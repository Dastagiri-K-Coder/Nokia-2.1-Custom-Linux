use crate::{sanitize_member_path, ArchiveError, ArchiveFormat, ArchiveResult};
use flate2::read::GzDecoder;
use rarchive::{Archive as RArchive, Entry as REntry, Sink};
use rf_core::entry::{EntryKind, FileEntry};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

/// Lists direct children inside an archive at `inner_path` so archives open like folders.
pub fn list_archive_folder(
    archive_path: &Path,
    inner_path: &str,
    password: Option<&str>,
) -> ArchiveResult<Vec<FileEntry>> {
    let format = ArchiveFormat::detect(archive_path)
        .ok_or_else(|| ArchiveError::Unsupported(archive_path.display().to_string()))?;

    let raw_items: Vec<(String, u64, bool)> = match format {
        ArchiveFormat::Zip | ArchiveFormat::Rar | ArchiveFormat::SevenZ => {
            let arc = RArchive::open_with_password(archive_path, password)
                .map_err(|e| ArchiveError::Engine(e.to_string()))?;
            arc.entries()
                .iter()
                .map(|e| (e.name.clone(), e.size, e.is_dir))
                .collect()
        }
        ArchiveFormat::Tar => list_tar_entries(File::open(archive_path)?)?,
        ArchiveFormat::TarGz => list_tar_entries(GzDecoder::new(File::open(archive_path)?))?,
        ArchiveFormat::TarZst => {
            let dec = zstd::stream::read::Decoder::new(File::open(archive_path)?)?;
            list_tar_entries(dec)?
        }
    };

    let prefix = inner_path.trim_matches('/');
    let prefix_slash = if prefix.is_empty() {
        String::new()
    } else {
        format!("{prefix}/")
    };

    let mut children: BTreeMap<String, (u64, bool)> = BTreeMap::new();
    for (raw_name, size, is_dir) in raw_items {
        let Ok(clean) = sanitize_member_path(&raw_name) else {
            continue;
        };
        if clean.is_empty() {
            continue;
        }
        let Some(rest) = clean.strip_prefix(&prefix_slash) else {
            continue;
        };
        if rest.is_empty() {
            continue;
        }
        if let Some((dir_name, _)) = rest.split_once('/') {
            children.entry(dir_name.to_string()).or_insert((0, true));
        } else {
            let entry = children.entry(rest.to_string()).or_insert((size, is_dir));
            if !is_dir {
                entry.0 = size;
                entry.1 = false;
            }
        }
    }

    let mut out = Vec::with_capacity(children.len());
    for (name, (size, is_dir)) in children {
        let virtual_path = if prefix.is_empty() {
            PathBuf::from(&name)
        } else {
            PathBuf::from(format!("{prefix}/{name}"))
        };
        out.push(FileEntry {
            name: name.clone(),
            path: virtual_path,
            kind: if is_dir {
                EntryKind::Directory
            } else {
                EntryKind::File
            },
            size,
            modified_secs: 0,
            mode: if is_dir { 0o755 } else { 0o644 },
            is_hidden: name.starts_with('.'),
            tag: None,
        });
    }
    out.sort_by(|a, b| {
        (a.kind != EntryKind::Directory)
            .cmp(&(b.kind != EntryKind::Directory))
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
    });
    Ok(out)
}

fn list_tar_entries<R: Read>(reader: R) -> ArchiveResult<Vec<(String, u64, bool)>> {
    let mut tar = tar::Archive::new(reader);
    let mut out = Vec::new();
    for entry in tar.entries()? {
        let Ok(e) = entry else { continue };
        let path = e.path()?.to_string_lossy().into_owned();
        let is_dir = e.header().entry_type().is_dir();
        let size = e.size();
        out.push((path, size, is_dir));
    }
    Ok(out)
}

struct DiskSink {
    dest_root: PathBuf,
    filter_prefix: Option<String>,
    current: Option<BufWriter<File>>,
}

impl Sink for DiskSink {
    fn begin(&mut self, e: &REntry) -> io::Result<bool> {
        self.current = None;
        let clean = sanitize_member_path(&e.name)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidInput, err.to_string()))?;
        if clean.is_empty() {
            return Ok(false);
        }
        if let Some(ref pref) = self.filter_prefix {
            if clean != *pref && !clean.starts_with(&format!("{pref}/")) {
                return Ok(false);
            }
        }
        let target = self.dest_root.join(&clean);
        if e.is_dir {
            fs::create_dir_all(&target)?;
            return Ok(false);
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let file = File::create(&target)?;
        self.current = Some(BufWriter::with_capacity(64 * 1024, file));
        Ok(true)
    }

    fn data(&mut self, bytes: &[u8]) -> io::Result<()> {
        if let Some(ref mut w) = self.current {
            w.write_all(bytes)?;
        }
        Ok(())
    }

    fn end(&mut self, _e: &REntry) -> io::Result<()> {
        if let Some(mut w) = self.current.take() {
            w.flush()?;
        }
        Ok(())
    }
}

pub fn extract_archive(
    archive_path: &Path,
    dest_dir: &Path,
    filter_prefix: Option<&str>,
    password: Option<&str>,
) -> ArchiveResult<()> {
    let format = ArchiveFormat::detect(archive_path)
        .ok_or_else(|| ArchiveError::Unsupported(archive_path.display().to_string()))?;
    fs::create_dir_all(dest_dir)?;

    match format {
        ArchiveFormat::Zip | ArchiveFormat::Rar | ArchiveFormat::SevenZ => {
            let arc = RArchive::open_with_password(archive_path, password)
                .map_err(|e| ArchiveError::Engine(e.to_string()))?;
            if password.is_some() {
                arc.verify_password()
                    .map_err(|e| ArchiveError::Engine(e.to_string()))?;
            }
            let mut sink = DiskSink {
                dest_root: dest_dir.to_path_buf(),
                filter_prefix: filter_prefix.map(|s| s.trim_matches('/').to_string()),
                current: None,
            };
            arc.extract(&mut sink)
                .map_err(|e| ArchiveError::Engine(e.to_string()))?;
            Ok(())
        }
        ArchiveFormat::Tar => extract_tar(File::open(archive_path)?, dest_dir, filter_prefix),
        ArchiveFormat::TarGz => {
            extract_tar(GzDecoder::new(File::open(archive_path)?), dest_dir, filter_prefix)
        }
        ArchiveFormat::TarZst => {
            let dec = zstd::stream::read::Decoder::new(File::open(archive_path)?)?;
            extract_tar(dec, dest_dir, filter_prefix)
        }
    }
}

fn extract_tar<R: Read>(
    reader: R,
    dest_dir: &Path,
    filter_prefix: Option<&str>,
) -> ArchiveResult<()> {
    let mut tar = tar::Archive::new(reader);
    for entry in tar.entries()? {
        let mut e = entry?;
        let raw = e.path()?.to_string_lossy().into_owned();
        let clean = sanitize_member_path(&raw)?;
        if clean.is_empty() {
            continue;
        }
        if let Some(pref) = filter_prefix.map(|s| s.trim_matches('/')) {
            if clean != pref && !clean.starts_with(&format!("{pref}/")) {
                continue;
            }
        }
        let target = dest_dir.join(&clean);
        if e.header().entry_type().is_dir() {
            fs::create_dir_all(&target)?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut out = BufWriter::with_capacity(64 * 1024, File::create(&target)?);
            io::copy(&mut e, &mut out)?;
            out.flush()?;
        }
    }
    Ok(())
}

pub fn read_member_preview(
    archive_path: &Path,
    member: &str,
    max_bytes: usize,
    password: Option<&str>,
) -> ArchiveResult<Vec<u8>> {
    struct BoundedMemSink {
        target: String,
        max_bytes: usize,
        buf: Vec<u8>,
        active: bool,
    }
    impl Sink for BoundedMemSink {
        fn begin(&mut self, e: &REntry) -> io::Result<bool> {
            let clean = sanitize_member_path(&e.name).unwrap_or_default();
            self.active = clean == self.target && !e.is_dir;
            Ok(self.active)
        }
        fn data(&mut self, bytes: &[u8]) -> io::Result<()> {
            if self.active && self.buf.len() < self.max_bytes {
                let take = (self.max_bytes - self.buf.len()).min(bytes.len());
                self.buf.extend_from_slice(&bytes[..take]);
            }
            Ok(())
        }
        fn end(&mut self, _: &REntry) -> io::Result<()> {
            self.active = false;
            Ok(())
        }
    }

    let format = ArchiveFormat::detect(archive_path)
        .ok_or_else(|| ArchiveError::Unsupported(archive_path.display().to_string()))?;
    let clean_target = sanitize_member_path(member)?;

    match format {
        ArchiveFormat::Zip | ArchiveFormat::Rar | ArchiveFormat::SevenZ => {
            let arc = RArchive::open_with_password(archive_path, password)
                .map_err(|e| ArchiveError::Engine(e.to_string()))?;
            let mut sink = BoundedMemSink {
                target: clean_target,
                max_bytes,
                buf: Vec::with_capacity(max_bytes.min(64 * 1024)),
                active: false,
            };
            arc.extract(&mut sink)
                .map_err(|e| ArchiveError::Engine(e.to_string()))?;
            Ok(sink.buf)
        }
        ArchiveFormat::Tar => read_tar_preview(File::open(archive_path)?, &clean_target, max_bytes),
        ArchiveFormat::TarGz => read_tar_preview(
            GzDecoder::new(File::open(archive_path)?),
            &clean_target,
            max_bytes,
        ),
        ArchiveFormat::TarZst => {
            let dec = zstd::stream::read::Decoder::new(File::open(archive_path)?)?;
            read_tar_preview(dec, &clean_target, max_bytes)
        }
    }
}

fn read_tar_preview<R: Read>(
    reader: R,
    target: &str,
    max_bytes: usize,
) -> ArchiveResult<Vec<u8>> {
    let mut tar = tar::Archive::new(reader);
    for entry in tar.entries()? {
        let e = entry?;
        let raw = e.path()?.to_string_lossy().into_owned();
        if sanitize_member_path(&raw).unwrap_or_default() == target {
            let mut buf = Vec::with_capacity(max_bytes.min(64 * 1024));
            e.take(max_bytes as u64).read_to_end(&mut buf)?;
            return Ok(buf);
        }
    }
    Ok(Vec::new())
}
