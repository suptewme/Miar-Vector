//! Подмодули интерфейса.
//!
//! * [`header`] — верхняя кастомная панель (название, меню, кнопки окна).
//! * [`menu_button`] — текстовая вкладка с плавным hover-фоном.
//! * [`workspace`] — центральная заглушка (будущий канвас vello).
//! * [`window_buttons`] — кастомные кнопки окна (свернуть/развернуть/закрыть).
//! * [`icons`] — векторные иконки, нарисованные `epaint`.
//! * [`utils`] — общие элементы (кнопки-«таблетки»).

pub mod header;
pub mod icons;
pub mod menu_button;
pub mod utils;
pub mod window_buttons;
pub mod workspace;
