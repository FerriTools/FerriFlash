use egui::{Color32, CornerRadius, Pos2, Shape, Stroke, Vec2};
use serde::{Deserialize, Serialize};

// Window & layout metrics
pub const WINDOW_WIDTH: f32 = 800.0;
pub const WINDOW_HEIGHT: f32 = 480.0;
pub const STEP_CARD_WIDTH: f32 = 222.0;
pub const STEP_CARD_HEIGHT: f32 = 294.0;
pub const STEP_CONNECTOR_WIDTH: f32 = 28.0;
pub const RADIUS_SM: u8 = 8;
pub const RADIUS_MD: u8 = 14;
pub const PROGRESS_BAR_HEIGHT: f32 = 12.0;
pub const PROGRESS_BAR_RADIUS: f32 = 6.0;

// Semantic status colors
pub const SUCCESS_GREEN: Color32 = Color32::from_rgb(0x10, 0xb9, 0x81);
pub const WARNING_AMBER: Color32 = Color32::from_rgb(0xf5, 0x9e, 0x0b);
pub const DANGER_RED: Color32 = Color32::from_rgb(0xef, 0x44, 0x44);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemePreset {
    #[default]
    FerriDark,
    NordicDark,
    EmeraldDark,
    FerriLight,
    PaperBlueLight,
    SageLight,
}

impl ThemePreset {
    pub const DARK_PRESETS: [Self; 3] = [Self::FerriDark, Self::NordicDark, Self::EmeraldDark];
    pub const LIGHT_PRESETS: [Self; 3] = [Self::FerriLight, Self::PaperBlueLight, Self::SageLight];

    pub fn is_dark(self) -> bool {
        matches!(self, Self::FerriDark | Self::NordicDark | Self::EmeraldDark)
    }

    pub fn toggle_dark_light(self) -> Self {
        match self {
            Self::FerriDark => Self::FerriLight,
            Self::FerriLight => Self::FerriDark,
            Self::NordicDark => Self::PaperBlueLight,
            Self::PaperBlueLight => Self::NordicDark,
            Self::EmeraldDark => Self::SageLight,
            Self::SageLight => Self::EmeraldDark,
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            Self::FerriDark => "Ferri Dark",
            Self::NordicDark => "Nordic Slate",
            Self::EmeraldDark => "Emerald Dark",
            Self::FerriLight => "Ferri Light",
            Self::PaperBlueLight => "Paper Blue",
            Self::SageLight => "Sage Light",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
    pub bg: Color32,
    pub bg_alt: Color32,
    pub surface: Color32,
    pub surface_2: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub text_soft: Color32,
    pub text_muted: Color32,
    pub disabled_bg: Color32,
    pub disabled_fg: Color32,
    pub progress_track: Color32,
    pub accent: Color32,
    pub accent_strong: Color32,
    pub accent_light: Color32,
    pub accent_tint: Color32,
    pub glow_color: Color32,
}

impl Palette {
    pub fn for_preset(preset: ThemePreset) -> Self {
        match preset {
            ThemePreset::FerriDark => Self {
                is_dark: true,
                bg: Color32::from_rgb(0x11, 0x0f, 0x0d),
                bg_alt: Color32::from_rgb(0x17, 0x13, 0x10),
                surface: Color32::from_rgb(0x1f, 0x19, 0x16),
                surface_2: Color32::from_rgb(0x29, 0x21, 0x1d),
                border: Color32::from_rgba_unmultiplied(0xe8, 0xa6, 0x80, 36),
                border_strong: Color32::from_rgba_unmultiplied(0xe8, 0xa6, 0x80, 72),
                text: Color32::from_rgb(0xf5, 0xef, 0xe9),
                text_soft: Color32::from_rgb(0xb8, 0xa6, 0x99),
                text_muted: Color32::from_rgb(0x8b, 0x79, 0x6d),
                disabled_bg: Color32::from_rgb(0x19, 0x14, 0x12),
                disabled_fg: Color32::from_rgb(0x5e, 0x50, 0x48),
                progress_track: Color32::from_rgb(0x2b, 0x22, 0x1e),
                accent: Color32::from_rgb(0xe8, 0x6a, 0x33),
                accent_strong: Color32::from_rgb(0xd0, 0x56, 0x22),
                accent_light: Color32::from_rgb(0xff, 0x98, 0x60),
                accent_tint: Color32::from_rgba_unmultiplied(0xe8, 0x6a, 0x33, 42),
                glow_color: Color32::from_rgb(0xe8, 0x6a, 0x33),
            },
            ThemePreset::NordicDark => Self {
                is_dark: true,
                bg: Color32::from_rgb(0x0e, 0x13, 0x1a),
                bg_alt: Color32::from_rgb(0x13, 0x1a, 0x24),
                surface: Color32::from_rgb(0x18, 0x21, 0x2e),
                surface_2: Color32::from_rgb(0x20, 0x2b, 0x3b),
                border: Color32::from_rgba_unmultiplied(0x94, 0xb8, 0xe8, 34),
                border_strong: Color32::from_rgba_unmultiplied(0x94, 0xb8, 0xe8, 68),
                text: Color32::from_rgb(0xee, 0xf4, 0xfb),
                text_soft: Color32::from_rgb(0xa4, 0xb5, 0xc9),
                text_muted: Color32::from_rgb(0x74, 0x87, 0x9e),
                disabled_bg: Color32::from_rgb(0x14, 0x1c, 0x26),
                disabled_fg: Color32::from_rgb(0x52, 0x62, 0x76),
                progress_track: Color32::from_rgb(0x22, 0x2e, 0x3f),
                accent: Color32::from_rgb(0x38, 0xbd, 0xf8),
                accent_strong: Color32::from_rgb(0x0e, 0xa5, 0xe9),
                accent_light: Color32::from_rgb(0x7d, 0xd3, 0xfc),
                accent_tint: Color32::from_rgba_unmultiplied(0x38, 0xbd, 0xf8, 40),
                glow_color: Color32::from_rgb(0x38, 0xbd, 0xf8),
            },
            ThemePreset::EmeraldDark => Self {
                is_dark: true,
                bg: Color32::from_rgb(0x0c, 0x14, 0x11),
                bg_alt: Color32::from_rgb(0x11, 0x1c, 0x17),
                surface: Color32::from_rgb(0x16, 0x24, 0x1e),
                surface_2: Color32::from_rgb(0x1e, 0x30, 0x28),
                border: Color32::from_rgba_unmultiplied(0x6e, 0xe7, 0xb7, 32),
                border_strong: Color32::from_rgba_unmultiplied(0x6e, 0xe7, 0xb7, 66),
                text: Color32::from_rgb(0xec, 0xf7, 0xf2),
                text_soft: Color32::from_rgb(0x9e, 0xc2, 0xb3),
                text_muted: Color32::from_rgb(0x6f, 0x91, 0x83),
                disabled_bg: Color32::from_rgb(0x12, 0x1d, 0x18),
                disabled_fg: Color32::from_rgb(0x4b, 0x66, 0x5b),
                progress_track: Color32::from_rgb(0x1f, 0x32, 0x2a),
                accent: Color32::from_rgb(0x10, 0xb9, 0x81),
                accent_strong: Color32::from_rgb(0x05, 0x96, 0x69),
                accent_light: Color32::from_rgb(0x34, 0xd3, 0x99),
                accent_tint: Color32::from_rgba_unmultiplied(0x10, 0xb9, 0x81, 40),
                glow_color: Color32::from_rgb(0x10, 0xb9, 0x81),
            },
            ThemePreset::FerriLight => Self {
                is_dark: false,
                bg: Color32::from_rgb(0xfa, 0xf7, 0xf4),
                bg_alt: Color32::from_rgb(0xf2, 0xec, 0xe6),
                surface: Color32::from_rgb(0xff, 0xff, 0xff),
                surface_2: Color32::from_rgb(0xf5, 0xee, 0xe8),
                border: Color32::from_rgba_unmultiplied(0x29, 0x1c, 0x12, 28),
                border_strong: Color32::from_rgba_unmultiplied(0x29, 0x1c, 0x12, 54),
                text: Color32::from_rgb(0x1c, 0x14, 0x10),
                text_soft: Color32::from_rgb(0x5c, 0x4a, 0x3e),
                text_muted: Color32::from_rgb(0x78, 0x64, 0x56),
                disabled_bg: Color32::from_rgb(0xec, 0xe4, 0xdc),
                disabled_fg: Color32::from_rgb(0xa3, 0x92, 0x85),
                progress_track: Color32::from_rgb(0xe8, 0xde, 0xd4),
                accent: Color32::from_rgb(0xe8, 0x6a, 0x33),
                accent_strong: Color32::from_rgb(0xd0, 0x56, 0x22),
                accent_light: Color32::from_rgb(0xf4, 0x84, 0x52),
                accent_tint: Color32::from_rgba_unmultiplied(0xe8, 0x6a, 0x33, 34),
                glow_color: Color32::from_rgb(0xe8, 0x6a, 0x33),
            },
            ThemePreset::PaperBlueLight => Self {
                is_dark: false,
                bg: Color32::from_rgb(0xf4, 0xf7, 0xfb),
                bg_alt: Color32::from_rgb(0xea, 0xf0, 0xf7),
                surface: Color32::from_rgb(0xff, 0xff, 0xff),
                surface_2: Color32::from_rgb(0xee, 0xf3, 0xf9),
                border: Color32::from_rgba_unmultiplied(0x1e, 0x3a, 0x5f, 26),
                border_strong: Color32::from_rgba_unmultiplied(0x1e, 0x3a, 0x5f, 52),
                text: Color32::from_rgb(0x11, 0x1b, 0x29),
                text_soft: Color32::from_rgb(0x47, 0x58, 0x6e),
                text_muted: Color32::from_rgb(0x64, 0x76, 0x8c),
                disabled_bg: Color32::from_rgb(0xe4, 0xeb, 0xf3),
                disabled_fg: Color32::from_rgb(0x94, 0xa3, 0xb8),
                progress_track: Color32::from_rgb(0xdc, 0xe5, 0xf0),
                accent: Color32::from_rgb(0x25, 0x63, 0xeb),
                accent_strong: Color32::from_rgb(0x1d, 0x4e, 0xd8),
                accent_light: Color32::from_rgb(0x60, 0xa5, 0xfa),
                accent_tint: Color32::from_rgba_unmultiplied(0x25, 0x63, 0xeb, 30),
                glow_color: Color32::from_rgb(0x25, 0x63, 0xeb),
            },
            ThemePreset::SageLight => Self {
                is_dark: false,
                bg: Color32::from_rgb(0xf3, 0xf7, 0xf4),
                bg_alt: Color32::from_rgb(0xe8, 0xf0, 0xeb),
                surface: Color32::from_rgb(0xff, 0xff, 0xff),
                surface_2: Color32::from_rgb(0xec, 0xf3, 0xef),
                border: Color32::from_rgba_unmultiplied(0x16, 0x42, 0x30, 26),
                border_strong: Color32::from_rgba_unmultiplied(0x16, 0x42, 0x30, 50),
                text: Color32::from_rgb(0x12, 0x24, 0x1c),
                text_soft: Color32::from_rgb(0x3f, 0x5c, 0x4e),
                text_muted: Color32::from_rgb(0x5e, 0x7a, 0x6c),
                disabled_bg: Color32::from_rgb(0xe2, 0xec, 0xe6),
                disabled_fg: Color32::from_rgb(0x8d, 0xa6, 0x99),
                progress_track: Color32::from_rgb(0xd7, 0xe6, 0xde),
                accent: Color32::from_rgb(0x05, 0x96, 0x69),
                accent_strong: Color32::from_rgb(0x04, 0x78, 0x57),
                accent_light: Color32::from_rgb(0x34, 0xd3, 0x99),
                accent_tint: Color32::from_rgba_unmultiplied(0x05, 0x96, 0x69, 30),
                glow_color: Color32::from_rgb(0x05, 0x96, 0x69),
            },
        }
    }
}

/// Apply the selected color theme preset and comfortable widget spacing to egui.
pub fn apply_theme(ctx: &egui::Context, preset: ThemePreset) {
    let p = Palette::for_preset(preset);
    let mut visuals = if p.is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = p.bg;
    visuals.window_fill = p.surface;
    visuals.window_stroke = Stroke::new(1.0_f32, p.border_strong);
    visuals.window_corner_radius = CornerRadius::same(RADIUS_MD);
    visuals.override_text_color = Some(p.text);

    visuals.widgets.noninteractive.bg_fill = p.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_soft);

    visuals.widgets.inactive.bg_fill = p.surface_2;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(RADIUS_SM);

    visuals.widgets.hovered.bg_fill = p.surface_2;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(RADIUS_SM);

    visuals.widgets.active.bg_fill = p.accent_strong;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(RADIUS_SM);

    visuals.selection.bg_fill = p.accent;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    ctx.set_visuals(visuals);

    // Comfortable sizing for checkboxes, buttons, and text fields + disable I-beam on non-input labels
    ctx.all_styles_mut(|style| {
        style.interaction.selectable_labels = false;
        style.spacing.icon_width = 20.0;
        style.spacing.icon_width_inner = 12.0;
        style.spacing.icon_spacing = 8.0;
        style.spacing.interact_size = Vec2::new(44.0, 30.0);
        style.spacing.button_padding = Vec2::new(12.0, 7.0);
        style.spacing.text_edit_width = 400.0;
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    });
}

/// Draw the FerriFlash layered isometric brand emblem (28x28) tinted to the active palette.
pub fn draw_brand_mark(ui: &mut egui::Ui, palette: Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 7.0, palette.accent_strong);

    let s = rect.width() / 32.0;
    let ox = rect.left();
    let oy = rect.top();
    let pt = |x: f32, y: f32| Pos2::new(ox + x * s, oy + y * s);

    p.add(Shape::convex_polygon(
        vec![pt(16.0, 4.5), pt(26.5, 10.5), pt(16.0, 16.5), pt(5.5, 10.5)],
        palette.accent_light,
        Stroke::NONE,
    ));
    p.add(Shape::convex_polygon(
        vec![
            pt(17.2, 6.4),
            pt(12.2, 11.2),
            pt(15.6, 11.2),
            pt(14.4, 14.8),
            pt(19.6, 10.0),
            pt(16.2, 10.0),
        ],
        Color32::from_rgb(0xff, 0xfb, 0xf5),
        Stroke::NONE,
    ));
    p.add(Shape::convex_polygon(
        vec![
            pt(5.5, 14.0),
            pt(16.0, 19.5),
            pt(26.5, 14.0),
            pt(26.5, 17.5),
            pt(16.0, 23.0),
            pt(5.5, 17.5),
        ],
        Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 200),
        Stroke::NONE,
    ));
    p.add(Shape::convex_polygon(
        vec![
            pt(5.5, 20.5),
            pt(16.0, 26.0),
            pt(26.5, 20.5),
            pt(26.5, 23.5),
            pt(16.0, 29.0),
            pt(5.5, 23.5),
        ],
        Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 240),
        Stroke::NONE,
    ));
}

/// Paint a smooth radial ambient glow behind the workspace.
pub fn paint_ambient_glow(ui: &egui::Ui, palette: Palette) {
    let rect = ui.max_rect();
    let center = Pos2::new(rect.center().x, rect.top() + 10.0);
    let painter = ui.painter();
    let steps = 18;
    let peak = if palette.is_dark { 7.0_f32 } else { 4.5_f32 };
    for i in 0..steps {
        let t = (i as f32 + 1.0) / steps as f32;
        let radius = 80.0 + t * 340.0;
        let alpha = ((1.0 - t).powf(1.8) * peak).round().clamp(1.0, peak) as u8;
        let col = Color32::from_rgba_unmultiplied(
            palette.glow_color.r(),
            palette.glow_color.g(),
            palette.glow_color.b(),
            alpha,
        );
        painter.circle_filled(center, radius, col);
    }
}

/// Format bytes in human-readable decimal units.
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1_000.0;
    const MB: f64 = 1_000_000.0;
    const GB: f64 = 1_000_000_000.0;
    const TB: f64 = 1_000_000_000_000.0;

    let b = bytes as f64;
    if b >= TB {
        format!("{:.2} TB", b / TB)
    } else if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

/// Format ETA seconds into a compact string like "1m 24s" or "18s".
pub fn format_eta(secs: u64) -> String {
    if secs >= 3600 {
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        format!("{h}h {m}m")
    } else if secs >= 60 {
        let m = secs / 60;
        let s = secs % 60;
        format!("{m}m {s:02}s")
    } else {
        format!("{secs}s")
    }
}
