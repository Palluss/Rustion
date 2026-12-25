// SPDX-License-Identifier: GPL-3.0-only
// Orçamento do inicializador: 400 linhas, sem dependências.
use super::*;
use std::os::unix::fs::MetadataExt;

#[test]
fn palette() -> io::Result<()> {
    assert_eq!(render(&BROWN)?, SVG);
    let mut swapped = BROWN;
    swapped.swap(0, 1);
    let result = render(&swapped)?;
    for color in BROWN {
        assert_eq!(result.matches(color).count(), SVG.matches(color).count());
    }
    for bad in [
        "", "1234567", "#12345", "#1234567", "#xxxxxx", "#1234é", "#00000\n",
    ] {
        assert!(render(&[bad; 5]).is_err());
    }
    assert_eq!(render(&["#abcdef"; 5])?.matches("#abcdef").count(), 5);
    Ok(())
}

#[test]
fn engine_paths() -> io::Result<()> {
    assert_eq!(
        engine(Path::new("/usr/lib/rustion/rustion"), true)?,
        Path::new("/opt/chromium.org/thorium/thorium")
    );
    let exe = Path::new("/tmp/ó a/rustion");
    assert_eq!(
        engine(exe, true)?,
        Path::new(if cfg!(avx512) {
            "/tmp/ó a/packages/m159-avx512/opt/chromium.org/thorium/thorium"
        } else {
            "/tmp/ó a/packages/m159/opt/chromium.org/thorium/thorium"
        })
    );
    assert!(engine(exe, false).is_err());
    assert!(engine(Path::new("/"), true).is_err());
    Ok(())
}

#[test]
fn desktop_paths() -> io::Result<()> {
    for invalid in ["", "relative", "/a\nExec=x", "/a\r", "/a\t"] {
        assert!(desktop(Path::new(invalid), Path::new("/icon")).is_err());
        assert!(desktop(Path::new("/exe"), Path::new(invalid)).is_err());
    }
    let entry = desktop(Path::new("/á b"), Path::new("/a b.svg"))?;
    assert_eq!(entry.matches("Exec=\"/á b\"").count(), 2);
    assert!(entry.contains("Icon=/a b.svg\n"));
    Ok(())
}

#[test]
fn persistence() -> io::Result<()> {
    let data = env::temp_dir().join(format!("rustion test {}", std::process::id()));
    fs::create_dir(&data)?;
    let exe = Path::new("/tmp/exec");
    let prefs = data.join("rustion/palette");
    let entry = data.join("applications/rustion.desktop");
    configure(&data, exe, None)?;
    assert_eq!(fs::read_to_string(&prefs)?, BROWN.join(" "));
    configure(&data, exe, Some(BLUE))?;
    let expected = fs::read_to_string(&entry)?;
    let inode = entry.metadata()?.ino();
    configure(&data, exe, None)?;
    assert_eq!(entry.metadata()?.ino(), inode);
    let icon = Path::new(
        expected
            .lines()
            .find_map(|l| l.strip_prefix("Icon="))
            .ok_or_else(|| invalid("Icon required"))?,
    );
    let target = data.join("copy.svg");
    fs::rename(icon, &target)?;
    std::os::unix::fs::symlink(&target, icon)?;
    configure(&data, exe, None)?;
    assert!(!icon.is_symlink());
    assert_eq!(fs::read_to_string(&target)?, render(&BLUE)?);
    fs::write(icon, "x".repeat(SVG.len()))?;
    configure(&data, exe, None)?;
    assert_eq!(fs::read_to_string(icon)?, render(&BLUE)?);
    fs::write(&entry, "broken")?;
    configure(&data, exe, None)?;
    assert_eq!(fs::read_to_string(&entry)?, expected);
    fs::remove_file(&entry)?;
    fs::create_dir(&entry)?;
    assert!(configure(&data, exe, Some(MULTI)).is_err());
    assert_eq!(fs::read_to_string(&prefs)?, BLUE.join(" "));
    fs::remove_dir(&entry)?;
    for bad in [
        String::new(),
        BROWN[..4].join(" "),
        [BROWN.join(" "), BLUE.join(" ")].join(" "),
        " ".repeat(4096),
    ] {
        fs::write(&prefs, bad)?;
        assert!(configure(&data, exe, None).is_err());
        assert!(!entry.exists());
    }
    configure(&data, exe, Some(MULTI))?;
    assert_eq!(fs::read_to_string(&prefs)?, MULTI.join(" "));
    fs::remove_dir_all(data)
}

#[test]
fn recovery() -> io::Result<()> {
    let data = env::temp_dir().join(format!("rustion recovery {}", std::process::id()));
    fs::create_dir(&data)?;
    let exe = Path::new("/tmp/exec");
    let prefs = data.join("rustion/palette");
    let pending = data.join("rustion/.palette.tmp");
    let draft = data.join("applications/.rustion.desktop.tmp");
    configure(&data, exe, None)?;
    fs::write(&pending, "partial")?;
    fs::write(&draft, "partial")?;
    configure(&data, exe, None)?;
    assert_eq!(fs::read_to_string(&prefs)?, BROWN.join(" "));
    fs::write(&pending, BLUE.join(" "))?;
    configure(&data, exe, None)?;
    assert_eq!(fs::read_to_string(&prefs)?, BLUE.join(" "));
    assert!(!pending.exists());
    assert!(!draft.exists());
    std::os::unix::fs::symlink(&draft, &pending)?;
    configure(&data, exe, None)?;
    assert_eq!(fs::read_to_string(&prefs)?, BLUE.join(" "));
    std::os::unix::fs::symlink(&pending, &draft)?;
    configure(&data, exe, None)?;
    assert!(!draft.is_symlink());
    fs::remove_dir_all(data)
}

#[test]
fn cli() -> io::Result<()> {
    let data = env::temp_dir().join(format!("rustion cli {}", std::process::id()));
    fs::create_dir(&data)?;
    let call = |mode: &str, args: &[&str]| {
        dispatch(
            &data,
            Path::new("/tmp/exec"),
            &data,
            mode.as_ref(),
            args.iter().map(OsString::from),
        )
    };
    for mode in [
        "--smoke-test",
        "--install",
        "--customize",
        "--colors",
        "--bad",
    ] {
        assert!(call(mode, &["extra"]).is_err());
    }
    assert!(call("--colors", &[]).is_err());
    assert!(call("--colors", &["#000000"; 6]).is_err());
    assert!(call("--bad", &[]).is_err());
    call("--colors", &BLUE)?;
    let prefs = data.join("rustion/palette");
    assert_eq!(fs::read_to_string(&prefs)?, BLUE.join(" "));
    let full = format!("{:256}", BLUE.join(" "));
    fs::write(&prefs, &full)?;
    assert_eq!(read_palette(&prefs)?, full);
    fs::write(&prefs, format!("{full}x"))?;
    assert!(read_palette(&prefs).is_err());
    fs::remove_file(&prefs)?;
    fs::create_dir(&prefs)?;
    let shortcut = data.join("applications/rustion.desktop");
    let before = fs::read(&shortcut)?;
    assert!(call("--colors", &MULTI).is_err());
    assert_eq!(fs::read(&shortcut)?, before);
    fs::remove_dir_all(data)
}

#[test]
fn cpu_requirements() {
    assert!(supported(true, true, true));
    assert!(!supported(false, true, true));
    assert!(!supported(true, false, true));
    assert_eq!(supported(true, true, false), !cfg!(avx512));
}
