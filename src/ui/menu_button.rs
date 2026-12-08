//! Текстовая «вкладка» меню: только текст, при наведении плавно
//! появляется белый скруглённый фон, при нажатии он чуть насыщеннее.
//!
//! Поведение:
//! * покой — прозрачный фон, тёмный текст;
//! * наведение — белый фон (плавно 180 мс), текст становится синим;
//! * нажатие/удержание — фон ещё чуть заметнее.

use eframe::egui;

/// Параметры вкладки.
pub struct MenuButton<'a> {
    /// Текст (подпись вкладки).
    pub label: &'a str,
    /// Закреплена ли вкладка активной (тогда фон держится).
    pub selected: bool,
    /// Если `false`, кнопка не кликабельна (для отладочных состояний).
    pub enabled: bool,
}

impl<'a> MenuButton<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            selected: false,
            enabled: true,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Рисует вкладку и возвращает `true`, если её нажали.
    pub fn show(self, ui: &mut egui::Ui) -> bool {
        let padding = crate::theme::TAB_PAD;
        let font = crate::theme::ui_font();

        // Размер: текст + поля.
        let galley = ui.painter().layout_no_wrap(
            self.label.to_owned(),
            font.clone(),
            crate::theme::TEXT,
        );
        let size = galley.size() + padding * 2.0;
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        let id = response.id;

        // Прогресс hover 0..1 с плавностью.
        let target = response.hovered() || self.selected;
        let hover = ui
            .ctx()
            .animate_bool_responsive(id.with("hover"), target);

        let radius = egui::CornerRadius::same(crate::theme::TAB_RADIUS as u8);
        let painter = ui.painter();

        if hover > 0.0 {
            let base = if self.selected || response.is_pointer_button_down_on() {
                crate::theme::TAB_ACTIVE_BG
            } else {
                crate::theme::TAB_HOVER_BG
            };
            let bg = base.gamma_multiply(hover);
            painter.rect_filled(rect, radius, bg);

            // Тонкая обводка, чтобы белый фон читался на шапке.
            if hover > 0.15 {
                let border = crate::theme::TAB_HOVER_BORDER.gamma_multiply(hover);
                painter.rect_stroke(
                    rect,
                    radius,
                    egui::Stroke::new(1.0, border),
                    egui::StrokeKind::Inside,
                );
            }
        }

        // Цвет текста: синий при наведении/выделении, иначе обычный.
        let text_color = if hover > 0.0 {
            lerp_color(crate::theme::TEXT, crate::theme::ACCENT_BLUE, hover)
        } else {
            crate::theme::TEXT
        };

        // Центрируем текст.
        let text_pos = rect.center() - galley.size() * 0.5;
        painter.galley(text_pos, galley, text_color);

        if self.enabled {
            response.clicked()
        } else {
            false
        }
    }
}

/// Линейная интерполяция между двумя цветами (0..1).
fn lerp_color(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let t = t.clamp(0.0, 1.0);
    let ca = a.to_array();
    let cb = b.to_array();
    let mix = |i: usize| (ca[i] as f32 + (cb[i] as f32 - ca[i] as f32) * t) as u8;
    egui::Color32::from_rgba_unmultiplied(mix(0), mix(1), mix(2), mix(3))
}
