//! Цветные «светофорные» кнопки окна (macOS-подобные).
//!
//! В покое — просто иконки (крестик / полоска / квадрат) приглушённого
//! цвета. При наведении вокруг плавно появляется цветной кружок:
//! красный (закрыть), жёлтый (свернуть), зелёный (развернуть).

use eframe::egui::{self, Color32, Pos2, Rect, Stroke};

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
            WindowButton::Close => crate::theme::WIN_CLOSE,
            WindowButton::Minimize => crate::theme::WIN_MINIMIZE,
            WindowButton::Maximize => crate::theme::WIN_MAXIMIZE,
        }
    }

    /// id-строка для анимации (разные кнопки не делят прогресс).
    fn key(self) -> &'static str {
        match self {
            WindowButton::Close => "close",
            WindowButton::Minimize => "minimize",
            WindowButton::Maximize => "maximize",
        }
    }
}

/// Рисует одну кнопку окна и возвращает `true`, если кликнули.
pub fn window_button(ui: &mut egui::Ui, which: WindowButton) -> bool {
    let size = egui::vec2(32.0, crate::theme::HEADER_HEIGHT - 8.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let id = response.id.with(which.key());
    let hover = ui.ctx().animate_bool_responsive(id, response.hovered());

    let painter = ui.painter();
    let center = rect.center();
    // Иконка плавно меняет цвет: приглушённый -> белый (на цветном кружке).
    let icon_color = lerp(crate::theme::TEXT_MUTED, Color32::WHITE, hover);

    // Кружок.
    if hover > 0.0 {
        let r = 8.0;
        let c = which.hover_color().gamma_multiply(hover);
        painter.circle_filled(center, r, c);
    }

    let stroke = Stroke::new(1.5, icon_color);
    let half = 3.5;
    match which {
        WindowButton::Close => {
            let d = egui::vec2(half, half);
            painter.line_segment([center - d, center + d], stroke);
            painter.line_segment(
                [center + egui::vec2(d.x, -d.y), center + egui::vec2(-d.x, d.y)],
                stroke,
            );
        }
        WindowButton::Minimize => {
            painter.line_segment(
                [Pos2::new(center.x - half, center.y), Pos2::new(center.x + half, center.y)],
                stroke,
            );
        }
        WindowButton::Maximize => {
            let r = Rect::from_center_size(center, egui::vec2(half * 2.0, half * 2.0));
            painter.rect_stroke(r, 1.0, stroke, egui::StrokeKind::Inside);
        }
    }

    response.clicked()
}

/// Линейная интерполяция цветов (0..1).
fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let ca = a.to_array();
    let cb = b.to_array();
    let m = |i: usize| (ca[i] as f32 + (cb[i] as f32 - ca[i] as f32) * t) as u8;
    Color32::from_rgba_unmultiplied(m(0), m(1), m(2), m(3))
}
