use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const MAX_HISTORY: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Location {
    Home,
    Local(PathBuf),
    Archive {
        archive_path: PathBuf,
        inner_path: String,
    },
    Shelf,
    Search {
        root: PathBuf,
        query: String,
    },
}

impl Location {
    pub fn display_title(&self) -> String {
        match self {
            Location::Home => "Home".to_string(),
            Location::Shelf => "Shelf".to_string(),
            Location::Local(p) => p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "/".to_string()),
            Location::Archive {
                archive_path,
                inner_path,
            } => {
                let base = archive_path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "Archive".to_string());
                if inner_path.is_empty() {
                    base
                } else {
                    format!("{base}/{inner_path}")
                }
            }
            Location::Search { query, .. } => format!("Search: {query}"),
        }
    }

    pub fn parent(&self) -> Option<Location> {
        match self {
            Location::Local(p) => p.parent().map(|par| Location::Local(par.to_path_buf())),
            Location::Archive {
                archive_path,
                inner_path,
            } => {
                if inner_path.is_empty() {
                    archive_path
                        .parent()
                        .map(|par| Location::Local(par.to_path_buf()))
                } else {
                    let trimmed = inner_path.trim_end_matches('/');
                    let parent_inner = match trimmed.rfind('/') {
                        Some(idx) => trimmed[..idx].to_string(),
                        None => String::new(),
                    };
                    Some(Location::Archive {
                        archive_path: archive_path.clone(),
                        inner_path: parent_inner,
                    })
                }
            }
            Location::Search { root, .. } => Some(Location::Local(root.clone())),
            Location::Home | Location::Shelf => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct NavigationHistory {
    entries: Vec<Location>,
    cursor: usize,
}

impl NavigationHistory {
    pub fn new(initial: Location) -> Self {
        Self {
            entries: vec![initial],
            cursor: 0,
        }
    }

    pub fn current(&self) -> &Location {
        &self.entries[self.cursor]
    }

    pub fn push(&mut self, loc: Location) {
        if self.entries[self.cursor] == loc {
            return;
        }
        self.entries.truncate(self.cursor + 1);
        self.entries.push(loc);
        if self.entries.len() > MAX_HISTORY {
            self.entries.remove(0);
        }
        self.cursor = self.entries.len() - 1;
    }

    pub fn can_back(&self) -> bool {
        self.cursor > 0
    }

    pub fn can_forward(&self) -> bool {
        self.cursor + 1 < self.entries.len()
    }

    pub fn back(&mut self) -> Option<&Location> {
        if self.can_back() {
            self.cursor -= 1;
            Some(&self.entries[self.cursor])
        } else {
            None
        }
    }

    pub fn forward(&mut self) -> Option<&Location> {
        if self.can_forward() {
            self.cursor += 1;
            Some(&self.entries[self.cursor])
        } else {
            None
        }
    }
}
