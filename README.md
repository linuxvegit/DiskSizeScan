# DiskSizeScan

A fast CLI tool that recursively scans a directory and shows the largest folders by size. Uses parallel directory traversal for performance on large drives.

## Installation

```bash
cargo install --path .
```

## Usage

```
disksizescan [PATH] [OPTIONS]
```

### Arguments

| Argument | Description | Default |
|----------|-------------|---------|
| `PATH` | Directory to scan | `.` (current directory) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-n, --top <N>` | Number of top folders to show | `20` |
| `-a, --all` | Include hidden files and directories | off |
| `--bytes` | Show raw byte counts instead of human-readable sizes | off |
| `--min-size <SIZE>` | Only show folders larger than this (e.g., `100MB`, `1GB`) | none |

### Examples

```bash
# Scan current directory, show top 20 largest folders
disksizescan

# Scan a specific path, show top 10
disksizescan C:\Users -n 10

# Include hidden directories (dot-prefixed and Windows hidden attribute)
disksizescan /home/user --all

# Show only folders larger than 1 GB
disksizescan D:\ --min-size 1GB

# Show raw byte counts
disksizescan . --bytes
```

### Sample Output

```
Scanning: C:\Users\me ...

 1.  15.3 GB  C:\Users\me\AppData
 2.   8.7 GB  C:\Users\me\.rustup
 3.   4.2 GB  C:\Users\me\Documents

Scanned 12,345 folders in 2.3s
```

## Building from Source

```bash
git clone <repo-url>
cd DiskSizeScan
cargo build --release
```

The binary will be at `target/release/disksizescan`.

## Running Tests

```bash
cargo test
```
