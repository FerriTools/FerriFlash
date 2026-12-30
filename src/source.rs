use crate::drives::DriveInfo;
use base64::Engine;
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use thiserror::Error;

/// All 16 supported image and archive extensions extracted from app.asar.
pub const SUPPORTED_EXTENSIONS: &[&str] = &[
    "bin",
    "bz2",
    "dmg",
    "dsk",
    "etch",
    "gz",
    "hddimg",
    "img",
    "iso",
    "raw",
    "rpi-sdimg",
    "sdcard",
    "vhd",
    "wic",
    "xz",
    "zip",
];

#[derive(Debug, Error)]
pub enum SourceError {
    #[error("Only http:// and https:// URLs are supported.")]
    UnsupportedProtocol,
    #[error("Failed to open source: {0}")]
    Io(#[from] std::io::Error),
    #[error("Failed to fetch URL: {0}")]
    Http(String),
    #[error("Compressed archive error: {0}")]
    Archive(String),
}

#[derive(Debug, Clone)]
pub enum SourceKind {
    LocalFile(PathBuf),
    Url {
        url: String,
        username: String,
        password: String,
    },
    CloneDrive(DriveInfo),
}

#[derive(Debug, Clone)]
pub struct ImageSource {
    pub kind: SourceKind,
    pub display_name: String,
    pub size: Option<u64>,
    pub is_compressed: bool,
    pub looks_like_windows: bool,
    pub has_partition_table: bool,
}

impl ImageSource {
    pub fn from_file(path: PathBuf) -> Result<Self, SourceError> {
        let meta = std::fs::metadata(&path)?;
        let display_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("image")
            .to_owned();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let is_compressed = matches!(ext.as_str(), "gz" | "bz2" | "xz" | "zip");
        let looks_like_windows = looks_like_windows_image(&display_name);
        let has_partition_table = if is_compressed {
            true
        } else {
            inspect_partition_table(&path)
        };

        Ok(Self {
            kind: SourceKind::LocalFile(path),
            display_name,
            size: Some(meta.len()),
            is_compressed,
            looks_like_windows,
            has_partition_table,
        })
    }

    pub fn from_url(url: String, username: String, password: String) -> Result<Self, SourceError> {
        let trimmed = url.trim().to_owned();
        if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
            return Err(SourceError::UnsupportedProtocol);
        }
        let display_name = trimmed
            .rsplit('/')
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or(&trimmed)
            .split('?')
            .next()
            .unwrap_or("remote-image")
            .to_owned();
        let lower = display_name.to_ascii_lowercase();
        let is_compressed = lower.ends_with(".gz")
            || lower.ends_with(".bz2")
            || lower.ends_with(".xz")
            || lower.ends_with(".zip");
        let looks_like_windows = looks_like_windows_image(&display_name);

        Ok(Self {
            kind: SourceKind::Url {
                url: trimmed,
                username,
                password,
            },
            display_name,
            size: None,
            is_compressed,
            looks_like_windows,
            has_partition_table: true,
        })
    }

    pub fn from_drive(drive: DriveInfo) -> Self {
        let display_name = format!("{} ({})", drive.description, drive.device);
        let size = Some(drive.size);
        Self {
            kind: SourceKind::CloneDrive(drive),
            display_name,
            size,
            is_compressed: false,
            looks_like_windows: false,
            has_partition_table: true,
        }
    }

    pub fn source_path_str(&self) -> Option<&str> {
        match &self.kind {
            SourceKind::LocalFile(p) => p.to_str(),
            _ => None,
        }
    }

    pub fn source_device_str(&self) -> Option<&str> {
        match &self.kind {
            SourceKind::CloneDrive(d) => Some(&d.device),
            _ => None,
        }
    }

    /// Open a streaming reader that transparently decompresses `.gz`, `.bz2`, `.xz`, and `.zip`.
    pub fn open_reader(&self) -> Result<(Box<dyn Read + Send>, Option<u64>), SourceError> {
        match &self.kind {
            SourceKind::LocalFile(path) => open_local_reader(path),
            SourceKind::CloneDrive(drive) => {
                let f = File::open(&drive.device)?;
                Ok((Box::new(BufReader::new(f)), Some(drive.size)))
            }
            SourceKind::Url {
                url,
                username,
                password,
            } => {
                let mut req = ureq::get(url);
                if !username.is_empty() {
                    let token = base64::engine::general_purpose::STANDARD
                        .encode(format!("{username}:{password}"));
                    req = req.header("Authorization", &format!("Basic {token}"));
                }
                let resp = req.call().map_err(|e| SourceError::Http(e.to_string()))?;
                let content_len = resp
                    .headers()
                    .get("content-length")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.parse::<u64>().ok());
                let reader = resp.into_body().into_reader();
                Ok((Box::new(reader), content_len))
            }
        }
    }
}

fn open_local_reader(path: &Path) -> Result<(Box<dyn Read + Send>, Option<u64>), SourceError> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let file = File::open(path)?;
    let raw_len = file.metadata().ok().map(|m| m.len());

    match ext.as_str() {
        "gz" => {
            let dec = flate2::read::GzDecoder::new(BufReader::new(file));
            Ok((Box::new(dec), None))
        }
        "bz2" => {
            let dec = bzip2_rs::DecoderReader::new(BufReader::new(file));
            Ok((Box::new(dec), None))
        }
        "xz" => {
            let mut input = BufReader::new(file);
            let mut decompressed = Vec::new();
            lzma_rs::xz_decompress(&mut input, &mut decompressed)
                .map_err(|e| SourceError::Archive(e.to_string()))?;
            let len = decompressed.len() as u64;
            Ok((Box::new(std::io::Cursor::new(decompressed)), Some(len)))
        }
        "zip" => {
            let mut archive = zip::ZipArchive::new(file)
                .map_err(|e| SourceError::Archive(e.to_string()))?;
            if archive.is_empty() {
                return Err(SourceError::Archive("ZIP archive is empty".to_owned()));
            }
            let mut entry = archive
                .by_index(0)
                .map_err(|e| SourceError::Archive(e.to_string()))?;
            let mut buf = Vec::with_capacity(entry.size() as usize);
            entry.read_to_end(&mut buf)?;
            let len = buf.len() as u64;
            Ok((Box::new(std::io::Cursor::new(buf)), Some(len)))
        }
        _ => Ok((Box::new(BufReader::new(file)), raw_len)),
    }
}

/// Matches the original regex `/windows|win7|win8|win10|winxp/i`.
pub fn looks_like_windows_image(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    ["windows", "win7", "win8", "win10", "winxp"]
        .iter()
        .any(|pat| lower.contains(pat))
}

/// Checks for MBR boot signature (0x55AA at 510), GPT header ("EFI PART" at 512),
/// or ISO-9660 primary volume descriptor ("CD001" at 32769).
pub fn inspect_partition_table(path: &Path) -> bool {
    let Ok(mut f) = File::open(path) else {
        return true;
    };
    let mut header = [0u8; 520];
    if f.read_exact(&mut header).is_ok() {
        if header[510] == 0x55 && header[511] == 0xAA {
            return true;
        }
        if &header[512..520] == b"EFI PART" {
            return true;
        }
    }
    if f.seek(SeekFrom::Start(32769)).is_ok() {
        let mut iso_sig = [0u8; 5];
        if f.read_exact(&mut iso_sig).is_ok() && &iso_sig == b"CD001" {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_image_detection_matches_original_patterns() {
        assert!(looks_like_windows_image("Win10_22H2_English_x64.iso"));
        assert!(looks_like_windows_image("windows-11.iso"));
        assert!(!looks_like_windows_image("ubuntu-24.04-desktop-amd64.iso"));
    }

    #[test]
    fn url_rejects_non_http_protocols() {
        let err = ImageSource::from_url("ftp://example.com/os.img".into(), String::new(), String::new());
        assert!(matches!(err, Err(SourceError::UnsupportedProtocol)));
    }
}
