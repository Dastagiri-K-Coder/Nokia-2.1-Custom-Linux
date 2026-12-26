use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct UsageEntry {
    pub name: String,
    pub path: PathBuf,
    pub bytes: u64,
    pub is_dir: bool,
}

pub fn folder_size(root: &Path) -> u64 {
    let mut total = 0u64;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for item in rd.flatten() {
            let p = item.path();
            let Ok(meta) = fs::symlink_metadata(&p) else {
                continue;
            };
            if meta.is_dir() {
                stack.push(p);
            } else {
                total = total.saturating_add(meta.len());
            }
        }
    }
    total
}

pub fn analyze_disk_usage(root: &Path) -> Vec<UsageEntry> {
    let Ok(rd) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for entry in rd.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        let is_dir = meta.is_dir();
        let bytes = if is_dir {
            folder_size(&path)
        } else {
            meta.len()
        };
        items.push(UsageEntry {
            name,
            path,
            bytes,
            is_dir,
        });
    }
    items.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    items
}
