# Miar Vector

Векторный графический редактор для Windows и Linux.
Стек: **Rust + egui (eframe 0.38, wgpu) + vello** (vello пока только как будущий
движок канваса — канвас ещё не сделан).

> Этот файл — описание структуры проекта для следующего разработчика/AI.
> Читается первым, чтобы не восстанавливать контекст заново.

## Правила проекта (соблюдать строго)

- Только заявленные технологии: Rust, egui/eframe, vello. Ничего «своего» не
  добавлять без явной просьбы (не придумывать фигуры-демки, панели, экраны).
- Интерфейс **крупный** — не делать мелкие кнопки/шрифты.
- Все цвета и размеры — в `src/theme.rs`. В модулях не хардкодить цвета.
- Каждое изменение — отдельным коммитом в приватный репозиторий
  `github.com/suptewme/Miar-Vector` (ветка `main`), чтобы можно было откатиться.

## Запуск

```bash
cargo run                 # отладочная сборка
cargo build --release     # релиз (без консольного окна на Windows)
```

На Windows консоль скрыта всегда (`#![cfg_attr(target_os="windows", windows_subsystem="windows")]`
в `src/main.rs`).

## Структура (src/)

```
src/
├── main.rs          Точка входа. NativeOptions: окно без рамки ОС (with_decorations(false)),
│                    размер 1280x800, min 720x480. Скрывает консоль на Windows.
├── app.rs           MiarVectorApp — корень. Держит состояние (вкладка, меню, проект,
│                    размер окна). eframe::App::ui() собирает всю сцену:
│                      Panel::top("header")  → ui::header::show
│                      Panel::top(border)    → тонкая линия под шапкой
│                      CentralPanel          → ui::workspace::show
│                      + app_dialogs::show_* (модалки)
│                    Обрабатывает HeaderAction (close/minimize/maximize/theme/menu/dialog).
├── theme.rs         Всё оформление:
│                      Theme{...} — палитра; LIGHT и DARK — константы палитр.
│                      current(ctx) — текущая палитра (по флагу в state).
│                      toggle(ctx)  — переключить светлую/тёмную.
│                      apply(ctx, dark) — применить визуалы egui.
│                      размеры: HEADER_HEIGHT, TAB_RADIUS, TAB_PAD, GAP, PAD_X, PANEL_RADIUS.
│                      шрифты: title_font/ui_font/version_font/heading_font/caption_font.
│                      install(ctx) — шрифты (Segoe UI/Inter/…) + визуалы.
│                      lerp(a,b,t) — смешивание цветов (для анимаций).
│                      Цвета кнопок окна: WIN_CLOSE / WIN_MINIMIZE / WIN_MAXIMIZE.
├── state.rs         Лёгкое состояние в ctx.data: is_dark(ctx) / set_dark(ctx,..).
│                    (Тема по умолчанию — ТЁМНАЯ.)
├── app_dialogs.rs   Модалки: Dialog{None,Settings,NewProject,ImportProject,About,Support}.
│                    show_settings / show_new_project / show_import / show_about / show_support.
│                    Каждая: затемнение (scrim) + центрированное окно (dialog_frame).
│                    Возвращают true, если диалог надо закрыть.
└── ui/
    ├── mod.rs       Список подмодулей.
    ├── header/
    │   ├── mod.rs   Шапка: раскладка слева/центр/справа, зона перетаскивания окна,
    │   │            вызов выпадающего меню. Возвращает HeaderAction.
    │   │            ВАЖНО: заголовок рисуется через brand::show_at по вертикали
    │   │            центра шапки (full.center().y) — выровнен со вкладками.
    │   ├── brand.rs Логотип (СЕЙЧАС СКРЫТ по просьбе), название «Miar Vector»
    │   │            (клик → переключение темы, синеет при hover), версия «v0.1.0».
    │   ├── nav.rs   Центр: домик, «Проекты», «Плагины», кнопка-меню (три точки ⋮).
    │   └── overflow.rs  Выпадающее меню ⋮. ШИРИНА — по самому длинному тексту;
    │                    высота — по содержимому (НЕ гигантское). Открытие/закрытие
    │                    анимировано (`anim` 0..1: прозрачность + всплытие). Пункты:
    │                      Настройки / Новый проект / Импорт проекта / Выйти
    │                      ─────
    │                      Справка
    │                      ─────
    │                      Справка Miar Vector (крупно, не кликается)
    │                      Об Miar Vector / Поддержка / Поддержать
    ├── menu_button.rs  Текстовая вкладка: hover → фон + синий текст (без обводки),
    │                   выбранная — фон держится.
    ├── window_buttons.rs  Кнопки окна (macOS-стиль): в покое иконка, при hover —
    │                      цветной кружок (красный/жёлтый/зелёный). Крупные (52x40).
    ├── icons.rs      Векторные иконки epaint: home, dots_vertical (⋮).
    ├── utils.rs      pill_button — крупная кнопка-«таблетка» для диалогов.
    └── workspace.rs  Центр — пока заглушка «Miar Vector — рабочий стол». Здесь будет
                      канвас vello.
```

## Текущее поведение UI

- Окно без системной рамки; вся шапка своя.
- Слева: «Miar Vector» + «v0.1.0». Клик по названию → светлая/тёмная тема.
- По центру: домик, Проекты, Плагины, три точки (⋮) → выпадающее меню.
  Все кнопки при наведении и нажатии подсвечиваются и синеют текст/иконка.
- Справа: свернуть / развернуть / закрыть (крупные).
- Шапку можно тянуть (перетаскивание окна), двойной клик — развернуть/восстановить.
- Тема по умолчанию — тёмная.
- Диалоги: Настройки, Новый проект, Импорт, О приложении/Справка, Поддержать.

## Технические заметки (egui 0.38)

- Реализуется `eframe::App::ui(&mut self, ui, frame)` (НЕ `update`).
- Панели: `egui::Panel::top(name).exact_size(h).show(ui, ..)`, центр —
  `egui::CentralPanel::no_frame().show(ui, ..)`.
- `Id::new` устарел → `Id::unique(..)` или `Id::NULL.with(..)`.
- Анимация появления: `ctx.animate_bool_responsive(id, bool)` → 0..1.
- `Rect::from_center_size`, `UiBuilder::max_rect`, `scope_builder` — для ручной раскладки.
- Цвет текста галереи: `painter.galley(pos, galley, color)`.
- Изменение фона окна за пределами egui: `App::clear_color`.
- `#![windows_subsystem = "windows"]` скрывает консоль на Windows.

## VCS

- Приватный репозиторий `suptewme/Miar-Vector`, ветка `main`.
- `.gitignore`: `/target`, `*.pdb`, `.vscode/`, `.idea/`.
- `Cargo.lock` коммитится.
- Коммиты — атомарные, с осмысленным сообщением; push в `origin/main`.
