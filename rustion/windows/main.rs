// SPDX-License-Identifier: GPL-3.0-only
mod hash;

use hash::sha256;
use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Error, Read},
    os::windows::{ffi::OsStringExt, fs::OpenOptionsExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    thread,
    time::Duration,
};

const VERSION: &str = "159.0.8154.74";
const AVX512: bool = cfg!(avx512);
const CPU: &str = if AVX512 { "AVX512" } else { "AVX2" };
const ZIP_SIZE: u64 = if AVX512 { 380_894_420 } else { 381_008_144 };
const ZIP_HASH: &str = if AVX512 {
    "ca984eb5d1354ce01aa4d9dae2273e7f321962efe2bd84d13fac359fe3f8d69a"
} else {
    "939351347d9833abd79dfd21f2a299a3367960f97dbde5921af0a60209e49750"
};
const EXE_HASH: &str = if AVX512 {
    "6b4a81403b5d127e09a413a936402e25d23f788a2d5fd67b1142658e75ba6515"
} else {
    "1df29296b3644e5eedda6e706acbd53e83c239a15a9523b767c5cd4c7e1f9af4"
};

fn archive() -> String {
    format!("Thorium_{CPU}_{VERSION}.zip")
}

fn compatible(features: [bool; 8]) -> bool {
    features[..if AVX512 { 8 } else { 3 }].iter().all(|&ok| ok)
}

fn check_cpu() -> io::Result<()> {
    use std::is_x86_feature_detected as has;
    if !compatible([
        has!("avx2"),
        has!("fma"),
        has!("f16c"),
        has!("avx512f"),
        has!("avx512cd"),
        has!("avx512vl"),
        has!("avx512bw"),
        has!("avx512dq"),
    ]) {
        return Err(Error::other(if AVX512 {
            "AVX-512 SKX indisponível. Experimente o Rustion AVX2."
        } else {
            "O Rustion requer AVX2, FMA e F16C."
        }));
    }
    Ok(())
}

#[link(name = "shell32")]
extern "system" {
    fn SHGetFolderPathW(hwnd: usize, id: i32, token: usize, flags: u32, path: *mut u16) -> i32;
}
#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(hwnd: usize, message: *const u16, title: *const u16, flags: u32) -> i32;
}

fn folder(id: i32) -> io::Result<PathBuf> {
    let mut buf = [0; 260];
    // SAFETY: SHGetFolderPathW requires a writable MAX_PATH buffer.
    let result = unsafe { SHGetFolderPathW(0, id, 0, 0, buf.as_mut_ptr()) };
    let len = buf.iter().position(|&n| n == 0).unwrap_or(0);
    let path = PathBuf::from(OsString::from_wide(&buf[..len]));
    if result != 0 {
        return Err(Error::other(format!("Pasta do Windows {id}: {result:#x}")));
    }
    if !path.is_absolute() {
        return Err(Error::other("Pasta sem caminho absoluto"));
    }
    Ok(path)
}

fn verify(reader: &mut impl Read, size: u64, expected: &str) -> io::Result<()> {
    if sha256(reader, size)? != expected {
        return Err(Error::other("SHA-256 incorreto. Abertura cancelada."));
    }
    Ok(())
}

fn check_engine(engine: &Path) -> io::Result<()> {
    let bin = engine.join("BIN");
    let mut exe = File::open(bin.join("thorium.exe"))?;
    let size = if AVX512 { 4_796_928 } else { 4_800_512 };
    verify(&mut exe, size, EXE_HASH)?;
    let mut dll = File::open(bin.join(VERSION).join("chrome.dll"))?;
    let (size, hash) = if AVX512 {
        (
            331_468_288,
            "79469a103b466b73a51a9b68ba52ace9177ce5be87782e8ba0afa2cf67233dd8",
        )
    } else {
        (
            332_097_536,
            "156df226f35afd37fe52878138ad96c9ae9e6f9f2586210ddc50c299b1b838a6",
        )
    };
    verify(&mut dll, size, hash)
}

fn reserve(root: &Path) -> io::Result<File> {
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(root.join("setup.lock"))?;
    file.try_lock()
        .map_err(|e| Error::other(format!("Instalação ocupada: {e}")))?;
    Ok(file)
}

fn run(cmd: &mut Command, seconds: u32) -> io::Result<()> {
    let mut child = cmd.spawn()?;
    for _ in 0..seconds * 5 {
        if let Some(status) = child.try_wait()? {
            return if status.success() {
                Ok(())
            } else {
                Err(Error::other(format!("{cmd:?}: {status}")))
            };
        }
        thread::sleep(Duration::from_millis(200));
    }
    child.kill()?;
    child.wait()?;
    Err(Error::other("Tempo esgotado. Tente novamente."))
}

fn install(stage: &Path, engine: &Path) -> io::Result<()> {
    const SYSTEM: i32 = 0x25;
    let system = folder(SYSTEM)?;
    let url = format!(
        "https://github.com/gz83/thorium/releases/download/M{VERSION}/{}",
        archive()
    );
    println!("Rustion {CPU} | Baixando Thorium {VERSION} (381 MB)...");
    run(
        Command::new(system.join("curl.exe"))
            .current_dir(stage)
            .args(["-q", "--fail", "--location", "--progress-bar"])
            .args(["--proto", "=https", "--proto-redir", "=https"])
            .args(["--max-redirs", "5", "--connect-timeout", "30"])
            .args(["--max-time", "1800", "--max-filesize"])
            .arg(ZIP_SIZE.to_string())
            .args(["-o", "motor.zip", &url]),
        1810,
    )?;
    println!("Verificando SHA-256...");
    // Keep the file open without write/delete sharing until tar exits.
    let mut zip = File::options()
        .read(true)
        .share_mode(1)
        .open(stage.join("motor.zip"))?;
    verify(&mut zip, ZIP_SIZE, ZIP_HASH)?;
    println!("Extraindo...");
    let unpacked = stage.join("unpacked");
    fs::create_dir(&unpacked)?;
    run(
        Command::new(system.join("tar.exe"))
            .current_dir(stage)
            .args(["-xf", "motor.zip", "-C", "unpacked", "BIN"]),
        600,
    )?;
    check_engine(&unpacked)?;
    fs::rename(unpacked, engine)
}

fn prepare(root: &Path) -> io::Result<()> {
    let engine = root.join("Engine");
    let _lock = reserve(root)?;
    if engine.try_exists()? {
        return check_engine(&engine);
    }
    let stage = root.join("Download");
    if stage.try_exists()? {
        fs::remove_dir_all(&stage)?;
    }
    fs::create_dir(&stage)?;
    let result = install(&stage, &engine);
    if let Err(err) = fs::remove_dir_all(&stage) {
        eprintln!("Limpeza: {err}");
    }
    result
}

fn browser(root: &Path) -> Command {
    let bin = root.join(r"Engine\BIN");
    let mut profile = OsString::from("--user-data-dir=");
    profile.push(root.join("Profile"));
    let mut cmd = Command::new(bin.join("thorium.exe"));
    cmd.current_dir(bin)
        .arg(profile)
        .arg("--no-first-run")
        .arg("--no-default-browser-check");
    cmd
}

fn desktop_install(root: &Path) -> io::Result<()> {
    let launcher = root.join("Rustion.exe");
    let source = std::env::current_exe()?;
    if launcher.exists() && launcher.canonicalize()? == source.canonicalize()? {
        return Ok(());
    }
    let _lock = reserve(root)?;
    let temp = root.join("Rustion.new");
    fs::copy(source, &temp)?;
    fs::rename(temp, &launcher)?;
    let link = folder(0x10)?.join(format!("Rustion {CPU}.lnk"));
    let shell = folder(0x25)?.join(r"WindowsPowerShell\v1.0\powershell.exe");
    run(
        Command::new(shell)
            .env("RUSTION_EXE", &launcher)
            .env("RUSTION_LINK", &link)
            .args(["-NoProfile", "-NonInteractive", "-Command"])
            .arg(include_str!("shortcut.ps1")),
        30,
    )?;
    if !link.is_file() {
        return Err(Error::other("Atalho ausente"));
    }
    Ok(())
}

fn launch() -> io::Result<()> {
    const LOCAL_APP_DATA: i32 = 0x1c;
    const DETACHED_PROCESS: u32 = 8;
    check_cpu()?;
    let root = folder(LOCAL_APP_DATA)?
        .join("Rustion")
        .join(format!("Preview-{VERSION}-{CPU}"));
    fs::create_dir_all(&root)?;
    prepare(&root)?;
    fs::create_dir_all(root.join("Profile"))?;
    let shortcut = desktop_install(&root);
    // The browser must outlive the bootstrapper.
    let _browser = browser(&root).creation_flags(DETACHED_PROCESS).spawn()?;
    shortcut.map_err(|e| {
        Error::other(format!(
            "Não foi possível instalar o atalho. Abra o EXE novamente. Pasta: {}. {e}",
            root.display()
        ))
    })
}

fn main() -> ExitCode {
    if let Err(err) = launch() {
        let text = format!("Rustion {CPU}\n{err}");
        eprintln!("{text}");
        let message: Vec<_> = text.encode_utf16().chain([0]).collect();
        let title: Vec<_> = "Rustion Preview\0".encode_utf16().collect();
        // SAFETY: both strings are NUL terminated and live through the dialog.
        // No action depends on the button; stderr also records the failure.
        unsafe { MessageBoxW(0, message.as_ptr(), title.as_ptr(), 0x10) };
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests;
