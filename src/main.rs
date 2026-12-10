use crate::app::App;
use std::process::exit;

pub mod app;
pub mod cli;
pub mod components;
pub mod config;
pub mod event;
pub mod projectlist;
pub mod ui;
pub mod utils;

use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    crossterm::{
        execute,
        terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
    },
};
use std::io::{self, Stderr};

/// this is basically just ratatui::try_init but with stderr as a backend
fn init_terminal() -> color_eyre::Result<Terminal<CrosstermBackend<Stderr>>> {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = restore_terminal();
        hook(info);
    }));
    enable_raw_mode()?;
    execute!(io::stderr(), EnterAlternateScreen)?;
    Ok(Terminal::new(CrosstermBackend::new(io::stderr()))?)
}

/// this is bascially just ratatui::try_restore but with stderr
fn restore_terminal() -> color_eyre::Result<()> {
    disable_raw_mode()?;
    execute!(io::stderr(), LeaveAlternateScreen)?;
    Ok(())
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let terminal = init_terminal()?;
    let result = App::new().and_then(|app| app.run(terminal));
    restore_terminal()?;

    match result {
        Ok(Some(str)) => {
            println!("{}", str);
            Ok(())
        }
        Ok(None) => exit(3),
        _ => result.map(|_| ()),
    }
}
