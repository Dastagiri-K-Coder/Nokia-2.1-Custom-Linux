use crate::location::Location;
use crate::{config_dir, home_dir, CoreResult};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedTab {
    pub primary: Location,
    pub secondary: Option<Location>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionState {
    pub tabs: Vec<SavedTab>,
    pub active_tab: usize,
    pub bookmarks: Vec<PathBuf>,
    pub shelf: Vec<PathBuf>,
}

impl Default for SessionState {
    fn default() -> Self {
        let home = home_dir();
        let mut bookmarks = vec![home.clone()];
        for sub in ["Downloads", "Documents", "Pictures", "Music"] {
            let p = home.join(sub);
            if p.exists() {
                bookmarks.push(p);
            }
        }
        Self {
            tabs: vec![SavedTab {
                primary: Location::Local(home),
                secondary: None,
            }],
            active_tab: 0,
            bookmarks,
            shelf: Vec::new(),
        }
    }
}

impl SessionState {
    pub fn load() -> Self {
        let path = config_dir().join("session.json");
        fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> CoreResult<()> {
        let dir = config_dir();
        fs::create_dir_all(&dir)?;
        let raw = serde_json::to_string_pretty(self)?;
        fs::write(dir.join("session.json"), raw)?;
        Ok(())
    }

    pub fn add_to_shelf(&mut self, path: PathBuf) {
        if !self.shelf.contains(&path) {
            self.shelf.push(path);
        }
    }

    pub fn clear_shelf(&mut self) {
        self.shelf.clear();
    }
}
