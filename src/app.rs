//! Корень приложения: состояние верхнего уровня + кадр.
//!
//! [`MiarVectorApp`] держит долгоживущее состояние (вкладка меню, анимации,
//! будущие документы/панели) и в каждом кадре собирает всю сцену через
//! [`crate::ui::header::show`] и [`crate::ui::workspace::show`].
//!
//! Примечание по API: в eframe 0.38 реализуется метод `App::ui(&mut self,
//! ui, frame)` (раньше это был `App::update`); `ui` — корневой `Ui` на всё
//! окно, а панели (`Panel`, `CentralPanel`) вставляются в него.

use eframe::egui;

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

/// Состояние меню-кнопки из трёх полосок («⋯»).
#[derive(Clone, Copy, Debug, Default)]
pub struct OverflowMenuState {
    /// Открыто ли выпадающее меню.
    pub open: bool,
}

impl OverflowMenuState {
    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    pub fn close(&mut self) {
        self.open = false;
    }
}

pub struct MiarVectorApp {
    /// Активная вкладка верхнего меню.
    pub tab: MenuTab,
    /// Состояние меню «⋯».
    pub overflow_menu: OverflowMenuState,
    /// Развёрнуто ли окно на весь экран (для кнопки квадрата).
    pub maximized: bool,
}

impl MiarVectorApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        crate::theme::install(&cc.egui_ctx);

        Self {
            tab: MenuTab::Home,
            overflow_menu: OverflowMenuState::default(),
            maximized: false,
        }
    }

    /// Центральная область — пока заглушка (позже тут будет канвас vello).
    fn show_body(&mut self, ui: &mut egui::Ui) {
        ui::workspace::show(ui);
    }

    /// Обрабатывает действия из шапки (закрытие окна и т.п.).
    fn handle_header_action(&mut self, ctx: &egui::Context, action: HeaderAction) {
        match action {
            HeaderAction::None => {}
            HeaderAction::Close => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            HeaderAction::Minimize => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true))
            }
            HeaderAction::ToggleMaximize => {
                self.maximized = !self.maximized;
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(self.maximized));
            }
            HeaderAction::SelectTab(tab) => {
                self.tab = tab;
                // Любая навигация закрывает выпадающее меню.
                self.overflow_menu.close();
            }
            HeaderAction::ToggleOverflow => self.overflow_menu.toggle(),
        }
    }
}

impl eframe::App for MiarVectorApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        let [r, g, b, a] = crate::theme::BG.to_normalized_gamma_f32();
        [r, g, b, a]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // Курсор по умолчанию — стрелка (перетаскивание окна задаёт его само).
        ctx.set_cursor_icon(egui::CursorIcon::Default);

        // ------------------------------------------------- Заголовочная панель
        egui::Panel::top("header")
            .resizable(false)
            .show_separator_line(false)
            .exact_size(crate::theme::HEADER_HEIGHT)
            .frame(egui::Frame::new().fill(crate::theme::HEADER_BG))
            .show(ui, |ui| {
                let action = ui::header::show(&ctx, ui, self);
                self.handle_header_action(&ctx, action);
            });

        // Тонкая разделительная линия под шапкой.
        egui::Panel::top("header_border")
            .resizable(false)
            .show_separator_line(false)
            .exact_size(1.0)
            .frame(egui::Frame::new().fill(crate::theme::HEADER_BORDER))
            .show(ui, |_ui| {});

        // ------------------------------------------------- Основная область
        egui::CentralPanel::no_frame().show(ui, |ui| self.show_body(ui));

        // Плавная анимация: перерисовываем каждый кадр, пока что-то движется.
        ctx.request_repaint();
    }
}
