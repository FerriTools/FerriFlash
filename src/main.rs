mod app;
mod drives;
mod flasher;
mod i18n;
mod settings;
mod source;
mod theme;

use app::FerriFlashApp;
use std::path::PathBuf;

const APP_ID: &str = "dev.ferritools.ferriflash";
const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

fn parse_cli_args() -> (Option<PathBuf>, bool) {
    let mut screenshot = None;
    let mut open_settings = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--screenshot" {
            screenshot = args.next().map(PathBuf::from);
        } else if let Some(rest) = arg.strip_prefix("--screenshot=") {
            screenshot = Some(PathBuf::from(rest));
        } else if arg == "--open-settings" {
            open_settings = true;
        }
    }
    (screenshot, open_settings)
}

/// Register the XDG icon and `.desktop` entry on Linux so Wayland compositors
/// resolve `app_id = dev.ferritools.ferriflash` to the FerriFlash taskbar icon.
#[cfg(target_os = "linux")]
fn ensure_wayland_desktop_icon() {
    let Some(base) = directories::BaseDirs::new() else {
        return;
    };
    let data_dir = base.data_local_dir();
    let icon_dir = data_dir.join("icons/hicolor/256x256/apps");
    let apps_dir = data_dir.join("applications");

    if std::fs::create_dir_all(&icon_dir).is_ok() {
        let icon_path = icon_dir.join(format!("{APP_ID}.png"));
        let _ = std::fs::write(&icon_path, APP_ICON_PNG);
    }

    if std::fs::create_dir_all(&apps_dir).is_ok() {
        let exec_path = std::env::current_exe()
            .ok()
            .and_then(|p| p.to_str().map(str::to_owned))
            .unwrap_or_else(|| "ferriflash".to_owned());
        let desktop_contents = format!(
            "[Desktop Entry]\n\
             Type=Application\n\
             Name=FerriFlash\n\
             Comment=Cross-platform OS image flasher in pure Rust\n\
             Exec=\"{exec_path}\"\n\
             Icon={APP_ID}\n\
             Terminal=false\n\
             Categories=Utility;System;\n\
             StartupWMClass={APP_ID}\n"
        );
        let desktop_path = apps_dir.join(format!("{APP_ID}.desktop"));
        let _ = std::fs::write(&desktop_path, desktop_contents);
    }
}

fn main() -> eframe::Result<()> {
    let (screenshot_path, open_settings) = parse_cli_args();
    let is_screenshot_mode = screenshot_path.is_some();

    #[cfg(target_os = "linux")]
    if !is_screenshot_mode {
        ensure_wayland_desktop_icon();
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([theme::WINDOW_WIDTH, theme::WINDOW_HEIGHT])
        .with_min_inner_size([theme::WINDOW_WIDTH, theme::WINDOW_HEIGHT])
        .with_resizable(false)
        .with_decorations(false)
        .with_app_id(APP_ID)
        .with_title("FerriFlash");

    if let Ok(icon) = eframe::icon_data::from_png_bytes(APP_ICON_PNG) {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    if is_screenshot_mode {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }

    #[cfg(target_os = "macos")]
    let event_loop_builder: Option<eframe::EventLoopBuilderHook> = if is_screenshot_mode {
        Some(Box::new(|builder| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            builder.with_activate_ignoring_other_apps(false);
        }))
    } else {
        None
    };

    #[cfg(not(target_os = "macos"))]
    let event_loop_builder: Option<eframe::EventLoopBuilderHook> = None;

    let options = eframe::NativeOptions {
        viewport,
        event_loop_builder,
        ..Default::default()
    };

    eframe::run_native(
        "FerriFlash",
        options,
        Box::new(move |cc| Ok(Box::new(FerriFlashApp::new(cc, screenshot_path, open_settings)))),
    )
}
