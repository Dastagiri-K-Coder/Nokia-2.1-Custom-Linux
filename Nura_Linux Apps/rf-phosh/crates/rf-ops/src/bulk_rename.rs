use crate::OpsResult;
use regex::Regex;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaseTransform {
    None,
    Lower,
    Upper,
    Title,
}

#[derive(Debug, Clone)]
pub struct BulkRenameSpec {
    pub find: String,
    pub replace: String,
    pub use_regex: bool,
    pub prefix: String,
    pub suffix: String,
    pub start_index: Option<usize>,
    pub case: CaseTransform,
}

#[derive(Debug, Clone)]
pub struct RenamePreview {
    pub original: PathBuf,
    pub proposed: PathBuf,
    pub changed: bool,
}

pub fn preview_bulk_rename(
    paths: &[PathBuf],
    spec: &BulkRenameSpec,
) -> OpsResult<Vec<RenamePreview>> {
    let re = if spec.use_regex && !spec.find.is_empty() {
        Some(Regex::new(&spec.find)?)
    } else {
        None
    };

    let mut out = Vec::with_capacity(paths.len());
    for (idx, path) in paths.iter().enumerate() {
        let parent = path.parent().unwrap_or_else(|| std::path::Path::new("/"));
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let ext = path
            .extension()
            .map(|e| format!(".{}", e.to_string_lossy()))
            .unwrap_or_default();

        let mut new_stem = if let Some(ref rx) = re {
            rx.replace_all(&stem, spec.replace.as_str()).into_owned()
        } else if !spec.find.is_empty() {
            stem.replace(&spec.find, &spec.replace)
        } else {
            stem
        };

        new_stem = match spec.case {
            CaseTransform::None => new_stem,
            CaseTransform::Lower => new_stem.to_lowercase(),
            CaseTransform::Upper => new_stem.to_uppercase(),
            CaseTransform::Title => title_case(&new_stem),
        };

        let num = spec
            .start_index
            .map(|start| format!("{:03}", start + idx))
            .unwrap_or_default();
        let final_name = format!("{}{}{}{}{}", spec.prefix, new_stem, spec.suffix, num, ext);
        let proposed = parent.join(final_name);
        let changed = proposed != *path;
        out.push(RenamePreview {
            original: path.clone(),
            proposed,
            changed,
        });
    }
    Ok(out)
}

pub fn apply_bulk_rename(previews: &[RenamePreview]) -> OpsResult<Vec<(PathBuf, PathBuf)>> {
    let mut applied = Vec::new();
    for item in previews {
        if item.changed && !item.proposed.exists() {
            fs::rename(&item.original, &item.proposed)?;
            applied.push((item.original.clone(), item.proposed.clone()));
        }
    }
    Ok(applied)
}

fn title_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut cap_next = true;
    for ch in s.chars() {
        if ch.is_whitespace() || ch == '_' || ch == '-' {
            out.push(ch);
            cap_next = true;
        } else if cap_next {
            out.extend(ch.to_uppercase());
            cap_next = false;
        } else {
            out.extend(ch.to_lowercase());
        }
    }
    out
}
