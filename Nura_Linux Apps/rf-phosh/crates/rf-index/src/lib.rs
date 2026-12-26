pub mod search;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone)]
pub struct IndexedEntry {
    pub name_lower: String,
    pub path: PathBuf,
    pub is_dir: bool,
}

#[derive(Debug, Default)]
pub struct NameIndex {
    entries: Vec<IndexedEntry>,
    max_entries: usize,
    root: Option<PathBuf>,
}

impl NameIndex {
    pub fn with_cap(max_entries: usize) -> Self {
        Self {
            entries: Vec::new(),
            max_entries,
            root: None,
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.entries.shrink_to_fit();
        self.root = None;
    }

    pub fn build(&mut self, root: &Path, cancel: &AtomicBool) -> usize {
        self.entries.clear();
        self.root = Some(root.to_path_buf());
        let cap = self.max_entries.max(1_000);
        self.entries.reserve(cap.min(8_192));

        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            if cancel.load(Ordering::Relaxed) || self.entries.len() >= cap {
                break;
            }
            if is_virtual_fs(&dir) {
                continue;
            }
            let Ok(rd) = fs::read_dir(&dir) else {
                continue;
            };
            for item in rd.flatten() {
                if self.entries.len() >= cap {
                    break;
                }
                let path = item.path();
                let name = item.file_name().to_string_lossy().into_owned();
                let is_dir = item.file_type().map(|t| t.is_dir()).unwrap_or(false);
                self.entries.push(IndexedEntry {
                    name_lower: name.to_ascii_lowercase(),
                    path: path.clone(),
                    is_dir,
                });
                if is_dir {
                    stack.push(path);
                }
            }
        }
        self.entries.len()
    }

    pub fn query(&self, needle: &str, limit: usize) -> Vec<IndexedEntry> {
        let tokens: Vec<String> = needle
            .to_ascii_lowercase()
            .split_whitespace()
            .map(str::to_string)
            .collect();
        if tokens.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for item in &self.entries {
            if tokens.iter().all(|t| item.name_lower.contains(t.as_str())) {
                out.push(item.clone());
                if out.len() >= limit {
                    break;
                }
            }
        }
        out
    }
}

fn is_virtual_fs(path: &Path) -> bool {
    matches!(
        path.to_str(),
        Some("/proc" | "/sys" | "/dev" | "/run" | "/tmp")
    )
}
