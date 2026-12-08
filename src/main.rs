//! Miar Vector — точка входа приложения.
//!
//! Запускает окно eframe (wgpu backend) с кастомной заголовочной панелью.
//! Вся отрисовка UI живёт в модуле [`app`]; этот файл только собирает
//! `NativeOptions` и передаёт управление `eframe`.

// На Windows не показывать консольное окно при запуске (в debug тоже) —
// иначе при двойном клике по exe вылезает чёрная консоль.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod app_dialogs;
mod state;
mod theme;
mod ui;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Miar Vector")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([720.0, 480.0])
            // Декорации окна (полоса заголовка ОС) выключаем — у нас своя
            // кастомная панель со своими кнопками окна.
            .with_decorations(false),
        ..Default::default()
    };

    eframe::run_native(
        "Miar Vector",
        native_options,
        Box::new(|cc| Ok(Box::new(app::MiarVectorApp::new(cc)))),
    )
}
