use crate::{IndexedEntry, NameIndex};
use rf_core::entry::{EntryKind, FileEntry};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

pub fn quick_search(
    index: &NameIndex,
    root: &Path,
    query: &str,
    limit: usize,
    cancel: &AtomicBool,
) -> Vec<FileEntry> {
    let raw: Vec<IndexedEntry> = if !index.is_empty() {
        index.query(query, limit)
    } else {
        streaming_search(root, query, limit, cancel)
    };

    raw.into_iter()
        .map(|item| {
            let meta = fs::symlink_metadata(&item.path).ok();
            let size = meta
                .as_ref()
                .map(|m| if m.is_dir() { 0 } else { m.len() })
                .unwrap_or(0);
            let name = item
                .path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| item.path.display().to_string());
            let kind = if item.is_dir {
                EntryKind::Directory
            } else if rf_core::entry::is_archive_name(&name) {
                EntryKind::Archive
            } else {
                EntryKind::File
            };
            FileEntry {
                is_hidden: name.starts_with('.'),
                name,
                path: item.path,
                kind,
                size,
                modified_secs: 0,
                mode: if item.is_dir { 0o755 } else { 0o644 },
                tag: None,
            }
        })
        .collect()
}

fn streaming_search(
    root: &Path,
    query: &str,
    limit: usize,
    cancel: &AtomicBool,
) -> Vec<IndexedEntry> {
    let tokens: Vec<String> = query
        .to_ascii_lowercase()
        .split_whitespace()
        .map(str::to_string)
        .collect();
    if tokens.is_empty() {
        return Vec::new();
    }
    let mut results = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    let mut visited = 0usize;

    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::Relaxed) || results.len() >= limit || visited > 50_000 {
            break;
        }
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for item in rd.flatten() {
            visited += 1;
            let path = item.path();
            let name_lower = item.file_name().to_string_lossy().to_ascii_lowercase();
            let is_dir = item.file_type().map(|t| t.is_dir()).unwrap_or(false);
            if tokens.iter().all(|t| name_lower.contains(t.as_str())) {
                results.push(IndexedEntry {
                    name_lower,
                    path: path.clone(),
                    is_dir,
                });
                if results.len() >= limit {
                    break;
                }
            }
            if is_dir {
                stack.push(path);
            }
        }
    }
    results
}
