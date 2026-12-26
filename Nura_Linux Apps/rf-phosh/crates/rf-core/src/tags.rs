use crate::{config_dir, CoreResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TagColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Purple,
}

impl TagColor {
    pub fn css_class(&self) -> &'static str {
        match self {
            TagColor::Red => "tag-red",
            TagColor::Orange => "tag-orange",
            TagColor::Yellow => "tag-yellow",
            TagColor::Green => "tag-green",
            TagColor::Blue => "tag-blue",
            TagColor::Purple => "tag-purple",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            TagColor::Red => "Red",
            TagColor::Orange => "Orange",
            TagColor::Yellow => "Yellow",
            TagColor::Green => "Green",
            TagColor::Blue => "Blue",
            TagColor::Purple => "Purple",
        }
    }

    pub const ALL: [TagColor; 6] = [
        TagColor::Red,
        TagColor::Orange,
        TagColor::Yellow,
        TagColor::Green,
        TagColor::Blue,
        TagColor::Purple,
    ];
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct TagStore {
    entries: HashMap<PathBuf, TagColor>,
}

impl TagStore {
    pub fn load() -> Self {
        let path = config_dir().join("tags.json");
        fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> CoreResult<()> {
        let dir = config_dir();
        fs::create_dir_all(&dir)?;
        let raw = serde_json::to_string(&self.entries)?;
        fs::write(dir.join("tags.json"), raw)?;
        Ok(())
    }

    pub fn get(&self, path: &Path) -> Option<TagColor> {
        self.entries.get(path).copied()
    }

    pub fn set(&mut self, path: PathBuf, color: Option<TagColor>) {
        match color {
            Some(c) => {
                self.entries.insert(path, c);
            }
            None => {
                self.entries.remove(&path);
            }
        }
    }
}
