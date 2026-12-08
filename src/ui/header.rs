//! Верхняя кастомная панель.
//!
//! Раскладка (слева направо):
//! ```text
//! [иконка] Miar Vector  v0.1.0      [🏠] Проекты  Плагины  [⚙]      [– □ ×]
//!  └─ логотип (drag) ──┘           └──────── центр ────────┘       └─ кнопки ─┘
//! ```
//!
//! * Левая группа (иконка + название + версия) — зона перетаскивания окна.
//! * Центр — вкладки меню: иконка домика (Главная), «Проекты», «Плагины»
//!   и шестерёнка, которая открывает меню из трёх полосок.
//! * Справа — кастомные кнопки окна (свернуть / развернуть / закрыть),
//!   в покое просто иконки, при наведении — светофорные кружки.

use eframe::egui::{self, Align, Layout, Sense};

use crate::app::{MenuTab, MiarVectorApp};
use crate::theme;
use crate::ui::menu_button::MenuButton;
use crate::ui::window_buttons::{WindowButton, window_button};
use crate::ui::icons;
/// Действие, которое шапка вернула обработчику в [`crate::app`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeaderAction {
    #[default]
    None,
    Close,
    Minimize,
    ToggleMaximize,
    SelectTab(MenuTab),
    ToggleOverflow,
}

/// Ширина зоны с иконкой домика.
const ICON_TAB_W: f32 = 30.0;
/// Ширина кнопки-шестерёнки.
const GEAR_BUTTON_W: f32 = 30.0;
/// Ширина выпадающего меню «⋯».
const MENU_WIDTH: f32 = 190.0;
/// Отступ между элементами шапки.
const GAP: f32 = 5.0;

// ---------------------------------------------------------------------------
// Точка входа
// ---------------------------------------------------------------------------

/// Рисует шапку и возвращает запрошенное действие.
pub fn show(ctx: &egui::Context, ui: &mut egui::Ui, app: &mut MiarVectorApp) -> HeaderAction {
    let mut action = HeaderAction::None;
    let full = ui.max_rect();
    let half = full.width() * 0.5;

    // Участки (не пересекаются, кроме границы).
    let combo_width = combo_width(ui, app.tab == MenuTab::Home);
    let left_zone = egui::Rect::from_min_size(full.left_top(), egui::vec2(half, full.height()));
    let center_x = full.center().x;
    let center_size = egui::vec2(combo_width, full.height());
    let center_zone = egui::Rect::from_center_size(full.center(), center_size);
    let right_start = (center_zone.right().max(center_x + combo_width * 0.5)).max(center_x);
    let right_zone =
        egui::Rect::from_min_max(egui::pos2(right_start, full.top()), full.right_bottom());

    // Пустые участки шапки — перетаскивание окна.
    // Левая свободная часть (после логотипа) и вся правая до кнопок.
    drag_zone(ctx, ui, left_zone, "header_drag_void_left");
    drag_zone(ctx, ui, right_zone, "header_drag_void_right");

    // ---------------------------------------------------------------- Левая
    ui.scope_builder(egui::UiBuilder::new().max_rect(left_zone), |ui| {
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            logo(ui);
            ui.add_space(GAP);
            brand(ui);
            ui.add_space(GAP);
            version(ui);
        });
    });

    // --------------------------------------------------------------- Центр
    ui.scope_builder(egui::UiBuilder::new().max_rect(center_zone), |ui| {
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            if icon_tab(ui, app.tab == MenuTab::Home) {
                action = HeaderAction::SelectTab(MenuTab::Home);
            }
            ui.add_space(GAP);
            if MenuButton::new("Проекты")
                .selected(app.tab == MenuTab::Projects)
                .show(ui)
            {
                action = HeaderAction::SelectTab(MenuTab::Projects);
            }
            ui.add_space(GAP);
            if MenuButton::new("Плагины")
                .selected(app.tab == MenuTab::Plugins)
                .show(ui)
            {
                action = HeaderAction::SelectTab(MenuTab::Plugins);
            }
            ui.add_space(GAP);
            if gear_button(ui, app.overflow_menu.open) {
                action = HeaderAction::ToggleOverflow;
            }
        });
    });

    // -------------------------------------------------------------- Правая
    ui.scope_builder(egui::UiBuilder::new().max_rect(right_zone), |ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            // right_to_left: первой кладём крестик — он окажется у правого края.
            if window_button(ui, WindowButton::Close) {
                action = HeaderAction::Close;
            }
            ui.add_space(2.0);
            if window_button(ui, WindowButton::Maximize) {
                action = HeaderAction::ToggleMaximize;
            }
            if window_button(ui, WindowButton::Minimize) {
                action = HeaderAction::Minimize;
            }
        });
    });

    // Выпадающее меню «⋯» (шестерёнка его открывает).
    if app.overflow_menu.open {
        // Позиционируем меню под правым краем центральной группы.
        let pos = egui::pos2(
            (center_zone.right() - MENU_WIDTH).max(full.left() + 8.0),
            full.bottom() + 4.0,
        );
        overflow_menu(ctx, pos, &mut action, &mut app.overflow_menu);
    }

    action
}

// ---------------------------------------------------------------------------
// Элементы шапки
// ---------------------------------------------------------------------------

/// Маленькая иконка-логотип приложения (стилизованная призма из квадратов).
fn logo(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    let r = 7.5;
    let blue = theme::ACCENT_BLUE;

    let top_pts = vec![
        c + egui::vec2(-r, r * 0.5),
        c + egui::vec2(0.0, -r),
        c + egui::vec2(r, r * 0.5),
        c + egui::vec2(0.0, r * 1.1),
    ];
    p.add(egui::Shape::convex_polygon(
        top_pts.clone(),
        blue,
        egui::Stroke::NONE,
    ));

    let bottom_pts = vec![
        top_pts[3],
        c + egui::vec2(0.0, r * 0.2),
        c + egui::vec2(-r, r * 0.5),
        top_pts[0],
    ];
    p.add(egui::Shape::convex_polygon(
        bottom_pts,
        blue.linear_multiply(0.6),
        egui::Stroke::NONE,
    ));

    // Светлая грань справа.
    let right_pts = vec![
        top_pts[2],
        top_pts[3],
        c + egui::vec2(0.0, r * 0.2),
    ];
    p.add(egui::Shape::convex_polygon(
        right_pts,
        blue.linear_multiply(0.8),
        egui::Stroke::NONE,
    ));
}

/// Название «Miar Vector» — при наведении плавно синеет.
fn brand(ui: &mut egui::Ui) {
    let galley =
        ui.painter()
            .layout_no_wrap("Miar Vector".to_owned(), theme::title_font(), theme::TEXT);
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::hover());
    let t = ui
        .ctx()
        .animate_bool_responsive(resp.id.with("brand_hover"), resp.hovered());
    let color = if t > 0.0 {
        lerp(theme::TEXT, theme::ACCENT_BLUE, t)
    } else {
        theme::TEXT
    };
    ui.painter().galley(rect.left_center(), galley, color);
}

/// Приглушённая версия «v0.1.0» рядом с названием.
fn version(ui: &mut egui::Ui) {
    let galley = ui.painter().layout_no_wrap(
        format!("v{}", theme::APP_VERSION),
        theme::version_font(),
        theme::TEXT_MUTED,
    );
    let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
    let color = theme::TEXT_MUTED.gamma_multiply(0.75);
    ui.painter().galley(rect.left_center(), galley, color);
}

/// Квадратная иконка-вкладка (домик). Возвращает `true` при клике.
fn icon_tab(ui: &mut egui::Ui, selected: bool) -> bool {
    let size = egui::vec2(ICON_TAB_W, 26.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let t = ui
        .ctx()
        .animate_bool_responsive(resp.id.with("icon_tab"), resp.hovered() || selected);

    if t > 0.0 {
        let radius = egui::CornerRadius::same(theme::TAB_RADIUS as u8);
        let bg = if selected {
            theme::TAB_ACTIVE_BG
        } else {
            theme::TAB_HOVER_BG
        };
        ui.painter()
            .rect_filled(rect, radius, bg.gamma_multiply(t));
        ui.painter().rect_stroke(
            rect,
            radius,
            egui::Stroke::new(1.0, theme::TAB_HOVER_BORDER.gamma_multiply(t)),
            egui::StrokeKind::Inside,
        );
    }

    let color = if t > 0.0 {
        lerp(theme::TEXT_MUTED, theme::ACCENT_BLUE, t)
    } else {
        theme::TEXT_MUTED
    };
    let icon_rect = egui::Rect::from_center_size(rect.center(), egui::vec2(19.0, 19.0));
    icons::home(ui.painter(), icon_rect, color);

    resp.clicked()
}

/// Кнопка-шестерёнка, открывающая меню «⋯». Возвращает `true` при клике.
fn gear_button(ui: &mut egui::Ui, open: bool) -> bool {
    let size = egui::vec2(GEAR_BUTTON_W, 26.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let t = ui
        .ctx()
        .animate_bool_responsive(resp.id.with("gear"), resp.hovered() || open);

    if t > 0.0 {
        let radius = egui::CornerRadius::same(theme::TAB_RADIUS as u8);
        let bg = if open {
            theme::TAB_ACTIVE_BG
        } else {
            theme::TAB_HOVER_BG
        };
        ui.painter()
            .rect_filled(rect, radius, bg.gamma_multiply(t));
        ui.painter().rect_stroke(
            rect,
            radius,
            egui::Stroke::new(1.0, theme::TAB_HOVER_BORDER.gamma_multiply(t)),
            egui::StrokeKind::Inside,
        );
    }

    let color = if t > 0.0 {
        lerp(theme::TEXT_MUTED, theme::ACCENT_BLUE, t)
    } else {
        theme::TEXT_MUTED
    };
    let icon_rect = egui::Rect::from_center_size(rect.center(), egui::vec2(17.0, 17.0));
    icons::gear(ui.painter(), icon_rect, color);

    resp.clicked()
}

/// Итоговая ширина центральной группы (для центрирования).
fn combo_width(ui: &egui::Ui, home_selected: bool) -> f32 {
    let _ = home_selected;
    let font = theme::ui_font();
    let w = |text: &str| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), font.clone(), theme::TEXT)
            .size()
            .x
            + theme::TAB_PAD.x * 2.0
    };
    ICON_TAB_W + GEAR_BUTTON_W + w("Проекты") + w("Плагины") + GAP * 3.0
}

// ---------------------------------------------------------------------------
// Меню «⋯»
// ---------------------------------------------------------------------------

/// Пункт выпадающего меню «⋯».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuItemAction {
    Settings,
    Shortcuts,
    About,
    Quit,
}

/// Рисует выпадающее меню «⋯» в позиции `pos` (левый верхний угол).
fn overflow_menu(
    ctx: &egui::Context,
    pos: egui::Pos2,
    action: &mut HeaderAction,
    state: &mut crate::app::OverflowMenuState,
) {
    let mut clicked_item: Option<MenuItemAction> = None;

    egui::Area::new(egui::Id::unique("overflow_menu_area"))
        .kind(egui::UiKind::Popup)
        .fixed_pos(pos)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let frame = egui::Frame::new()
                .fill(theme::HEADER_BG)
                .stroke(egui::Stroke::new(1.0, theme::TAB_HOVER_BORDER))
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(6, 6))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 4],
                    blur: 16,
                    spread: 0,
                    color: egui::Color32::from_black_alpha(28),
                });
            frame.show(ui, |ui| {
                ui.set_min_width(180.0);
                // Три горизонтальные полоски — заголовок меню.
                let (bar_rect, _) = ui.allocate_exact_size(egui::vec2(180.0, 20.0), Sense::hover());
                icons::hamburger(
                    ui.painter(),
                    egui::Rect::from_center_size(bar_rect.center(), egui::vec2(16.0, 16.0)),
                    theme::TEXT_MUTED,
                );
                ui.add_space(2.0);

                let items = [
                    ("Настройки", MenuItemAction::Settings),
                    ("Сочетания клавиш", MenuItemAction::Shortcuts),
                    ("О приложении", MenuItemAction::About),
                    ("Выход", MenuItemAction::Quit),
                ];
                for (label, item) in items {
                    if menu_item(ui, label) {
                        clicked_item = Some(item);
                    }
                }
            });
        });

    // Обработка закрытия: клик по пункту, клик вне меню или Esc.
    let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let click_anywhere = ctx.input(|i| i.pointer.any_click());
    let any_click_inside = ctx.input(|i| i.pointer.any_click());

    if let Some(item) = clicked_item {
        state.close();
        if item == MenuItemAction::Quit {
            *action = HeaderAction::Close;
        }
    } else if escape {
        state.close();
    } else if click_anywhere && !any_click_inside {
        state.close();
    }
}

/// Простой пункт меню (текст + плавный hover-фон). Возвращает `true` при клике.
fn menu_item(ui: &mut egui::Ui, label: &str) -> bool {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::ui_font(), theme::TEXT);
    let size = egui::vec2(ui.available_width(), galley.size().y + 10.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let t = ui
        .ctx()
        .animate_bool_responsive(resp.id.with("menu_item"), resp.hovered());
    if t > 0.0 {
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::same(5),
            theme::TAB_ACTIVE_BG.gamma_multiply(t),
        );
    }
    let text_pos = egui::pos2(rect.left() + 8.0, rect.center().y - galley.size().y * 0.5);
    let color = if t > 0.0 {
        lerp(theme::TEXT, theme::ACCENT_BLUE, t)
    } else {
        theme::TEXT
    };
    ui.painter().galley(text_pos, galley, color);
    resp.clicked()
}

// ---------------------------------------------------------------------------
// Вспомогательное
// ---------------------------------------------------------------------------

/// Область шапки, по которой можно перетаскивать окно.
fn drag_zone(ctx: &egui::Context, ui: &egui::Ui, rect: egui::Rect, id: &str) {
    let resp = ui.interact(rect, egui::Id::unique(id), Sense::click_and_drag());
    if resp.drag_started() {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    if resp.double_clicked() {
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    }
}

/// Линейная интерполяция цветов (0..1).
pub(crate) fn lerp(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let t = t.clamp(0.0, 1.0);
    let ca = a.to_array();
    let cb = b.to_array();
    let m = |i: usize| (ca[i] as f32 + (cb[i] as f32 - ca[i] as f32) * t) as u8;
    egui::Color32::from_rgba_unmultiplied(m(0), m(1), m(2), m(3))
}
