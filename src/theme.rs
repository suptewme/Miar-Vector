//! Тема: светлая/тёмная палитры + общие размеры и шрифты.
//!
//! `Theme` — это просто набор цветов. Текущую тему читаем через
//! `crate::theme::current(ctx)`; новые элементы рисуются по ней же.

use eframe::egui::{self, Color32, FontFamily, FontId};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub dark: bool,
    pub bg: Color32,
    pub header_bg: Color32,
    pub header_border: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub hover_bg: Color32,
    pub active_bg: Color32,
    pub panel_bg: Color32,
    pub border: Color32,
    pub scrim: Color32,
}

pub const LIGHT: Theme = Theme {
    dark: false,
    bg: Color32::from_rgb(0xF6, 0xF6, 0xF8),
    header_bg: Color32::from_rgb(0xFA, 0xFA, 0xFC),
    header_border: Color32::from_rgb(0xE1, 0xE1, 0xE6),
    text: Color32::from_rgb(0x1D, 0x1D, 0x22),
    text_muted: Color32::from_rgb(0x8E, 0x8E, 0x98),
    accent: Color32::from_rgb(0x1E, 0x74, 0xE8),
    hover_bg: Color32::from_rgb(0xE8, 0xE9, 0xED),
    active_bg: Color32::from_rgb(0xE9, 0xEA, 0xEF),
    panel_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    border: Color32::from_rgb(0xDD, 0xDD, 0xE3),
    scrim: Color32::from_black_alpha(60),
};

pub const DARK: Theme = Theme {
    dark: true,
    bg: Color32::from_rgb(0x1B, 0x1C, 0x1F),
    header_bg: Color32::from_rgb(0x21, 0x22, 0x26),
    header_border: Color32::from_rgb(0x30, 0x32, 0x37),
    text: Color32::from_rgb(0xF0, 0xF0, 0xF3),
    text_muted: Color32::from_rgb(0x86, 0x87, 0x90),
    accent: Color32::from_rgb(0x5D, 0xA0, 0xFF),
    hover_bg: Color32::from_rgb(0x2D, 0x2F, 0x35),
    active_bg: Color32::from_rgb(0x38, 0x3A, 0x42),
    panel_bg: Color32::from_rgb(0x26, 0x28, 0x2C),
    border: Color32::from_rgb(0x3A, 0x3C, 0x43),
    scrim: Color32::from_black_alpha(120),
};

/// Текущая тема приложения.
pub fn current(ctx: &egui::Context) -> Theme {
    if crate::state::is_dark(ctx) { DARK } else { LIGHT }
}

/// Фоновый цвет окна текущей темы (для `clear_color`).
pub fn current_bg() -> Color32 {
    DARK.bg
}

/// Переключает светлую/тёмную тему.
pub fn toggle(ctx: &egui::Context) {
    let dark = !crate::state::is_dark(ctx);
    crate::state::set_dark(ctx, dark);
    apply(ctx, dark);
}

/// Применяет базовые визуалы egui под тему.
pub fn apply(ctx: &egui::Context, dark: bool) {
    let t = if dark { DARK } else { LIGHT };
    ctx.set_theme(if dark {
        egui::ThemePreference::Dark
    } else {
        egui::ThemePreference::Light
    });
    ctx.all_styles_mut(|style| {
        style.visuals.panel_fill = t.bg;
        style.visuals.window_fill = t.bg;
        style.visuals.override_text_color = Some(t.text);
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.interaction.selectable_labels = false;
        // Все анимации выключены — интерфейс реагирует мгновенно.
        style.animation_time = 0.0;
    });
}

pub fn install(ctx: &egui::Context) {
    install_fonts(ctx);
    apply(ctx, crate::state::is_dark(ctx));
}

// ------------------------------------------------------------------ размеры
/// Высота шапки.
pub const HEADER_HEIGHT: f32 = 52.0;
pub const TAB_RADIUS: f32 = 8.0;
pub const TAB_PAD: egui::Vec2 = egui::Vec2::new(18.0, 12.0);
pub const PANEL_RADIUS: f32 = 12.0;
/// Отступ от левого края шапки.
pub const PAD_X: f32 = 14.0;

/// Прогресс hover без анимации: мгновенно 1.0 или 0.0.
/// (Анимации отключены — кнопки реагируют сразу.)
pub fn hover(target: bool) -> f32 {
    if target {
        1.0
    } else {
        0.0
    }
}

// --------------------------------------------------------------- типографика
pub const TITLE_FONT_SIZE: f32 = 19.0;
pub const UI_FONT_SIZE: f32 = 16.0;
pub const VERSION_FONT_SIZE: f32 = 12.0;
pub const HEADING_FONT_SIZE: f32 = 17.0;
pub const CAPTION_FONT_SIZE: f32 = 13.0;

pub fn title_font() -> FontId {
    FontId::new(TITLE_FONT_SIZE, FontFamily::Proportional)
}
pub fn ui_font() -> FontId {
    FontId::new(UI_FONT_SIZE, FontFamily::Proportional)
}
pub fn version_font() -> FontId {
    FontId::new(VERSION_FONT_SIZE, FontFamily::Proportional)
}
pub fn heading_font() -> FontId {
    FontId::new(HEADING_FONT_SIZE, FontFamily::Proportional)
}
pub fn caption_font() -> FontId {
    FontId::new(CAPTION_FONT_SIZE, FontFamily::Proportional)
}

// ------------------------------------------------------------------- прочее
pub const WIN_CLOSE: Color32 = Color32::from_rgb(0xE8, 0x4A, 0x3B);
pub const WIN_MINIMIZE: Color32 = Color32::from_rgb(0xF5, 0xB5, 0x1F);
pub const WIN_MAXIMIZE: Color32 = Color32::from_rgb(0x27, 0xC2, 0x3E);

/// Системный шрифт без засечек (Segoe UI на Windows).
fn install_fonts(ctx: &egui::Context) {
    let candidates = [
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "/usr/share/fonts/truetype/inter/Inter-Regular.ttf",
        "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ];
    let Some(bytes) = candidates.iter().find_map(|p| std::fs::read(p).ok()) else {
        return;
    };
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "ui".to_owned(),
        std::sync::Arc::new(egui::FontData::from_owned(bytes)),
    );
    if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
        family.insert(0, "ui".to_owned());
    }
    ctx.set_fonts(fonts);
}

/// Смешивание цветов.
pub fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let ca = a.to_array();
    let cb = b.to_array();
    let m = |i: usize| (ca[i] as f32 + (cb[i] as f32 - ca[i] as f32) * t) as u8;
    Color32::from_rgba_unmultiplied(m(0), m(1), m(2), m(3))
}
