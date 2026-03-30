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
}
