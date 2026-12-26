use crate::{OpsError, OpsResult};
use crossbeam_channel::Sender;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictPolicy {
    Replace,
    Skip,
    KeepBoth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferMode {
    Copy,
    Move,
}

#[derive(Debug, Clone)]
pub struct TransferOptions {
    pub mode: TransferMode,
    pub conflict: ConflictPolicy,
    pub verify_bytes: bool,
    pub speed_limit_mbps: u32,
}

#[derive(Debug, Clone)]
pub struct TransferProgress {
    pub current_file: String,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub files_done: usize,
    pub files_total: usize,
    pub finished: bool,
    pub error: Option<String>,
}

#[derive(Clone, Default)]
pub struct TransferControl {
    pub paused: Arc<AtomicBool>,
    pub cancelled: Arc<AtomicBool>,
}

impl TransferControl {
    pub fn set_paused(&self, p: bool) {
        self.paused.store(p, Ordering::Relaxed);
    }
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

pub fn unique_destination(desired: &Path) -> PathBuf {
    if !desired.exists() {
        return desired.to_path_buf();
    }
    let parent = desired.parent().unwrap_or_else(|| Path::new("/"));
    let stem = desired
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());
    let ext = desired
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    for i in 1..10_000 {
        let candidate = parent.join(format!("{stem} ({i}){ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    desired.to_path_buf()
}

pub fn run_transfer(
    sources: &[PathBuf],
    dest_dir: &Path,
    opts: &TransferOptions,
    control: &TransferControl,
    progress_tx: Option<&Sender<TransferProgress>>,
) -> OpsResult<Vec<(PathBuf, PathBuf)>> {
    let mut plan: Vec<(PathBuf, PathBuf, u64)> = Vec::new();
    for src in sources {
        let name = src
            .file_name()
            .ok_or_else(|| OpsError::Invalid(src.display().to_string()))?;
        let base_dest = dest_dir.join(name);
        collect_plan(src, &base_dest, &mut plan)?;
    }

    let files_total = plan.len();
    let bytes_total: u64 = plan.iter().map(|(_, _, sz)| *sz).sum();
    let mut bytes_done = 0u64;
    let mut files_done = 0usize;
    let mut completed = Vec::with_capacity(files_total);
    let mut buf = vec![0u8; 128 * 1024];

    for (src, raw_dest, _sz) in plan {
        if control.cancelled.load(Ordering::Relaxed) {
            return Err(OpsError::Cancelled);
        }
        while control.paused.load(Ordering::Relaxed) {
            if control.cancelled.load(Ordering::Relaxed) {
                return Err(OpsError::Cancelled);
            }
            thread::sleep(Duration::from_millis(80));
        }

        let dest = if raw_dest.exists() {
            match opts.conflict {
                ConflictPolicy::Skip => {
                    files_done += 1;
                    continue;
                }
                ConflictPolicy::Replace => raw_dest,
                ConflictPolicy::KeepBoth => unique_destination(&raw_dest),
            }
        } else {
            raw_dest
        };

        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }

        if opts.mode == TransferMode::Move && !opts.verify_bytes && fs::rename(&src, &dest).is_ok()
        {
            let moved_sz = fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
            bytes_done += moved_sz;
            files_done += 1;
            completed.push((src, dest));
            emit_progress(progress_tx, "", bytes_done, bytes_total, files_done, files_total, false, None);
            continue;
        }

        let mut reader = File::open(&src)?;
        let mut writer = File::create(&dest)?;
        let file_label = src
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let limit_bps = (opts.speed_limit_mbps as u64) * 1024 * 1024;
        let mut window_start = Instant::now();
        let mut window_bytes = 0u64;

        loop {
            if control.cancelled.load(Ordering::Relaxed) {
                drop(writer);
                let _ = fs::remove_file(&dest);
                return Err(OpsError::Cancelled);
            }
            while control.paused.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(80));
            }
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            writer.write_all(&buf[..n])?;
            bytes_done += n as u64;
            window_bytes += n as u64;

            if limit_bps > 0 && window_bytes >= 256 * 1024 {
                let expected = Duration::from_secs_f64(window_bytes as f64 / limit_bps as f64);
                let elapsed = window_start.elapsed();
                if expected > elapsed {
                    thread::sleep(expected - elapsed);
                }
                window_start = Instant::now();
                window_bytes = 0;
            }

            emit_progress(progress_tx, &file_label, bytes_done, bytes_total, files_done, files_total, false, None);
        }
        writer.flush()?;

        if opts.verify_bytes && !verify_files_equal(&src, &dest)? {
            return Err(OpsError::VerifyMismatch(dest.display().to_string()));
        }

        if opts.mode == TransferMode::Move {
            fs::remove_file(&src)?;
        }

        files_done += 1;
        completed.push((src, dest));
    }

    if opts.mode == TransferMode::Move {
        for src in sources {
            if src.is_dir() {
                let _ = fs::remove_dir_all(src);
            }
        }
    }

    emit_progress(progress_tx, "Done", bytes_total, bytes_total, files_done, files_total, true, None);
    Ok(completed)
}

fn collect_plan(
    src: &Path,
    dest: &Path,
    plan: &mut Vec<(PathBuf, PathBuf, u64)>,
) -> OpsResult<()> {
    let meta = fs::symlink_metadata(src)?;
    if meta.is_dir() {
        fs::create_dir_all(dest)?;
        for entry in fs::read_dir(src)? {
            let de = entry?;
            let child_src = de.path();
            let child_dest = dest.join(de.file_name());
            collect_plan(&child_src, &child_dest, plan)?;
        }
    } else if meta.is_file() {
        plan.push((src.to_path_buf(), dest.to_path_buf(), meta.len()));
    }
    Ok(())
}

pub fn verify_files_equal(a: &Path, b: &Path) -> OpsResult<bool> {
    let mut fa = File::open(a)?;
    let mut fb = File::open(b)?;
    if fa.metadata()?.len() != fb.metadata()?.len() {
        return Ok(false);
    }
    let mut ba = vec![0u8; 64 * 1024];
    let mut bb = vec![0u8; 64 * 1024];
    loop {
        let na = fa.read(&mut ba)?;
        let nb = fb.read(&mut bb)?;
        if na != nb || ba[..na] != bb[..nb] {
            return Ok(false);
        }
        if na == 0 {
            return Ok(true);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_progress(
    tx: Option<&Sender<TransferProgress>>,
    file: &str,
    bytes_done: u64,
    bytes_total: u64,
    files_done: usize,
    files_total: usize,
    finished: bool,
    error: Option<String>,
) {
    if let Some(ch) = tx {
        let _ = ch.try_send(TransferProgress {
            current_file: file.to_string(),
            bytes_done,
            bytes_total,
            files_done,
            files_total,
            finished,
            error,
        });
    }
}
