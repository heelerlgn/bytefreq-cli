//! Integration checks that exercise the compiled binary end to end.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn fixture(name: &str, bytes: &[u8]) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!("bfreq-{}-{name}", std::process::id()));
    fs::write(&path, bytes).expect("write fixture");
    path
}

fn bfreq() -> Command {
    Command::new(env!("CARGO_BIN_EXE_bytefreq-cli"))
}

#[test]
fn prints_entropy_for_ascii_input() {
    let path = fixture("ascii.bin", b"abababab");
    let output = bfreq()
        .arg(&path)
        .arg("--top")
        .arg("2")
        .output()
        .expect("run bfreq");
    let _ = fs::remove_file(&path);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("entropy: 1.0000 bits/byte"), "{stdout}");
    assert!(stdout.contains("0x61"), "{stdout}");
}

#[test]
fn rejects_empty_file() {
    let path = fixture("empty.bin", b"");
    let output = bfreq().arg(&path).output().expect("run bfreq");
    let _ = fs::remove_file(&path);
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn rejects_zero_top() {
    let path = fixture("zero.bin", b"xyz");
    let output = bfreq()
        .arg(&path)
        .arg("--top")
        .arg("0")
        .output()
        .expect("run bfreq");
    let _ = fs::remove_file(&path);
    assert_eq!(output.status.code(), Some(2));
}
