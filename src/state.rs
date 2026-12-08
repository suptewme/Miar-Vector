//! Состояние, которое не надо таскать через сигнатуры: флаг темы.
//!
//! Хранится в памяти egui (`ctx.data`), а не в `App`, чтобы любой виджет
//! мог узнать тему без лишних параметров.

use eframe::egui;

fn key() -> egui::Id {
    egui::Id::NULL.with("miar_dark")
}

/// Тёмная тема сейчас? По умолчанию — да.
pub fn is_dark(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(key()).unwrap_or(true))
}

/// Запомнить режим темы (без применения визуалов).
pub fn set_dark(ctx: &egui::Context, dark: bool) {
    ctx.data_mut(|d| d.insert_temp(key(), dark));
}
