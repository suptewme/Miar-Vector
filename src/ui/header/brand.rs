//! Логотип, название (клик — тема), версия.
//!
//! Рисуем явно по центру шапки (а не через раскладку), чтобы название и
//! версия гарантированно были на одной вертикали с вкладками навигации.

use eframe::egui::{Pos2, Rect, Sense};

use crate::theme::{self, Theme};

/// Рисует название + версию, выровненные по вертикальному центру шапки.
/// Возвращает `true`, если кликнули по названию (переключить тему).
pub fn show_at(ui: &mut egui::Ui, t: &Theme, full: Rect) -> bool {
    let painter = ui.painter();

    // Название.
    let title = painter.layout_no_wrap("Miar Vector".to_owned(), theme::title_font(), t.text);

    let resp = ui.interact(
        Rect::from_min_max(
            egui::pos2(full.left() + theme::PAD_X, full.top()),
            egui::pos2(full.left() + theme::PAD_X + title.size().x, full.bottom()),
        ),
        egui::Id::NULL.with("brand_title"),
        Sense::click(),
    );
    let hover = theme::hover(resp.hovered());
    let color = theme::lerp(t.text, t.accent, hover);
    painter.galley(
        Pos2::new(
            full.left() + theme::PAD_X,
            full.center().y - title.size().y * 0.5,
        ),
        title.clone(),
        color,
    );

    resp.clicked()
}
