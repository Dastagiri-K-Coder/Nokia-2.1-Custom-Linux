use crate::tags::{TagColor, TagStore};
use crate::CoreResult;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryKind {
    Directory,
    File,
    Symlink,
    Archive,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortField {
    Name,
    Size,
    Modified,
    Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortOrder {
    Ascending,
    Descending,
}

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub kind: EntryKind,
    pub size: u64,
    pub modified_secs: i64,
    pub mode: u32,
    pub is_hidden: bool,
    pub tag: Option<TagColor>,
}

impl FileEntry {
    pub fn icon_name(&self) -> &'static str {
        match self.kind {
            EntryKind::Directory => "folder-symbolic",
            EntryKind::Archive => "package-x-generic-symbolic",
            EntryKind::Symlink => "emblem-symbolic-link-symbolic",
            EntryKind::File => icon_for_extension(&self.name),
            EntryKind::Other => "text-x-generic-symbolic",
        }
    }

    pub fn permissions_string(&self) -> String {
        let mut s = String::with_capacity(9);
        let bits = [
            (0o400, 'r'), (0o200, 'w'), (0o100, 'x'),
            (0o040, 'r'), (0o020, 'w'), (0o010, 'x'),
            (0o004, 'r'), (0o002, 'w'), (0o001, 'x'),
        ];
        for (mask, ch) in bits {
            s.push(if self.mode & mask != 0 { ch } else { '-' });
        }
        s
    }
}

pub fn is_archive_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".zip")
        || lower.ends_with(".rar")
        || lower.ends_with(".7z")
        || lower.ends_with(".tar")
        || lower.ends_with(".tar.gz")
        || lower.ends_with(".tgz")
        || lower.ends_with(".tar.zst")
        || lower.ends_with(".iso")
        || lower.ends_with(".apk")
}

fn icon_for_extension(name: &str) -> &'static str {
    let ext = Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" | "bmp" => "image-x-generic-symbolic",
        "mp4" | "mkv" | "webm" | "avi" | "mov" => "video-x-generic-symbolic",
        "mp3" | "ogg" | "flac" | "wav" | "opus" | "m4a" => "audio-x-generic-symbolic",
        "pdf" => "x-office-document-symbolic",
        "rs" | "c" | "h" | "py" | "sh" | "toml" | "json" | "md" | "txt" | "yaml" | "yml" => {
            "text-x-script-symbolic"
        }
        _ => "text-x-generic-symbolic",
    }
}

/// Non-blocking friendly directory lister intended to run on a worker thread.
pub fn list_directory(
    dir: &Path,
    show_hidden: bool,
    sort_field: SortField,
    sort_order: SortOrder,
    tags: &TagStore,
) -> CoreResult<Vec<FileEntry>> {
    let mut entries = Vec::with_capacity(64);
    for item in fs::read_dir(dir)? {
        let Ok(de) = item else { continue };
        let name = de.file_name().to_string_lossy().into_owned();
        let is_hidden = name.starts_with('.');
        if is_hidden && !show_hidden {
            continue;
        }
        let path = de.path();
        let meta = match fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(_) => continue,
        };
        let ft = meta.file_type();
        let kind = if ft.is_dir() {
            EntryKind::Directory
        } else if ft.is_symlink() {
            EntryKind::Symlink
        } else if ft.is_file() {
            if is_archive_name(&name) {
                EntryKind::Archive
            } else {
                EntryKind::File
            }
        } else {
            EntryKind::Other
        };
        let modified_secs = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let tag = tags.get(&path);
        entries.push(FileEntry {
            name,
            path,
            kind,
            size: if ft.is_dir() { 0 } else { meta.len() },
            modified_secs,
            mode: meta.mode(),
            is_hidden,
            tag,
        });
    }
    sort_entries(&mut entries, sort_field, sort_order);
    Ok(entries)
}

pub fn sort_entries(entries: &mut [FileEntry], field: SortField, order: SortOrder) {
    entries.sort_by(|a, b| {
        let dir_ord = (a.kind != EntryKind::Directory).cmp(&(b.kind != EntryKind::Directory));
        if dir_ord != Ordering::Equal {
            return dir_ord;
        }
        let ord = match field {
            SortField::Name => a
                .name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase()),
            SortField::Size => a.size.cmp(&b.size),
            SortField::Modified => a.modified_secs.cmp(&b.modified_secs),
            SortField::Kind => format!("{:?}", a.kind).cmp(&format!("{:?}", b.kind)),
        };
        match order {
            SortOrder::Ascending => ord,
            SortOrder::Descending => ord.reverse(),
        }
    });
}
