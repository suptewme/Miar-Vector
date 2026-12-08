//! Общие элементы рисования: крупные «таблетки»-кнопки для диалогов.

use eframe::egui::{self, Align2, Sense};

use crate::theme::{self, Theme};

/// Крупная кнопка-«таблетка» для диалогов.
///
/// * в покое — спокойный фон; при наведении подсвечивается;
/// * при нажатии — фон чуть темнее, текст синий, обводки нет.
///
/// `primary` — акцентная кнопка (синий текст в покое).
pub fn pill_button(ui: &mut egui::Ui, t: &Theme, label: &str, height: f32, primary: bool) -> egui::Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::ui_font(), t.text);
    let pad = egui::vec2(20.0, 0.0);
    let size = egui::vec2(galley.size().x + pad.x * 2.0, height);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());

    let hover = ui
        .ctx()
        .animate_bool_responsive(resp.id.with("pill_hover"), resp.hovered());
    let pressed = resp.is_pointer_button_down_on();

    let fill = if pressed {
        t.active_bg
    } else if hover > 0.0 {
        theme::lerp(t.panel_bg, t.hover_bg, hover)
    } else {
        t.panel_bg
    };

    let radius = egui::CornerRadius::same((height * 0.5) as u8);
    ui.painter().rect_filled(rect, radius, fill);

    let color = if pressed {
        t.accent
    } else if primary {
        theme::lerp(t.accent, t.text, hover * 0.5)
    } else {
        theme::lerp(t.text, t.accent, hover)
    };

    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        theme::ui_font(),
        color,
    );

    resp
}
