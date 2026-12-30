<p align="center">
  <img src="assets/icon.png" alt="FerriFlash Icon" width="96" height="96" />
</p>

<h1 align="center">FerriFlash</h1>

<p align="center">
  <strong>Fast, memory-safe, cross-platform OS image flasher written in 100% pure Rust.</strong>
</p>

<p align="center">
  <a href="https://github.com/FerriTools/FerriFlash/actions/workflows/ci.yml">
    <img src="https://github.com/FerriTools/FerriFlash/actions/workflows/ci.yml/badge.svg" alt="CI" />
  </a>
  <a href="https://github.com/FerriTools/FerriFlash/releases">
    <img src="https://img.shields.io/github/v/release/FerriTools/FerriFlash?include_prereleases&label=release" alt="Release" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT License" />
  </a>
  <img src="https://img.shields.io/badge/rust-2024%20edition-orange.svg" alt="Rust 2024 Edition" />
</p>

---

**FerriFlash** (`v0.1.0`) is a lightweight, native desktop OS image flasher built with Rust (`egui` / `eframe`) — no Electron, no Chromium runtime, and zero `unsafe` blocks. It streams raw and compressed OS images directly to USB drives and SD cards with live SHA-256 read-back verification and multi-layer drive safety checks.

<p align="center">
  <img src="landing/assets/shot-main.png" alt="FerriFlash Main Workflow" width="49%" />
  <img src="landing/assets/shot-settings.png" alt="FerriFlash Settings and Themes" width="49%" />
</p>

---

## Features

- **Streaming Multi-Target Flashing & SHA-256 Verification**: Writes in constant `1 MiB` chunks to one or more target drives simultaneously, syncs OS buffers, and reads back written bytes to verify the SHA-256 digest without loading entire images into RAM (validation can be skipped during the verification phase).
- **Drive Safety Shield**:
  - Hides system drives by default to prevent accidental OS disk erasure.
  - **Hard-blocks** read-only (`Locked`), undersized (`Too small`), and source drives (`Source drive`).
  - **Warns and requires explicit confirmation** before flashing system drives or large drives (`> 128 GB`).
  - Automatically unmounts target drives upon completion (configurable).
- **16 Supported Formats & Pure-Rust Decompression**:
  - Raw & disk images: `.bin`, `.dmg`, `.dsk`, `.etch`, `.hddimg`, `.img`, `.iso`, `.raw`, `.rpi-sdimg`, `.sdcard`, `.vhd`, `.wic`
  - Transparent on-the-fly decompression (pure Rust, no C libraries): `.gz`, `.bz2`, `.xz`, `.zip`
- **Flexible Image Sources**:
  - Local files (file picker or drag-and-drop)
  - Remote `http://` and `https://` URLs with optional HTTP Basic Authentication
  - Direct physical drive-to-drive cloning
  - Virtual `.img` test targets for safe dry-run testing
- **Image Inspection**:
  - Bootable partition table check (MBR `0x55 0xAA`, GPT `EFI PART`, ISO 9660 `CD001`).
  - Detection and warning for Windows installer ISOs that typically require special boot preparation.
- **Themes & Languages**:
  - **6 built-in themes**: `Ferri Dark`, `Nordic Slate`, `Emerald Dark`, `Ferri Light`, `Paper Blue`, and `Sage Light`.
  - **3 UI languages**: Spanish (`ES`), English (`EN`), and Catalan (`CA`).
- **Native Desktop Integration**:
  - Compact `800×480` frameless draggable window with animated vector icons (`animateicons`).
  - Automatic Linux Wayland/X11 `.desktop` and icon registration (`dev.ferritools.ferriflash`).

---

## Download & Installation

Pre-built packages are published automatically on the [GitHub Releases](https://github.com/FerriTools/FerriFlash/releases) page along with `SHA256SUMS.txt`:

| Platform | Available Formats |
|---|---|
| **Linux (`x86_64`)** | `.tar.gz` standalone binary, `.AppImage`, `.deb` (Debian/Ubuntu), `.rpm` (Fedora/RHEL/openSUSE), `.pkg.tar.zst` (Arch Linux) |
| **Windows (`x86_64`)** | `.zip` portable package (`ferriflash.exe`) |
| **macOS (`arm64`)** | `.dmg` (`FerriFlash.app`) |

### Permissions for Raw Block Device Writing

Writing directly to physical USB drives or SD cards requires OS-level block device permissions:
- **Linux**: Run with elevated privileges (e.g., `pkexec` / `sudo`) or grant your user write access to removable block devices (e.g., `disk` / `storage` group or udev rules).
- **Windows**: Run as **Administrator** when flashing physical drives (`\\.\PhysicalDriveN`).
- **macOS**: Run with appropriate disk write permissions (`sudo` or Full Disk Access for raw `/dev/rdiskN` access).

---

## Building from Source

### Prerequisites

- **Rust** (stable toolchain supporting Rust 2024 edition)
- **Linux only** (Ubuntu/Debian example):
  ```bash
  sudo apt-get update
  sudo apt-get install -y \
    pkg-config libgtk-3-dev libxkbcommon-dev libwayland-dev \
    libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libgl1-mesa-dev
  ```

### Build, Test & Run

```bash
# Run unit tests
cargo test --locked

# Lint all targets
cargo clippy --all-targets

# Build optimized release binary
cargo build --release --locked

# Run FerriFlash
cargo run --release
```

### CLI Options

```bash
# Capture a headless screenshot of the main window
cargo run --release -- --screenshot shots/main.png

# Capture a headless screenshot of the Settings modal
cargo run --release -- --open-settings --screenshot shots/settings.png
```

---

## Privacy & Telemetry

- **Zero telemetry and zero analytics**: FerriFlash does not collect, store, or transmit usage data, crash reports, device identifiers, or analytics.
- **Zero ads**: No embedded web views, promotional banners, or third-party trackers.
- **Offline by default**: FerriFlash makes no network requests unless you explicitly choose **Flash from URL** and enter an `http://` or `https://` address.
- **Local configuration**: User preferences are stored locally in `settings.json` inside your standard OS configuration directory (`dev.ferritools.FerriFlash`).

---

## Legal & Disclaimers

### Data Loss & Hardware Risk Disclaimer

> **WARNING:** Flashing an operating system image writes raw bytes directly to the selected storage device and **permanently destroys all existing partitions and data** on that target drive.

Although FerriFlash implements safety checks (hiding system drives by default, blocking read-only/source/undersized drives, and requiring explicit confirmation for system or `> 128 GB` drives), **you are solely responsible** for verifying the selected target device and backing up any important data before starting a flash operation.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES, DATA LOSS, HARDWARE DAMAGE, OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

### Trademarks & Affiliation

FerriFlash is an independent open-source project under the **FerriTools** organization. It is **not affiliated with, endorsed by, or sponsored by** Balena Ltd., balenaEtcher, Microsoft Corporation, Apple Inc., The Linux Foundation, or any operating system distribution or hardware manufacturer. All product names, logos, and trademarks are the property of their respective owners and are used strictly for descriptive compatibility purposes.

### License

FerriFlash is licensed under the **MIT License**. See [LICENSE](LICENSE) for the full text.

### Third-Party Open-Source Licenses

FerriFlash is built with the following direct open-source Rust crates (also listed in-app under **Settings → About**):

| Crate | Version | License (SPDX) | Purpose |
|---|---|---|---|
| `eframe` | `0.38` | `MIT OR Apache-2.0` | Cross-platform native window & GPU framework |
| `egui` | `0.38` | `MIT OR Apache-2.0` | Immediate-mode GUI library |
| `animateicons` | `0.1.2` | `MIT OR Apache-2.0` | Animated vector icons for Rust GUIs |
| `rfd` | `0.18` | `MIT` | Native OS file dialogs |
| `image` | `0.25` | `MIT OR Apache-2.0` | PNG icon & screenshot encoding |
| `serde` | `1` | `MIT OR Apache-2.0` | Serialization framework |
| `serde_json` | `1` | `MIT OR Apache-2.0` | JSON settings & drive metadata parser |
| `directories` | `6` | `MIT OR Apache-2.0` | Cross-platform user config paths |
| `thiserror` | `2` | `MIT OR Apache-2.0` | Structured error types |
| `sha2` | `0.11` | `MIT OR Apache-2.0` | SHA-256 read-back verification |
| `flate2` | `1.2` | `MIT OR Apache-2.0` | Gzip (`.gz`) decompression |
| `bzip2-rs` | `0.1` | `MIT OR Apache-2.0` | Pure-Rust Bzip2 (`.bz2`) decompression |
| `lzma-rs` | `0.3` | `MIT` | Pure-Rust XZ/LZMA (`.xz`) decompression |
| `zip` | `9` | `MIT` | ZIP (`.zip`) image extraction |
| `ureq` | `3` | `MIT OR Apache-2.0` | HTTP/HTTPS remote image streaming |
| `base64` | `0.23` | `MIT OR Apache-2.0` | HTTP Basic Auth encoding |
| `winit` *(macOS)* | `0.30` | `Apache-2.0` | macOS event loop integration |
