use std::path::{Path, PathBuf};

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn test_binary() -> PathBuf {
    match std::env::var_os("GGEN_BIN") {
        Some(bin) if !bin.is_empty() => PathBuf::from(bin),
        _ => root()
            .join("target/debug")
            .join(if cfg!(windows) { "ggen.exe" } else { "ggen" }),
    }
}

/// Links `exe` to the binary under test.
pub fn link_test_binary(exe: &Path) {
    std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(test_binary(), exe).unwrap();
    #[cfg(windows)]
    std::fs::copy(test_binary(), exe).unwrap();
}

/// Writes an executable script from another process, so that a fork of a concurrent test does not
/// hold it open for writing when it runs.
#[cfg(unix)]
pub fn write_script(path: &Path, script: &str) {
    let mut cp = std::process::Command::new("sh")
        .args(["-c", "cat > \"$0\" && chmod 755 \"$0\""])
        .arg(path)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut cp.stdin.take().unwrap(), script.as_bytes()).unwrap();
    assert!(cp.wait().unwrap().success());
}
