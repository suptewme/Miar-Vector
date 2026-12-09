//! Центральная навигация: домик, «Проекты», «Плагины» + кнопка-меню.
//!
//! Анимаций нет — фон и цвет меняются мгновенно при наведении/нажатии.

use eframe::egui::{self, Sense};

use crate::app::MenuTab;
use crate::theme::{self, Theme};
use crate::ui::icons;
use crate::ui::menu_button::MenuButton;

/// Высота кнопок навигации.
const NAV_H: f32 = 44.0;
/// Ширина иконки-домика.
const HOME_W: f32 = 48.0;
/// Ширина кнопки-меню (три точки).
const DOTS_W: f32 = 48.0;
/// Небольшой отступ между вкладками (плотно).
const TAB_GAP: f32 = 2.0;
/// Размер иконки «три точки».
const DOTS_ICON: f32 = 22.0;

/// Рисует вкладки, возвращает выбранную (если нажали).
pub fn show(ui: &mut egui::Ui, t: &Theme, current: MenuTab) -> Option<MenuTab> {
    let mut picked = None;

    if home(ui, t, current == MenuTab::Home) {
        picked = Some(MenuTab::Home);
    }
    ui.add_space(TAB_GAP);
    if MenuButton::new("Проекты")
        .selected(current == MenuTab::Projects)
        .show(ui, t)
    {
        picked = Some(MenuTab::Projects);
    }
    ui.add_space(TAB_GAP);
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
    HOME_W + DOTS_W + w("Проекты") + w("Плагины") + TAB_GAP * 4.0
}

/// Вкладка-домик. Иконка синеет при наведении и нажатии.
fn home(ui: &mut egui::Ui, t: &Theme, selected: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(HOME_W, NAV_H), Sense::click());
    let pressed = resp.is_pointer_button_down_on();
    let badge = theme::hover(resp.hovered() || selected || pressed);

    if badge > 0.0 {
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::same(theme::TAB_RADIUS as u8),
            t.hover_bg,
        );
    }
    let color = if pressed || selected {
        t.accent
    } else {
        theme::lerp(t.text_muted, t.accent, badge)
    };
    let icon = egui::Rect::from_center_size(rect.center(), egui::vec2(24.0, 24.0));
    icons::home(ui.painter(), icon, color);
    resp.clicked()
}

/// Кнопка-меню (три вертикальные точки), открывает выпадающее меню.
pub mod dots {
    use eframe::egui::{self, Sense};

    use super::{DOTS_ICON, DOTS_W, NAV_H};
    use crate::theme::{self, Theme};
    use crate::ui::icons;

    /// Кнопка «⋮». `open` — меню открыто (подсветка держится).
    pub fn button(ui: &mut egui::Ui, t: &Theme, open: bool) -> bool {
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(DOTS_W, NAV_H), Sense::click());
        let pressed = resp.is_pointer_button_down_on();
        let badge = theme::hover(resp.hovered() || open || pressed);
        if badge > 0.0 {
            ui.painter().rect_filled(
                rect,
                egui::CornerRadius::same(theme::TAB_RADIUS as u8),
                t.hover_bg,
            );
        }
        // Точки синеют при наведении/открытии/нажатии.
        let color = if pressed || open {
            t.accent
        } else {
            theme::lerp(t.text_muted, t.accent, badge)
        };
        let icon = egui::Rect::from_center_size(rect.center(), egui::vec2(DOTS_ICON, DOTS_ICON));
        icons::dots_vertical(ui.painter(), icon, color);
        resp.clicked()
    }
}

/// Шапка вызывает `nav::gear::button`.
pub mod gear {
    pub use super::dots::button;
}
