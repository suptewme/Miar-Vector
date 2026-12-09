//! Выпадающее меню кнопки-«три точки».
//!
//! Ширина — по самому длинному тексту (не растянуто на пол-экрана).
//! Высота — по содержимому. Появление/исчезновение анимировано (`anim` 0..1:
//! прозрачность + лёгкое «всплытие»).
//!
//! Порядок пунктов:
//! ```text
//! Настройки
//! Новый проект
//! Импорт проекта
//! Выйти
//! ───────────────
//! Справка
//! ───────────────
//! Справка Miar Vector   (крупно, статично)
//! Об Miar Vector
//! Поддержка
//! Поддержать
//! ```

use eframe::egui::{self, Align2, Sense};

use super::MenuItem;
use crate::theme::{self, Theme};

const ROW_H: f32 = 34.0;
const PAD: f32 = 8.0;
const TEXT_PAD: f32 = 12.0;

/// Все текстовые строки меню (для расчёта ширины по самому длинному).
const LABELS: [&str; 9] = [
    "Настройки",
    "Новый проект",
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

/// Высота меню (сумма строк).
fn height() -> f32 {
    // 4 пункта + 2 разделителя + 1 заголовок + 3 пункта.
    ROW_H * 4.0 + 14.0 + ROW_H + 14.0 + ROW_H + 4.0 + 3.0 * ROW_H + 12.0
}

/// Рисует меню. `anim` — прогресс появления 0..1. Возвращает выбранный пункт.
pub fn show(ctx: &egui::Context, pos: egui::Pos2, anim: f32) -> Option<MenuItem> {
    let t = theme::current(ctx);
    let mut picked = None;
    let alpha = anim.clamp(0.0, 1.0);
    // Смещаем содержимое: при anim<1 меню «всплывает» снизу.
    let lift = (1.0 - alpha) * 6.0;

    egui::Area::new(egui::Id::NULL.with("gear_menu"))
        .kind(egui::UiKind::Popup)
        .fixed_pos(pos + egui::vec2(0.0, lift))
        .order(egui::Order::Foreground)
        .constrain(true)
        .show(ctx, |ui| {
            let fade = |c: egui::Color32| {
                if alpha >= 1.0 {
                    c
                } else {
                    c.gamma_multiply(alpha)
                }
            };
            let frame = egui::Frame::new()
                .fill(fade(t.panel_bg))
                .stroke(egui::Stroke::new(1.0, fade(t.border)))
                .corner_radius(egui::CornerRadius::same(theme::PANEL_RADIUS as u8))
                .inner_margin(egui::Margin::same(PAD as i8))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 0,
                    color: egui::Color32::from_black_alpha(
                        ((if t.dark { 110 } else { 36 }) as f32 * alpha) as u8,
                    ),
                });
            frame.show(ui, |ui| {
                ui.set_width(width(ctx) - PAD * 2.0);
                // Пока открывается — пункты не кликаются.
                let interactive = alpha >= 0.99;

                // Верхняя группа.
                for (label, item) in [
                    ("Настройки", MenuItem::Settings),
                    ("Новый проект", MenuItem::NewProject),
                    ("Импорт проекта", MenuItem::ImportProject),
                    ("Выйти", MenuItem::Quit),
                ] {
                    if row(ui, &t, label, alpha, interactive) {
                        picked = Some(item);
                    }
                }

                separator(ui, &t, alpha);

                if row(ui, &t, "Справка", alpha, interactive) {
                    picked = Some(MenuItem::Help);
                }

                separator(ui, &t, alpha);

                // Секция «Справка Miar Vector»: заголовок не кликается.
                header(ui, &t, alpha, "Справка Miar Vector");
                for (label, item) in [
                    ("Об Miar Vector", MenuItem::About),
                    ("Поддержка", MenuItem::Support),
                    ("Поддержать", MenuItem::Support),
                ] {
                    if row(ui, &t, label, alpha, interactive) {
                        picked = Some(item);
                    }
                }
            });
        });

    picked
}

/// Обычная строка-пункт. `true`, если нажали.
fn row(ui: &mut egui::Ui, t: &Theme, label: &str, alpha: f32, interactive: bool) -> bool {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::ui_font(), t.text);
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), ROW_H), Sense::click());

    let hover = if interactive {
        ui.ctx()
            .animate_bool_with_time(resp.id.with(("row", label)), resp.hovered(), theme::HOVER_TIME)
    } else {
        0.0
    };
    let pressed = interactive && resp.is_pointer_button_down_on();
    if hover > 0.0 {
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::same(7),
            t.hover_bg.gamma_multiply(hover * alpha),
        );
    }
    let base = theme::lerp(t.text, t.accent, hover);
    let color = if pressed { t.accent } else { base };
    let color = if alpha >= 1.0 { color } else { color.gamma_multiply(alpha) };
    ui.painter().galley(
        egui::pos2(rect.left() + TEXT_PAD, rect.center().y - galley.size().y * 0.5),
        galley,
        color,
    );
    interactive && resp.clicked()
}

/// Крупный статичный заголовок секции.
fn header(ui: &mut egui::Ui, t: &Theme, alpha: f32, text: &str) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), ROW_H + 4.0), Sense::hover());
    let color = if alpha >= 1.0 {
        t.text
    } else {
        t.text.gamma_multiply(alpha)
    };
    ui.painter().text(
        egui::pos2(rect.left() + TEXT_PAD, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        theme::heading_font(),
        color,
    );
}

/// Горизонтальный разделитель с вертикальными полями.
fn separator(ui: &mut egui::Ui, t: &Theme, alpha: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 13.0), Sense::hover());
    let y = rect.center().y;
    let color = if alpha >= 1.0 {
        t.border
    } else {
        t.border.gamma_multiply(alpha)
    };
    ui.painter().line_segment(
        [egui::pos2(rect.left() + 4.0, y), egui::pos2(rect.right() - 4.0, y)],
        egui::Stroke::new(1.0, color),
    );
}
