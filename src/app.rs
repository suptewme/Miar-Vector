//! Корень приложения: состояние верхнего уровня + кадр.
//!
//! [`MiarVectorApp`] держит долгоживущее состояние (вкладка меню, имя проекта)
//! и в каждом кадре собирает всю сцену через [`crate::ui::header::show`] и
//! [`crate::ui::workspace::show`].
//!
//! Примечание по API: в eframe 0.38 реализуется метод `App::ui(&mut self,
//! ui, frame)`; `ui` — корневой `Ui` на всё окно, а панели (`Panel`,
//! `CentralPanel`) вставляются в него.

use eframe::egui;

use crate::app_dialogs::{self as dialogs, Dialog};
use crate::ui;
use crate::ui::header::HeaderAction;

/// Вкладки верхнего меню (домой / Проекты / Плагины).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuTab {
    /// Главная (иконка домика).
    Home,
    /// Список проектов.
    Projects,
    /// Менеджер плагинов.
    Plugins,
}

/// Состояние выпадающего меню (шестерёнка).
#[derive(Clone, Copy, Debug, Default)]
pub struct OverflowMenuState {
    /// Открыто ли меню (цель анимации).
    pub open: bool,
    /// Прогресс анимации открытия/закрытия 0..1 (двигается к `open`).
    pub anim: f32,
}

impl OverflowMenuState {
    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    /// Меню сейчас на экране (открыто или ещё анимируется закрытие).
    pub fn visible(&self) -> bool {
        self.anim > 0.001
    }
}

pub struct MiarVectorApp {
    /// Активная вкладка верхнего меню.
    pub tab: MenuTab,
    /// Состояние выпадающего меню.
    pub overflow_menu: OverflowMenuState,
    /// Развёрнуто ли окно на весь экран (для кнопки квадрата).
    pub maximized: bool,
    /// Имя текущего проекта (показывается в меню).
    pub project_name: String,
    /// Открытый сейчас диалог.
    pub dialog: Dialog,
}

impl MiarVectorApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        crate::theme::install(&cc.egui_ctx);

        Self {
            tab: MenuTab::Home,
            overflow_menu: OverflowMenuState::default(),
            maximized: false,
            project_name: "Без имени".to_owned(),
            dialog: Dialog::None,
        }
    }

    /// Центральная область — пока заглушка (позже тут будет канвас vello).
    fn show_body(&mut self, ui: &mut egui::Ui) {
        ui::workspace::show(ui);
    }

    /// Обрабатывает действия из шапки (закрытие окна, пункты меню и т.п.).
    fn handle_header_action(&mut self, ctx: &egui::Context, action: HeaderAction) {
        match action {
            HeaderAction::None => {}
            HeaderAction::Close => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            HeaderAction::Minimize => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true))
            }
            HeaderAction::ToggleMaximize => {
                let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(self.maximized));
                self.maximized = !maximized;
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(self.maximized));
            }
            HeaderAction::SelectTab(tab) => {
                self.tab = tab;
                self.overflow_menu.close();
            }
            HeaderAction::ToggleTheme => crate::theme::toggle(ctx),
            HeaderAction::ToggleOverflow => self.overflow_menu.toggle(),
            HeaderAction::OpenDialog(dialog) => self.dialog = dialog,
        }
    }

    /// Рисует активный диалог (если открыт). `true` — диалог закрыли.
    fn show_dialog(&mut self, ctx: &egui::Context) -> bool {
        match self.dialog {
            Dialog::None => false,
            Dialog::Settings => {
                if dialogs::show_settings(ctx) {
                    self.dialog = Dialog::None;
                }
                true
            }
            Dialog::NewProject => {
                if dialogs::show_new_project(ctx, &mut self.project_name) {
                    self.dialog = Dialog::None;
                }
                true
            }
            Dialog::ImportProject => {
                if dialogs::show_import(ctx) {
                    self.dialog = Dialog::None;
                }
                true
            }
            Dialog::About => {
                if dialogs::show_about(ctx) {
                    self.dialog = Dialog::None;
                }
                true
            }
            Dialog::Support => {
                if dialogs::show_support(ctx) {
                    self.dialog = Dialog::None;
                }
                true
            }
        }
    }
}

impl eframe::App for MiarVectorApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        let [r, g, b, a] = crate::theme::current_bg().to_normalized_gamma_f32();
        [r, g, b, a]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let t = crate::theme::current(&ctx);

        // Курсор по умолчанию — стрелка.
        ctx.set_cursor_icon(egui::CursorIcon::Default);

        // ------------------------------------------------- Заголовочная панель
        egui::Panel::top("header")
            .resizable(false)
            .show_separator_line(false)
            .exact_size(crate::theme::HEADER_HEIGHT)
            .frame(egui::Frame::new().fill(t.header_bg))
            .show(ui, |ui| {
                let action = ui::header::show(&ctx, ui, self);
                self.handle_header_action(&ctx, action);
            });

        // Тонкая разделительная линия под шапкой.
        egui::Panel::top("header_border")
            .resizable(false)
            .show_separator_line(false)
            .exact_size(1.0)
            .frame(egui::Frame::new().fill(t.header_border))
            .show(ui, |_ui| {});

        // ------------------------------------------------- Основная область
        egui::CentralPanel::no_frame().show(ui, |ui| self.show_body(ui));

        // ------------------------------------------------- Диалоги
        let dialog_shown = self.show_dialog(&ctx);
        if dialog_shown && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.dialog = Dialog::None;
        }

        // Плавная анимация: перерисовываем каждый кадр, пока что-то движется.
        ctx.request_repaint();
    }
}
