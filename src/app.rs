use crate::drives::{CompatibilityLevel, DriveInfo, scan_drives};
use crate::flasher::{FlashJob, FlashPhase, FlashProgress, start_flash_job};
use crate::i18n::{DEPENDENCIES, Lang, Strings, tr};
use crate::settings::AppSettings;
use crate::source::{ImageSource, SUPPORTED_EXTENSIONS};
use crate::theme::{
    self, DANGER_RED, PROGRESS_BAR_HEIGHT, PROGRESS_BAR_RADIUS, Palette, RADIUS_MD, RADIUS_SM,
    STEP_CARD_HEIGHT, STEP_CARD_WIDTH, STEP_CONNECTOR_WIDTH, SUCCESS_GREEN, ThemePreset,
    WARNING_AMBER,
};
use animateicons::egui::{AnimatedIcon, Icon, Trigger};
use egui::{
    Align, Color32, CornerRadius, CursorIcon, FontId, Layout, Pos2, RichText, Sense, Stroke, Vec2,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const DRIVE_POLL_INTERVAL: Duration = Duration::from_millis(2000);
const SCREENSHOT_TARGET_FRAME: u32 = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Main,
    Finish,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveModal {
    None,
    SelectTarget,
    SelectSourceDrive,
    SelectUrl,
    Settings,
    ConfirmDangerousFlash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    General,
    About,
}

pub struct FerriFlashApp {
    page: Page,
    modal: ActiveModal,
    settings_tab: SettingsTab,
    settings: AppSettings,

    // Source & Target selection
    source: Option<ImageSource>,
    available_drives: Vec<DriveInfo>,
    selected_targets: Vec<DriveInfo>,
    show_system_drives: bool,
    last_drive_scan: Instant,

    // URL modal fields
    url_input: String,
    url_username: String,
    url_password: String,
    url_show_auth: bool,
    status_banner: Option<(String, Color32)>,

    // Active / last flash job
    active_job: Option<FlashJob>,
    last_progress: FlashProgress,

    // --screenshot <path> support
    screenshot_path: Option<PathBuf>,
    frame_count: u32,
    screenshot_requested: bool,
    screenshot_saved: Arc<AtomicBool>,
}

impl FerriFlashApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        screenshot_path: Option<PathBuf>,
        open_settings: bool,
    ) -> Self {
        let settings = AppSettings::load();
        theme::apply_theme(&cc.egui_ctx, settings.theme);
        let available_drives = scan_drives();
        Self {
            page: Page::Main,
            modal: if open_settings {
                ActiveModal::Settings
            } else {
                ActiveModal::None
            },
            settings_tab: SettingsTab::General,
            settings,
            source: None,
            available_drives,
            selected_targets: Vec::new(),
            show_system_drives: false,
            last_drive_scan: Instant::now(),
            url_input: String::new(),
            url_username: String::new(),
            url_password: String::new(),
            url_show_auth: false,
            status_banner: None,
            active_job: None,
            last_progress: FlashProgress::default(),
            screenshot_path,
            frame_count: 0,
            screenshot_requested: false,
            screenshot_saved: Arc::new(AtomicBool::new(false)),
        }
    }

    fn palette(&self) -> Palette {
        Palette::for_preset(self.settings.theme)
    }

    fn s(&self) -> &'static Strings {
        tr(self.settings.language)
    }

    fn set_theme(&mut self, ctx: &egui::Context, preset: ThemePreset) {
        self.settings.theme = preset;
        self.settings.save();
        theme::apply_theme(ctx, preset);
    }

    fn is_flashing(&self) -> bool {
        self.active_job.is_some()
    }

    fn refresh_drives(&mut self) {
        self.available_drives = scan_drives();
        self.last_drive_scan = Instant::now();
        let available_devs: Vec<&str> = self
            .available_drives
            .iter()
            .map(|d| d.device.as_str())
            .collect();
        self.selected_targets
            .retain(|t| t.is_virtual_file || available_devs.contains(&t.device.as_str()));
    }

    fn open_file_picker(&mut self) {
        let dialog = rfd::FileDialog::new()
            .set_title("FerriFlash")
            .add_filter("OS Images", SUPPORTED_EXTENSIONS)
            .add_filter("All Files", &["*"]);
        if let Some(path) = dialog.pick_file() {
            self.set_source_file(path);
        }
    }

    fn set_source_file(&mut self, path: PathBuf) {
        match ImageSource::from_file(path) {
            Ok(src) => {
                self.source = Some(src);
                self.status_banner = None;
                self.prune_incompatible_targets();
            }
            Err(err) => {
                self.status_banner = Some((err.to_string(), DANGER_RED));
            }
        }
    }

    fn prune_incompatible_targets(&mut self) {
        let src_size = self.source.as_ref().and_then(|s| s.size);
        let src_path = self
            .source
            .as_ref()
            .and_then(|s| s.source_path_str())
            .map(str::to_owned);
        let src_dev = self
            .source
            .as_ref()
            .and_then(|s| s.source_device_str())
            .map(str::to_owned);
        self.selected_targets.retain(|d| {
            !d.has_blocking_error(src_size, src_path.as_deref(), src_dev.as_deref(), true)
        });
    }

    fn any_selected_target_dangerous(&self) -> bool {
        self.selected_targets.iter().any(DriveInfo::has_danger_warning)
    }

    fn begin_flash(&mut self) {
        let Some(source) = self.source.clone() else {
            return;
        };
        if self.selected_targets.is_empty() {
            return;
        }
        self.status_banner = None;
        self.modal = ActiveModal::None;
        self.last_progress = FlashProgress::default();
        self.active_job = Some(start_flash_job(
            source,
            self.selected_targets.clone(),
            self.settings.clone(),
        ));
    }

    fn poll_flash_job(&mut self, ctx: &egui::Context) {
        if let Some(job) = &self.active_job {
            let snap = job.snapshot();
            self.last_progress = snap.clone();
            match snap.phase {
                FlashPhase::Completed | FlashPhase::Failed => {
                    self.active_job = None;
                    self.page = Page::Finish;
                }
                FlashPhase::Cancelled => {
                    self.active_job = None;
                    self.status_banner = Some((self.s().flash_cancelled.to_owned(), WARNING_AMBER));
                }
                _ => {
                    ctx.request_repaint_after(Duration::from_millis(50));
                }
            }
        }
    }

    fn handle_screenshot_lifecycle(&mut self, ctx: &egui::Context) {
        let Some(path) = self.screenshot_path.clone() else {
            return;
        };
        if self.screenshot_saved.load(Ordering::Relaxed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        ctx.request_repaint();
        self.frame_count = self.frame_count.saturating_add(1);

        if !self.screenshot_requested && self.frame_count >= SCREENSHOT_TARGET_FRAME {
            self.screenshot_requested = true;
            let saved_flag = Arc::clone(&self.screenshot_saved);
            let ctx_clone = ctx.clone();
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                egui::ScreenshotCallback::new(move |color_image| {
                    if let Some(parent) = path.parent()
                        && !parent.as_os_str().is_empty()
                    {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let size = color_image.resolution();
                    let width = size[0] as u32;
                    let height = size[1] as u32;
                    let raw_rgba: Vec<u8> = color_image
                        .pixels()
                        .iter()
                        .flat_map(|c| c.to_array())
                        .collect();
                    if let Err(err) = image::save_buffer(
                        &path,
                        &raw_rgba,
                        width,
                        height,
                        image::ColorType::Rgba8,
                    ) {
                        eprintln!("Failed to save screenshot to {}: {err}", path.display());
                    }
                    saved_flag.store(true, Ordering::Relaxed);
                    ctx_clone.send_viewport_cmd(egui::ViewportCommand::Close);
                }),
            ));
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        if self.is_flashing() || self.page != Page::Main {
            return;
        }
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        if let Some(first) = dropped.into_iter().next() {
            self.set_source_file(first);
        }
    }

    fn draw_top_bar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let pal = self.palette();
        let s = self.s();

        egui::Panel::top("top_header")
            .exact_size(52.0)
            .frame(
                egui::Frame::new()
                    .fill(pal.bg_alt)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .inner_margin(egui::Margin::symmetric(16, 11)),
            )
            .show(ui, |ui| {
                // Make the titlebar background draggable so the borderless window moves smoothly
                let bar_rect = ui.max_rect();
                let drag_resp = ui.interact(
                    bar_rect,
                    egui::Id::unique("titlebar_drag"),
                    Sense::click_and_drag(),
                );
                if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }

                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    theme::draw_brand_mark(ui, pal);
                    ui.label(
                        RichText::new("FerriFlash")
                            .size(15.5)
                            .strong()
                            .color(pal.text),
                    );
                    egui::Frame::new()
                        .fill(pal.accent_tint)
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(egui::Margin::symmetric(7, 2))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(concat!("v", env!("CARGO_PKG_VERSION")))
                                    .size(10.0)
                                    .monospace()
                                    .strong()
                                    .color(pal.accent),
                            );
                        });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;

                        // Close button (30x30)
                        if header_square_button(ui, pal, Icon::LuX, true, "Close").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        // Minimize button (30x30)
                        if header_square_button(ui, pal, Icon::LuMinus, false, "Minimize")
                            .clicked()
                        {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }

                        // Subtle vertical divider between app tools and window controls
                        let (div_rect, _) =
                            ui.allocate_exact_size(Vec2::new(8.0, 18.0), Sense::hover());
                        ui.painter().line_segment(
                            [
                                Pos2::new(div_rect.center().x, div_rect.top()),
                                Pos2::new(div_rect.center().x, div_rect.bottom()),
                            ],
                            Stroke::new(1.0_f32, pal.border_strong),
                        );

                        // Settings icon-only button (30x30)
                        if header_square_button(ui, pal, Icon::LuSettings, false, s.settings)
                            .clicked()
                        {
                            self.modal = ActiveModal::Settings;
                        }

                        // Dark / Light toggle icon-only button (30x30) for current color theme
                        let theme_icon = if self.settings.theme.is_dark() {
                            Icon::LuMoon
                        } else {
                            Icon::LuSun
                        };
                        if header_square_button(ui, pal, theme_icon, false, s.theme_tooltip)
                            .clicked()
                        {
                            let toggled = self.settings.theme.toggle_dark_light();
                            self.set_theme(&ctx, toggled);
                        }

                        // ES | EN | CA segmented language switcher (exact 30px height)
                        let (lang_rect, _) =
                            ui.allocate_exact_size(Vec2::new(98.0, 30.0), Sense::hover());
                        ui.painter()
                            .rect_filled(lang_rect, CornerRadius::same(RADIUS_SM), pal.surface);
                        ui.painter().rect_stroke(
                            lang_rect,
                            CornerRadius::same(RADIUS_SM),
                            Stroke::new(1.0_f32, pal.border_strong),
                            egui::StrokeKind::Inside,
                        );
                        let mut lang_ui = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(lang_rect.shrink(3.0))
                                .layout(Layout::left_to_right(Align::Center)),
                        );
                        lang_ui.spacing_mut().item_spacing.x = 2.0;
                        for lang in Lang::ALL {
                            let active = self.settings.language == lang;
                            let bg = if active { pal.accent } else { Color32::TRANSPARENT };
                            let fg = if active { Color32::WHITE } else { pal.text_soft };
                            let (btn_rect, btn_resp) =
                                lang_ui.allocate_exact_size(Vec2::new(29.0, 24.0), Sense::click());
                            let btn_resp = btn_resp.on_hover_cursor(CursorIcon::PointingHand);
                            let fill = if !active && btn_resp.hovered() {
                                pal.surface_2
                            } else {
                                bg
                            };
                            lang_ui
                                .painter()
                                .rect_filled(btn_rect, CornerRadius::same(5), fill);
                            lang_ui.painter().text(
                                btn_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                lang.code(),
                                FontId::proportional(11.0),
                                fg,
                            );
                            if btn_resp.clicked() {
                                self.settings.language = lang;
                                self.settings.save();
                            }
                        }
                    });
                });
            });
    }

    fn draw_bottom_bar(&self, ui: &mut egui::Ui) {
        let pal = self.palette();
        let s = self.s();
        egui::Panel::bottom("bottom_status")
            .exact_size(34.0)
            .frame(
                egui::Frame::new()
                    .fill(pal.bg_alt)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .inner_margin(egui::Margin::symmetric(20, 6)),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    let removable_count = self
                        .available_drives
                        .iter()
                        .filter(|d| !d.is_system)
                        .count();
                    let plug_color = if removable_count > 0 {
                        SUCCESS_GREEN
                    } else {
                        pal.text_muted
                    };
                    ui.add(
                        AnimatedIcon::new(Icon::LuPlug)
                            .size(14.0)
                            .color(plug_color)
                            .trigger(Trigger::Hover),
                    );
                    let drive_text = match removable_count {
                        0 => s.no_removable_drives.to_owned(),
                        1 => s.one_removable_drive.to_owned(),
                        n => format!("{n} {}", s.many_removable_drives),
                    };
                    ui.label(RichText::new(drive_text).size(11.5).color(pal.text_soft));

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.label(
                            RichText::new(s.pure_rust_badge)
                                .size(11.0)
                                .monospace()
                                .color(pal.text_muted),
                        );
                        ui.label(RichText::new("•").size(11.0).color(pal.border_strong));
                        ui.label(
                            RichText::new(s.drop_image_hint)
                                .size(11.5)
                                .color(pal.text_muted),
                        );
                    });
                });
            });
    }

    fn draw_main_page(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        theme::paint_ambient_glow(ui, pal);

        let has_source = self.source.is_some();
        let has_target = !self.selected_targets.is_empty();
        let is_flashing = self.is_flashing();

        ui.vertical_centered(|ui| {
            ui.add_space(34.0);

            let total_w = STEP_CARD_WIDTH * 3.0 + STEP_CONNECTOR_WIDTH * 2.0;
            ui.allocate_ui_with_layout(
                Vec2::new(total_w, STEP_CARD_HEIGHT),
                Layout::left_to_right(Align::Min),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;

                    step_card_frame(ui, pal, true, !has_source, |ui| {
                        self.draw_source_step(ui, pal, is_flashing);
                    });

                    draw_step_connector(ui, pal, has_source);

                    step_card_frame(ui, pal, has_source, has_source && !has_target, |ui| {
                        self.draw_target_step(ui, pal, has_source, is_flashing);
                    });

                    draw_step_connector(ui, pal, has_source && has_target);

                    step_card_frame(
                        ui,
                        pal,
                        has_source && has_target,
                        has_source && has_target,
                        |ui| {
                            self.draw_flash_step(ui, pal, has_source && has_target, is_flashing);
                        },
                    );
                },
            );

            if let Some((msg, color)) = &self.status_banner {
                ui.add_space(12.0);
                egui::Frame::new()
                    .fill(pal.surface)
                    .stroke(Stroke::new(1.0_f32, *color))
                    .corner_radius(CornerRadius::same(RADIUS_SM))
                    .inner_margin(egui::Margin::symmetric(14, 6))
                    .show(ui, |ui| {
                        ui.label(RichText::new(msg).size(12.0).color(*color));
                    });
            }
        });
    }

    fn draw_source_step(&mut self, ui: &mut egui::Ui, pal: Palette, is_flashing: bool) {
        let s = self.s();
        step_badge(ui, pal, "01", s.step_source, true);
        ui.add_space(14.0);

        let icon_color = if self.source.is_some() {
            pal.accent
        } else {
            pal.text
        };
        icon_medallion(ui, pal, Icon::LuDisc, icon_color, true, Trigger::Hover);
        ui.add_space(18.0);

        if let Some(src) = self.source.clone() {
            ui.label(
                RichText::new(truncate_label(&src.display_name, 22))
                    .size(13.5)
                    .strong()
                    .color(pal.text),
            )
            .on_hover_text(&src.display_name);

            ui.add_space(5.0);
            let size_label = src
                .size
                .map(theme::format_bytes)
                .unwrap_or_else(|| s.remote_stream.to_owned());
            ui.label(
                RichText::new(size_label)
                    .size(11.5)
                    .monospace()
                    .color(pal.text_muted),
            );

            if src.looks_like_windows {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    ui.add(
                        AnimatedIcon::new(Icon::LuTriangleAlert)
                            .size(13.0)
                            .color(WARNING_AMBER),
                    );
                    ui.label(
                        RichText::new(s.windows_image_badge)
                            .size(11.0)
                            .color(WARNING_AMBER),
                    )
                    .on_hover_text(s.windows_image_tip);
                });
            } else if !src.has_partition_table {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    ui.add(
                        AnimatedIcon::new(Icon::LuTriangleAlert)
                            .size(13.0)
                            .color(WARNING_AMBER),
                    );
                    ui.label(
                        RichText::new(s.no_partition_badge)
                            .size(11.0)
                            .color(WARNING_AMBER),
                    )
                    .on_hover_text(s.no_partition_tip);
                });
            }

            if !is_flashing {
                ui.add_space(16.0);
                if action_button(ui, pal, Some(Icon::LuTrash), s.remove, ButtonStyle::Ghost, true)
                    .clicked()
                {
                    self.source = None;
                    self.status_banner = None;
                }
            }
        } else {
            if action_button(
                ui,
                pal,
                Some(Icon::LuFolderOpen),
                s.flash_from_file,
                ButtonStyle::Primary,
                true,
            )
            .clicked()
            {
                self.open_file_picker();
            }
            ui.add_space(10.0);
            if action_button(
                ui,
                pal,
                Some(Icon::LuGlobe),
                s.flash_from_url,
                ButtonStyle::Secondary,
                true,
            )
            .clicked()
            {
                self.modal = ActiveModal::SelectUrl;
            }
            ui.add_space(10.0);
            if action_button(
                ui,
                pal,
                Some(Icon::LuCopy),
                s.clone_drive,
                ButtonStyle::Secondary,
                true,
            )
            .clicked()
            {
                self.refresh_drives();
                self.modal = ActiveModal::SelectSourceDrive;
            }
        }
    }

    fn draw_target_step(&mut self, ui: &mut egui::Ui, pal: Palette, enabled: bool, is_flashing: bool) {
        let s = self.s();
        step_badge(ui, pal, "02", s.step_target, enabled);
        ui.add_space(14.0);

        let icon_color = if !self.selected_targets.is_empty() {
            pal.accent
        } else if enabled {
            pal.text
        } else {
            pal.disabled_fg
        };
        icon_medallion(ui, pal, Icon::LuHardDrive, icon_color, enabled, Trigger::Hover);
        ui.add_space(18.0);

        if !self.selected_targets.is_empty() {
            if self.selected_targets.len() == 1 {
                let d = &self.selected_targets[0];
                ui.label(
                    RichText::new(truncate_label(&d.description, 22))
                        .size(13.5)
                        .strong()
                        .color(pal.text),
                )
                .on_hover_text(&d.description);
                ui.add_space(5.0);
                let sub = if d.is_virtual_file {
                    format!("File: {}", truncate_label(&d.device, 20))
                } else {
                    format!("{} • {}", d.device, theme::format_bytes(d.size))
                };
                ui.label(
                    RichText::new(sub)
                        .size(11.5)
                        .monospace()
                        .color(pal.text_muted),
                );
            } else {
                ui.label(
                    RichText::new(format!("{} {}", self.selected_targets.len(), s.targets_plural))
                        .size(13.5)
                        .strong()
                        .color(pal.text),
                );
                ui.add_space(5.0);
                let total: u64 = self.selected_targets.iter().map(|d| d.size).sum();
                ui.label(
                    RichText::new(format!("{} {}", s.total_label, theme::format_bytes(total)))
                        .size(11.5)
                        .monospace()
                        .color(pal.text_muted),
                );
            }

            if self.any_selected_target_dangerous() {
                ui.add_space(8.0);
                ui.label(
                    RichText::new(s.system_large_badge)
                        .size(11.0)
                        .color(WARNING_AMBER),
                );
            }

            if !is_flashing {
                ui.add_space(16.0);
                if action_button(
                    ui,
                    pal,
                    Some(Icon::LuRefreshCw),
                    s.change,
                    ButtonStyle::Ghost,
                    true,
                )
                .clicked()
                {
                    self.refresh_drives();
                    self.modal = ActiveModal::SelectTarget;
                }
            }
        } else {
            let style = if enabled {
                ButtonStyle::Primary
            } else {
                ButtonStyle::Disabled
            };
            if action_button(ui, pal, None, s.select_target, style, enabled).clicked() {
                self.refresh_drives();
                self.modal = ActiveModal::SelectTarget;
            }
            ui.add_space(14.0);
            ui.label(
                RichText::new(if enabled {
                    s.hint_choose_target
                } else {
                    s.hint_select_source_first
                })
                .size(11.5)
                .color(pal.text_muted),
            );
        }
    }

    fn draw_flash_step(&mut self, ui: &mut egui::Ui, pal: Palette, ready: bool, is_flashing: bool) {
        let s = self.s();
        step_badge(ui, pal, "03", s.step_flash, ready || is_flashing);
        ui.add_space(14.0);

        let icon_color = if is_flashing {
            match self.last_progress.phase {
                FlashPhase::Decompressing => WARNING_AMBER,
                FlashPhase::Validating => SUCCESS_GREEN,
                _ => pal.accent,
            }
        } else if ready {
            pal.accent
        } else {
            pal.disabled_fg
        };
        let trigger = if is_flashing {
            Trigger::Loop
        } else {
            Trigger::Hover
        };
        icon_medallion(ui, pal, Icon::LuZap, icon_color, ready || is_flashing, trigger);
        ui.add_space(18.0);

        if is_flashing {
            let prog = &self.last_progress;
            let bar_color = match prog.phase {
                FlashPhase::Decompressing => WARNING_AMBER,
                FlashPhase::Validating => SUCCESS_GREEN,
                _ => pal.accent,
            };
            let phase_text = match prog.phase {
                FlashPhase::Starting => s.phase_starting,
                FlashPhase::Decompressing => s.phase_decompressing,
                FlashPhase::Flashing => s.phase_flashing,
                FlashPhase::Validating => s.phase_validating,
                FlashPhase::Finishing => s.phase_finishing,
                _ => prog.phase.label(),
            };

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{phase_text} {:.0}%", prog.percentage))
                        .size(12.5)
                        .strong()
                        .color(pal.text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let is_verifying = prog.phase == FlashPhase::Validating;
                    let action_text = if is_verifying { s.skip } else { s.cancel };
                    if ui
                        .add(
                            egui::Button::new(RichText::new(action_text).size(11.5).color(pal.accent))
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        if let Some(job) = &self.active_job {
                            if is_verifying {
                                job.skip_validation();
                            } else {
                                job.cancel();
                            }
                        }
                    }
                });
            });

            ui.add_space(8.0);
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(186.0, PROGRESS_BAR_HEIGHT), Sense::hover());
            let p = ui.painter();
            p.rect_filled(rect, PROGRESS_BAR_RADIUS, pal.progress_track);
            let frac = (prog.percentage / 100.0).clamp(0.0, 1.0);
            if frac > 0.0 {
                let fill_rect = egui::Rect::from_min_size(
                    rect.min,
                    Vec2::new((rect.width() * frac).max(PROGRESS_BAR_HEIGHT), rect.height()),
                );
                p.rect_filled(fill_rect, PROGRESS_BAR_RADIUS, bar_color);
            }

            ui.add_space(10.0);
            let eta_text = prog
                .eta_secs
                .map(|secs| format!("ETA {}", theme::format_eta(secs)))
                .unwrap_or_else(|| "ETA --".to_owned());
            ui.label(
                RichText::new(format!("{:.1} MB/s • {eta_text}", prog.speed_mb_s))
                    .size(11.0)
                    .monospace()
                    .color(pal.text_muted),
            );
        } else {
            let dangerous = self.any_selected_target_dangerous();
            let style = if !ready {
                ButtonStyle::Disabled
            } else if dangerous {
                ButtonStyle::Warning
            } else {
                ButtonStyle::Primary
            };
            if action_button(ui, pal, None, s.flash_now, style, ready).clicked() {
                if dangerous {
                    self.modal = ActiveModal::ConfirmDangerousFlash;
                } else {
                    self.begin_flash();
                }
            }
            ui.add_space(14.0);
            ui.label(
                RichText::new(if ready {
                    s.hint_writes_verifies
                } else {
                    s.hint_waiting
                })
                .size(11.5)
                .color(pal.text_muted),
            );
        }
    }

    fn draw_finish_page(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette();
        let s = self.s();
        theme::paint_ambient_glow(ui, pal);

        let results = self.last_progress.results.clone();
        let succeeded_count = results.iter().filter(|r| r.success).count();
        let failed: Vec<_> = results.into_iter().filter(|r| !r.success).collect();
        let all_failed = succeeded_count == 0;
        let src_name = self
            .source
            .as_ref()
            .map(|src| src.display_name.clone())
            .unwrap_or_else(|| "Image".to_owned());
        let avg_speed = self.last_progress.average_speed_mb_s;
        let checksum = self.last_progress.source_checksum.clone();

        ui.vertical_centered(|ui| {
            ui.add_space(34.0);

            let (icon, title, title_color) = if all_failed {
                (Icon::LuTriangleAlert, s.flash_failed, DANGER_RED)
            } else {
                (Icon::LuCheck, s.flash_completed, SUCCESS_GREEN)
            };

            icon_medallion(ui, pal, icon, title_color, true, Trigger::Hover);
            ui.add_space(12.0);
            ui.label(RichText::new(title).size(24.0).strong().color(title_color));

            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "{src_name}  •  {succeeded_count} {}, {} {}",
                    s.succeeded_label,
                    failed.len(),
                    s.failed_label
                ))
                .size(13.0)
                .color(pal.text_soft),
            );

            if !all_failed {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("{}: {avg_speed:.1} MB/s", s.effective_speed))
                        .size(12.0)
                        .monospace()
                        .color(pal.text_muted),
                );
            }

            if let Some(hash) = &checksum {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("SHA-256: {}...", &hash[..16.min(hash.len())]))
                        .size(11.0)
                        .monospace()
                        .color(pal.text_muted),
                )
                .on_hover_text(hash);
            }

            if !failed.is_empty() {
                ui.add_space(10.0);
                egui::Frame::new()
                    .fill(pal.surface)
                    .stroke(Stroke::new(1.0_f32, DANGER_RED))
                    .corner_radius(CornerRadius::same(RADIUS_SM))
                    .inner_margin(egui::Margin::symmetric(14, 8))
                    .show(ui, |ui| {
                        for res in &failed {
                            let err_msg = res.error.as_deref().unwrap_or("Unknown error");
                            ui.label(
                                RichText::new(format!(
                                    "{} ({}): {err_msg}",
                                    res.drive.description, res.drive.device
                                ))
                                .size(11.5)
                                .color(DANGER_RED),
                            );
                        }
                    });
            }

            ui.add_space(22.0);
            ui.horizontal(|ui| {
                ui.add_space(if failed.is_empty() { 300.0 } else { 200.0 });
                if action_button(
                    ui,
                    pal,
                    Some(Icon::LuRefreshCw),
                    s.flash_another,
                    ButtonStyle::Primary,
                    true,
                )
                .clicked()
                {
                    self.source = None;
                    self.selected_targets.clear();
                    self.status_banner = None;
                    self.page = Page::Main;
                }
                if !failed.is_empty() {
                    ui.add_space(12.0);
                    if action_button(
                        ui,
                        pal,
                        Some(Icon::LuZap),
                        s.retry_failed,
                        ButtonStyle::Warning,
                        true,
                    )
                    .clicked()
                    {
                        self.selected_targets = failed.iter().map(|r| r.drive.clone()).collect();
                        self.page = Page::Main;
                        self.begin_flash();
                    }
                }
            });
        });
    }

    fn draw_modals(&mut self, ctx: &egui::Context) {
        match self.modal {
            ActiveModal::None => {}
            ActiveModal::SelectTarget => self.draw_drive_modal(ctx, true),
            ActiveModal::SelectSourceDrive => self.draw_drive_modal(ctx, false),
            ActiveModal::SelectUrl => self.draw_url_modal(ctx),
            ActiveModal::Settings => self.draw_settings_modal(ctx),
            ActiveModal::ConfirmDangerousFlash => self.draw_confirm_danger_modal(ctx),
        }
    }

    fn draw_drive_modal(&mut self, ctx: &egui::Context, for_target: bool) {
        let pal = self.palette();
        let s = self.s();
        let title = if for_target {
            s.modal_select_target
        } else {
            s.modal_select_source_drive
        };
        let mut close = false;

        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(640.0, 360.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(
                        &mut self.show_system_drives,
                        RichText::new(s.show_hidden_drives).size(13.5),
                    )
                    .on_hover_cursor(CursorIcon::PointingHand);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .button(RichText::new(s.refresh).size(13.0))
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .clicked()
                        {
                            self.refresh_drives();
                        }
                        if for_target
                            && ui
                                .button(RichText::new(s.save_test_img).size(13.0))
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .clicked()
                        {
                            if let Some(path) = rfd::FileDialog::new()
                                .set_title(s.save_test_img)
                                .set_file_name("flashed-test.img")
                                .save_file()
                            {
                                let path_str = path.to_string_lossy().into_owned();
                                let vdrive = DriveInfo {
                                    device: path_str.clone(),
                                    description: "Virtual Test Image".to_owned(),
                                    size: 0,
                                    is_system: false,
                                    is_removable: true,
                                    is_read_only: false,
                                    mountpoints: Vec::new(),
                                    bus_type: "FILE".to_owned(),
                                    is_virtual_file: true,
                                };
                                if !self.selected_targets.iter().any(|d| d.device == path_str) {
                                    self.selected_targets.push(vdrive);
                                }
                                close = true;
                            }
                        }
                    });
                });

                ui.separator();

                let src_size = self.source.as_ref().and_then(|src| src.size);
                let src_path = self
                    .source
                    .as_ref()
                    .and_then(|src| src.source_path_str())
                    .map(str::to_owned);
                let src_dev = self
                    .source
                    .as_ref()
                    .and_then(|src| src.source_device_str())
                    .map(str::to_owned);

                let visible: Vec<DriveInfo> = self
                    .available_drives
                    .iter()
                    .filter(|d| self.show_system_drives || !d.is_system)
                    .cloned()
                    .collect();

                egui::ScrollArea::vertical()
                    .max_height(240.0)
                    .show(ui, |ui| {
                        if visible.is_empty() {
                            ui.add_space(50.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(s.no_drives_found)
                                        .size(13.0)
                                        .color(pal.text_muted),
                                );
                            });
                        } else {
                            for drive in &visible {
                                let statuses = drive.compatibility_statuses(
                                    src_size,
                                    src_path.as_deref(),
                                    src_dev.as_deref(),
                                    for_target,
                                );
                                let blocked = statuses
                                    .iter()
                                    .any(|st| st.level == CompatibilityLevel::Error);

                                egui::Frame::new()
                                    .fill(pal.surface_2)
                                    .stroke(Stroke::new(1.0_f32, pal.border))
                                    .corner_radius(CornerRadius::same(RADIUS_SM))
                                    .inner_margin(egui::Margin::symmetric(12, 10))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            if for_target {
                                                let mut selected = self
                                                    .selected_targets
                                                    .iter()
                                                    .any(|t| t.device == drive.device);
                                                let cb_resp = ui.add_enabled(
                                                    !blocked,
                                                    egui::Checkbox::without_text(&mut selected),
                                                );
                                                let cb_resp = if !blocked {
                                                    cb_resp.on_hover_cursor(CursorIcon::PointingHand)
                                                } else {
                                                    cb_resp
                                                };
                                                if cb_resp.changed() {
                                                    if selected {
                                                        self.selected_targets.push(drive.clone());
                                                    } else {
                                                        self.selected_targets
                                                            .retain(|t| t.device != drive.device);
                                                    }
                                                }
                                            } else if ui
                                                .button(RichText::new(s.select).size(13.0))
                                                .on_hover_cursor(CursorIcon::PointingHand)
                                                .clicked()
                                            {
                                                self.source =
                                                    Some(ImageSource::from_drive(drive.clone()));
                                                self.prune_incompatible_targets();
                                                close = true;
                                            }

                                            ui.vertical(|ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        RichText::new(&drive.description)
                                                            .size(13.5)
                                                            .strong()
                                                            .color(if blocked {
                                                                pal.disabled_fg
                                                            } else {
                                                                pal.text
                                                            }),
                                                    );
                                                    for st in &statuses {
                                                        let col = match st.level {
                                                            CompatibilityLevel::Error => DANGER_RED,
                                                            CompatibilityLevel::Warning => {
                                                                WARNING_AMBER
                                                            }
                                                        };
                                                        ui.label(
                                                            RichText::new(format!("[{}]", st.label))
                                                                .size(11.5)
                                                                .color(col),
                                                        )
                                                        .on_hover_text(&st.message);
                                                    }
                                                });
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{}  •  {}  •  {}",
                                                        drive.device,
                                                        theme::format_bytes(drive.size),
                                                        if drive.bus_type.is_empty() {
                                                            "DISK"
                                                        } else {
                                                            &drive.bus_type
                                                        }
                                                    ))
                                                    .size(11.5)
                                                    .monospace()
                                                    .color(pal.text_muted),
                                                );
                                            });
                                        });
                                    });
                                ui.add_space(6.0);
                            }
                        }
                    });

                ui.separator();
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .button(RichText::new(s.done).size(13.5))
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        close = true;
                    }
                    if for_target
                        && !self.selected_targets.is_empty()
                        && ui
                            .button(RichText::new(s.clear).size(13.5))
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .clicked()
                    {
                        self.selected_targets.clear();
                    }
                });
            });

        if close {
            self.modal = ActiveModal::None;
        }
    }

    fn draw_url_modal(&mut self, ctx: &egui::Context) {
        let pal = self.palette();
        let s = self.s();
        let mut close = false;
        egui::Window::new(s.modal_url_title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(540.0, 290.0))
            .show(ctx, |ui| {
                ui.label(RichText::new(s.modal_url_prompt).size(13.5));
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.url_input)
                        .hint_text("https://example.com/os-image.img.xz")
                        .font(FontId::proportional(14.5))
                        .margin(egui::Margin::symmetric(12, 9))
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(10.0);
                ui.checkbox(
                    &mut self.url_show_auth,
                    RichText::new(s.auth_basic).size(13.5),
                )
                .on_hover_cursor(CursorIcon::PointingHand);
                if self.url_show_auth {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(s.username).size(13.5));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.url_username)
                                .font(FontId::proportional(14.0))
                                .margin(egui::Margin::symmetric(10, 7))
                                .desired_width(f32::INFINITY),
                        );
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(s.password).size(13.5));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.url_password)
                                .password(true)
                                .font(FontId::proportional(14.0))
                                .margin(egui::Margin::symmetric(10, 7))
                                .desired_width(f32::INFINITY),
                        );
                    });
                }
                ui.add_space(16.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(s.ok)
                                    .size(13.5)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(pal.accent)
                            .min_size(Vec2::new(88.0, 34.0)),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        match ImageSource::from_url(
                            self.url_input.clone(),
                            self.url_username.clone(),
                            self.url_password.clone(),
                        ) {
                            Ok(src) => {
                                self.source = Some(src);
                                self.status_banner = None;
                                close = true;
                            }
                            Err(err) => {
                                self.status_banner = Some((err.to_string(), DANGER_RED));
                                close = true;
                            }
                        }
                    }
                    if ui
                        .add(
                            egui::Button::new(RichText::new(s.cancel).size(13.5))
                                .min_size(Vec2::new(88.0, 34.0)),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        close = true;
                    }
                });
            });
        if close {
            self.modal = ActiveModal::None;
        }
    }

    fn draw_settings_modal(&mut self, ctx: &egui::Context) {
        let pal = self.palette();
        let s = self.s();
        let mut close = false;
        let mut changed = false;
        let mut new_theme: Option<ThemePreset> = None;

        egui::Window::new(s.settings)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(580.0, 360.0))
            .show(ctx, |ui| {
                // Tab bar: Settings | About
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for (tab, label, icon) in [
                        (SettingsTab::General, s.settings, Icon::LuSettings),
                        (SettingsTab::About, s.about, Icon::LuInfo),
                    ] {
                        let active = self.settings_tab == tab;
                        let bg = if active { pal.accent } else { pal.surface_2 };
                        let fg = if active { Color32::WHITE } else { pal.text_soft };
                        let (tab_rect, tab_resp) =
                            ui.allocate_exact_size(Vec2::new(118.0, 32.0), Sense::click());
                        let tab_resp = tab_resp.on_hover_cursor(CursorIcon::PointingHand);
                        ui.painter()
                            .rect_filled(tab_rect, CornerRadius::same(RADIUS_SM), bg);
                        ui.painter().rect_stroke(
                            tab_rect,
                            CornerRadius::same(RADIUS_SM),
                            Stroke::new(
                                1.0_f32,
                                if active { pal.accent } else { pal.border_strong },
                            ),
                            egui::StrokeKind::Inside,
                        );
                        let mut tab_ui = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(tab_rect)
                                .layout(Layout::left_to_right(Align::Center)),
                        );
                        tab_ui.spacing_mut().item_spacing.x = 6.0;
                        tab_ui.add_space(12.0);
                        tab_ui.add(
                            AnimatedIcon::new(icon)
                                .size(14.5)
                                .color(fg)
                                .sense(Sense::empty())
                                .trigger(Trigger::Active(tab_resp.hovered())),
                        );
                        tab_ui.label(RichText::new(label).size(12.5).strong().color(fg));
                        if tab_resp.clicked() {
                            self.settings_tab = tab;
                        }
                    }
                });

                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);

                // Fixed-height scrollable body so the window never overflows or clips
                egui::ScrollArea::vertical()
                    .id_salt("settings_body_scroll")
                    .max_height(255.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.settings_tab {
                        SettingsTab::General => {
                            ui.label(
                                RichText::new(s.theme_section_label)
                                    .size(12.5)
                                    .strong()
                                    .color(pal.text_soft),
                            );
                            ui.add_space(6.0);

                            // Row 1: Dark themes (3 equal chips)
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                for preset in ThemePreset::DARK_PRESETS {
                                    if theme_preset_chip(
                                        ui,
                                        pal,
                                        preset,
                                        self.settings.theme == preset,
                                    )
                                    .clicked()
                                    {
                                        new_theme = Some(preset);
                                    }
                                }
                            });
                            ui.add_space(6.0);
                            // Row 2: Light themes (3 equal chips)
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                for preset in ThemePreset::LIGHT_PRESETS {
                                    if theme_preset_chip(
                                        ui,
                                        pal,
                                        preset,
                                        self.settings.theme == preset,
                                    )
                                    .clicked()
                                    {
                                        new_theme = Some(preset);
                                    }
                                }
                            });

                            ui.add_space(10.0);
                            ui.separator();
                            ui.add_space(6.0);

                            ui.spacing_mut().item_spacing.y = 8.0;
                            changed |= ui
                                .checkbox(
                                    &mut self.settings.validate_write_on_success,
                                    RichText::new(s.setting_validate).size(13.0),
                                )
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .changed();
                            changed |= ui
                                .checkbox(
                                    &mut self.settings.auto_unmount,
                                    RichText::new(s.setting_unmount).size(13.0),
                                )
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .changed();
                            changed |= ui
                                .checkbox(
                                    &mut self.settings.auto_blockmapping,
                                    RichText::new(s.setting_blockmap).size(13.0),
                                )
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .changed();
                            changed |= ui
                                .checkbox(
                                    &mut self.settings.decompress_first,
                                    RichText::new(s.setting_decompress).size(13.0),
                                )
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .changed();
                            changed |= ui
                                .checkbox(
                                    &mut self.settings.desktop_notifications,
                                    RichText::new(s.setting_notifications).size(13.0),
                                )
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .changed();
                            changed |= ui
                                .checkbox(
                                    &mut self.settings.trim_ext_partitions,
                                    RichText::new(s.setting_trim).size(13.0),
                                )
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .changed();
                        }
                        SettingsTab::About => {
                            ui.horizontal(|ui| {
                                theme::draw_brand_mark(ui, pal);
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(concat!(
                                            "FerriFlash v",
                                            env!("CARGO_PKG_VERSION")
                                        ))
                                        .size(15.0)
                                        .strong()
                                        .color(pal.text),
                                    );
                                    ui.label(
                                        RichText::new(s.about_desc)
                                            .size(12.5)
                                            .color(pal.text_soft),
                                    );
                                });
                            });
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(format!(
                                    "{} ({}): {}",
                                    s.supported_formats,
                                    SUPPORTED_EXTENSIONS.len(),
                                    SUPPORTED_EXTENSIONS.join(", ")
                                ))
                                .size(11.5)
                                .color(pal.text_muted),
                            );
                            ui.add_space(10.0);
                            ui.label(
                                RichText::new(s.dependencies_heading)
                                    .size(13.0)
                                    .strong()
                                    .color(pal.text),
                            );
                            ui.add_space(6.0);

                            for dep in DEPENDENCIES {
                                egui::Frame::new()
                                    .fill(pal.surface_2)
                                    .stroke(Stroke::new(1.0_f32, pal.border))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(egui::Margin::symmetric(10, 6))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} {}",
                                                    dep.name, dep.version
                                                ))
                                                .size(12.0)
                                                .monospace()
                                                .strong()
                                                .color(pal.text),
                                            );
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    egui::Frame::new()
                                                        .fill(pal.accent_tint)
                                                        .corner_radius(CornerRadius::same(5))
                                                        .inner_margin(egui::Margin::symmetric(
                                                            6, 1,
                                                        ))
                                                        .show(ui, |ui| {
                                                            ui.label(
                                                                RichText::new(dep.license)
                                                                    .size(10.5)
                                                                    .monospace()
                                                                    .color(pal.accent),
                                                            );
                                                        });
                                                },
                                            );
                                        });
                                        ui.label(
                                            RichText::new(dep.purpose)
                                                .size(11.0)
                                                .color(pal.text_muted),
                                        );
                                    });
                                ui.add_space(4.0);
                            }
                        }
                    });

                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(s.ok)
                                    .size(13.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(pal.accent)
                            .min_size(Vec2::new(88.0, 30.0)),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        close = true;
                    }
                });
            });

        if let Some(preset) = new_theme {
            self.set_theme(ctx, preset);
        }
        if changed {
            self.settings.save();
        }
        if close {
            self.modal = ActiveModal::None;
        }
    }

    fn draw_confirm_danger_modal(&mut self, ctx: &egui::Context) {
        let s = self.s();
        let mut close = false;
        let mut proceed = false;

        egui::Window::new(s.danger_title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(480.0, 195.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add(
                        AnimatedIcon::new(Icon::LuShieldAlert)
                            .size(28.0)
                            .color(WARNING_AMBER)
                            .trigger(Trigger::Loop),
                    );
                    ui.label(
                        RichText::new(s.danger_body)
                            .size(13.5)
                            .color(WARNING_AMBER),
                    );
                });
                ui.add_space(16.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(s.yes_im_sure)
                                    .size(13.5)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(DANGER_RED)
                            .min_size(Vec2::new(120.0, 34.0)),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        proceed = true;
                    }
                    if ui
                        .add(
                            egui::Button::new(RichText::new(s.cancel).size(13.5))
                                .min_size(Vec2::new(90.0, 34.0)),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        close = true;
                    }
                });
            });

        if proceed {
            self.begin_flash();
        } else if close {
            self.modal = ActiveModal::None;
        }
    }
}

impl eframe::App for FerriFlashApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.is_flashing()
            && self.page == Page::Main
            && self.last_drive_scan.elapsed() >= DRIVE_POLL_INTERVAL
        {
            self.refresh_drives();
        }

        self.poll_flash_job(&ctx);
        self.handle_dropped_files(&ctx);

        self.draw_top_bar(ui);
        self.draw_bottom_bar(ui);

        let pal = self.palette();
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(pal.bg))
            .show(ui, |ui| match self.page {
                Page::Main => self.draw_main_page(ui),
                Page::Finish => self.draw_finish_page(ui),
            });

        self.draw_modals(&ctx);
        self.handle_screenshot_lifecycle(&ctx);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ButtonStyle {
    Primary,
    Secondary,
    Warning,
    Ghost,
    Disabled,
}

fn step_card_frame(
    ui: &mut egui::Ui,
    pal: Palette,
    enabled: bool,
    highlighted: bool,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let border_col = if highlighted {
        pal.accent.linear_multiply(0.70)
    } else if enabled {
        pal.border_strong
    } else {
        pal.border
    };
    let fill = if enabled { pal.surface } else { pal.bg_alt };

    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border_col))
        .corner_radius(CornerRadius::same(RADIUS_MD))
        .inner_margin(egui::Margin::symmetric(16, 18))
        .show(ui, |ui| {
            ui.set_width(STEP_CARD_WIDTH - 32.0);
            ui.set_height(STEP_CARD_HEIGHT - 36.0);
            // Zero default vertical spacing so every internal gap is exact and balanced
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
            ui.with_layout(Layout::top_down(Align::Center), add_contents);
        });
}

fn step_badge(ui: &mut egui::Ui, pal: Palette, num: &str, label: &str, active: bool) {
    ui.allocate_ui_with_layout(
        Vec2::new(STEP_CARD_WIDTH - 32.0, 22.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let bg = if active { pal.accent_tint } else { pal.surface_2 };
            let fg = if active { pal.accent } else { pal.disabled_fg };
            egui::Frame::new()
                .fill(bg)
                .corner_radius(CornerRadius::same(6))
                .inner_margin(egui::Margin::symmetric(7, 3))
                .show(ui, |ui| {
                    ui.label(RichText::new(num).size(10.5).monospace().strong().color(fg));
                });
            ui.label(
                RichText::new(label)
                    .size(11.0)
                    .monospace()
                    .strong()
                    .color(if active { pal.text_soft } else { pal.disabled_fg }),
            );
        },
    );
}

fn icon_medallion(
    ui: &mut egui::Ui,
    pal: Palette,
    icon: Icon,
    color: Color32,
    enabled: bool,
    trigger: Trigger,
) {
    let border = if enabled { pal.border_strong } else { pal.border };
    egui::Frame::new()
        .fill(pal.surface_2)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(12, 13))
        .show(ui, |ui| {
            ui.set_width(STEP_CARD_WIDTH - 56.0);
            ui.vertical_centered(|ui| {
                ui.add(
                    AnimatedIcon::new(icon)
                        .size(30.0)
                        .color(color)
                        .hover_color(if enabled { pal.accent_light } else { color })
                        .trigger(if enabled { trigger } else { Trigger::Static }),
                );
            });
        });
}

fn draw_step_connector(ui: &mut egui::Ui, pal: Palette, active: bool) {
    // Align connector horizontally with the icon medallion center (top 18 + badge 22 + gap 14 + medallion half 28 = 82px)
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(STEP_CONNECTOR_WIDTH, STEP_CARD_HEIGHT),
        Sense::hover(),
    );
    let color = if active { pal.accent } else { pal.border_strong };
    let y = rect.top() + 82.0;
    let p = ui.painter();
    p.line_segment(
        [
            Pos2::new(rect.left() + 5.0, y),
            Pos2::new(rect.right() - 5.0, y),
        ],
        Stroke::new(2.0_f32, color),
    );
    p.circle_filled(Pos2::new(rect.center().x, y), 2.8, color);
}

fn header_square_button(
    ui: &mut egui::Ui,
    pal: Palette,
    icon: Icon,
    is_close: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
    let hovered = resp.hovered();

    let (fill, border, icon_col) = if hovered && is_close {
        (DANGER_RED, DANGER_RED, Color32::WHITE)
    } else if hovered {
        (pal.surface_2, pal.accent, pal.accent)
    } else {
        (pal.surface, pal.border_strong, pal.text_soft)
    };

    ui.painter()
        .rect_filled(rect, CornerRadius::same(RADIUS_SM), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(RADIUS_SM),
        Stroke::new(1.0_f32, border),
        egui::StrokeKind::Inside,
    );

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::centered_and_justified(egui::Direction::LeftToRight)),
    );
    child.add(
        AnimatedIcon::new(icon)
            .size(14.5)
            .color(icon_col)
            .sense(Sense::empty())
            .trigger(Trigger::Active(hovered)),
    );

    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

fn theme_preset_chip(
    ui: &mut egui::Ui,
    pal: Palette,
    preset: ThemePreset,
    selected: bool,
) -> egui::Response {
    let preview = Palette::for_preset(preset);
    let fill = if selected {
        pal.accent_tint
    } else {
        pal.surface_2
    };
    let border = if selected { pal.accent } else { pal.border_strong };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(172.0, 32.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    ui.painter()
        .rect_filled(rect, CornerRadius::same(RADIUS_SM), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(RADIUS_SM),
        Stroke::new(1.0_f32, if resp.hovered() { pal.accent } else { border }),
        egui::StrokeKind::Inside,
    );

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    child.spacing_mut().item_spacing.x = 8.0;
    child.add_space(10.0);
    let (swatch_rect, _) = child.allocate_exact_size(Vec2::new(22.0, 14.0), Sense::hover());
    child.painter().circle_filled(
        Pos2::new(swatch_rect.left() + 6.0, swatch_rect.center().y),
        6.0,
        preview.bg,
    );
    child.painter().circle_stroke(
        Pos2::new(swatch_rect.left() + 6.0, swatch_rect.center().y),
        6.0,
        Stroke::new(1.0_f32, pal.border_strong),
    );
    child.painter().circle_filled(
        Pos2::new(swatch_rect.left() + 16.0, swatch_rect.center().y),
        6.0,
        preview.accent,
    );
    child.label(
        RichText::new(preset.short_name())
            .size(12.0)
            .strong()
            .color(if selected { pal.accent } else { pal.text }),
    );
    resp
}

fn action_button(
    ui: &mut egui::Ui,
    pal: Palette,
    icon: Option<Icon>,
    label: &str,
    style: ButtonStyle,
    enabled: bool,
) -> egui::Response {
    let (bg, fg, border) = match style {
        ButtonStyle::Primary => (pal.accent, Color32::WHITE, pal.accent),
        ButtonStyle::Secondary => (pal.surface_2, pal.text, pal.border_strong),
        ButtonStyle::Warning => (
            WARNING_AMBER,
            Color32::from_rgb(0x1c, 0x14, 0x10),
            WARNING_AMBER,
        ),
        ButtonStyle::Ghost => (Color32::TRANSPARENT, pal.accent, pal.border_strong),
        ButtonStyle::Disabled => (pal.disabled_bg, pal.disabled_fg, pal.border),
    };

    let size = Vec2::new(STEP_CARD_WIDTH - 32.0, 36.0);
    let (rect, resp) = ui.allocate_exact_size(
        size,
        if enabled { Sense::click() } else { Sense::hover() },
    );
    let resp = if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    };

    let hovered = enabled && resp.hovered();
    let fill = if hovered {
        match style {
            ButtonStyle::Primary => pal.accent_strong,
            ButtonStyle::Secondary | ButtonStyle::Ghost => pal.surface_2,
            ButtonStyle::Warning => WARNING_AMBER,
            ButtonStyle::Disabled => bg,
        }
    } else {
        bg
    };
    let stroke_col = if hovered { pal.accent } else { border };

    ui.painter()
        .rect_filled(rect, CornerRadius::same(RADIUS_SM), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(RADIUS_SM),
        Stroke::new(1.0_f32, stroke_col),
        egui::StrokeKind::Inside,
    );

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let text_galley = child.painter().layout_no_wrap(
        label.to_owned(),
        FontId::proportional(12.5),
        fg,
    );
    let content_w = text_galley.size().x + if icon.is_some() { 22.0 } else { 0.0 };
    let pad = ((rect.width() - content_w) * 0.5).max(8.0);
    child.spacing_mut().item_spacing.x = 7.0;
    child.add_space(pad);
    if let Some(ic) = icon {
        child.add(
            AnimatedIcon::new(ic)
                .size(15.0)
                .color(fg)
                .sense(Sense::empty())
                .trigger(Trigger::Active(hovered)),
        );
    }
    child.label(RichText::new(label).size(12.5).strong().color(fg));

    resp
}

fn truncate_label(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_owned()
    } else {
        let mut s: String = text.chars().take(max_chars.saturating_sub(1)).collect();
        s.push('…');
        s
    }
}
