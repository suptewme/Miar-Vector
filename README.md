# Miar Vector

Векторный графический редактор для Windows и Linux.
Стек: **Rust + egui (eframe 0.38, wgpu) + vello** (vello пока только в зависимостях,
канвас ещё не подключён).

## Сборка / запуск

```
cargo run          # запуск (dev-профиль с opt-level=1 — быстрее JSON-логика/GUI)
cargo build --release
```

## Структура проекта (для ИИ-ассистента / нового контрибьютора)

```
Cargo.toml            — зависимости. egui/eframe 0.38, vello 0.12.
src/
  main.rs             — точка входа. Создаёт eframe NativeOptions:
                        • окно 1280x800, min 720x480
                        • .with_decorations(false)  ← окно БЕЗ системных рамок,
                          поэтому вся шапка и кнопки окна — свои (см. ui/header.rs)
                        — передаёт управление MiarVectorApp::new(cc)
  app.rs              — корневое состояние приложения + реализация eframe::App.
                        ⚠ В eframe 0.38 реализуется метод `fn ui(&mut self, ui, frame)`
                        (НЕ `update`, как в старых версиях!). Корневой `ui` приходит
                        на всё окно, панели вставляются через Panel::top / CentralPanel.
                        Структура:
                          • MiarVectorApp { tab: MenuTab, overflow_menu, maximized }
                          • MenuTab = Home | Projects | Plugins  (вкладки меню)
                          • handle_header_action() — реакция на кнопки шапки
                            (Close/Minimize/ToggleMaximize через ViewportCommand)
                          • ui(): Panel::top("header") + Panel::top("header_border")
                            (1px линия) + CentralPanel::no_frame() -> workspace
  theme.rs            — ВСЕ цвета, размеры, шрифты и глобальный стиль egui (.install).
                        Меняешь визуал — правь здесь, а не в UI-коде.
                        • install_fonts(): грузит системный шрифт (Segoe UI на Win,
                          Inter/Ubuntu/Cantarell/DejaVu на Linux)
                        • install(): светлая тема + all_styles_mut (⚠ в 0.38 нет
                          ctx.set_style, есть ctx.all_styles_mut / set_style_of)
  ui/
    mod.rs            — объявление подмодулей
    header.rs         — ВЕРХНЯЯ ШАПКА (главное!)
                        Раскладка: [лого][Miar Vector][v0.1.0]   [🏠][Проекты][Плагины][⚙]
                                   ...драг зона...                ...драг зона... [– □ ×]
                        • left_zone  — лого + название + версия, зона перетаскивания окна
                        • center_zone — вкладки (MenuButton), иконка домика, шестерёнка
                        • right_zone — кнопки окна (window_buttons.rs), right_to_left
                        • drag_zone(): double click = развернуть/восстановить окно
                        • HeaderAction — enum возвращаемых действий (обрабатывает app.rs)
                        • overflow_menu() — выпадающее меню «⋯» (Area поверх всего),
                          открывается шестерёнкой; пункты: Настройки / Сочетания /
                          О приложении / Выход
                        • logo() — логотип-призма (эпиксельные полигоны)
                        • brand() — «Miar Vector», плавно СИНЕЕТ при hover
                        • version() — «v0.1.0» приглушённым шрифтом
    menu_button.rs    — текстовая вкладка: только текст, при hover плавный БЕЛЫЙ фон
                        (скругление 5, обводка), при нажатии фон чуть насыщеннее,
                        текст становится синим (lerp TEXT -> ACCENT_BLUE по animate_bool)
    window_buttons.rs — 3 кнопки окна: в покое просто иконки (крестик/полоска/квадрат)
                        приглушённым цветом; при hover — светофорные кружки:
                        красный(close)/жёлтый(minimize)/зелёный(maximize), иконка белеет
    icons.rs          — векторные иконки epaint: home(), hamburger() (3 полоски),
                        gear() (шестерёнка)
    workspace.rs      — центральная область: пока заглушка «Miar Vector — рабочий стол».
                        СЮДА будет подключён канвас vello.

LICENSE               — Apache-2.0
```

## Соглашения

- Все цвета/размеры/шрифты — в `theme.rs`, не хардкодить в UI.
- Анимации hover — через `ctx.animate_bool_responsive(id, bool)` (возвращает 0..1).
- Цвета смешивать через локальные `lerp()` или `gamma_multiply(alpha)`.
- `Id::new` в egui 0.38 deprecated — использовать `Id::unique(...)`.
- Панели: `egui::Panel::top(..)` / `CentralPanel` (`.show(ui, ...)`, а не ctx).
- Коммиты — атомарные, с осмысленным сообщением; push в `origin/main`.
