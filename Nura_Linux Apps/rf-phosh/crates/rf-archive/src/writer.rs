use crate::{ArchiveError, ArchiveFormat, ArchiveResult};
use flate2::write::GzEncoder;
use flate2::Compression;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

pub fn create_archive(
    sources: &[PathBuf],
    dest_path: &Path,
    format: ArchiveFormat,
) -> ArchiveResult<()> {
    match format {
        ArchiveFormat::Zip => create_zip(sources, dest_path),
        ArchiveFormat::Tar => create_tar(sources, File::create(dest_path)?),
        ArchiveFormat::TarGz => {
            let enc = GzEncoder::new(File::create(dest_path)?, Compression::fast());
            create_tar(sources, enc)
        }
        ArchiveFormat::TarZst => {
            let enc = zstd::stream::write::Encoder::new(File::create(dest_path)?, 3)?.auto_finish();
            create_tar(sources, enc)
        }
        ArchiveFormat::Rar | ArchiveFormat::SevenZ => {
            Err(ArchiveError::Unsupported(format!("{format:?} creation")))
        }
    }
}

fn create_zip(sources: &[PathBuf], dest_path: &Path) -> ArchiveResult<()> {
    let file = BufWriter::with_capacity(64 * 1024, File::create(dest_path)?);
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o644);

    for src in sources {
        let base_name = src
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "item".to_string());
        add_path_to_zip(&mut zip, src, &base_name, opts)?;
    }
    zip.finish()
        .map_err(|e| ArchiveError::Engine(e.to_string()))?;
    Ok(())
}

fn add_path_to_zip<W: Write + io::Seek>(
    zip: &mut ZipWriter<W>,
    src: &Path,
    rel_name: &str,
    opts: SimpleFileOptions,
) -> ArchiveResult<()> {
    if src.is_dir() {
        let dir_name = format!("{}/", rel_name.trim_end_matches('/'));
        zip.add_directory(&dir_name, opts)
            .map_err(|e| ArchiveError::Engine(e.to_string()))?;
        for entry in fs::read_dir(src)? {
            let de = entry?;
            let child_path = de.path();
            let child_rel = format!(
                "{}/{}",
                rel_name.trim_end_matches('/'),
                de.file_name().to_string_lossy()
            );
            add_path_to_zip(zip, &child_path, &child_rel, opts)?;
        }
    } else if src.is_file() {
        zip.start_file(rel_name, opts)
            .map_err(|e| ArchiveError::Engine(e.to_string()))?;
        let mut f = File::open(src)?;
        io::copy(&mut f, zip)?;
    }
    Ok(())
}

fn create_tar<W: Write>(sources: &[PathBuf], writer: W) -> ArchiveResult<()> {
    let mut builder = tar::Builder::new(BufWriter::with_capacity(64 * 1024, writer));
    for src in sources {
        let name = src
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "item".to_string());
        if src.is_dir() {
            builder.append_dir_all(&name, src)?;
        } else if src.is_file() {
            builder.append_path_with_name(src, &name)?;
        }
    }
    builder.finish()?;
    Ok(())
}
