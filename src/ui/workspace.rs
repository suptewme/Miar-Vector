//! Центральная область — пока заглушка.
//!
//! Здесь будет канвас редактора (vello). Пока показываем только спокойный
//! фон и подсказку, чтобы сразу было видно, что окно живое.

use eframe::egui::{self, Align2, FontId};

use crate::theme;

pub fn show(ui: &mut egui::Ui) {
    let rect = ui.max_rect();
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, theme::BG);

    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        "Miar Vector — рабочий стол",
        FontId::proportional(15.0),
        theme::TEXT_MUTED,
    );
    painter.text(
        rect.center() + egui::vec2(0.0, 22.0),
        Align2::CENTER_CENTER,
        format!("v{}", theme::APP_VERSION),
        FontId::proportional(11.0),
        theme::TEXT_MUTED.gamma_multiply(0.6),
    );
}
