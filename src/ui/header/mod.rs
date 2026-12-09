//! Верхняя кастомная панель.
//!
//! Раскладка:
//! ```text
//! [M] Miar Vector  v0.1.0          [🏠] Проекты  Плагины  [⚙]              [– ◻ ×]
//!  └ клик по названию = светлая/тёмная тема ┘        └ навигация ┘        └ окно ┘
//! ```
//!
//! * Логотип (слева) + название + версия. Клик по названию переключает тему.
//!   Вертикально всё выровнено по центру шапки.
//! * Центр — вкладки: домик, «Проекты», «Плагины» + шестерёнка,
//!   которая открывает выпадающее меню.
//! * Справа — кастомные кнопки окна (свернуть / развернуть / закрыть).

mod brand;
mod nav;
mod overflow;

use eframe::egui::{self, Align, Layout};

use crate::app::{MenuTab, MiarVectorApp};
use crate::app_dialogs::Dialog;
use crate::theme;
use crate::ui::window_buttons::{window_button, WindowButton};

/// Действие, которое шапка возвращает в [`crate::app`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeaderAction {
    #[default]
    None,
    Close,
    Minimize,
    ToggleMaximize,
    SelectTab(MenuTab),
    ToggleTheme,
    ToggleOverflow,
    OpenDialog(Dialog),
}

/// Пункт выпадающего меню шестерёнки (в порядке показа).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuItem {
    Settings,
    ImportProject,
    Quit,
    Help,
    Support,
    About,
}

/// Рисует шапку и возвращает запрошенное действие.
pub fn show(ctx: &egui::Context, ui: &mut egui::Ui, app: &mut MiarVectorApp) -> HeaderAction {
    let mut action = HeaderAction::None;
    let t = theme::current(ctx);
    let full = ui.max_rect();

    // Зона перетаскивания окна под всеми виджетами.
    drag_zone(ctx, ui, full);

    // Высота «полосы» контента — по ней центрируем все три группы.
    let band_h = 40.0;

    // ---------------------------------------------------------------- центр
    let nav_w = nav::width(ui, &t);
    let center_zone = egui::Rect::from_center_size(full.center(), egui::vec2(nav_w, band_h));
    let mut dots_rect = egui::Rect::NOTHING;
    ui.scope_builder(egui::UiBuilder::new().max_rect(center_zone), |ui| {
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            if let Some(tab) = nav::show(ui, &t, app.tab) {
                action = HeaderAction::SelectTab(tab);
            }
            // Кнопка-меню — запоминаем её точный прямоугольник, чтобы меню
            // встало ровно по её центральной вертикальной оси.
            let before = ui.cursor().left();
            if nav::gear::button(ui, &t, app.overflow_menu.open) {
                action = HeaderAction::ToggleOverflow;
            }
            let after = ui.cursor().left();
            dots_rect = egui::Rect::from_min_max(
                egui::pos2(before, center_zone.top()),
                egui::pos2(after, center_zone.bottom()),
            );
        });
    });

    // --------------------------------------------------------------- слева
    // Слева: название + версия. Рисуем по центру шапки явно — так выравнивание
    // гарантировано одинаковое с навигацией.
    if brand::show_at(ui, &t, full) {
        action = HeaderAction::ToggleTheme;
    }

    // -------------------------------------------------------------- справа
    let right_area = egui::Rect::from_min_max(
        egui::pos2(center_zone.right() + 16.0, full.center().y - band_h * 0.5),
        egui::pos2(full.right(), full.center().y + band_h * 0.5),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(right_area), |ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if window_button(ui, &t, WindowButton::Close) {
                action = HeaderAction::Close;
            }
            if window_button(ui, &t, WindowButton::Maximize) {
                action = HeaderAction::ToggleMaximize;
            }
            if window_button(ui, &t, WindowButton::Minimize) {
                action = HeaderAction::Minimize;
            }
        });
    });

    // ----------------------------------------------------------- выпадашка
    // Без анимации: меню либо есть, либо нет.
    if app.overflow_menu.open {
        // Под кнопкой-меню: центральная вертикальная ось меню совпадает
        // с осью кнопки-«три точки» (берём её реальный прямоугольник).
        let axis = if dots_rect.is_finite() && dots_rect.width() > 0.0 {
            dots_rect.center().x
        } else {
            full.center().x
        };
        let pos = egui::pos2(
            overflow::centered_left_x(ctx, axis).max(full.left() + 8.0),
            full.bottom() + 6.0,
        );

        let clicked = overflow::show(ctx, pos);

        // Реагируем только если меню «открыто» (клики по пунктам).
        if let Some(item) = clicked {
            app.overflow_menu.close();
            action = match item {
                MenuItem::Quit => HeaderAction::Close,
                MenuItem::Settings => HeaderAction::OpenDialog(Dialog::Settings),
                MenuItem::ImportProject => HeaderAction::OpenDialog(Dialog::ImportProject),
                MenuItem::Help | MenuItem::About => HeaderAction::OpenDialog(Dialog::About),
                MenuItem::Support => HeaderAction::OpenDialog(Dialog::Support),
            };
        }

        // Клик вне меню (и не по самой кнопке — она закрывает себя сама) /
        // Escape — закрыть.
        if app.overflow_menu.open {
            let clicked_out = ctx.input(|i| i.pointer.any_click())
                && !overflow::contains(ctx, pos, ctx.pointer_latest_pos());
            if clicked_out || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                app.overflow_menu.close();
            }
        }
    }

    action
}

/// Пустая полоса шапки — перетаскивание окна (двойной клик = развернуть).
fn drag_zone(ctx: &egui::Context, ui: &egui::Ui, rect: egui::Rect) {
    let resp = ui.interact(
        rect,
        egui::Id::NULL.with("header_drag"),
        egui::Sense::click_and_drag(),
    );
    if resp.drag_started() {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    if resp.double_clicked() {
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    }
}
