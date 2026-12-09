//! Выпадающее меню кнопки-«три точки».
//!
//! Ширина — по самому длинному тексту (не растянуто на пол-экрана).
//! Высота — по содержимому. Появление/исчезновение анимировано (`anim` 0..1:
//! прозрачность + лёгкое «всплытие»).
//!
//! Порядок пунктов:
//! ```text
//! Настройки
//! Импорт проекта
//! Выйти
//! ───────────────
//! Справка
//! ───────────────
//! Справка Miar Vector   (крупно, статично)
//! Об Miar Vector
//! Поддержка
//! Поддержать
//! ───────────────
//! v0.1.0                (мелко, статично)
//! ```
//!
//! Меню выровнено по вертикальной оси кнопки-«три точки» и не анимируется.

use eframe::egui::{self, Align2, Sense};

use super::MenuItem;
use crate::theme::{self, Theme};

const ROW_H: f32 = 34.0;
/// Высота горизонтальных разделителей.
const SEP_H: f32 = 13.0;
/// Высота строки заголовка секции.
const HEAD_H: f32 = ROW_H + 4.0;
/// Высота строки версии.
const VERSION_H: f32 = 28.0;
const PAD: f32 = 8.0;
const TEXT_PAD: f32 = 12.0;

/// Все текстовые строки меню (для расчёта ширины по самому длинному).
const LABELS: [&str; 8] = [
    "Настройки",
    "Импорт проекта",
    "Выйти",
    "Справка",
    "Справка Miar Vector",
    "Об Miar Vector",
    "Поддержка",
    "Поддержать",
];

/// Ширина меню по самому длинному тексту + поля.
pub fn width(ctx: &egui::Context) -> f32 {
    let t = theme::current(ctx);
    let font = theme::ui_font();
    let heading = theme::heading_font();
    let longest = LABELS
        .iter()
        .map(|s| {
            let f = if *s == "Справка Miar Vector" {
                heading.clone()
            } else {
                font.clone()
            };
            ctx.fonts_mut(|fonts| fonts.layout_no_wrap((*s).to_owned(), f, t.text))
                .size()
                .x
        })
        .fold(0.0_f32, f32::max);

    (longest + TEXT_PAD * 2.0 + PAD * 2.0).max(180.0)
}

/// Прямоугольник меню, открытого в `pos` (для проверки клика «вне меню»).
pub fn contains(ctx: &egui::Context, pos: egui::Pos2, point: Option<egui::Pos2>) -> bool {
    let Some(p) = point else { return false };
    let w = width(ctx);
    let rect = egui::Rect::from_min_size(pos, egui::vec2(w, height()));
    rect.contains(p)
}

/// X-координата левого края меню, чтобы его центральная вертикальная ось
/// совпадала с осью кнопки-«три точки» (`center_x`).
pub fn centered_left_x(ctx: &egui::Context, center_x: f32) -> f32 {
    center_x - width(ctx) * 0.5
}

/// Высота меню (сумма строк).
fn height() -> f32 {
    // 3 пункта + 2 разделителя + заголовок + 3 пункта + разделитель + версия.
    ROW_H * 3.0 + SEP_H * 2.0 + HEAD_H + ROW_H * 3.0 + SEP_H + VERSION_H + PAD * 2.0
}

/// Рисует меню в `pos`. Возвращает выбранный пункт.
pub fn show(ctx: &egui::Context, pos: egui::Pos2) -> Option<MenuItem> {
    let t = theme::current(ctx);
    let mut picked = None;

    egui::Area::new(egui::Id::NULL.with("gear_menu"))
        .kind(egui::UiKind::Popup)
        .fixed_pos(pos)
        .order(egui::Order::Foreground)
        .constrain(true)
        .show(ctx, |ui| {
            let frame = egui::Frame::new()
                .fill(t.panel_bg)
                .stroke(egui::Stroke::new(1.0, t.border))
                .corner_radius(egui::CornerRadius::same(theme::PANEL_RADIUS as u8))
                .inner_margin(egui::Margin::same(PAD as i8))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 0,
                    color: egui::Color32::from_black_alpha(if t.dark { 110 } else { 36 }),
                });
            frame.show(ui, |ui| {
                ui.set_width(width(ctx) - PAD * 2.0);

                // Верхняя группа.
                for (label, item) in [
                    ("Настройки", MenuItem::Settings),
                    ("Импорт проекта", MenuItem::ImportProject),
                    ("Выйти", MenuItem::Quit),
                ] {
                    if row(ui, &t, label) {
                        picked = Some(item);
                    }
                }

                separator(ui, &t);

                if row(ui, &t, "Справка") {
                    picked = Some(MenuItem::Help);
                }

                separator(ui, &t);

                // Секция «Справка Miar Vector»: заголовок не кликается.
                header(ui, &t, "Справка Miar Vector");
                for (label, item) in [
                    ("Об Miar Vector", MenuItem::About),
                    ("Поддержка", MenuItem::Support),
                    ("Поддержать", MenuItem::Support),
                ] {
                    if row(ui, &t, label) {
                        picked = Some(item);
                    }
                }

                separator(ui, &t);

                // Версия — мелко, в самом низу, не кликается.
                version(ui, &t);
            });
        });

    picked
}

/// Обычная строка-пункт. `true`, если нажали.
fn row(ui: &mut egui::Ui, t: &Theme, label: &str) -> bool {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::ui_font(), t.text);
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), ROW_H), Sense::click());

    let hover = theme::hover(resp.hovered());
    let pressed = resp.is_pointer_button_down_on();
    if hover > 0.0 {
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::same(7),
            t.hover_bg,
        );
    }
    let base = theme::lerp(t.text, t.accent, hover);
    let color = if pressed { t.accent } else { base };
    ui.painter().galley(
        egui::pos2(rect.left() + TEXT_PAD, rect.center().y - galley.size().y * 0.5),
        galley,
        color,
    );
    resp.clicked()
}

/// Крупный статичный заголовок секции.
fn header(ui: &mut egui::Ui, t: &Theme, text: &str) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), HEAD_H), Sense::hover());
    ui.painter().text(
        egui::pos2(rect.left() + TEXT_PAD, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        theme::heading_font(),
        t.text,
    );
}

/// Мелкая статичная строка с версией приложения.
fn version(ui: &mut egui::Ui, t: &Theme) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), VERSION_H), Sense::hover());
    ui.painter().text(
        egui::pos2(rect.left() + TEXT_PAD, rect.center().y),
        Align2::LEFT_CENTER,
        format!("v{}", theme::APP_VERSION),
        theme::version_font(),
        t.text_muted,
    );
}

/// Горизонтальный разделитель с вертикальными полями.
fn separator(ui: &mut egui::Ui, t: &Theme) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), SEP_H), Sense::hover());
    let y = rect.center().y;
    ui.painter().line_segment(
        [egui::pos2(rect.left() + 4.0, y), egui::pos2(rect.right() - 4.0, y)],
        egui::Stroke::new(1.0, t.border),
    );
}
