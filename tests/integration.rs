use std::fs;
use std::process::Command;

#[test]
fn test_scan_temp_directory() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path();

    fs::create_dir_all(base.join("big")).unwrap();
    fs::create_dir_all(base.join("small")).unwrap();
    fs::write(base.join("big/data.bin"), vec![0u8; 50_000]).unwrap();
    fs::write(base.join("small/note.txt"), vec![0u8; 500]).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_disksizescan"))
        .arg(base.to_str().unwrap())
        .arg("-n")
        .arg("10")
        .output()
        .expect("failed to run disksizescan");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("big"), "should list 'big' folder");
    assert!(stdout.contains("small"), "should list 'small' folder");
    assert!(stdout.contains("Scanned"), "should show summary line");
}

#[test]
fn test_bytes_flag() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path();

    fs::create_dir_all(base.join("folder")).unwrap();
    fs::write(base.join("folder/f.bin"), vec![0u8; 2048]).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_disksizescan"))
        .arg(base.to_str().unwrap())
        .arg("--bytes")
        .output()
        .expect("failed to run");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("2048"), "should show raw byte count");
}

#[test]
fn test_invalid_path() {
    let output = Command::new(env!("CARGO_BIN_EXE_disksizescan"))
        .arg("/nonexistent/path/xyz")
        .output()
        .expect("failed to run");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Error"), "should print error message");
}

#[test]
fn test_min_size_flag() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path();

    fs::create_dir_all(base.join("big")).unwrap();
    fs::create_dir_all(base.join("tiny")).unwrap();
    fs::write(base.join("big/data.bin"), vec![0u8; 1_048_576]).unwrap(); // 1 MB
    fs::write(base.join("tiny/small.txt"), vec![0u8; 100]).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_disksizescan"))
        .arg(base.to_str().unwrap())
        .arg("--min-size")
        .arg("1MB")
        .output()
        .expect("failed to run");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("big"), "should list big folder");
    assert!(!stdout.contains("tiny"), "should filter out tiny folder");
}

#[test]
fn test_hidden_excluded_by_default() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path();

    fs::create_dir_all(base.join(".hidden")).unwrap();
    fs::create_dir_all(base.join("visible")).unwrap();
    fs::write(base.join(".hidden/file.txt"), vec![0u8; 1000]).unwrap();
    fs::write(base.join("visible/file.txt"), vec![0u8; 1000]).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_disksizescan"))
        .arg(base.to_str().unwrap())
        .output()
        .expect("failed to run");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("visible"), "should show visible folder");
    assert!(!stdout.contains(".hidden"), "should hide hidden folder by default");
}

#[test]
fn test_hidden_included_with_all_flag() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path();

    fs::create_dir_all(base.join(".hidden")).unwrap();
    fs::create_dir_all(base.join("visible")).unwrap();
    fs::write(base.join(".hidden/file.txt"), vec![0u8; 1000]).unwrap();
    fs::write(base.join("visible/file.txt"), vec![0u8; 1000]).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_disksizescan"))
        .arg(base.to_str().unwrap())
        .arg("--all")
        .output()
        .expect("failed to run");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("visible"), "should show visible folder");
    assert!(stdout.contains(".hidden"), "should show hidden folder with --all");
}
