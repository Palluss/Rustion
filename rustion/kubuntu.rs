// SPDX-License-Identifier: GPL-3.0-only
use std::{
    env,
    ffi::{OsStr, OsString},
    fs::{self, File},
    io::{self, Error, ErrorKind, Read, Write},
    os::unix::{fs::OpenOptionsExt, process::CommandExt},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
};

type Palette<'a> = [&'a str; 5];
const SVG: &str = include_str!("../logos/Rustion/rustion.svg");
const BROWN: [&str; 5] = ["#75402B", "#B76C43", "#E6AD79", "#321B13", "#A8522A"];
const BLUE: [&str; 5] = ["#1967D2", "#669DF6", "#AECBFA", "#000000", "#1A73E8"];
const MULTI: [&str; 5] = ["#DA5141", "#138677", "#F2B547", "#FFF3D9", "#38519E"];
const MAX_PREFS: u64 = 256;
const LOCK_TRIES: usize = 250;
const LOCK_DELAY: Duration = Duration::from_millis(8);

fn invalid(message: &str) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}

fn render(colors: &Palette) -> io::Result<String> {
    let mut svg = SVG.to_owned();
    for (old, new) in BROWN.iter().zip(colors) {
        if new.len() != 7
            || !new.starts_with('#')
            || !new.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
        {
            return Err(invalid("Informe cinco cores #RRGGBB"));
        }
        // Read positions from the original so swaps work. Leave the clip path intact.
        let start = SVG
            .find(old)
            .ok_or_else(|| Error::other("SVG incompatível"))?;
        svg.replace_range(start..start + old.len(), new);
    }
    Ok(svg)
}

fn dialog(title: &str, args: &[&str]) -> io::Result<Option<String>> {
    let out = Command::new("kdialog")
        .args(["--title", title])
        .args(args)
        .output()?;
    match out.status.code() {
        Some(0) => String::from_utf8(out.stdout)
            .map(|s| Some(s.trim().to_owned()))
            .map_err(|_| invalid("Resposta inválida do KDialog")),
        Some(1) => Ok(None),
        _ => Err(Error::other(format!(
            "KDialog ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ))),
    }
}

fn customize() -> io::Result<Option<[String; 5]>> {
    const MENU: [&str; 10] = [
        "--menu",
        "Ícone do Rustion",
        "brown",
        "Rustion",
        "blue",
        "Thorium",
        "multi",
        "Multicor",
        "custom",
        "Escolher cinco cores",
    ];
    let choice = dialog("Rustion", &MENU)?;
    let preset = match choice.as_deref() {
        None => return Ok(None),
        Some("brown") => BROWN,
        Some("blue") => BLUE,
        Some("multi") => MULTI,
        Some("custom") => {
            let mut chosen = BROWN.map(String::from);
            for (label, color) in ["Topo", "Esquerda", "Direita", "Anel", "Centro"]
                .into_iter()
                .zip(&mut chosen)
            {
                let Some(value) = dialog(label, &["--default", color, "--getcolor"])? else {
                    return Ok(None);
                };
                *color = value;
            }
            return Ok(Some(chosen));
        }
        _ => return Err(invalid("Opção inválida do KDialog")),
    };
    Ok(Some(preset.map(String::from)))
}

fn path_text(path: &Path) -> io::Result<&str> {
    let text = path.to_str().ok_or_else(|| invalid("Caminho sem UTF-8"))?;
    if !path.is_absolute() || text.chars().any(char::is_control) {
        return Err(invalid("Caminho inválido para o atalho"));
    }
    Ok(text)
}

fn desktop(exe: &Path, icon: &Path) -> io::Result<String> {
    // Exec has a second escaping pass after desktop string decoding.
    let bin = path_text(exe)?;
    if bin.contains(['\\', '"', '$', '`', '%']) {
        return Err(invalid("Caractere reservado em Exec"));
    }
    let icon = path_text(icon)?.replace('\\', r"\\");
    Ok(format!(
        "[Desktop Entry]\n\
Type=Application\n\
Name=Rustion (Preview)\n\
Comment=Thorium M159 com perfil separado\n\
Exec=\"{bin}\"\n\
Icon={icon}\n\
Categories=Network;WebBrowser;\n\
StartupWMClass=Rustion\n\
Actions=Customize;\n\n\
[Desktop Action Customize]\n\
Name=Personalizar ícone\n\
Exec=\"{bin}\" --customize\n"
    ))
}

fn read_text(path: &Path, limit: u64) -> io::Result<String> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(invalid("Arquivo de configuração inválido"));
    }
    let mut text = String::new();
    File::open(path)?
        .take(limit + 1)
        .read_to_string(&mut text)?;
    if text.len() as u64 > limit {
        return Err(invalid("Arquivo de configuração muito grande"));
    }
    Ok(text)
}

fn read_palette(path: &Path) -> io::Result<String> {
    match read_text(path, MAX_PREFS) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(BROWN.join(" ")),
        result => result,
    }
}

fn lock(dir: &File) -> io::Result<()> {
    for _ in 0..LOCK_TRIES {
        match dir.try_lock() {
            Ok(()) => return Ok(()),
            Err(fs::TryLockError::WouldBlock) => thread::sleep(LOCK_DELAY),
            Err(fs::TryLockError::Error(e)) => return Err(e),
        }
    }
    Err(Error::new(
        ErrorKind::TimedOut,
        "Outra personalização em andamento",
    ))
}

fn discard(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

fn stage(path: &Path, text: &str) -> io::Result<()> {
    let mut file = File::options()
        .write(true)
        .create_new(true)
        .mode(0o644)
        .open(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

fn matches_file(path: &Path, text: &str) -> bool {
    read_text(path, text.len() as u64).is_ok_and(|saved| saved == text)
}

fn recover(dir: &File, draft: &Path, pending: &Path, prefs: &Path) -> io::Result<()> {
    // The desktop rename commits the choice. Recover before reading the palette.
    if draft.try_exists()? || draft.is_symlink() {
        discard(pending)?;
        dir.sync_all()?;
        discard(draft)?;
    } else if pending.is_symlink() {
        discard(pending)?;
    } else if pending.try_exists()? {
        fs::rename(pending, prefs)?;
        dir.sync_all()?;
    }
    Ok(())
}

fn configure(data: &Path, exe: &Path, selection: Option<Palette>) -> io::Result<()> {
    let icons = data.join("rustion");
    let apps = data.join("applications");
    fs::create_dir_all(&icons)?;
    let dir = File::open(&icons)?;
    lock(&dir)?;
    fs::create_dir_all(&apps)?;
    let menu = File::open(&apps)?;
    let prefs = icons.join("palette");
    let pending = icons.join(".palette.tmp");
    let shortcut = apps.join("rustion.desktop");
    let draft = apps.join(".rustion.desktop.tmp");
    let image = icons.join(".icon.tmp");
    recover(&dir, &draft, &pending, &prefs)?;
    discard(&image)?;
    let saved;
    let colors = if let Some(colors) = selection {
        colors
    } else {
        saved = read_palette(&prefs)?;
        saved
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| invalid("Paleta inválida. Use --colors ou --customize"))?
    };
    let svg = render(&colors)?;
    let icon = icons.join(format!("{}.svg", colors.join("").replace('#', "")));
    let entry = desktop(exe, &icon)?;
    if prefs.is_dir() || shortcut.is_dir() {
        return Err(invalid("Destino de configuração é uma pasta"));
    }
    let palette = colors.join(" ");
    if matches_file(&prefs, &palette)
        && matches_file(&shortcut, &entry)
        && matches_file(&icon, &svg)
    {
        return Ok(());
    }
    stage(&image, &svg)?;
    fs::rename(&image, icon)?;
    dir.sync_all()?;
    stage(&draft, &entry)?;
    menu.sync_all()?;
    stage(&pending, &palette)?;
    dir.sync_all()?;
    fs::rename(&draft, shortcut)?;
    menu.sync_all()?;
    fs::rename(pending, prefs)?;
    dir.sync_all()
}

fn supported(avx2: bool, fma_f16c: bool, skx: bool) -> bool {
    avx2 && fma_f16c && (!cfg!(avx512) || skx)
}

// Keep the launcher baseline-safe so it can reject incompatible CPUs before exec.
fn cpu_supported() -> bool {
    use std::is_x86_feature_detected as has;
    supported(
        has!("avx2"),
        has!("fma") && has!("f16c"),
        has!("avx512f")
            && has!("avx512cd")
            && has!("avx512vl")
            && has!("avx512bw")
            && has!("avx512dq"),
    )
}

fn engine(exe: &Path, compatible: bool) -> io::Result<PathBuf> {
    if !compatible {
        return Err(Error::new(
            ErrorKind::Unsupported,
            if cfg!(avx512) {
                "Rustion requer AVX-512 SKX, AVX2, FMA e F16C"
            } else {
                "Rustion requer AVX2, FMA e F16C"
            },
        ));
    }
    if exe == Path::new("/usr/lib/rustion/rustion") {
        return Ok(PathBuf::from("/opt/chromium.org/thorium/thorium"));
    }
    Ok(exe
        .parent()
        .ok_or_else(|| invalid("Executável inválido"))?
        .join(if cfg!(avx512) {
            "packages/m159-avx512"
        } else {
            "packages/m159"
        })
        .join("opt/chromium.org/thorium/thorium"))
}

fn launch(home: &Path, exe: &Path, smoke: bool) -> io::Result<()> {
    let bin = engine(exe, cpu_supported())?;
    let mut cmd = Command::new(&bin);
    let mut profile = OsString::from("--user-data-dir=");
    profile.push(home.join(".config/rustion-preview"));
    cmd.arg(profile).args([
        "--class=Rustion",
        "--no-first-run",
        "--no-default-browser-check",
    ]);
    if smoke {
        cmd.args([
            "--headless",
            "--disable-background-networking",
            "--dump-dom",
            "data:text/html,<title>Rustion M159</title>",
        ]);
    }
    let e = cmd.exec();
    Err(Error::new(
        e.kind(),
        format!("Thorium M159 em {}: {e}", bin.display()),
    ))
}

fn run() -> io::Result<()> {
    let home = env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or_else(|| invalid("HOME deve ser absoluto"))?;
    let exe = env::current_exe()?;
    let mut args = env::args_os().skip(1);
    let Some(mode) = args.next() else {
        return launch(&home, &exe, false);
    };
    let data = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home.join(".local/share"));
    dispatch(&home, &exe, &data, &mode, args)
}

fn dispatch(
    home: &Path,
    exe: &Path,
    data: &Path,
    mode: &OsStr,
    mut args: impl Iterator<Item = OsString>,
) -> io::Result<()> {
    if mode != "--colors" && args.next().is_some() {
        return Err(invalid("Argumentos extras"));
    }
    let selection = match mode.to_str() {
        Some("--smoke-test") => return launch(home, exe, true),
        Some("--install") => None,
        Some("--customize") => match customize()? {
            Some(colors) => Some(colors),
            None => return Ok(()),
        },
        Some("--colors") => {
            let mut colors = [const { String::new() }; 5];
            for color in &mut colors {
                *color = args
                    .next()
                    .and_then(|s| s.into_string().ok())
                    .ok_or_else(|| invalid("Informe cinco cores #RRGGBB"))?;
            }
            if args.next().is_some() {
                return Err(invalid("Argumentos extras"));
            }
            Some(colors)
        }
        _ => return Err(invalid("Opção inválida")),
    };
    configure(
        data,
        exe,
        selection.as_ref().map(|p| p.each_ref().map(String::as_str)),
    )
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Rustion: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests;
