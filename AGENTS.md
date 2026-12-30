# AGENTS.md — FerriFlash Engineering Guide

FerriFlash (`v0.1.0`) is a fast, memory-safe, cross-platform OS image flasher written in pure Rust (`egui` / `eframe` 0.38, Rust 2024 edition), modeled on balenaEtcher's flashing mechanics, drive safety checks, and desktop workflow.

## Repository Layout

- [Cargo.toml](Cargo.toml) — Package manifest (`ferriflash` binary crate, Rust 2024 edition, release profile with `opt-level = 3` and `lto = "thin"`).
- [src/main.rs](src/main.rs) — Desktop GUI entry point, CLI argument parser (`--screenshot <path>`, `--open-settings`), embedded 256x256 PNG app icon (`assets/icon.png`), fixed `800×480` frameless viewport setup, and Linux Wayland XDG `.desktop`/icon registration (`dev.ferritools.ferriflash`).
- [src/app.rs](src/app.rs) — Full `eframe::App` desktop UI (`FerriFlashApp`), 3-step workflow (Select Source → Select Target → Flash!), finish summary screen, modals (`SelectTarget`, `SelectSourceDrive`, `SelectUrl`, `Settings`, `ConfirmDangerousFlash`), drag-and-drop image loading, 2s background drive polling, and headless `--screenshot` capture support.
- [src/source.rs](src/source.rs) — Image source handling (`LocalFile`, `Url` with optional HTTP Basic Auth via `ureq`/`base64`, and `CloneDrive`), 16 supported extensions (`SUPPORTED_EXTENSIONS`), transparent archive decompression (`gz`, `bz2`, `xz`, `zip`), Windows image detection, and bootable partition table inspection (MBR `0x55 0xAA`, GPT `EFI PART`, ISO 9660 `CD001`).
- [src/drives.rs](src/drives.rs) — Cross-platform block device enumeration (`scan_drives`), post-flash unmounting (`unmount_drive`), virtual test `.img` target support, and drive safety/compatibility evaluation (`LARGE_DRIVE_SIZE`, read-only, capacity, source-drive, and system-drive checks).
- [src/flasher.rs](src/flasher.rs) — Asynchronous multi-target streaming flash engine (`start_flash_job`), 1 MiB chunked writes (`WRITE_CHUNK_SIZE`), live SHA-256 read-back verification, skippable validation, cancellation atomics, and decimal MB/s throughput & ETA calculation (`MEGABYTE_DIVISOR`).
- [src/settings.rs](src/settings.rs) — Persistent JSON user settings (`AppSettings`) stored via `directories::ProjectDirs::from("dev", "ferritools", "FerriFlash")` (`settings.json`).
- [src/theme.rs](src/theme.rs) — Layout metrics (`800×480` window, step cards, progress bar) and 6 theme presets (`FerriDark`, `NordicDark`, `EmeraldDark`, `FerriLight`, `PaperBlueLight`, `SageLight`) with semantic status tokens (`Palette`).
- [src/i18n.rs](src/i18n.rs) — Multilingual UI strings (`Lang::Es`, `Lang::En`, `Lang::Ca`) and the `DEPENDENCIES` SPDX license table displayed in `Settings → About`.
- [MECHANICS.md](MECHANICS.md) & [mechanics.json](mechanics.json) — Extracted design specification, color/layout tokens, drive safety rules, and flashing/verification constants.
- [assets/](assets/) — Linux desktop entry (`dev.ferritools.ferriflash.desktop`) and 256×256 PNG application icon (`icon.png`).
- [landing/](landing/) — Static multilingual showcase page (`index.html`, `styles.css`, `script.js`, `assets/`).
- [.github/workflows/ci.yml](.github/workflows/ci.yml) & [.github/workflows/release.yml](.github/workflows/release.yml) — Cross-platform CI (Ubuntu 24.04, Windows, macOS) and automated multi-format release packaging.

## Build, Test, and Lint Commands

CI enforces `--locked` builds and clean Clippy checks across all targets:

```bash
# Run unit tests
cargo test --locked

# Lint all targets
cargo clippy --all-targets

# Build optimized release binary
cargo build --release --locked

# Run GUI
cargo run --release

# Launch GUI in headless screenshot mode (main view or settings modal)
cargo run --release -- --screenshot shots/main.png
cargo run --release -- --open-settings --screenshot shots/settings.png
```

## Core Invariants & Engineering Rules

1. **Preserve Drive Safety & Flashing Invariants**:
   - Never weaken drive compatibility checks in `src/drives.rs`: read-only (`Locked`), insufficient size (`Too small`), and source-drive (`Source drive`) MUST remain `CompatibilityLevel::Error` (blocking selection); system drives and drives larger than `LARGE_DRIVE_SIZE` (`128_000_000_000` bytes) MUST trigger warnings and confirmation before flashing.
   - Keep flashing/unit constants (`WRITE_CHUNK_SIZE = 1_048_576`, `MEGABYTE_DIVISOR = 1_000_000.0`, `SUPPORTED_EXTENSIONS`) aligned with [MECHANICS.md](MECHANICS.md) and [mechanics.json](mechanics.json).
   - Keep SHA-256 read-back verification streaming in chunks without buffering entire OS images in RAM.
2. **Non-Blocking UI & Thread Safety**:
   - Never run flashing, decompression, HTTP downloads, or verification synchronously on the `egui` UI thread; run them in background worker threads via `FlashJob` (`Arc<Mutex<FlashProgress>>` + `cancel_flag` / `skip_validation_flag` atomics).
3. **Multilingual & Theme Consistency**:
   - Every user-facing string in `src/app.rs` MUST be routed through `src/i18n.rs` with complete translations for `Es`, `En`, and `Ca`.
   - Use `Palette` tokens from `src/theme.rs` so all 6 dark/light presets stay readable and consistent.
   - When adding, removing, or bumping direct crates in [Cargo.toml](Cargo.toml), update `DEPENDENCIES` in [src/i18n.rs](src/i18n.rs) so `Settings → About` stays accurate.
4. **Desktop & Packaging Metadata**:
   - Keep the application ID `dev.ferritools.ferriflash` consistent across `src/main.rs`, `assets/dev.ferritools.ferriflash.desktop`, and `.github/workflows/release.yml`.
5. **Strict Safety & Dependency Hygiene**:
   - Pure safe Rust (no `unsafe` blocks).
   - Avoid adding unnecessary crates; whenever [Cargo.toml](Cargo.toml) changes, keep [Cargo.lock](Cargo.lock) committed and verify `cargo test --locked`, `cargo clippy --all-targets`, and `cargo build --release --locked`.
