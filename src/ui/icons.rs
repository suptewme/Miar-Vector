//! Векторные иконки, нарисованные через `epaint` (без картинок и шрифтов).
//!
//! Все функции рисуют в заданном `rect` (квадрате) и используют переданный
//! цвет/толщину линии. Так иконки масштабируются идеально и не зависят от
//! набора символов шрифта.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke};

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

/// Иконка «три вертикальные точки» (кнопка меню). Маленькие аккуратные
/// точки с плотным ровным шагом.
pub fn dots_vertical(painter: &egui::Painter, rect: Rect, color: Color32) {
    let s = rect.size().x;
    // Небольшой радиус + плотный шаг: точки — аккуратный столбик, не «жирняк».
    let r = s * 0.075;
    let gap = s * 0.20;
    let c = rect.center();
    for dy in [-gap, 0.0, gap] {
        painter.circle_filled(Pos2::new(c.x, c.y + dy), r, color);
    }
}

