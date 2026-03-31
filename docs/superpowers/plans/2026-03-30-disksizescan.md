# DiskSizeScan Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a Rust CLI tool that recursively scans a directory using parallel traversal and displays the top N largest folders by size.

**Architecture:** Three-module design — `scanner` for parallel directory traversal via `jwalk`, `formatter` for human-readable size conversion and parsing, and `main` for CLI orchestration via `clap`. Hidden file filtering uses dot-prefix detection (Unix) and `FILE_ATTRIBUTE_HIDDEN` (Windows).

**Tech Stack:** Rust, jwalk 0.8, clap 4 (derive)

---

### Task 1: Project Setup

**Files:**
- Create: `Cargo.toml`
- Create: `src/main.rs`

- [ ] **Step 1: Initialize Cargo project**

```bash
cd Q:/src/DiskSizeScan
cargo init --name disksizescan
```

- [ ] **Step 2: Add dependencies to Cargo.toml**

Replace the generated `Cargo.toml` with:

```toml
[package]
name = "disksizescan"
version = "0.1.0"
edition = "2021"

[dependencies]
jwalk = "0.8"
clap = { version = "4", features = ["derive"] }
```

- [ ] **Step 3: Verify it compiles**

```bash
cargo build
```

Expected: Compiles successfully with no errors.

- [ ] **Step 4: Commit**

```bash
git init
git add Cargo.toml Cargo.lock src/main.rs
git commit -m "chore: initialize Rust project with jwalk and clap dependencies"
```

---

### Task 2: Formatter Module — `format_size`

**Files:**
- Create: `src/formatter.rs`
- Modify: `src/main.rs` (add `mod formatter;`)

- [ ] **Step 1: Add module declaration to main.rs**

In `src/main.rs`, replace the contents with:

```rust
mod formatter;

fn main() {
    println!("Hello, world!");
}
```

- [ ] **Step 2: Write failing tests for `format_size`**

Create `src/formatter.rs` with tests only:

```rust
pub fn format_size(bytes: u64) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(1023), "1023 B");
    }

    #[test]
    fn test_format_kilobytes() {
        assert_eq!(format_size(1024), "1.0 KB");
        assert_eq!(format_size(1536), "1.5 KB");
        assert_eq!(format_size(10240), "10.0 KB");
    }

    #[test]
    fn test_format_megabytes() {
        assert_eq!(format_size(1_048_576), "1.0 MB");
        assert_eq!(format_size(1_572_864), "1.5 MB");
    }

    #[test]
    fn test_format_gigabytes() {
        assert_eq!(format_size(1_073_741_824), "1.0 GB");
        assert_eq!(format_size(15_032_385_536), "14.0 GB");
    }

    #[test]
    fn test_format_terabytes() {
        assert_eq!(format_size(1_099_511_627_776), "1.0 TB");
    }
}
```

- [ ] **Step 3: Run tests to verify they fail**

```bash
cargo test --lib formatter
```

Expected: All 5 tests FAIL with `not yet implemented`.

- [ ] **Step 4: Implement `format_size`**

Replace the `todo!()` body of `format_size` in `src/formatter.rs`:

```rust
pub fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{} B", bytes);
    }
    let mut size = bytes as f64;
    let mut unit_index = 0;
    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }
    format!("{:.1} {}", size, UNITS[unit_index])
}
```

- [ ] **Step 5: Run tests to verify they pass**

```bash
cargo test --lib formatter
```

Expected: All 5 tests PASS.

- [ ] **Step 6: Commit**

```bash
git add src/formatter.rs src/main.rs
git commit -m "feat: add format_size for human-readable byte display"
```

---

### Task 3: Formatter Module — `parse_size`

**Files:**
- Modify: `src/formatter.rs`

- [ ] **Step 1: Write failing tests for `parse_size`**

Add to `src/formatter.rs` after the `format_size` function:

```rust
pub fn parse_size(input: &str) -> Result<u64, String> {
    todo!()
}
```

Add these tests to the existing `mod tests` block:

```rust
    #[test]
    fn test_parse_bytes() {
        assert_eq!(parse_size("100B").unwrap(), 100);
        assert_eq!(parse_size("0B").unwrap(), 0);
    }

    #[test]
    fn test_parse_kilobytes() {
        assert_eq!(parse_size("1KB").unwrap(), 1024);
        assert_eq!(parse_size("10KB").unwrap(), 10240);
    }

    #[test]
    fn test_parse_megabytes() {
        assert_eq!(parse_size("100MB").unwrap(), 104_857_600);
        assert_eq!(parse_size("1MB").unwrap(), 1_048_576);
    }

    #[test]
    fn test_parse_gigabytes() {
        assert_eq!(parse_size("1GB").unwrap(), 1_073_741_824);
        assert_eq!(parse_size("2GB").unwrap(), 2_147_483_648);
    }

    #[test]
    fn test_parse_terabytes() {
        assert_eq!(parse_size("1TB").unwrap(), 1_099_511_627_776);
    }

    #[test]
    fn test_parse_case_insensitive() {
        assert_eq!(parse_size("100mb").unwrap(), 104_857_600);
        assert_eq!(parse_size("1gb").unwrap(), 1_073_741_824);
    }

    #[test]
    fn test_parse_with_space() {
        assert_eq!(parse_size("100 MB").unwrap(), 104_857_600);
    }

    #[test]
    fn test_parse_invalid() {
        assert!(parse_size("abc").is_err());
        assert!(parse_size("").is_err());
        assert!(parse_size("100XB").is_err());
    }
```

- [ ] **Step 2: Run tests to verify they fail**

```bash
cargo test --lib formatter
```

Expected: New tests FAIL with `not yet implemented`, existing tests still pass.

- [ ] **Step 3: Implement `parse_size`**

Replace the `todo!()` body of `parse_size` in `src/formatter.rs`:

```rust
pub fn parse_size(input: &str) -> Result<u64, String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("empty size string".to_string());
    }

    let input_upper = input.to_uppercase();
    let (num_str, unit) = match input_upper.find(|c: char| c.is_alphabetic()) {
        Some(pos) => (input_upper[..pos].trim(), &input_upper[pos..]),
        None => return Err(format!("invalid size format: '{}'", input)),
    };

    let num: f64 = num_str
        .parse()
        .map_err(|_| format!("invalid number: '{}'", num_str))?;

    let multiplier: u64 = match unit.trim() {
        "B" => 1,
        "KB" => 1024,
        "MB" => 1024 * 1024,
        "GB" => 1024 * 1024 * 1024,
        "TB" => 1024 * 1024 * 1024 * 1024,
        other => return Err(format!("unknown unit: '{}'", other)),
    };

    Ok((num * multiplier as f64) as u64)
}
```

- [ ] **Step 4: Run tests to verify they pass**

```bash
cargo test --lib formatter
```

Expected: All formatter tests PASS.

- [ ] **Step 5: Commit**

```bash
git add src/formatter.rs
git commit -m "feat: add parse_size for human-readable size string parsing"
```

---

### Task 4: Scanner Module

**Files:**
- Create: `src/scanner.rs`
- Modify: `src/main.rs` (add `mod scanner;`)

- [ ] **Step 1: Add module declaration**

In `src/main.rs`, add `mod scanner;` so it reads:

```rust
mod formatter;
mod scanner;

fn main() {
    println!("Hello, world!");
}
```

- [ ] **Step 2: Write failing test for scanner**

Create `src/scanner.rs`:

```rust
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct ScanResult {
    pub dirs: Vec<(PathBuf, u64)>,
    pub total_dirs: usize,
}

pub fn scan(path: &Path, include_hidden: bool) -> ScanResult {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn create_test_dir() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path();

        // Create subdirectories
        fs::create_dir_all(base.join("large_folder")).unwrap();
        fs::create_dir_all(base.join("small_folder")).unwrap();
        fs::create_dir_all(base.join("nested/deep")).unwrap();
        fs::create_dir_all(base.join(".hidden_folder")).unwrap();

        // Write files of known sizes
        fs::write(base.join("large_folder/big.bin"), vec![0u8; 10_000]).unwrap();
        fs::write(base.join("small_folder/small.txt"), vec![0u8; 100]).unwrap();
        fs::write(base.join("nested/deep/file.dat"), vec![0u8; 5_000]).unwrap();
        fs::write(base.join(".hidden_folder/secret.txt"), vec![0u8; 3_000]).unwrap();

        dir
    }

    #[test]
    fn test_scan_finds_directories() {
        let dir = create_test_dir();
        let result = scan(dir.path(), true);
        assert!(result.total_dirs > 0);
        assert!(!result.dirs.is_empty());
    }

    #[test]
    fn test_scan_sizes_correct() {
        let dir = create_test_dir();
        let result = scan(dir.path(), true);
        let sizes: HashMap<_, _> = result
            .dirs
            .iter()
            .map(|(p, s)| (p.file_name().unwrap().to_str().unwrap().to_string(), *s))
            .collect();

        assert_eq!(*sizes.get("large_folder").unwrap(), 10_000);
        assert_eq!(*sizes.get("small_folder").unwrap(), 100);
        assert_eq!(*sizes.get("deep").unwrap(), 5_000);
    }

    #[test]
    fn test_scan_excludes_hidden() {
        let dir = create_test_dir();
        let result = scan(dir.path(), false);
        let names: Vec<String> = result
            .dirs
            .iter()
            .filter_map(|(p, _)| p.file_name()?.to_str().map(String::from))
            .collect();
        assert!(!names.contains(&".hidden_folder".to_string()));
    }

    #[test]
    fn test_scan_includes_hidden_when_flag_set() {
        let dir = create_test_dir();
        let result = scan(dir.path(), true);
        let names: Vec<String> = result
            .dirs
            .iter()
            .filter_map(|(p, _)| p.file_name()?.to_str().map(String::from))
            .collect();
        assert!(names.contains(&".hidden_folder".to_string()));
    }

    #[test]
    fn test_scan_bubbles_up_sizes() {
        let dir = create_test_dir();
        let result = scan(dir.path(), true);
        let sizes: HashMap<_, _> = result
            .dirs
            .iter()
            .map(|(p, s)| (p.file_name().unwrap().to_str().unwrap().to_string(), *s))
            .collect();

        // "nested" should include the size of "nested/deep/file.dat"
        assert_eq!(*sizes.get("nested").unwrap(), 5_000);
    }
}
```

- [ ] **Step 3: Add tempfile dev-dependency**

Add to `Cargo.toml`:

```toml
[dev-dependencies]
tempfile = "3"
```

- [ ] **Step 4: Run tests to verify they fail**

```bash
cargo test --lib scanner
```

Expected: All 5 tests FAIL with `not yet implemented`.

- [ ] **Step 5: Implement the scanner**

Replace the `todo!()` body of `scan` in `src/scanner.rs` with:

```rust
pub fn scan(path: &Path, include_hidden: bool) -> ScanResult {
    let mut dir_sizes: HashMap<PathBuf, u64> = HashMap::new();

    let walker = jwalk::WalkDir::new(path)
        .skip_hidden(false) // we handle hidden filtering ourselves
        .process_read_dir(move |_depth, _path, _state, children| {
            if !include_hidden {
                children.retain(|entry_result| {
                    entry_result
                        .as_ref()
                        .map(|entry| !is_hidden(entry))
                        .unwrap_or(true)
                });
            }
        });

    for entry in walker {
        match entry {
            Ok(entry) => {
                if entry.file_type().is_file() {
                    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    // Add size to every ancestor directory up to (but not including) the root scan path
                    let file_path = entry.path();
                    let mut current = file_path.parent();
                    while let Some(parent) = current {
                        if parent < path {
                            break;
                        }
                        if parent != path {
                            *dir_sizes.entry(parent.to_path_buf()).or_insert(0) += size;
                        }
                        current = parent.parent();
                    }
                }
            }
            Err(e) => {
                eprintln!("Warning: {}", e);
            }
        }
    }

    let total_dirs = dir_sizes.len();
    let dirs: Vec<(PathBuf, u64)> = dir_sizes.into_iter().collect();

    ScanResult { dirs, total_dirs }
}

fn is_hidden(entry: &jwalk::DirEntry<((), ())>) -> bool {
    let dot_hidden = entry
        .file_name()
        .to_str()
        .map(|s| s.starts_with('.'))
        .unwrap_or(false);

    if dot_hidden {
        return true;
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
        if let Ok(meta) = entry.metadata() {
            if meta.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0 {
                return true;
            }
        }
    }

    false
}
```

- [ ] **Step 6: Run tests to verify they pass**

```bash
cargo test --lib scanner
```

Expected: All 5 scanner tests PASS.

- [ ] **Step 7: Commit**

```bash
git add src/scanner.rs src/main.rs Cargo.toml
git commit -m "feat: add parallel directory scanner with hidden file filtering"
```

---

### Task 5: CLI Argument Parsing

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Implement CLI struct and argument parsing**

Replace `src/main.rs` with:

```rust
mod formatter;
mod scanner;

use clap::Parser;
use std::path::PathBuf;

/// Recursively scan a directory and show the top N largest folders.
#[derive(Parser, Debug)]
#[command(name = "disksizescan", version, about)]
struct Cli {
    /// Directory to scan.
    #[arg(default_value = ".")]
    path: PathBuf,

    /// Number of top folders to display.
    #[arg(short = 'n', long = "top", default_value_t = 20)]
    top: usize,

    /// Show raw byte counts instead of human-readable sizes.
    #[arg(long = "bytes")]
    bytes: bool,

    /// Include hidden files and directories.
    #[arg(short = 'a', long = "all")]
    all: bool,

    /// Only show folders larger than this size (e.g., "100MB", "1GB").
    #[arg(long = "min-size")]
    min_size: Option<String>,
}

fn main() {
    let cli = Cli::parse();

    // Validate path
    if !cli.path.exists() {
        eprintln!("Error: path does not exist: {}", cli.path.display());
        std::process::exit(1);
    }
    if !cli.path.is_dir() {
        eprintln!("Error: path is not a directory: {}", cli.path.display());
        std::process::exit(1);
    }

    // Parse min-size filter
    let min_size: u64 = match &cli.min_size {
        Some(s) => match formatter::parse_size(s) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Error: invalid size format: {}", e);
                std::process::exit(1);
            }
        },
        None => 0,
    };

    // Scan
    let canonical = cli.path.canonicalize().unwrap_or_else(|_| cli.path.clone());
    println!("Scanning: {} ...\n", canonical.display());
    let start = std::time::Instant::now();
    let result = scanner::scan(&canonical, cli.all);
    let elapsed = start.elapsed();

    // Sort by size descending
    let mut dirs = result.dirs;
    dirs.sort_by(|a, b| b.1.cmp(&a.1));

    // Apply min-size filter
    let dirs: Vec<_> = dirs.into_iter().filter(|(_, size)| *size >= min_size).collect();

    if dirs.is_empty() {
        println!("No folders found");
        return;
    }

    // Display top N
    let display_count = dirs.len().min(cli.top);
    let rank_width = display_count.to_string().len();

    for (i, (path, size)) in dirs.iter().take(display_count).enumerate() {
        let size_str = if cli.bytes {
            format!("{}", size)
        } else {
            formatter::format_size(*size)
        };
        println!("{:>width$}. {:>10}  {}", i + 1, size_str, path.display(), width = rank_width);
    }

    println!(
        "\nScanned {} folders in {:.1}s",
        result.total_dirs,
        elapsed.as_secs_f64()
    );
}
```

- [ ] **Step 2: Verify it compiles**

```bash
cargo build
```

Expected: Compiles with no errors.

- [ ] **Step 3: Test CLI help output**

```bash
cargo run -- --help
```

Expected: Shows help with all options documented.

- [ ] **Step 4: Commit**

```bash
git add src/main.rs
git commit -m "feat: wire up CLI with clap, scanner, and formatter"
```

---

### Task 6: Integration Test

**Files:**
- Create: `tests/integration.rs`

- [ ] **Step 1: Write integration test**

Create `tests/integration.rs`:

```rust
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
```

- [ ] **Step 2: Run integration tests**

```bash
cargo test --test integration
```

Expected: All 6 integration tests PASS.

- [ ] **Step 3: Commit**

```bash
git add tests/integration.rs
git commit -m "test: add integration tests for CLI flags and output"
```

---

### Task 7: Manual Smoke Test

**Files:** None (runtime verification only)

- [ ] **Step 1: Run against a real directory**

```bash
cargo run -- Q:/src -n 10
```

Expected: Displays top 10 largest folders under `Q:/src` with human-readable sizes and a summary line.

- [ ] **Step 2: Test --bytes flag**

```bash
cargo run -- Q:/src -n 5 --bytes
```

Expected: Shows raw byte counts instead of human-readable.

- [ ] **Step 3: Test --all flag**

```bash
cargo run -- Q:/src -n 10 --all
```

Expected: Includes hidden directories (e.g., `.git` folders) in results.

- [ ] **Step 4: Test --min-size flag**

```bash
cargo run -- Q:/src --min-size 100MB
```

Expected: Only shows folders >= 100 MB.

- [ ] **Step 5: Run all tests one final time**

```bash
cargo test
```

Expected: All unit and integration tests PASS.

- [ ] **Step 6: Final commit if any adjustments were made**

```bash
git add -A
git commit -m "fix: address issues found during smoke testing"
```

(Skip if no changes were needed.)
