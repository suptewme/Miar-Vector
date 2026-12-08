//! Цветные «светофорные» кнопки окна (macOS-подобные).
//!
//! В покое — просто иконки (крестик / полоска / квадрат) приглушённого
//! цвета. При наведении вокруг плавно появляется цветной кружок:
//! красный (закрыть), жёлтый (свернуть), зелёный (развернуть).
//! Кнопки крупные.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke};

use crate::theme::{self, Theme};

/// Какая из трёх кнопок окна.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowButton {
    Close,
    Minimize,
    Maximize,
}

impl WindowButton {
    /// Цвет кружка при наведении.
    fn hover_color(self) -> Color32 {
        match self {
            WindowButton::Close => theme::WIN_CLOSE,
            WindowButton::Minimize => theme::WIN_MINIMIZE,
            WindowButton::Maximize => theme::WIN_MAXIMIZE,
        }
    }

    /// id-строка для анимации.
    fn key(self) -> &'static str {
        match self {
            WindowButton::Close => "close",
            WindowButton::Minimize => "minimize",
            WindowButton::Maximize => "maximize",
        }
    }
}

/// Размер кнопки окна (ширина, высота).
pub const BUTTON_SIZE: egui::Vec2 = egui::Vec2::new(52.0, 40.0);
/// Радиус цветного кружка.
const CIRCLE_R: f32 = 13.0;
/// Полуразмер иконки внутри.
const ICON_HALF: f32 = 5.5;

/// Рисует одну кнопку окна и возвращает `true`, если кликнули.
pub fn window_button(ui: &mut egui::Ui, t: &Theme, which: WindowButton) -> bool {
    let (rect, response) = ui.allocate_exact_size(BUTTON_SIZE, egui::Sense::click());
    let id = response.id.with(which.key());
    let hover = ui.ctx().animate_bool_responsive(id, response.hovered());

    let painter = ui.painter();
    let center = rect.center();

    // Кружок плавно появляется.
    if hover > 0.0 {
        painter.circle_filled(center, CIRCLE_R, which.hover_color().gamma_multiply(hover));
    }

    // Иконка: приглушённая -> белая на цветном кружке.
    let icon_color = theme::lerp(t.text_muted, Color32::WHITE, hover);
    let stroke = Stroke::new(1.8, icon_color);

    match which {
        WindowButton::Close => {
            let d = egui::vec2(ICON_HALF, ICON_HALF);
            painter.line_segment([center - d, center + d], stroke);
            painter.line_segment(
                [center + egui::vec2(d.x, -d.y), center + egui::vec2(-d.x, d.y)],
                stroke,
            );
        }
        WindowButton::Minimize => {
            painter.line_segment(
                [
                    Pos2::new(center.x - ICON_HALF, center.y),
                    Pos2::new(center.x + ICON_HALF, center.y),
                ],
                stroke,
            );
        }
        WindowButton::Maximize => {
            let r = Rect::from_center_size(center, egui::vec2(ICON_HALF * 2.0, ICON_HALF * 2.0));
            painter.rect_stroke(r, 1.5, stroke, egui::StrokeKind::Inside);
        }
    }

    response.clicked()
}
