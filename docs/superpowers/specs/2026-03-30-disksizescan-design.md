# DiskSizeScan Design Spec

## Overview

A Rust CLI tool that recursively scans a directory, calculates the total size of every folder, and displays the top N largest folders sorted by size. Uses multi-threaded parallel traversal for performance on large drives.

## CLI Interface

```
disksizescan <PATH> [OPTIONS]

Arguments:
  <PATH>    Directory to scan (defaults to current directory)

Options:
  -n, --top <N>       Number of top folders to show (default: 20)
      --bytes         Show raw byte counts instead of human-readable (default: human-readable)
  -a, --all           Include hidden files and directories (default: skip hidden)
      --min-size <S>  Only show folders larger than this (e.g., "100MB", "1GB")
```

## Architecture

Three modules plus the entry point:

### 1. `scanner` (`src/scanner.rs`)

Responsible for recursive directory traversal and size accumulation.

- Uses `jwalk::WalkDir` for parallel directory walking (Rayon-based work-stealing)
- Accepts an `include_hidden` flag; when false, skips entries whose name starts with `.` (Unix) or that have the Windows hidden file attribute
- Iterates all file entries, accumulating file sizes per parent directory
- Bubbles up sizes: each directory's total includes all its descendants
- Returns a `Vec<(PathBuf, u64)>` of (directory_path, total_size) pairs
- Handles permission-denied errors gracefully: logs a warning to stderr, skips the directory, continues scanning

### 2. `formatter` (`src/formatter.rs`)

Handles size display formatting and parsing.

- `format_size(bytes: u64) -> String`: Converts bytes to human-readable format (B, KB, MB, GB, TB) using 1024-based units
- `parse_size(input: &str) -> Result<u64>`: Parses human-readable size strings (e.g., "100MB", "1GB") for the `--min-size` filter

### 3. `main` (`src/main.rs`)

Entry point and orchestration.

- Parses CLI arguments using `clap` with derive macros
- Validates the provided path exists and is a directory
- Calls scanner to collect directory sizes
- Sorts results by size descending
- Applies `--min-size` filter if provided
- Truncates to top N results
- Formats and prints output
- Prints summary line (folder count, elapsed time)

## Output Format

```
Scanning: C:\Users ...

  1.  15.3 GB  C:\Users\xumou\AppData
  2.   8.7 GB  C:\Users\xumou\.rustup
  3.   4.2 GB  C:\Users\xumou\Documents
  ...
 20. 128.4 MB  C:\Users\xumou\Desktop

Scanned 12,345 folders in 2.3s
```

- Rank number right-aligned, followed by right-aligned size, followed by path
- Human-readable sizes by default, raw bytes with `--bytes` flag
- Summary line at the end showing total folders scanned and elapsed time

## Dependencies

| Crate   | Purpose                        | Version |
|---------|--------------------------------|---------|
| `jwalk` | Parallel directory traversal   | latest  |
| `clap`  | CLI argument parsing (derive)  | latest  |

No other external dependencies.

## Error Handling

| Scenario                    | Behavior                                      |
|-----------------------------|-----------------------------------------------|
| Path does not exist         | Exit with error: "Error: path does not exist"  |
| Path is not a directory     | Exit with error: "Error: path is not a directory" |
| Permission denied on subdir | Print warning to stderr, skip, continue        |
| No folders found            | Print "No folders found"                       |
| Invalid `--min-size` value  | Exit with error: "Error: invalid size format"  |

## Non-Goals

- No GUI or TUI interface
- No file-level breakdown (folders only)
- No export to file (JSON, CSV, etc.) — can be added later if needed
- No watch/live mode
- No delete/cleanup functionality
