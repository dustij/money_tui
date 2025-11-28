pub mod view;
pub mod viewmodel;
pub mod controller;

pub use view::render;
pub use viewmodel::{NotificationsViewModel, ViewMode};
pub use controller::handle_input;
