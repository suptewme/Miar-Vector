//! Выпадающее меню шестерёнки.
//!
//! Ширина — по самому длинному тексту (не растянуто на пол-экрана).
//! Высота — по содержимому.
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
//! <имя проекта>          (крупно, статично)
//! Об название проекта
//! Поддержка
//! Поддержать
//! ```

use eframe::egui::{self, Align2, Sense};

use super::MenuItem;
use crate::theme::{self, Theme};

/// Рисует меню. Возвращает выбранный пункт, если по нему кликнули.
const ROW_H: f32 = 34.0;
const PAD: f32 = 8.0;
const TEXT_PAD: f32 = 12.0;

/// Ширина меню по самому длинному тексту + поля.
pub fn width(ctx: &egui::Context) -> f32 {
    let t = theme::current(ctx);
    let font = theme::ui_font();
    let longest = [
        "Новый проект",
        "Импорт проекта",
        "Об название проекта",
        "Настройки",
        "Поддержка",
        "Поддержать",
        "Справка",
        "Выйти",
    ]
    .iter()
    .map(|s| {
        ctx.fonts_mut(|f| f.layout_no_wrap((*s).to_owned(), font.clone(), t.text))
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
    // 4 пункта + 2 разделителя + 1 заголовок проекта + 3 пункта.
    ROW_H * 4.0 + 14.0 + ROW_H + 14.0 + ROW_H + 4.0 + 3.0 * ROW_H + 12.0
}

/// Рисует меню. Возвращает выбранный пункт, если по нему кликнули.
pub fn show(ctx: &egui::Context, pos: egui::Pos2, project: &str) -> Option<MenuItem> {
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
                    ("Новый проект", MenuItem::NewProject),
                    ("Импорт проекта", MenuItem::ImportProject),
                    ("Выйти", MenuItem::Quit),
                ] {
                    if row(ui, &t, label, false) {
                        picked = Some(item);
                    }
                }

                separator(ui, &t);

                if row(ui, &t, "Справка", false) {
                    picked = Some(MenuItem::Help);
                }

                separator(ui, &t);

                // Секция проекта: заголовок не кликается.
                project_header(ui, &t, project);
                for (label, item) in [
                    ("Об название проекта", MenuItem::About),
                    ("Поддержка", MenuItem::Support),
                    ("Поддержать", MenuItem::Support),
                ] {
                    if row(ui, &t, label, false) {
                        picked = Some(item);
                    }
                }
            });
        });

    picked
}

/// Обычная строка-пункт. `true`, если нажали.
fn row(ui: &mut egui::Ui, t: &Theme, label: &str, bold: bool) -> bool {
    let font = if bold { theme::heading_font() } else { theme::ui_font() };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, t.text);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), ROW_H), Sense::click());

    let hover = ui
        .ctx()
        .animate_bool_responsive(resp.id.with(("row", label)), resp.hovered());
    if hover > 0.0 {
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::same(7),
            t.hover_bg.gamma_multiply(hover),
        );
    }
    ui.painter().galley(
        egui::pos2(rect.left() + TEXT_PAD, rect.center().y - galley.size().y * 0.5),
        galley,
        theme::lerp(t.text, t.accent, hover),
    );
    resp.clicked()
}

/// Крупный заголовок — имя проекта (не кликается).
fn project_header(ui: &mut egui::Ui, t: &Theme, project: &str) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), ROW_H + 4.0), Sense::hover());
    ui.painter().text(
        egui::pos2(rect.left() + TEXT_PAD, rect.center().y),
        Align2::LEFT_CENTER,
        project,
        theme::heading_font(),
        t.text,
    );
}

/// Горизонтальный разделитель с вертикальными полями.
fn separator(ui: &mut egui::Ui, t: &Theme) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 13.0), Sense::hover());
    let y = rect.center().y;
    ui.painter().line_segment(
        [egui::pos2(rect.left() + 4.0, y), egui::pos2(rect.right() - 4.0, y)],
        egui::Stroke::new(1.0, t.border),
    );
}
