use std::path::Path;

/// Threshold above which a drive is flagged as a "Large drive" warning (128 GB decimal).
pub const LARGE_DRIVE_SIZE: u64 = 128_000_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveInfo {
    pub device: String,
    pub description: String,
    pub size: u64,
    pub is_system: bool,
    pub is_removable: bool,
    pub is_read_only: bool,
    pub mountpoints: Vec<String>,
    pub bus_type: String,
    pub is_virtual_file: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompatibilityLevel {
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompatibilityStatus {
    pub level: CompatibilityLevel,
    pub label: String,
    pub message: String,
}

impl DriveInfo {
    pub fn is_large(&self) -> bool {
        !self.is_virtual_file && self.size > LARGE_DRIVE_SIZE
    }

    pub fn is_large_enough(&self, source_size: Option<u64>) -> bool {
        if self.is_virtual_file {
            return true;
        }
        match source_size {
            Some(required) if required > 0 => self.size >= required,
            _ => true,
        }
    }

    pub fn is_source_drive(&self, source_path: Option<&str>, source_device: Option<&str>) -> bool {
        if let Some(dev) = source_device
            && self.device == dev
        {
            return true;
        }
        if let Some(path_str) = source_path {
            let src_path = Path::new(path_str);
            for mp in &self.mountpoints {
                if !mp.is_empty() && mp != "/" && src_path.starts_with(Path::new(mp)) {
                    return true;
                }
            }
        }
        false
    }

    /// Evaluate all compatibility warnings and errors for using this drive as a flash target.
    pub fn compatibility_statuses(
        &self,
        source_size: Option<u64>,
        source_path: Option<&str>,
        source_device: Option<&str>,
        for_write: bool,
    ) -> Vec<CompatibilityStatus> {
        let mut out = Vec::new();

        if for_write && self.is_read_only {
            out.push(CompatibilityStatus {
                level: CompatibilityLevel::Error,
                label: "Locked".to_owned(),
                message: "The drive is write-protected.".to_owned(),
            });
        }

        if for_write && !self.is_large_enough(source_size) {
            out.push(CompatibilityStatus {
                level: CompatibilityLevel::Error,
                label: "Too small".to_owned(),
                message: "Not enough space on the drive for the selected image.".to_owned(),
            });
        }

        if for_write && self.is_source_drive(source_path, source_device) {
            out.push(CompatibilityStatus {
                level: CompatibilityLevel::Error,
                label: "Source drive".to_owned(),
                message: "Contains the image you chose to flash.".to_owned(),
            });
        }

        if self.is_system {
            out.push(CompatibilityStatus {
                level: CompatibilityLevel::Warning,
                label: "System drive".to_owned(),
                message: "Selecting your system drive is dangerous and will erase your OS!"
                    .to_owned(),
            });
        } else if self.is_large() {
            out.push(CompatibilityStatus {
                level: CompatibilityLevel::Warning,
                label: "Large drive".to_owned(),
                message: "This is a large drive (>128 GB). Make sure it doesn't contain files you want to keep."
                    .to_owned(),
            });
        }

        out
    }

    pub fn has_blocking_error(
        &self,
        source_size: Option<u64>,
        source_path: Option<&str>,
        source_device: Option<&str>,
        for_write: bool,
    ) -> bool {
        self.compatibility_statuses(source_size, source_path, source_device, for_write)
            .iter()
            .any(|s| s.level == CompatibilityLevel::Error)
    }

    pub fn has_danger_warning(&self) -> bool {
        self.is_system || self.is_large()
    }
}

/// Scan currently attached storage drives across Linux, macOS, and Windows.
pub fn scan_drives() -> Vec<DriveInfo> {
    #[cfg(target_os = "linux")]
    {
        scan_drives_linux()
    }
    #[cfg(target_os = "macos")]
    {
        scan_drives_macos()
    }
    #[cfg(target_os = "windows")]
    {
        scan_drives_windows()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        Vec::new()
    }
}

/// Best-effort unmount of all mounted partitions on a drive before writing or after flashing.
pub fn unmount_drive(drive: &DriveInfo) -> Result<(), String> {
    if drive.is_virtual_file || drive.mountpoints.is_empty() {
        return Ok(());
    }

    #[cfg(target_os = "linux")]
    {
        for mp in &drive.mountpoints {
            if mp.is_empty() {
                continue;
            }
            let status = std::process::Command::new("umount").arg(mp).status();
            if let Ok(s) = status
                && !s.success()
            {
                // Non-fatal fallback: try lazy unmount or continue to let open() report permission error
                let _ = std::process::Command::new("umount").arg("-l").arg(mp).status();
            }
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("diskutil")
            .args(["unmountDisk", &drive.device])
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
        }
        Ok(())
    }

    #[cfg(target_os = "windows")]
    {
        Ok(())
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        Ok(())
    }
}

#[cfg(target_os = "linux")]
fn scan_drives_linux() -> Vec<DriveInfo> {
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct LsblkOut {
        blockdevices: Vec<LsblkDev>,
    }

    #[derive(Deserialize)]
    struct LsblkDev {
        name: String,
        path: Option<String>,
        size: Option<u64>,
        model: Option<String>,
        vendor: Option<String>,
        rm: Option<bool>,
        ro: Option<bool>,
        hotplug: Option<bool>,
        tran: Option<String>,
        #[serde(rename = "type")]
        dev_type: Option<String>,
        mountpoint: Option<String>,
        mountpoints: Option<Vec<Option<String>>>,
        children: Option<Vec<LsblkDev>>,
    }

    fn collect_mounts(dev: &LsblkDev, out: &mut Vec<String>) {
        if let Some(mp) = &dev.mountpoint
            && !mp.is_empty()
            && !out.contains(mp)
        {
            out.push(mp.clone());
        }
        if let Some(mps) = &dev.mountpoints {
            for mp in mps.iter().flatten() {
                if !mp.is_empty() && !out.contains(mp) {
                    out.push(mp.clone());
                }
            }
        }
        if let Some(children) = &dev.children {
            for child in children {
                collect_mounts(child, out);
            }
        }
    }

    let output = std::process::Command::new("lsblk")
        .args([
            "-J",
            "-b",
            "-o",
            "NAME,PATH,SIZE,MODEL,VENDOR,RM,RO,HOTPLUG,TRAN,TYPE,MOUNTPOINTS",
        ])
        .output();

    let Ok(out) = output else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }

    let Ok(parsed) = serde_json::from_slice::<LsblkOut>(&out.stdout) else {
        return Vec::new();
    };

    let mut drives = Vec::new();
    for dev in parsed.blockdevices {
        if dev.dev_type.as_deref() != Some("disk") {
            continue;
        }
        if dev.name.starts_with("loop") || dev.name.starts_with("ram") || dev.name.starts_with("zram") {
            continue;
        }
        let size = dev.size.unwrap_or(0);
        if size == 0 {
            continue;
        }

        let mut mountpoints = Vec::new();
        collect_mounts(&dev, &mut mountpoints);

        let is_removable = dev.rm.unwrap_or(false) || dev.hotplug.unwrap_or(false);
        let bus = dev.tran.clone().unwrap_or_default();
        let has_system_mount = mountpoints.iter().any(|mp| {
            mp == "/" || mp == "/boot" || mp == "/boot/efi" || mp == "/home" || mp == "[SWAP]"
        });
        let is_system = has_system_mount || (!is_removable && bus != "usb" && bus != "mmc");

        let vendor = dev.vendor.as_deref().unwrap_or("").trim();
        let model = dev.model.as_deref().unwrap_or("").trim();
        let description = match (vendor.is_empty(), model.is_empty()) {
            (false, false) => format!("{vendor} {model}"),
            (true, false) => model.to_owned(),
            (false, true) => vendor.to_owned(),
            (true, true) => format!("Disk {}", dev.name),
        };

        let device = dev.path.unwrap_or_else(|| format!("/dev/{}", dev.name));
        drives.push(DriveInfo {
            device,
            description,
            size,
            is_system,
            is_removable,
            is_read_only: dev.ro.unwrap_or(false),
            mountpoints,
            bus_type: bus.to_uppercase(),
            is_virtual_file: false,
        });
    }

    drives
}

#[cfg(target_os = "macos")]
fn scan_drives_macos() -> Vec<DriveInfo> {
    let Ok(out) = std::process::Command::new("diskutil")
        .args(["list", "external", "physical"])
        .output()
    else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut drives = Vec::new();
    for line in text.lines() {
        if let Some(dev) = line.split_whitespace().next()
            && dev.starts_with("/dev/disk")
        {
            drives.push(DriveInfo {
                device: dev.to_owned(),
                description: format!("External Disk ({dev})"),
                size: 0,
                is_system: false,
                is_removable: true,
                is_read_only: false,
                mountpoints: Vec::new(),
                bus_type: "USB".to_owned(),
                is_virtual_file: false,
            });
        }
    }
    drives
}

#[cfg(target_os = "windows")]
fn scan_drives_windows() -> Vec<DriveInfo> {
    use serde::Deserialize;

    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct WinDisk {
        number: u32,
        friendly_name: Option<String>,
        size: Option<u64>,
        bus_type: Option<String>,
        is_system: Option<bool>,
        is_read_only: Option<bool>,
    }

    let Ok(out) = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Get-Disk | Select-Object Number,FriendlyName,Size,BusType,IsSystem,IsReadOnly | ConvertTo-Json",
        ])
        .output()
    else {
        return Vec::new();
    };

    let raw = String::from_utf8_lossy(&out.stdout);
    let parsed: Vec<WinDisk> = serde_json::from_str(&raw)
        .or_else(|_| serde_json::from_str::<WinDisk>(&raw).map(|d| vec![d]))
        .unwrap_or_default();

    parsed
        .into_iter()
        .map(|d| {
            let bus = d.bus_type.unwrap_or_default();
            let is_removable = bus.eq_ignore_ascii_case("USB") || bus.eq_ignore_ascii_case("SD");
            DriveInfo {
                device: format!(r"\\.\PhysicalDrive{}", d.number),
                description: d
                    .friendly_name
                    .unwrap_or_else(|| format!("PhysicalDrive{}", d.number)),
                size: d.size.unwrap_or(0),
                is_system: d.is_system.unwrap_or(!is_removable),
                is_removable,
                is_read_only: d.is_read_only.unwrap_or(false),
                mountpoints: Vec::new(),
                bus_type: bus,
                is_virtual_file: false,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_drive(size: u64, is_system: bool, is_read_only: bool) -> DriveInfo {
        DriveInfo {
            device: "/dev/sdb".to_owned(),
            description: "SanDisk Ultra".to_owned(),
            size,
            is_system,
            is_removable: !is_system,
            is_read_only,
            mountpoints: vec!["/media/usb".to_owned()],
            bus_type: "USB".to_owned(),
            is_virtual_file: false,
        }
    }

    #[test]
    fn large_drive_threshold_flags_drives_above_128gb() {
        let drive = sample_drive(LARGE_DRIVE_SIZE + 1, false, false);
        assert!(drive.is_large());
    }

    #[test]
    fn read_only_drive_reports_blocking_error() {
        let drive = sample_drive(32_000_000_000, false, true);
        assert!(drive.has_blocking_error(Some(4_000_000_000), None, None, true));
    }

    #[test]
    fn drive_smaller_than_image_reports_blocking_error() {
        let drive = sample_drive(2_000_000_000, false, false);
        assert!(drive.has_blocking_error(Some(4_000_000_000), None, None, true));
    }
}
