use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct ScanResult {
    pub dirs: Vec<(PathBuf, u64)>,
    pub total_dirs: usize,
}

pub fn scan(path: &Path, include_hidden: bool) -> ScanResult {
    let mut dir_sizes: HashMap<PathBuf, u64> = HashMap::new();

    let walker = jwalk::WalkDir::new(path)
        .skip_hidden(false) // we handle hidden filtering ourselves
        .process_read_dir(move |depth, _path, _state, children| {
            // depth is None for the root entry itself — never filter the scan root.
            if !include_hidden && depth.is_some() {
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
                        if !parent.starts_with(path) || parent == path {
                            break;
                        }
                        *dir_sizes.entry(parent.to_path_buf()).or_insert(0) += size;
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
