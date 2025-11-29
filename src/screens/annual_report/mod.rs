pub mod view;
pub mod viewmodel;
pub mod controller;

pub use view::render;
pub use viewmodel::{AnnualReportViewModel, Mode, VisualPanel};
pub use controller::handle_input;
