use std::ffi::CString;
use std::fs;
use std::mem::MaybeUninit;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct MountPoint {
    pub label: String,
    pub path: PathBuf,
    pub fs_type: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub is_removable: bool,
}

/// Reads /proc/mounts to locate internal eMMC, microSD (mmcblk1*), and USB OTG (sd*).
pub fn detect_mounts() -> Vec<MountPoint> {
    let mut mounts = Vec::new();
    let Ok(content) = fs::read_to_string("/proc/mounts") else {
        return mounts;
    };
    let mut seen = Vec::new();
    for line in content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 3 {
            continue;
        }
        let dev = parts[0];
        let target = parts[1].replace("\\040", " ");
        let fs_type = parts[2];
        if matches!(
            fs_type,
            "proc" | "sysfs" | "devtmpfs" | "tmpfs" | "devpts" | "cgroup" | "cgroup2" | "pstore" | "tracefs" | "debugfs" | "securityfs" | "fusectl" | "configfs"
        ) {
            continue;
        }
        let path = PathBuf::from(&target);
        if seen.contains(&path) {
            continue;
        }
        let is_root = target == "/";
        let is_media = target.starts_with("/media/")
            || target.starts_with("/mnt/")
            || target.starts_with("/run/media/");
        let is_sd_or_usb = dev.contains("mmcblk1") || dev.starts_with("/dev/sd");
        if !(is_root || is_media || is_sd_or_usb) {
            continue;
        }
        seen.push(path.clone());
        let (total_bytes, free_bytes) = stat_filesystem(&path);
        let label = if is_root {
            "Internal Storage".to_string()
        } else if dev.contains("mmcblk1") {
            format!(
                "microSD ({})",
                path.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "SD".to_string())
            )
        } else if dev.starts_with("/dev/sd") {
            format!(
                "USB OTG ({})",
                path.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "USB".to_string())
            )
        } else {
            path.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| target.clone())
        };
        mounts.push(MountPoint {
            label,
            path,
            fs_type: fs_type.to_string(),
            total_bytes,
            free_bytes,
            is_removable: is_sd_or_usb || is_media,
        });
    }
    mounts
}

pub fn stat_filesystem(path: &Path) -> (u64, u64) {
    let Ok(cpath) = CString::new(path.as_os_str().as_bytes()) else {
        return (0, 0);
    };
    let mut stat = MaybeUninit::<libc::statvfs>::uninit();
    let rc = unsafe { libc::statvfs(cpath.as_ptr(), stat.as_mut_ptr()) };
    if rc != 0 {
        return (0, 0);
    }
    let st = unsafe { stat.assume_init() };
    let block = st.f_frsize as u64;
    let total = (st.f_blocks as u64).saturating_mul(block);
    let free = (st.f_bavail as u64).saturating_mul(block);
    (total, free)
}
