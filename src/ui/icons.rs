//! Векторные иконки, нарисованные через `epaint` (без картинок и шрифтов).
//!
//! Все функции рисуют в заданном `rect` (квадрате) и используют переданный
//! цвет/толщину линии. Так иконки масштабируются идеально и не зависят от
//! набора символов шрифта.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

/// Толщина линии иконок по умолчанию.
pub const ICON_STROKE: f32 = 1.6;

/// Иконка «дом» (пункт главной страницы).
pub fn home(painter: &egui::Painter, rect: Rect, color: Color32) {
    let s = rect.size().x;
    let stroke = Stroke::new(ICON_STROKE, color);
    let pad = s * 0.14;

    // Очертания крыши-пятиугольника + домик.
    let left = rect.left() + pad;
    let right = rect.right() - pad;
    let bottom = rect.bottom() - pad;
    let roof_y = rect.top() + s * 0.42;

    let left_wall_top = Pos2::new(left, roof_y);
    let right_wall_top = Pos2::new(right, roof_y);
    let apex = Pos2::new(rect.center().x, rect.top() + pad);
    let left_bottom = Pos2::new(left, bottom);
    let right_bottom = Pos2::new(right, bottom);

    painter.add(egui::Shape::closed_line(
        vec![
            left_wall_top,
            apex,
            right_wall_top,
            right_bottom,
            left_bottom,
        ],
        stroke,
    ));

    // Дверь.
    let door_w = s * 0.2;
    let door_h = s * 0.28;
    let door = Rect::from_min_max(
        Pos2::new(rect.center().x - door_w * 0.5, bottom - door_h),
        Pos2::new(rect.center().x + door_w * 0.5, bottom),
    );
    painter.line_segment([door.left_top(), door.left_bottom()], stroke);
    painter.line_segment([door.right_top(), door.right_bottom()], stroke);
    painter.line_segment([door.left_top(), door.right_top()], stroke);
}

/// Иконка «3 горизонтальные полоски» (меню «…»).
pub fn hamburger(painter: &egui::Painter, rect: Rect, color: Color32) {
    let s = rect.size().x;
    let stroke = Stroke::new(ICON_STROKE, color);
    let left = rect.left() + s * 0.18;
    let right = rect.right() - s * 0.18;
    let cy = rect.center().y;
    let gap = s * 0.21;
    for dy in [-gap, 0.0, gap] {
        painter.line_segment([Pos2::new(left, cy + dy), Pos2::new(right, cy + dy)], stroke);
    }
}

/// Иконка шестерёнки (открывает меню «⋯»).
pub fn gear(painter: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = rect.size().x * 0.40;
    let stroke = Stroke::new(ICON_STROKE, color);

    // Тело шестерёнки — круг.
    painter.circle_stroke(c, r * 0.62, stroke);

    // Зубцы — короткие радиальные штрихи.
    let teeth = 8;
    let r_in = r * 0.78;
    let r_out = r * 1.02;
    for i in 0..teeth {
        let a = std::f32::consts::TAU * (i as f32) / (teeth as f32);
        let (dir, out) = (Vec2::angled(a), Vec2::angled(a) * r_out);
        painter.line_segment([c + dir * r_in, c + out], stroke);
    }
}
