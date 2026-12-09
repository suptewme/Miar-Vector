//! Текстовая «вкладка» меню: только текст, при наведении плавно
//! появляется скруглённый фон (без обводки), текст становится синим.
//!
//! Поведение:
//! * покой — прозрачный фон, обычный текст;
//! * наведение — светлый фон + синий текст (быстро, без обводки);
//! * нажатие — фон держится, текст синий, кнопка чуть «ужимается».

use eframe::egui::{self, Align2};

use crate::theme::{self, Theme};

/// Параметры вкладки.
pub struct MenuButton<'a> {
    /// Текст (подпись вкладки).
    pub label: &'a str,
    /// Закреплена ли вкладка активной.
    pub selected: bool,
}

impl<'a> MenuButton<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            selected: false,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Рисует вкладку и возвращает `true`, если её нажали.
    pub fn show(self, ui: &mut egui::Ui, t: &Theme) -> bool {
        let padding = theme::TAB_PAD;
        let font = theme::ui_font();

        let galley = ui
            .painter()
            .layout_no_wrap(self.label.to_owned(), font, t.text);
        let size = galley.size() + padding * 2.0;
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());

        let pressed = response.is_pointer_button_down_on();
        let target = response.hovered() || self.selected || pressed;
        let hover = ui
            .ctx()
            .animate_bool_with_time(response.id.with("hover"), target, theme::HOVER_TIME);

        let radius = egui::CornerRadius::same(theme::TAB_RADIUS as u8);
        let painter = ui.painter();

        if hover > 0.0 {
            painter.rect_filled(rect, radius, t.hover_bg.gamma_multiply(hover));
        }

        // Текст синеет при наведении и нажатии (в т.ч. активная вкладка).
        let text_color = if pressed || self.selected {
            t.accent
        } else {
            theme::lerp(t.text, t.accent, hover)
        };
        // При нажатии чуть уменьшаем текст — «нажимается».
        let scale = if pressed { 0.97 } else { 1.0 };
        let pos = rect.center() - galley.size() * scale * 0.5;
        painter.galley(pos, galley, text_color);
        let _ = Align2::CENTER_CENTER;

        response.clicked()
    }
}
