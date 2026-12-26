use crate::OpsResult;
use std::fs;
use std::path::PathBuf;

const MAX_UNDO_STEPS: usize = 32;

#[derive(Debug, Clone)]
pub enum UndoAction {
    Rename { from: PathBuf, to: PathBuf },
    BulkRename(Vec<(PathBuf, PathBuf)>),
    Move(Vec<(PathBuf, PathBuf)>),
    CopyCreated(Vec<PathBuf>),
    Mkdir(PathBuf),
}

#[derive(Debug, Default)]
pub struct UndoHistory {
    undo_stack: Vec<UndoAction>,
    redo_stack: Vec<UndoAction>,
}

impl UndoHistory {
    pub fn record(&mut self, action: UndoAction) {
        self.redo_stack.clear();
        self.undo_stack.push(action);
        if self.undo_stack.len() > MAX_UNDO_STEPS {
            self.undo_stack.remove(0);
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo(&mut self) -> OpsResult<bool> {
        let Some(action) = self.undo_stack.pop() else {
            return Ok(false);
        };
        match &action {
            UndoAction::Rename { from, to } => {
                if to.exists() {
                    fs::rename(to, from)?;
                }
            }
            UndoAction::BulkRename(pairs) | UndoAction::Move(pairs) => {
                for (from, to) in pairs.iter().rev() {
                    if to.exists() {
                        if let Some(p) = from.parent() {
                            fs::create_dir_all(p)?;
                        }
                        fs::rename(to, from)?;
                    }
                }
            }
            UndoAction::CopyCreated(created) => {
                for p in created.iter().rev() {
                    if p.is_dir() {
                        let _ = fs::remove_dir_all(p);
                    } else if p.exists() {
                        let _ = fs::remove_file(p);
                    }
                }
            }
            UndoAction::Mkdir(dir) => {
                if dir.exists() {
                    let _ = fs::remove_dir(dir);
                }
            }
        }
        self.redo_stack.push(action);
        Ok(true)
    }

    pub fn redo(&mut self) -> OpsResult<bool> {
        let Some(action) = self.redo_stack.pop() else {
            return Ok(false);
        };
        match &action {
            UndoAction::Rename { from, to } => {
                if from.exists() {
                    fs::rename(from, to)?;
                }
            }
            UndoAction::BulkRename(pairs) | UndoAction::Move(pairs) => {
                for (from, to) in pairs {
                    if from.exists() {
                        if let Some(p) = to.parent() {
                            fs::create_dir_all(p)?;
                        }
                        fs::rename(from, to)?;
                    }
                }
            }
            UndoAction::CopyCreated(_) => {}
            UndoAction::Mkdir(dir) => {
                fs::create_dir_all(dir)?;
            }
        }
        self.undo_stack.push(action);
        Ok(true)
    }
}
