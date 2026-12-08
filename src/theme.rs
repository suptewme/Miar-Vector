//! Централизованная тема: цвета, размеры, шрифты, глобальный стиль egui.
//!
//! Все визуальные константы приложения собраны здесь, чтобы UI-код не
//! разбрасывал «магические» числа и цвета по файлам. Меняешь стиль —
//! меняй здесь.

use std::sync::Arc;

use eframe::egui::{self, Color32, FontFamily, FontId};

/// Версия приложения, показываемая рядом с названием в шапке.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

// ---------------------------------------------------------------------------
// Цвета
// ---------------------------------------------------------------------------

/// Основной фон окна (светлая тема).
pub const BG: Color32 = Color32::from_rgb(0xF6, 0xF6, 0xF7);
/// Фон заголовочной панели.
pub const HEADER_BG: Color32 = Color32::from_rgb(0xFA, 0xFA, 0xFB);
/// Тонкая линия под шапкой.
pub const HEADER_BORDER: Color32 = Color32::from_rgb(0xE2, 0xE2, 0xE6);

/// Основной текст.
pub const TEXT: Color32 = Color32::from_rgb(0x1F, 0x1F, 0x24);
/// Приглушённый текст (иконки, «v0.1.0»).
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x9A, 0x9A, 0xA3);
/// Синий акцент (hover-цвет названия вкладок).
pub const ACCENT_BLUE: Color32 = Color32::from_rgb(0x1E, 0x74, 0xE8);

// Фон вкладок (Проекты / Плагины / меню).
/// Фон вкладки при наведении.
pub const TAB_HOVER_BG: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
/// Обводка вкладки при наведении (чтобы белый фон читался на белой шапке).
pub const TAB_HOVER_BORDER: Color32 = Color32::from_rgb(0xE4, 0xE4, 0xEA);
/// Фон вкладки при нажатии / открытом меню (чуть насыщеннее hover).
pub const TAB_ACTIVE_BG: Color32 = Color32::from_rgb(0xEC, 0xEC, 0xF1);

// Управление окном (macOS-подобные «светофорные» кружки).
/// Кнопка «закрыть» при наведении — красный.
pub const WIN_CLOSE: Color32 = Color32::from_rgb(0xE8, 0x4A, 0x3B);
/// Кнопка «свернуть» при наведении — жёлтый.
pub const WIN_MINIMIZE: Color32 = Color32::from_rgb(0xF5, 0xB5, 0x1F);
/// Кнопка «развернуть» при наведении — зелёный.
pub const WIN_MAXIMIZE: Color32 = Color32::from_rgb(0x27, 0xC2, 0x3E);

// ---------------------------------------------------------------------------
// Размеры
// ---------------------------------------------------------------------------

/// Высота заголовочной панели, в точках.
pub const HEADER_HEIGHT: f32 = 40.0;
/// Скругление вкладок.
pub const TAB_RADIUS: f32 = 5.0;
/// Полное поле текстовой вкладки (текст + отступы).
pub const TAB_PAD: egui::Vec2 = egui::Vec2::new(10.0, 5.0);

// ---------------------------------------------------------------------------
// Типографика
// ---------------------------------------------------------------------------

/// Название приложения.
pub const TITLE_FONT_SIZE: f32 = 15.0;
/// Вкладки навигации и пункты меню.
pub const UI_FONT_SIZE: f32 = 14.0;
/// Приглушённый текст «v0.1.0».
pub const VERSION_FONT_SIZE: f32 = 11.0;

/// Шрифт для названия приложения.
pub fn title_font() -> FontId {
    FontId::new(TITLE_FONT_SIZE, FontFamily::Proportional)
}

/// Обычный UI-шрифт (вкладки, кнопки окна).
pub fn ui_font() -> FontId {
    FontId::new(UI_FONT_SIZE, FontFamily::Proportional)
}

/// Шрифт для номера версии рядом с названием.
pub fn version_font() -> FontId {
    FontId::new(VERSION_FONT_SIZE, FontFamily::Proportional)
}

// ---------------------------------------------------------------------------
// Шрифты
// ---------------------------------------------------------------------------

/// Подключает красивый системный шрифт без засечек первым в семействе
/// `Proportional`. Если системный шрифт не найден — остаются шрифты egui.
fn install_fonts(ctx: &egui::Context) {
    let candidates = [
        // Windows
        "C:\\Windows\\Fonts\\segoeui.ttf",
        // Linux
        "/usr/share/fonts/truetype/inter/Inter-Regular.ttf",
        "/usr/share/fonts/opentype/inter/Inter-Regular.otf",
        "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
        "/usr/share/fonts/truetype/cantarell/Cantarell-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
    ];

    let Some(bytes) = candidates
        .iter()
        .find_map(|path| std::fs::read(path).ok())
    else {
        return;
    };

    let mut fonts = egui::FontDefinitions::default();
    fonts
        .font_data
        .insert("ui".to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
    if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
        family.insert(0, "ui".to_owned());
    }
    ctx.set_fonts(fonts);
}

// ---------------------------------------------------------------------------
// Глобальный стиль egui
// ---------------------------------------------------------------------------

/// Применяет базовый стиль к контексту egui: шрифты, светлая тема и
/// нейтральные visuals. Компоненты шапки рисуют фон/обводку сами.
pub fn install(ctx: &egui::Context) {
    install_fonts(ctx);
    ctx.set_theme(egui::ThemePreference::Light);
    ctx.set_visuals(egui::Visuals::light());

    ctx.all_styles_mut(|style| {
        style.visuals.panel_fill = BG;
        style.visuals.window_fill = BG;
        style.visuals.override_text_color = Some(TEXT);
        style.spacing.item_spacing = egui::vec2(5.0, 5.0);
        style.interaction.selectable_labels = false;
    });
}
