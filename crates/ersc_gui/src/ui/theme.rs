use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, Pos2, Stroke, Vec2};

// iOS Liquid Glass palette — deep midnight backdrop with translucent frosted surfaces.
pub const BG_BASE: Color32 = Color32::from_rgb(10, 12, 19);
pub const GLASS_SIDEBAR: Color32 = Color32::from_rgba_premultiplied(16, 19, 29, 175);
pub const GLASS_CARD: Color32 = Color32::from_rgba_premultiplied(19, 22, 33, 155);
pub const GLASS_INPUT: Color32 = Color32::from_rgba_premultiplied(14, 14, 14, 14);
pub const GLASS_HOVER: Color32 = Color32::from_rgba_premultiplied(26, 26, 26, 26);
pub const GLASS_ACTIVE: Color32 = Color32::from_rgba_premultiplied(38, 38, 38, 38);
pub const GLASS_RIM: Color32 = Color32::from_rgba_premultiplied(38, 38, 38, 38);
pub const GLASS_RIM_STRONG: Color32 = Color32::from_rgba_premultiplied(72, 72, 72, 72);

// Refined luminous accents (replaces heavy gold with serene champagne-white / sky glass).
pub const ACCENT: Color32 = Color32::from_rgb(122, 186, 255);
pub const ACCENT_SOFT: Color32 = Color32::from_rgba_premultiplied(20, 31, 42, 42);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(245, 247, 252);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(158, 168, 188);
pub const STATUS_OK: Color32 = Color32::from_rgb(92, 214, 148);
pub const STATUS_WARN: Color32 = Color32::from_rgb(244, 196, 98);
pub const STATUS_ERR: Color32 = Color32::from_rgb(245, 108, 118);

// Kept as alias for existing tab modules.
pub const GOLD: Color32 = TEXT_PRIMARY;

/// Paint a seamless edge-to-edge midnight glass shell with drifting aurora blobs.
/// Native Windows 11 rounded corners are applied via DWM in `apply_window_rounding`.
pub fn paint_backdrop(ui: &egui::Ui) {
    let rect = ui.max_rect();
    let t = ui.ctx().input(|i| i.time) as f32;
    let painter = ui.painter();

    // Solid midnight base fills every pixel edge-to-edge (zero corner triangles).
    painter.rect_filled(rect, 0.0, BG_BASE);

    let blobs = [
        (
            Pos2::new(
                rect.left() + rect.width() * (0.20 + 0.045 * (t * 0.22).sin()),
                rect.top() + rect.height() * (0.16 + 0.035 * (t * 0.17).cos()),
            ),
            rect.width() * 0.36,
            Color32::from_rgba_unmultiplied(72, 130, 238, 40),
        ),
        (
            Pos2::new(
                rect.right() - rect.width() * (0.16 + 0.04 * (t * 0.19).cos()),
                rect.top() + rect.height() * (0.30 + 0.045 * (t * 0.14).sin()),
            ),
            rect.width() * 0.32,
            Color32::from_rgba_unmultiplied(148, 96, 230, 30),
        ),
        (
            Pos2::new(
                rect.left() + rect.width() * (0.52 + 0.05 * (t * 0.15).sin()),
                rect.bottom() - rect.height() * (0.16 + 0.03 * (t * 0.21).cos()),
            ),
            rect.width() * 0.38,
            Color32::from_rgba_unmultiplied(56, 178, 206, 26),
        ),
    ];

    let clip_painter = painter.with_clip_rect(rect);
    for (center, radius, color) in blobs {
        for step in (1..=5).rev() {
            let ratio = step as f32 / 5.0;
            let alpha = ((color.a() as f32) * (1.0 - ratio * 0.68) * 0.55) as u8;
            let c = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha);
            clip_painter.circle_filled(center, radius * ratio, c);
        }
    }

    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(33));
}

/// Apply native Windows 11 rounded corners + subtle borderless shadow via DWM.
#[cfg(windows)]
pub fn apply_window_rounding() {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn GetActiveWindow() -> *mut c_void;
    }
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: *mut c_void,
            dw_attribute: u32,
            pv_attribute: *const c_void,
            cb_attribute: u32,
        ) -> i32;
    }

    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_ROUND: u32 = 2;

    unsafe {
        let hwnd = GetActiveWindow();
        if !hwnd.is_null() {
            let pref = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &pref as *const u32 as *const c_void,
                std::mem::size_of::<u32>() as u32,
            );
        }
    }
}

#[cfg(not(windows))]
pub fn apply_window_rounding() {}

/// Apply the frosted iOS glass theme globally to the egui context.
pub fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = Color32::from_rgba_unmultiplied(24, 28, 42, 220);
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.faint_bg_color = GLASS_INPUT;
    visuals.extreme_bg_color = Color32::from_rgba_unmultiplied(8, 10, 16, 190);
    visuals.selection.bg_fill = ACCENT_SOFT;
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    visuals.window_corner_radius = CornerRadius::same(18);
    visuals.menu_corner_radius = CornerRadius::same(14);
    visuals.popup_shadow = egui::Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(0, 0, 0, 110),
    };

    visuals.widgets.noninteractive.bg_fill = GLASS_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, GLASS_RIM);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(12);

    visuals.widgets.inactive.bg_fill = GLASS_INPUT;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, GLASS_RIM);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(10);

    visuals.widgets.hovered.bg_fill = GLASS_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, GLASS_RIM_STRONG);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(10);

    visuals.widgets.active.bg_fill = GLASS_ACTIVE;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(10);

    ctx.set_visuals_of(egui::Theme::Dark, visuals);

    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.spacing.item_spacing = Vec2::new(12.0, 10.0);
    style.spacing.button_padding = Vec2::new(14.0, 8.0);
    style.spacing.slider_width = 210.0;
    ctx.set_style_of(egui::Theme::Dark, style);
}

/// Frosted glass card container with soft specular rim.
pub fn card(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    Frame::new()
        .fill(GLASS_CARD)
        .stroke(Stroke::new(1.0, GLASS_RIM))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add_contents(ui);
        });
}

/// Minimalist clean section title.
pub fn section_title(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    ui.label(
        egui::RichText::new(title)
            .size(23.0)
            .strong()
            .color(TEXT_PRIMARY),
    );
    ui.add_space(2.0);
    ui.label(egui::RichText::new(subtitle).size(12.5).color(TEXT_MUTED));
    ui.add_space(10.0);
}

/// Primary frosted-accent pill button with smooth hover/press animation.
pub fn gold_button(ui: &mut egui::Ui, text: &str, min_size: Vec2) -> egui::Response {
    let id = ui.scope_id().with(("gold_btn", text));
    let (rect, resp) = ui.allocate_exact_size(min_size, egui::Sense::click());
    let hover = ui.ctx().animate_bool_with_time(id.with("h"), resp.hovered(), 0.14);
    let press = ui.ctx().animate_bool_with_time(id.with("p"), resp.is_pointer_button_down_on(), 0.08);

    // Subtle lift on hover, micro-press compression on click.
    let scale = 1.0 + hover * 0.025 - press * 0.035;
    let draw_rect = egui::Rect::from_center_size(rect.center(), rect.size() * scale);

    let fill_lum = (232.0 + hover * 18.0 - press * 20.0).clamp(0.0, 255.0) as u8;
    let fill = Color32::from_rgb(fill_lum.saturating_sub(6), fill_lum.saturating_sub(1), fill_lum);
    let rim_alpha = (165.0 + hover * 70.0).clamp(0.0, 255.0) as u8;

    let painter = ui.painter();
    if hover > 0.01 {
        let glow = Color32::from_rgba_unmultiplied(150, 200, 255, (hover * 45.0) as u8);
        painter.rect_filled(draw_rect.expand(3.0), CornerRadius::same(22), glow);
    }
    painter.rect_filled(draw_rect, CornerRadius::same(20), fill);
    painter.rect_stroke(
        draw_rect,
        CornerRadius::same(20),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, rim_alpha)),
        egui::StrokeKind::Inside,
    );

    let font_id = egui::FontId::proportional(14.0);
    painter.text(
        draw_rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        font_id,
        Color32::from_rgb(10, 14, 22),
    );

    resp
}

/// Secondary frosted-glass pill button matching `gold_button`.
pub fn glass_button(ui: &mut egui::Ui, text: &str, min_size: Vec2) -> egui::Response {
    let id = ui.scope_id().with(("glass_btn", text));
    let (rect, resp) = ui.allocate_exact_size(min_size, egui::Sense::click());
    let hover = ui.ctx().animate_bool_with_time(id.with("h"), resp.hovered(), 0.14);
    let press = ui
        .ctx()
        .animate_bool_with_time(id.with("p"), resp.is_pointer_button_down_on(), 0.08);

    let scale = 1.0 + hover * 0.025 - press * 0.035;
    let draw_rect = egui::Rect::from_center_size(rect.center(), rect.size() * scale);

    let fill_alpha = (28.0 + hover * 26.0 - press * 10.0).clamp(0.0, 255.0) as u8;
    let rim_alpha = (60.0 + hover * 90.0).clamp(0.0, 255.0) as u8;

    let painter = ui.painter();
    painter.rect_filled(
        draw_rect,
        CornerRadius::same(20),
        Color32::from_rgba_unmultiplied(255, 255, 255, fill_alpha),
    );
    painter.rect_stroke(
        draw_rect,
        CornerRadius::same(20),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, rim_alpha)),
        egui::StrokeKind::Inside,
    );

    let font_id = egui::FontId::proportional(13.5);
    painter.text(
        draw_rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        font_id,
        TEXT_PRIMARY,
    );

    resp
}

/// Smoothly lerp between two colors.
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgba_premultiplied(
        (a.r() as f32 * inv + b.r() as f32 * t) as u8,
        (a.g() as f32 * inv + b.g() as f32 * t) as u8,
        (a.b() as f32 * inv + b.b() as f32 * t) as u8,
        (a.a() as f32 * inv + b.a() as f32 * t) as u8,
    )
}

/// Compact rounded status pill.
pub fn status_pill(ui: &mut egui::Ui, label: &str, color: Color32) {
    Frame::new()
        .fill(Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 28))
        .stroke(Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 72),
        ))
        .corner_radius(CornerRadius::same(99))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(label).small().strong().color(color));
        });
}
