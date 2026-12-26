use crate::copy_engine::verify_files_equal;
use crate::OpsResult;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffStatus {
    OnlyInLeft,
    OnlyInRight,
    LeftNewer,
    RightNewer,
    SizeDiffers,
    ContentDiffers,
    Identical,
}

#[derive(Debug, Clone)]
pub struct CompareItem {
    pub name: String,
    pub left: Option<PathBuf>,
    pub right: Option<PathBuf>,
    pub status: DiffStatus,
}

pub fn compare_folders(
    left_dir: &Path,
    right_dir: &Path,
    compare_contents: bool,
) -> OpsResult<Vec<CompareItem>> {
    let left_map = read_dir_meta(left_dir)?;
    let right_map = read_dir_meta(right_dir)?;

    let mut results = Vec::new();
    for (name, (lpath, lsize, lmtime)) in &left_map {
        match right_map.get(name) {
            None => results.push(CompareItem {
                name: name.clone(),
                left: Some(lpath.clone()),
                right: None,
                status: DiffStatus::OnlyInLeft,
            }),
            Some((rpath, rsize, rmtime)) => {
                let status = if lsize != rsize {
                    DiffStatus::SizeDiffers
                } else if (*lmtime - *rmtime).abs() > 2 {
                    if lmtime > rmtime {
                        DiffStatus::LeftNewer
                    } else {
                        DiffStatus::RightNewer
                    }
                } else if compare_contents
                    && lpath.is_file()
                    && rpath.is_file()
                    && !verify_files_equal(lpath, rpath)?
                {
                    DiffStatus::ContentDiffers
                } else {
                    DiffStatus::Identical
                };
                results.push(CompareItem {
                    name: name.clone(),
                    left: Some(lpath.clone()),
                    right: Some(rpath.clone()),
                    status,
                });
            }
        }
    }

    for (name, (rpath, _, _)) in &right_map {
        if !left_map.contains_key(name) {
            results.push(CompareItem {
                name: name.clone(),
                left: None,
                right: Some(rpath.clone()),
                status: DiffStatus::OnlyInRight,
            });
        }
    }

    results.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
    Ok(results)
}

fn read_dir_meta(dir: &Path) -> OpsResult<HashMap<String, (PathBuf, u64, i64)>> {
    let mut map = HashMap::new();
    for entry in fs::read_dir(dir)? {
        let de = entry?;
        let name = de.file_name().to_string_lossy().into_owned();
        let path = de.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        map.insert(name, (path, meta.len(), mtime));
    }
    Ok(map)
}
