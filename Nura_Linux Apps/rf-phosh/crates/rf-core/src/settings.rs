use crate::entry::{SortField, SortOrder};
use crate::{config_dir, CoreResult};
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewMode {
    List,
    Compact,
    Grid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub view_mode: ViewMode,
    pub sort_field: SortField,
    pub sort_order: SortOrder,
    pub show_hidden: bool,
    pub dual_pane: bool,
    pub confirm_permanent_delete: bool,
    pub verify_copy_bytes: bool,
    pub copy_speed_limit_mbps: u32,
    pub max_index_entries: usize,
    pub worker_threads: usize,
    pub archive_mem_budget_mb: usize,
    pub thumbnails_enabled: bool,
}

impl Default for Settings {
    /// Tuned for Nokia 2.1 (Snapdragon 425 4xA53, 1 GB LPDDR3 RAM, 720x1280 Phosh).
    fn default() -> Self {
        Self {
            view_mode: ViewMode::Compact,
            sort_field: SortField::Name,
            sort_order: SortOrder::Ascending,
            show_hidden: false,
            dual_pane: false,
            confirm_permanent_delete: true,
            verify_copy_bytes: false,
            copy_speed_limit_mbps: 0,
            max_index_entries: 40_000,
            worker_threads: 2,
            archive_mem_budget_mb: 32,
            thumbnails_enabled: false,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let path = config_dir().join("settings.json");
        fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> CoreResult<()> {
        let dir = config_dir();
        fs::create_dir_all(&dir)?;
        let raw = serde_json::to_string_pretty(self)?;
        fs::write(dir.join("settings.json"), raw)?;
        Ok(())
    }
}
