// SPDX-License-Identifier: GPL-3.0-only
// Teto de 320 linhas para o inicializador.
use super::*;
use std::env;

#[test]
fn cpu_matrix() {
    for mask in 0..=255 {
        let features = std::array::from_fn(|i| mask & (1 << i) != 0);
        assert_eq!(
            compatible(features),
            if cfg!(avx512) {
                mask == 255
            } else {
                mask & 7 == 7
            }
        );
    }
}

#[test]
fn profile_and_sandbox() {
    let root = Path::new(r"C:\Usuário com espaço\Rustion");
    let cmd = browser(root);
    assert_eq!(
        cmd.get_args().collect::<Vec<_>>(),
        [
            r"--user-data-dir=C:\Usuário com espaço\Rustion\Profile",
            "--no-first-run",
            "--no-default-browser-check"
        ]
    );
    assert_eq!(cmd.get_program(), root.join(r"Engine\BIN\thorium.exe"));
    assert_eq!(
        cmd.get_current_dir(),
        Some(root.join(r"Engine\BIN").as_path())
    );
}

#[test]
fn integrity() -> io::Result<()> {
    let mut input = &b"abc"[..];
    assert_eq!(
        sha256(&mut input, 3)?,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert!(sha256(&mut &b"ab"[..], 3).is_err());
    assert!(sha256(&mut &b"abcd"[..], 3).is_err());
    assert!(verify(&mut &b"abc"[..], 3, ZIP_HASH).is_err());
    Ok(())
}

#[test]
fn interrupted_and_concurrent() -> io::Result<()> {
    let root = env::temp_dir().join(format!("Rustion prévia {}", std::process::id()));
    fs::create_dir(&root)?;
    let lock = reserve(&root)?;
    assert!(reserve(&root).is_err());
    assert!(prepare(&root).is_err());
    assert!(!root.join("Download").try_exists()?);
    assert!(!root.join("Engine").try_exists()?);
    drop(lock);
    let retry = reserve(&root)?;
    let engine = root.join("Engine");
    fs::create_dir_all(engine.join("BIN"))?;
    assert!(check_engine(&engine).is_err());
    fs::write(engine.join("BIN/thorium.exe"), b"fake")?;
    assert!(check_engine(&engine).is_err());
    drop(retry);
    fs::remove_dir_all(root)
}

#[test]
#[ignore = "Requires the official ZIP in the current directory"]
fn official_archive() -> io::Result<()> {
    let mut file = File::open(archive())?;
    verify(&mut file, ZIP_SIZE, ZIP_HASH)
}

#[test]
#[ignore = "Downloads and extracts the pinned release without starting the browser"]
fn live_setup() -> io::Result<()> {
    let root = env::temp_dir().join(format!("Rustion real é {}", std::process::id()));
    fs::create_dir(&root)?;
    let stage = root.join("Download");
    fs::create_dir(&stage)?;
    fs::write(stage.join("motor.zip"), b"incomplete")?;
    let profile = root.join("Profile");
    fs::create_dir(&profile)?;
    let marker = profile.join("data");
    fs::write(&marker, b"original")?;
    prepare(&root)?;
    assert!(!stage.try_exists()?);
    let engine = root.join("Engine");
    let bin = engine.join("BIN");
    assert!(bin.join("thorium.exe").is_file());
    assert!(bin.join(VERSION).join("chrome.dll").is_file());
    assert!(!engine.join("THORIUM.BAT").try_exists()?);
    assert!(!engine.join("USER_DATA").try_exists()?);
    assert_eq!(
        fs::read_to_string(bin.join("thor_ver"))?,
        format!("Win\n{CPU}\n")
    );
    let exe = bin.join("thorium.exe");
    let created = exe.metadata()?.created()?;
    prepare(&root)?;
    assert_eq!(exe.metadata()?.created()?, created);
    fs::write(bin.join(VERSION).join("chrome.dll"), b"tampered")?;
    assert!(prepare(&root).is_err());
    assert!(!stage.try_exists()?);
    fs::write(&exe, b"invalid")?;
    assert!(prepare(&root).is_err());
    assert_eq!(fs::read(&exe)?, b"invalid");
    assert_eq!(fs::read(marker)?, b"original");
    fs::remove_dir_all(root)
}

#[test]
fn hash_boundaries() -> io::Result<()> {
    for (len, expected) in [
        (
            0,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        ),
        (
            16383,
            "2e1023f5ad46df0d01aa4b73ce3db452ed0a768387949efa5a858b532b763012",
        ),
        (
            16384,
            "f3336bea752b5a28743033dd2c844a4a63fba08871aaee2586a2bf2d69be83a2",
        ),
        (
            16385,
            "608b801060d579a7b659a01755259a13dec8853b97d3d8062763c97ffac6ddae",
        ),
    ] {
        let data = vec![b'a'; len];
        assert_eq!(sha256(&mut data.as_slice(), len as u64)?, expected);
        assert!(verify(&mut data.as_slice(), len as u64, expected).is_ok());
    }
    Ok(())
}

#[test]
fn system_paths_and_exit_codes() -> io::Result<()> {
    let system = folder(0x25)?;
    assert!(system.is_absolute());
    assert_ne!(system, folder(0x1c)?);
    assert!(folder(-1).is_err());
    let mut cmd = Command::new(system.join("cmd.exe"));
    cmd.args(["/d", "/c", "exit", "1"]);
    assert!(run(&mut cmd, 10).is_err());
    assert!(run(&mut Command::new(system.join("nonexistent-rustion.exe")), 4).is_err());
    assert!(run(
        Command::new(system.join("cmd.exe")).args(["/d", "/c", "exit", "0"]),
        4
    )
    .is_ok());
    Ok(())
}
