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
