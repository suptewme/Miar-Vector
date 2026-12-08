//! Центральная область — пока заглушка.
//!
//! Здесь будет канвас редактора (vello). Пока показываем спокойный фон
//! и подсказку, чтобы сразу было видно, что окно живое.

use eframe::egui::{self, Align2};

use crate::theme;

pub fn show(ui: &mut egui::Ui) {
    let t = theme::current(ui.ctx());
    let rect = ui.max_rect();
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, t.bg);

    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        "Miar Vector — рабочий стол",
        theme::ui_font(),
        t.text_muted,
    );
    painter.text(
        rect.center() + egui::vec2(0.0, 24.0),
        Align2::CENTER_CENTER,
        format!("v{}", theme::APP_VERSION),
        theme::caption_font(),
        t.text_muted.gamma_multiply(0.6),
    );
}
