//! Модальные диалоги приложения: «Настройки», «Новый проект», «Импорт»,
//! «О программе», «Поддержать».
//!
//! Каждый диалог — затемнённый фон + центрированное окно с заголовком.
//! Размеры адекватные (не гигантские), кнопки крупные.
//!
//! Функции `show_*` возвращают `true`, если диалог нужно закрыть.

use eframe::egui::{self, Align2, Color32};

use crate::theme::{self, Theme};
use crate::ui::utils::pill_button;

/// Какой диалог открыт сейчас.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dialog {
    /// Никакой.
    #[default]
    None,
    /// «Настройки».
    Settings,
    /// «Новый проект». Пункт временно убран из меню — диалог оставлен на будущее.
    #[allow(dead_code)]
    NewProject,
    /// «Импорт проекта».
    ImportProject,
    /// «О программе» / справка.
    About,
    /// «Поддержать».
    Support,
}

/// Ширина модального окна.
const DIALOG_W: f32 = 460.0;

/// Затемняющий фон под модалкой.
fn scrim(ctx: &egui::Context, t: &Theme) {
    let rect = ctx.content_rect();
    ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::NULL.with("dialog_scrim"),
    ))
    .rect_filled(rect, 0.0, t.scrim);
}

/// Общая рамка диалога: заголовок + содержимое из `body`.
fn dialog_frame<R>(
    ctx: &egui::Context,
    title: &str,
    body: impl FnOnce(&mut egui::Ui, &Theme) -> R,
) -> R {
    let t = theme::current(ctx);
    scrim(ctx, &t);

    let screen = ctx.content_rect();
    let pos = egui::pos2(screen.center().x - DIALOG_W * 0.5, screen.top() + 70.0);
    let mut result: Option<R> = None;

    egui::Area::new(egui::Id::NULL.with(("dialog", title)))
        .fixed_pos(pos)
        .order(egui::Order::Foreground)
        .constrain(true)
        .show(ctx, |ui| {
            let frame = egui::Frame::new()
                .fill(t.panel_bg)
                .stroke(egui::Stroke::new(1.0, t.border))
                .corner_radius(egui::CornerRadius::same(theme::PANEL_RADIUS as u8))
                .inner_margin(egui::Margin::same(24))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 14],
                    blur: 36,
                    spread: 0,
                    color: Color32::from_black_alpha(if t.dark { 140 } else { 50 }),
                });
            frame.show(ui, |ui| {
                ui.set_width(DIALOG_W - 48.0);
                ui.painter().text(
                    ui.cursor().left_top(),
                    Align2::LEFT_TOP,
                    title,
                    theme::heading_font(),
                    t.text,
                );
                ui.add_space(34.0);
                result = Some(body(ui, &t));
            });
        });

    result.expect("dialog frame always runs body")
}

/// Подпись над полем.
fn label(ui: &mut egui::Ui, t: &Theme, text: &str) {
    ui.painter().text(
        ui.cursor().left_top(),
        Align2::LEFT_TOP,
        text,
        theme::caption_font(),
        t.text_muted,
    );
    ui.add_space(22.0);
}

/// Однострочное поле ввода с рамкой.
fn text_field(ui: &mut egui::Ui, t: &Theme, value: &mut String, hint: &str) {
    let edit = egui::TextEdit::singleline(value)
        .font(theme::ui_font())
        .hint_text(hint)
        .margin(egui::Margin::symmetric(12, 10))
        .desired_width(f32::INFINITY);
    let resp = ui.add(edit);
    ui.painter().rect_stroke(
        resp.rect,
        egui::CornerRadius::same(8),
        egui::Stroke::new(1.0, t.border),
        egui::StrokeKind::Inside,
    );
    if !resp.has_focus() {
        resp.request_focus();
    }
}

// ---------------------------------------------------------------------------
// «Настройки»
// ---------------------------------------------------------------------------

/// Возвращает `true`, если диалог надо закрыть.
pub fn show_settings(ctx: &egui::Context) -> bool {
    let dark = crate::state::is_dark(ctx);
    let mut close = false;

    dialog_frame(ctx, "Настройки", |ui, t| {
        label(ui, t, "Тема интерфейса");
        ui.horizontal(|ui| {
            let caption = if dark { "Светлая тема" } else { "Тёмная тема" };
            if pill_button(ui, t, caption, 42.0, false).clicked() {
                crate::theme::toggle(ctx);
            }
        });

        ui.add_space(22.0);
        if pill_button(ui, t, "Готово", 44.0, true).clicked() {
            close = true;
        }
    });

    close
}

// ---------------------------------------------------------------------------
// «Новый проект»
// ---------------------------------------------------------------------------

/// Возвращает `true`, если диалог надо закрыть. Имя пишется прямо в `name`.
pub fn show_new_project(ctx: &egui::Context, name: &mut String) -> bool {
    let mut close = false;

    dialog_frame(ctx, "Новый проект", |ui, t| {
        label(ui, t, "Название проекта");
        text_field(ui, t, name, "Например: Логотип");
        ui.add_space(22.0);
        ui.horizontal(|ui| {
            if pill_button(ui, t, "Создать", 44.0, true).clicked() {
                close = true;
            }
            if pill_button(ui, t, "Отмена", 44.0, false).clicked() {
                close = true;
            }
        });
    });

    close
}

// ---------------------------------------------------------------------------
// «Импорт проекта»
// ---------------------------------------------------------------------------

/// Возвращает `true`, если диалог надо закрыть.
pub fn show_import(ctx: &egui::Context) -> bool {
    let mut path = String::new();
    let mut close = false;

    dialog_frame(ctx, "Импорт проекта", |ui, t| {
        label(ui, t, "Путь к файлу проекта");
        text_field(ui, t, &mut path, "C:\\Проекты\\рога.miar");
        ui.add_space(22.0);
        ui.horizontal(|ui| {
            if pill_button(ui, t, "Импортировать", 44.0, true).clicked() {
                close = true;
            }
            if pill_button(ui, t, "Отмена", 44.0, false).clicked() {
                close = true;
            }
        });
    });

    close
}

// ---------------------------------------------------------------------------
// «О программе» / справка
// ---------------------------------------------------------------------------

/// Возвращает `true`, если диалог надо закрыть.
pub fn show_about(ctx: &egui::Context) -> bool {
    let mut close = false;

    dialog_frame(ctx, "О программе", |ui, t| {
        ui.painter().text(
            ui.cursor().left_top(),
            Align2::LEFT_TOP,
            format!("Miar Vector  v{}", theme::APP_VERSION),
            theme::title_font(),
            t.text,
        );
        ui.add_space(28.0);
        ui.painter().text(
            ui.cursor().left_top(),
            Align2::LEFT_TOP,
            "Векторный редактор для Windows и Linux.\nRust · egui · vello",
            theme::caption_font(),
            t.text_muted,
        );
        ui.add_space(40.0);
        if pill_button(ui, t, "Закрыть", 44.0, true).clicked() {
            close = true;
        }
    });

    close
}

// ---------------------------------------------------------------------------
// «Поддержать»
// ---------------------------------------------------------------------------

/// Возвращает `true`, если диалог надо закрыть.
pub fn show_support(ctx: &egui::Context) -> bool {
    let mut close = false;

    dialog_frame(ctx, "Поддержать", |ui, t| {
        ui.painter().text(
            ui.cursor().left_top(),
            Align2::LEFT_TOP,
            "Miar Vector — проект, который живёт благодаря поддержке.",
            theme::ui_font(),
            t.text,
        );
        ui.add_space(30.0);
        ui.painter().text(
            ui.cursor().left_top(),
            Align2::LEFT_TOP,
            "Любая помощь помогает выпускать обновления чаще.",
            theme::caption_font(),
            t.text_muted,
        );
        ui.add_space(40.0);
        ui.horizontal(|ui| {
            if pill_button(ui, t, "Закрыть", 44.0, true).clicked() {
                close = true;
            }
        });
    });

    close
}
