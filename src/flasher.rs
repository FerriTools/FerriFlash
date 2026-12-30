use crate::drives::{DriveInfo, unmount_drive};
use crate::settings::AppSettings;
use crate::source::ImageSource;
use sha2::{Digest, Sha256};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// 1 MiB streaming buffer chunk size (documented in MECHANICS.md).
pub const WRITE_CHUNK_SIZE: usize = 1_048_576;
/// Decimal megabytes divisor matching original `bytesToMegabytes(e) = e / 1e6`.
pub const MEGABYTE_DIVISOR: f64 = 1_000_000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlashPhase {
    Starting,
    Decompressing,
    Flashing,
    Validating,
    Finishing,
    Completed,
    Failed,
    Cancelled,
}

impl FlashPhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Starting => "Starting...",
            Self::Decompressing => "Decompressing...",
            Self::Flashing => "Flashing...",
            Self::Validating => "Validating...",
            Self::Finishing => "Finishing...",
            Self::Completed => "Flash Completed!",
            Self::Failed => "Flash Failed.",
            Self::Cancelled => "Cancelled",
        }
    }
}

#[derive(Debug, Clone)]
pub struct TargetResult {
    pub drive: DriveInfo,
    pub success: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct FlashProgress {
    pub phase: FlashPhase,
    pub percentage: f32,
    pub speed_mb_s: f64,
    pub average_speed_mb_s: f64,
    pub eta_secs: Option<u64>,
    pub bytes_processed: u64,
    pub total_bytes: Option<u64>,
    pub results: Vec<TargetResult>,
    pub error_message: Option<String>,
    pub source_checksum: Option<String>,
}

impl Default for FlashProgress {
    fn default() -> Self {
        Self {
            phase: FlashPhase::Starting,
            percentage: 0.0,
            speed_mb_s: 0.0,
            average_speed_mb_s: 0.0,
            eta_secs: None,
            bytes_processed: 0,
            total_bytes: None,
            results: Vec::new(),
            error_message: None,
            source_checksum: None,
        }
    }
}

pub struct FlashJob {
    pub progress: Arc<Mutex<FlashProgress>>,
    pub cancel_flag: Arc<AtomicBool>,
    pub skip_validation_flag: Arc<AtomicBool>,
}

impl FlashJob {
    pub fn cancel(&self) {
        self.cancel_flag.store(true, Ordering::Relaxed);
    }

    pub fn skip_validation(&self) {
        self.skip_validation_flag.store(true, Ordering::Relaxed);
    }

    pub fn snapshot(&self) -> FlashProgress {
        self.progress
            .lock()
            .map(|p| p.clone())
            .unwrap_or_default()
    }
}

/// Spawn a background thread that flashes `source` to all `targets` and optionally verifies SHA-256.
pub fn start_flash_job(
    source: ImageSource,
    targets: Vec<DriveInfo>,
    settings: AppSettings,
) -> FlashJob {
    let progress = Arc::new(Mutex::new(FlashProgress::default()));
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let skip_validation_flag = Arc::new(AtomicBool::new(false));

    let p_clone = Arc::clone(&progress);
    let c_clone = Arc::clone(&cancel_flag);
    let s_clone = Arc::clone(&skip_validation_flag);

    std::thread::spawn(move || {
        run_flash_worker(source, targets, settings, p_clone, c_clone, s_clone);
    });

    FlashJob {
        progress,
        cancel_flag,
        skip_validation_flag,
    }
}

fn update_progress(progress: &Arc<Mutex<FlashProgress>>, f: impl FnOnce(&mut FlashProgress)) {
    if let Ok(mut guard) = progress.lock() {
        f(&mut guard);
    }
}

fn run_flash_worker(
    source: ImageSource,
    targets: Vec<DriveInfo>,
    settings: AppSettings,
    progress: Arc<Mutex<FlashProgress>>,
    cancel_flag: Arc<AtomicBool>,
    skip_validation_flag: Arc<AtomicBool>,
) {
    let start_time = Instant::now();

    update_progress(&progress, |p| {
        p.phase = if source.is_compressed {
            FlashPhase::Decompressing
        } else {
            FlashPhase::Starting
        };
        p.total_bytes = source.size;
    });

    // 1. Open source stream
    let (mut reader, known_total) = match source.open_reader() {
        Ok(res) => res,
        Err(err) => {
            update_progress(&progress, |p| {
                p.phase = FlashPhase::Failed;
                p.error_message = Some(err.to_string());
                p.results = targets
                    .iter()
                    .cloned()
                    .map(|d| TargetResult {
                        drive: d,
                        success: false,
                        error: Some(err.to_string()),
                    })
                    .collect();
            });
            return;
        }
    };

    let total_bytes = known_total.or(source.size);
    update_progress(&progress, |p| {
        p.total_bytes = total_bytes;
        p.phase = FlashPhase::Flashing;
    });

    // 2. Unmount and open target handles
    let mut open_targets: Vec<(DriveInfo, Option<File>, Option<String>)> = Vec::new();
    for drive in targets {
        if let Err(err) = unmount_drive(&drive) {
            open_targets.push((drive, None, Some(format!("Unmount failed: {err}"))));
            continue;
        }

        let open_res = if drive.is_virtual_file {
            OpenOptions::new()
                .create(true)
                .write(true)
                .read(true)
                .truncate(true)
                .open(&drive.device)
        } else {
            OpenOptions::new().write(true).read(true).open(&drive.device)
        };

        match open_res {
            Ok(file) => open_targets.push((drive, Some(file), None)),
            Err(err) => {
                let hint = if err.kind() == std::io::ErrorKind::PermissionDenied {
                    format!("{err} (try running with administrator/root privileges)")
                } else {
                    err.to_string()
                };
                open_targets.push((drive, None, Some(hint)));
            }
        }
    }

    if open_targets.iter().all(|(_, f, _)| f.is_none()) {
        let first_err = open_targets
            .iter()
            .find_map(|(_, _, e)| e.clone())
            .unwrap_or_else(|| "Unable to open any target drive.".to_owned());
        update_progress(&progress, |p| {
            p.phase = FlashPhase::Failed;
            p.error_message = Some(first_err);
            p.results = open_targets
                .into_iter()
                .map(|(drive, _, error)| TargetResult {
                    drive,
                    success: false,
                    error,
                })
                .collect();
        });
        return;
    }

    // 3. Stream-write in 1 MiB chunks while computing SHA-256
    let mut buffer = vec![0u8; WRITE_CHUNK_SIZE];
    let mut source_hasher = Sha256::new();
    let mut bytes_written: u64 = 0;
    let write_start = Instant::now();

    loop {
        if cancel_flag.load(Ordering::Relaxed) {
            update_progress(&progress, |p| {
                p.phase = FlashPhase::Cancelled;
            });
            return;
        }

        let n = match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(err) => {
                update_progress(&progress, |p| {
                    p.phase = FlashPhase::Failed;
                    p.error_message = Some(format!("Read error: {err}"));
                });
                return;
            }
        };

        let chunk = &buffer[..n];
        source_hasher.update(chunk);

        let mut any_alive = false;
        for (_, maybe_file, maybe_err) in &mut open_targets {
            if let Some(file) = maybe_file {
                if let Err(err) = file.write_all(chunk) {
                    *maybe_err = Some(format!("Write error: {err}"));
                    *maybe_file = None;
                } else {
                    any_alive = true;
                }
            }
        }

        if !any_alive {
            break;
        }

        bytes_written += n as u64;
        let elapsed = write_start.elapsed().as_secs_f64().max(0.001);
        let speed_mb_s = (bytes_written as f64 / elapsed) / MEGABYTE_DIVISOR;
        let (percentage, eta_secs) = match total_bytes {
            Some(total) if total > 0 => {
                let pct = ((bytes_written as f64 / total as f64) * 100.0).min(100.0) as f32;
                let remaining = total.saturating_sub(bytes_written) as f64;
                let bps = bytes_written as f64 / elapsed;
                let eta = if bps > 0.0 {
                    Some((remaining / bps).ceil() as u64)
                } else {
                    None
                };
                (pct, eta)
            }
            _ => (0.0, None),
        };

        update_progress(&progress, |p| {
            p.phase = FlashPhase::Flashing;
            p.bytes_processed = bytes_written;
            p.percentage = percentage;
            p.speed_mb_s = speed_mb_s;
            p.eta_secs = eta_secs;
        });
    }

    // Flush & sync all active targets
    for (_, maybe_file, maybe_err) in &mut open_targets {
        if let Some(file) = maybe_file
            && let Err(err) = file.sync_all()
        {
            *maybe_err = Some(format!("Sync error: {err}"));
            *maybe_file = None;
        }
    }

    let expected_digest = source_hasher.finalize();
    let checksum_hex = expected_digest
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();

    // 4. Optional read-back SHA-256 verification
    if settings.validate_write_on_success && bytes_written > 0 {
        let verify_start = Instant::now();
        update_progress(&progress, |p| {
            p.phase = FlashPhase::Validating;
            p.percentage = 0.0;
            p.eta_secs = None;
        });

        let active_count = open_targets.iter().filter(|(_, f, _)| f.is_some()).count().max(1);
        let mut total_verified_all: u64 = 0;

        for (_, maybe_file, maybe_err) in &mut open_targets {
            if skip_validation_flag.load(Ordering::Relaxed) {
                break;
            }
            if cancel_flag.load(Ordering::Relaxed) {
                update_progress(&progress, |p| {
                    p.phase = FlashPhase::Cancelled;
                });
                return;
            }

            let Some(file) = maybe_file else {
                continue;
            };

            if let Err(err) = file.seek(SeekFrom::Start(0)) {
                *maybe_err = Some(format!("Validation seek error: {err}"));
                *maybe_file = None;
                continue;
            }

            let mut target_hasher = Sha256::new();
            let mut remaining = bytes_written;

            while remaining > 0 {
                if skip_validation_flag.load(Ordering::Relaxed) {
                    break;
                }
                if cancel_flag.load(Ordering::Relaxed) {
                    update_progress(&progress, |p| {
                        p.phase = FlashPhase::Cancelled;
                    });
                    return;
                }

                let to_read = (remaining as usize).min(buffer.len());
                match file.read(&mut buffer[..to_read]) {
                    Ok(0) => {
                        *maybe_err = Some("Unexpected EOF during validation.".to_owned());
                        *maybe_file = None;
                        break;
                    }
                    Ok(n) => {
                        target_hasher.update(&buffer[..n]);
                        remaining -= n as u64;
                        total_verified_all += n as u64;

                        let elapsed = verify_start.elapsed().as_secs_f64().max(0.001);
                        let speed_mb_s = (total_verified_all as f64 / elapsed) / MEGABYTE_DIVISOR;
                        let total_expected = bytes_written * active_count as u64;
                        let pct = ((total_verified_all as f64 / total_expected as f64) * 100.0)
                            .min(100.0) as f32;
                        let rem_all = total_expected.saturating_sub(total_verified_all) as f64;
                        let bps = total_verified_all as f64 / elapsed;
                        let eta = if bps > 0.0 {
                            Some((rem_all / bps).ceil() as u64)
                        } else {
                            None
                        };

                        update_progress(&progress, |p| {
                            p.phase = FlashPhase::Validating;
                            p.percentage = pct;
                            p.speed_mb_s = speed_mb_s;
                            p.eta_secs = eta;
                        });
                    }
                    Err(err) => {
                        *maybe_err = Some(format!("Validation read error: {err}"));
                        *maybe_file = None;
                        break;
                    }
                }
            }

            if !skip_validation_flag.load(Ordering::Relaxed) && maybe_file.is_some() {
                let actual_digest = target_hasher.finalize();
                if actual_digest != expected_digest {
                    *maybe_err = Some(
                        "Validation failed: written data checksum does not match source image."
                            .to_owned(),
                    );
                    *maybe_file = None;
                }
            }
        }
    }

    // 5. Finishing & auto-unmount
    update_progress(&progress, |p| {
        p.phase = FlashPhase::Finishing;
        p.percentage = 100.0;
        p.eta_secs = Some(0);
    });

    let mut results = Vec::with_capacity(open_targets.len());
    for (drive, maybe_file, maybe_err) in open_targets {
        drop(maybe_file);
        let success = maybe_err.is_none();
        if success && settings.auto_unmount {
            let _ = unmount_drive(&drive);
        }
        results.push(TargetResult {
            drive,
            success,
            error: maybe_err,
        });
    }

    let total_elapsed = start_time.elapsed().as_secs_f64().max(0.001);
    let average_speed_mb_s = (bytes_written as f64 / total_elapsed) / MEGABYTE_DIVISOR;
    let any_success = results.iter().any(|r| r.success);

    update_progress(&progress, |p| {
        p.phase = if any_success {
            FlashPhase::Completed
        } else {
            FlashPhase::Failed
        };
        p.percentage = 100.0;
        p.average_speed_mb_s = average_speed_mb_s;
        p.source_checksum = Some(checksum_hex);
        p.results = results;
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn flash_and_verify_virtual_target_succeeds_with_matching_bytes() {
        let dir = std::env::temp_dir().join("flashforge_test_flash");
        let _ = std::fs::create_dir_all(&dir);
        let src_path = dir.join("source.img");
        let dst_path = dir.join("target.img");

        let payload: Vec<u8> = (0..65_536u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(&src_path, &payload).expect("write source");

        let source = ImageSource::from_file(src_path.clone()).expect("load source");
        let target = DriveInfo {
            device: dst_path.to_string_lossy().into_owned(),
            description: "Virtual Test".to_owned(),
            size: payload.len() as u64,
            is_system: false,
            is_removable: true,
            is_read_only: false,
            mountpoints: Vec::new(),
            bus_type: "FILE".to_owned(),
            is_virtual_file: true,
        };

        let job = start_flash_job(source, vec![target], AppSettings::default());
        for _ in 0..200 {
            let snap = job.snapshot();
            if matches!(snap.phase, FlashPhase::Completed | FlashPhase::Failed) {
                assert_eq!(snap.phase, FlashPhase::Completed);
                assert_eq!(snap.results.len(), 1);
                assert!(snap.results[0].success);
                assert!(snap.source_checksum.is_some());
                let written = std::fs::read(&dst_path).expect("read written target");
                assert_eq!(written, payload);
                let _ = std::fs::remove_dir_all(&dir);
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("flash job did not complete in time");
    }
}
