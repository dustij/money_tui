mod app;
mod context;
mod history;
mod import;
mod models;
mod notifications;
mod persistence;
mod screens;

use app::App;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::new().run(terminal);
    ratatui::restore();
    result
}
