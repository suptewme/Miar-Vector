//! Центральная навигация: домик, «Проекты», «Плагины» + кнопка-меню.

use eframe::egui::{self, Sense};

use crate::app::MenuTab;
use crate::theme::{self, Theme};
use crate::ui::icons;
use crate::ui::menu_button::MenuButton;

/// Ширина иконки-домика.
const HOME_W: f32 = 46.0;
/// Ширина кнопки-меню (три точки).
const MENU_W: f32 = 46.0;

/// Рисует вкладки, возвращает выбранную (если нажали).
pub fn show(ui: &mut egui::Ui, t: &Theme, current: MenuTab) -> Option<MenuTab> {
    let mut picked = None;

    if home(ui, t, current == MenuTab::Home) {
        picked = Some(MenuTab::Home);
    }
    ui.add_space(theme::GAP);
    if MenuButton::new("Проекты")
        .selected(current == MenuTab::Projects)
        .show(ui, t)
    {
        picked = Some(MenuTab::Projects);
    }
    ui.add_space(theme::GAP);
    if MenuButton::new("Плагины")
        .selected(current == MenuTab::Plugins)
        .show(ui, t)
    {
        picked = Some(MenuTab::Plugins);
    }
    picked
}

/// Ширина всей группы (домик + 2 вкладки + кнопка-меню + отступы).
pub fn width(ui: &egui::Ui, t: &Theme) -> f32 {
    let font = theme::ui_font();
    let w = |text: &str| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), font.clone(), t.text)
            .size()
            .x
            + theme::TAB_PAD.x * 2.0
    };
    HOME_W + MENU_W + w("Проекты") + w("Плагины") + theme::GAP * 3.0
}

/// Вкладка-домик.
fn home(ui: &mut egui::Ui, t: &Theme, selected: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(HOME_W, 40.0), Sense::click());
    let badge = ui
        .ctx()
        .animate_bool_responsive(resp.id.with("home"), resp.hovered() || selected);

    if badge > 0.0 {
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::same(theme::TAB_RADIUS as u8),
            t.hover_bg.gamma_multiply(badge),
        );
    }
    let color = theme::lerp(t.text_muted, t.accent, badge);
    let icon = egui::Rect::from_center_size(rect.center(), egui::vec2(24.0, 24.0));
    icons::home(ui.painter(), icon, color);
    resp.clicked()
}

/// Кнопка-меню (три вертикальные точки), открывает выпадающее меню.
pub mod dots {
    use eframe::egui::{self, Sense};

    use super::MENU_W;
    use crate::theme::{self, Theme};
    use crate::ui::icons;

    /// Кнопка «⋮». `open` — меню открыто (подсветка держится).
    pub fn button(ui: &mut egui::Ui, t: &Theme, open: bool) -> bool {
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(MENU_W, 40.0), Sense::click());
        let badge = ui
            .ctx()
            .animate_bool_responsive(resp.id.with("dots"), resp.hovered() || open);
        if badge > 0.0 {
            ui.painter().rect_filled(
                rect,
                egui::CornerRadius::same(theme::TAB_RADIUS as u8),
                t.hover_bg.gamma_multiply(badge),
            );
        }
        let color = theme::lerp(t.text_muted, t.accent, badge);
        let icon = egui::Rect::from_center_size(rect.center(), egui::vec2(22.0, 22.0));
        icons::dots_vertical(ui.painter(), icon, color);
        resp.clicked()
    }
}

/// Шапка вызывает `nav::gear::button`.
pub mod gear {
    pub use super::dots::button;
}
