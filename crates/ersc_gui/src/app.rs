use eframe::egui::{self, Margin, Stroke, Vec2};
use std::path::{Path, PathBuf};

use crate::bridge_ctl::BridgeController;
use crate::config::{ErscSettings, LocaleData};
use crate::installer::detect_elden_ring_folders;
use crate::launcher::{
    check_mod_files, detect_default_mod_dir, find_ach_hook_dll, launch_ersc, launch_vanilla,
    spawn_ach_hook_injector, FileCheck,
};
use crate::prefs::AppPrefs;
use crate::saves::{list_save_files, SaveFileEntry};
use crate::ui::{dashboard, gameplay, locale_tab, mod_files_tab, scaling, session, theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Dashboard,
    ModFiles,
    Gameplay,
    Scaling,
    Session,
    Locale,
}

impl Tab {
    const ALL: [Tab; 6] = [
        Tab::Dashboard,
        Tab::ModFiles,
        Tab::Gameplay,
        Tab::Scaling,
        Tab::Session,
        Tab::Locale,
    ];

    fn label(self) -> &'static str {
        match self {
            Tab::Dashboard => "Overview",
            Tab::ModFiles => "Mod Files",
            Tab::Gameplay => "Gameplay",
            Tab::Scaling => "Scaling",
            Tab::Session => "Session",
            Tab::Locale => "Locale",
        }
    }
}

pub struct ErscApp {
    pub active_tab: Tab,
    pub mod_dir: PathBuf,
    pub game_dir: PathBuf,
    pub overwrite_settings_on_install: bool,
    pub settings: ErscSettings,
    pub settings_dirty: bool,
    pub show_password: bool,
    pub file_checks: Vec<FileCheck>,
    pub save_files: Vec<SaveFileEntry>,
    pub locale_files: Vec<PathBuf>,
    pub locale: LocaleData,
    pub locale_filter: String,
    pub bridge: BridgeController,
    pub status_message: String,
    pub status_is_error: bool,
    tab_switch_time: f64,
    theme_applied: bool,
}

impl ErscApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let prefs = AppPrefs::load();
        let mod_dir = prefs
            .mod_dir
            .filter(|p| p.is_dir())
            .unwrap_or_else(detect_default_mod_dir);
        let game_dir = prefs
            .game_dir
            .filter(|p| p.is_dir())
            .or_else(|| detect_elden_ring_folders().into_iter().next())
            .unwrap_or_default();

        let mut bridge = BridgeController::default();
        if let Some(id) = prefs.app_id {
            bridge.app_id = id;
        }
        if let Some(pipe) = prefs.pipe_name {
            bridge.pipe_name = pipe;
        }

        let mut app = Self {
            active_tab: Tab::Dashboard,
            mod_dir,
            game_dir,
            overwrite_settings_on_install: false,
            settings: ErscSettings::default(),
            settings_dirty: false,
            show_password: false,
            file_checks: Vec::new(),
            save_files: Vec::new(),
            locale_files: Vec::new(),
            locale: LocaleData::default(),
            locale_filter: String::new(),
            bridge,
            status_message: "Ready.".to_string(),
            status_is_error: false,
            tab_switch_time: -10.0,
            theme_applied: false,
        };
        app.reload_all();
        app
    }

    pub fn save_prefs(&self) {
        AppPrefs {
            mod_dir: Some(self.mod_dir.clone()),
            game_dir: if self.game_dir.as_os_str().is_empty() {
                None
            } else {
                Some(self.game_dir.clone())
            },
            app_id: Some(self.bridge.app_id.clone()),
            pipe_name: Some(self.bridge.pipe_name.clone()),
        }
        .save();
    }

    pub fn refresh_saves(&mut self) {
        self.save_files = list_save_files(&self.settings.save_file_extension);
    }

    pub fn settings_path(&self) -> PathBuf {
        self.mod_dir
            .join("SeamlessCoop")
            .join("ersc_settings.ini")
    }

    pub fn set_mod_dir(&mut self, dir: PathBuf) {
        self.mod_dir = dir;
        self.save_prefs();
        self.reload_all();
    }

    pub fn reload_all(&mut self) {
        self.file_checks = check_mod_files(&self.mod_dir);
        self.locale_files = LocaleData::list_files(&self.mod_dir);
        self.refresh_saves();

        let settings_path = self.settings_path();
        if settings_path.is_file() {
            match ErscSettings::load(&settings_path) {
                Ok(s) => {
                    self.settings = s;
                    self.settings_dirty = false;
                    self.set_status(
                        format!("Loaded {}", settings_path.display()),
                        false,
                    );
                }
                Err(e) => {
                    self.set_status(format!("Failed to load settings: {e}"), true);
                }
            }
        } else {
            self.settings = ErscSettings::default();
            self.settings_dirty = false;
            self.set_status(
                "ersc_settings.ini not found — using defaults until saved.",
                false,
            );
        }

        if let Some(first_locale) = self.locale_files.first().cloned() {
            self.load_locale(&first_locale);
        } else {
            self.locale = LocaleData::default();
        }
    }

    pub fn load_locale(&mut self, path: &Path) {
        match LocaleData::load(path) {
            Ok(data) => {
                self.locale = data;
            }
            Err(e) => {
                self.set_status(format!("Failed to load locale: {e}"), true);
            }
        }
    }

    pub fn save_settings(&mut self) {
        let path = self.settings_path();
        match self.settings.save(&path) {
            Ok(()) => {
                self.settings_dirty = false;
                self.file_checks = check_mod_files(&self.mod_dir);
                self.set_status(format!("Saved {}", path.display()), false);
            }
            Err(e) => {
                self.set_status(format!("Save failed: {e}"), true);
            }
        }
    }

    pub fn save_locale(&mut self) {
        match self.locale.save() {
            Ok(()) => {
                let name = self.locale.file_name();
                self.set_status(format!("Saved locale {name}."), false);
            }
            Err(e) => {
                self.set_status(format!("Failed to save locale: {e}"), true);
            }
        }
    }

    pub fn launch_mod(&mut self) {
        if self.settings_dirty {
            self.save_settings();
            if self.status_is_error {
                return;
            }
        }
        match launch_ersc(&self.mod_dir, &self.game_dir) {
            Ok(work_dir) => {
                // Automatically start the achievement bridge in the background (use game_dir so
                // steam_api64.dll and SeamlessCoop\ersc_ach_bridge.log point to the active game).
                let bridge_note = if self.bridge.is_running() {
                    "Bridge running."
                } else {
                    match self.bridge.start(&work_dir) {
                        Ok(()) => "Bridge started.",
                        Err(e) => {
                            self.set_status(
                                format!(
                                    "Launched in {}. (Bridge skipped: {e})",
                                    work_dir.display()
                                ),
                                false,
                            );
                            return;
                        }
                    }
                };

                // Automatically load sinvenus_coop.dll achievement hook into eldenring.exe.
                let hook_note = if let Some(hook_dll) =
                    find_ach_hook_dll(&self.mod_dir, &self.game_dir)
                {
                    spawn_ach_hook_injector(
                        hook_dll,
                        work_dir.clone(),
                        self.bridge.pipe_name.clone(),
                    );
                    "Achievement hook queued."
                } else {
                    "sinvenus_coop.dll not found (achievements won't forward)."
                };

                self.set_status(
                    format!(
                        "Launched in {}. {bridge_note} {hook_note}",
                        work_dir.display()
                    ),
                    false,
                );
            }
            Err(e) => {
                self.set_status(format!("Launch failed: {e}"), true);
            }
        }
    }

    pub fn launch_vanilla(&mut self) {
        match launch_vanilla(&self.mod_dir, &self.game_dir) {
            Ok(work_dir) => {
                self.set_status(
                    format!(
                        "Launching vanilla Elden Ring via Steam ({}).",
                        work_dir.display()
                    ),
                    false,
                );
            }
            Err(e) => {
                self.set_status(format!("Vanilla launch failed: {e}"), true);
            }
        }
    }

    pub fn set_status(&mut self, message: impl Into<String>, is_error: bool) {
        self.status_message = message.into();
        self.status_is_error = is_error;
    }
}

impl eframe::App for ErscApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if !self.theme_applied {
            theme::apply_theme(ui.ctx());
            theme::apply_window_rounding();
            self.theme_applied = true;
        }

        // Transparent rounded glass root container.
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                theme::paint_backdrop(ui);

                // Minimal invisible drag handle strip + subtle iOS-style window controls (no title head).
                egui::Panel::top("drag_strip")
                    .exact_size(34.0)
                    .show_separator_line(false)
                    .frame(
                        egui::Frame::new()
                            .fill(egui::Color32::TRANSPARENT)
                            .inner_margin(Margin {
                                left: 18,
                                right: 14,
                                top: 8,
                                bottom: 0,
                            }),
                    )
                    .show(ui, |ui| {
                        let bar_rect = ui.max_rect();
                        let drag_resp = ui.interact(
                            bar_rect,
                            ui.scope_id().with("win_drag"),
                            egui::Sense::drag(),
                        );
                        if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }

                        ui.horizontal(|ui| {
                            // Compact status text on top-left instead of a heavy title bar.
                            let status_color = if self.status_is_error {
                                theme::STATUS_ERR
                            } else {
                                theme::TEXT_MUTED
                            };
                            ui.label(
                                egui::RichText::new(&self.status_message)
                                    .small()
                                    .color(status_color),
                            );

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.spacing_mut().item_spacing.x = 0.0;
                                    if win_caption_button(
                                        ui,
                                        "close_btn",
                                        "×",
                                        egui::Color32::from_rgba_unmultiplied(232, 17, 35, 230),
                                    )
                                    .clicked()
                                    {
                                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                                    }

                                    let is_max = ui
                                        .ctx()
                                        .input(|i| i.viewport().maximized.unwrap_or(false));
                                    if win_caption_button(
                                        ui,
                                        "max_btn",
                                        if is_max { "❐" } else { "□" },
                                        theme::GLASS_HOVER,
                                    )
                                    .clicked()
                                    {
                                        ui.ctx().send_viewport_cmd(
                                            egui::ViewportCommand::Maximized(!is_max),
                                        );
                                    }

                                    if win_caption_button(
                                        ui,
                                        "min_btn",
                                        "–",
                                        theme::GLASS_HOVER,
                                    )
                                    .clicked()
                                    {
                                        ui.ctx().send_viewport_cmd(
                                            egui::ViewportCommand::Minimized(true),
                                        );
                                    }
                                },
                            );
                        });
                    });

                // Floating iOS Liquid Glass bottom dock navigation bar
                egui::Panel::bottom("bottom_dock")
                    .exact_size(74.0)
                    .show_separator_line(false)
                    .frame(
                        egui::Frame::new()
                            .fill(egui::Color32::TRANSPARENT)
                            .inner_margin(Margin {
                                left: 16,
                                right: 16,
                                top: 4,
                                bottom: 14,
                            }),
                    )
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            egui::Frame::new()
                                .fill(theme::GLASS_SIDEBAR)
                                .stroke(Stroke::new(1.0, theme::GLASS_RIM_STRONG))
                                .corner_radius(egui::CornerRadius::same(26))
                                .inner_margin(Margin::symmetric(10, 8))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;

                                        for tab in Tab::ALL {
                                            let selected = self.active_tab == tab;
                                            let id = ui.scope_id().with(("dock_tab", tab.label()));
                                            let (rect, resp) = ui.allocate_exact_size(
                                                Vec2::new(92.0, 36.0),
                                                egui::Sense::click(),
                                            );
                                            let sel_t = ui.ctx().animate_bool_with_time(
                                                id.with("sel"),
                                                selected,
                                                0.18,
                                            );
                                            let hov_t = ui.ctx().animate_bool_with_time(
                                                id.with("hov"),
                                                resp.hovered() && !selected,
                                                0.14,
                                            );

                                            let fill_t = (sel_t + hov_t * 0.45).clamp(0.0, 1.0);
                                            if fill_t > 0.01 {
                                                let fill = theme::lerp_color(
                                                    egui::Color32::TRANSPARENT,
                                                    theme::GLASS_ACTIVE,
                                                    fill_t,
                                                );
                                                ui.painter().rect_filled(
                                                    rect,
                                                    egui::CornerRadius::same(18),
                                                    fill,
                                                );
                                            }
                                            if sel_t > 0.01 {
                                                let rim = theme::lerp_color(
                                                    egui::Color32::TRANSPARENT,
                                                    theme::GLASS_RIM_STRONG,
                                                    sel_t,
                                                );
                                                ui.painter().rect_stroke(
                                                    rect,
                                                    egui::CornerRadius::same(18),
                                                    Stroke::new(1.0, rim),
                                                    egui::StrokeKind::Inside,
                                                );
                                            }

                                            let text_color = theme::lerp_color(
                                                theme::TEXT_MUTED,
                                                theme::TEXT_PRIMARY,
                                                (sel_t + hov_t * 0.65).clamp(0.0, 1.0),
                                            );
                                            ui.painter().text(
                                                rect.center(),
                                                egui::Align2::CENTER_CENTER,
                                                tab.label(),
                                                egui::FontId::proportional(13.5),
                                                text_color,
                                            );

                                            if resp.clicked() && !selected {
                                                self.active_tab = tab;
                                                self.tab_switch_time =
                                                    ui.ctx().input(|i| i.time);
                                            }
                                        }

                                        if self.settings_dirty {
                                            ui.add_space(6.0);
                                            if theme::gold_button(
                                                ui,
                                                "Save",
                                                Vec2::new(72.0, 34.0),
                                            )
                                            .clicked()
                                            {
                                                self.save_settings();
                                            }
                                        }
                                    });
                                });
                        });
                    });

                // Main content area with smooth fade & gentle slide-in on tab switch
                let now = ui.ctx().input(|i| i.time);
                let elapsed = (now - self.tab_switch_time).clamp(0.0, 0.22) as f32;
                let progress = elapsed / 0.22;
                let eased = 1.0 - (1.0 - progress).powi(3);
                if progress < 1.0 {
                    ui.ctx().request_repaint();
                }

                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::new()
                            .fill(egui::Color32::TRANSPARENT)
                            .inner_margin(Margin {
                                left: 26,
                                right: 26,
                                top: (10.0 + (1.0 - eased) * 10.0) as i8,
                                bottom: 6,
                            }),
                    )
                    .show(ui, |ui| {
                        ui.set_opacity(eased);
                        egui::ScrollArea::vertical().show(ui, |ui| match self.active_tab {
                            Tab::Dashboard => dashboard::show(self, ui),
                            Tab::ModFiles => mod_files_tab::show(self, ui),
                            Tab::Gameplay => gameplay::show(self, ui),
                            Tab::Scaling => scaling::show(self, ui),
                            Tab::Session => session::show(self, ui),
                            Tab::Locale => locale_tab::show(self, ui),
                        });
                    });
            });
    }
}

fn win_caption_button(
    ui: &mut egui::Ui,
    salt: &str,
    glyph: &str,
    hover_fill: egui::Color32,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(42.0, 28.0), egui::Sense::click());
    let hover = ui
        .ctx()
        .animate_bool_with_time(ui.scope_id().with(salt), resp.hovered(), 0.12);
    let painter = ui.painter();
    if hover > 0.01 {
        let bg = theme::lerp_color(egui::Color32::TRANSPARENT, hover_fill, hover);
        painter.rect_filled(rect, egui::CornerRadius::same(6), bg);
    }
    let fg = theme::lerp_color(theme::TEXT_MUTED, egui::Color32::WHITE, hover);
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        egui::FontId::proportional(14.0),
        fg,
    );
    resp
}
