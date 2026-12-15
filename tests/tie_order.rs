//! Checks that equal-count byte values come back in ascending order.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn fixture() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!("bfreq-ties-{}.bin", std::process::id()));
    fs::write(&path, [0x03u8, 0x01, 0x02]).expect("write fixture");
    path
}

#[test]
fn ties_are_ordered_by_byte_value() {
    let path = fixture();
    let output = Command::new(env!("CARGO_BIN_EXE_bytefreq-cli"))
        .arg(&path)
        .arg("--top")
        .arg("3")
        .output()
        .expect("run bfreq");
    let _ = fs::remove_file(&path);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let first = stdout.find("0x01").expect("row for 0x01");
    let second = stdout.find("0x02").expect("row for 0x02");
    let third = stdout.find("0x03").expect("row for 0x03");
    assert!(first < second && second < third, "{stdout}");
}
