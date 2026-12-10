use std::io::Stderr;

use crate::cli;
use crate::config::Config;
use crate::event::{AppEvent, Event, EventHandler};
use crate::ui::settings::SettingsView;

use crate::projectlist::ProjectListView;
use clap::Parser;
use ratatui::Terminal;
use ratatui::crossterm::event::KeyEvent;
use ratatui::prelude::CrosstermBackend;

/// Application.
#[derive(Debug)]
pub struct App {
    pub state: AppState,
    pub events: EventHandler,

    pub tab: Tab,
    pub popups: Vec<Popup>,
    pub projects: ProjectListView,
    // pub settings: Settings,
    pub settings: SettingsView,
}

#[derive(Debug, Default)]
pub enum AppState {
    #[default]
    Running,
    Exit,
    Result(String),
}

#[derive(Debug)]
pub enum Popup {
    Error(String),
}

#[derive(Debug, Clone, Copy)]
pub enum Tab {
    Projects,
    Templates,
    Settings,
}

impl Tab {
    pub const ALL: [Tab; 3] = [Tab::Projects, Tab::Templates, Tab::Settings];
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn title(self) -> &'static str {
        match self {
            Tab::Projects => "Projects",
            Tab::Templates => "Templates",
            Tab::Settings => "Settings",
        }
    }
    pub fn next(self) -> Tab {
        match self {
            Tab::Projects => Tab::Settings,
            Tab::Templates => Tab::Settings,
            Tab::Settings => Tab::Projects,
        }
    }
    pub fn prev(self) -> Tab {
        match self {
            Tab::Projects => Tab::Settings,
            Tab::Templates => Tab::Projects,
            Tab::Settings => Tab::Projects,
        }
    }
}

impl App {
    pub fn new() -> color_eyre::Result<Self> {
        let args = cli::Args::parse();
        let Config {
            categories,
            settings,
        } = Config::load(&args.config)?;
        Ok(Self {
            state: AppState::Running,
            events: EventHandler::new(),

            tab: Tab::Projects,
            popups: Vec::new(),
            projects: ProjectListView::new(categories),
            settings: SettingsView::new(settings),
        })
    }
    pub fn save(&self) -> color_eyre::Result<()> {
        let cfg = Config {
            categories: self.projects.categories.clone(),
            settings: self.settings.data.clone(),
        };
        cfg.save()?;
        Ok(())
    }

    pub fn run(
        mut self,
        mut terminal: Terminal<CrosstermBackend<Stderr>>,
    ) -> color_eyre::Result<Option<String>> {
        while matches!(self.state, AppState::Running) {
            terminal.draw(|frame| frame.render_widget(&mut self, frame.area()))?;
            self.handle_events()?;
        }
        if let AppState::Result(p) = self.state {
            Ok(Some(p))
        } else {
            Ok(None)
        }
    }

    pub fn handle_events(&mut self) -> color_eyre::Result<()> {
        match self.events.next()? {
            Event::Tick => {}
            Event::Crossterm(event) => match event {
                ratatui::crossterm::event::Event::Key(key_event)
                    if key_event.kind == ratatui::crossterm::event::KeyEventKind::Press =>
                {
                    self.handle_key_event(key_event)?
                }
                _ => {}
            },
            Event::App(app_event) => match app_event {
                AppEvent::Quit => self.state = AppState::Exit,
                AppEvent::QuitWithSelected => {
                    if let Some((_, p)) = self.projects.get_from_rendered() {
                        self.state = AppState::Result(p.path.to_string_lossy().to_string());
                    } else {
                        self.state = AppState::Exit;
                    }
                }
                AppEvent::Save => self.save().unwrap_or_else(|e| {
                    self.error_popup(e);
                }),
                AppEvent::NextTab => self.tab = self.tab.next(),
                AppEvent::PrevTab => self.tab = self.tab.prev(),
            },
        }
        Ok(())
    }

    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        if !self.popups.is_empty() {
            self.popups.pop();
            return Ok(());
        }

        if let Some(event) = match &mut self.tab {
            Tab::Projects => self
                .projects
                .handle_key_event(key_event, &self.settings.data),
            Tab::Settings => self.settings.handle_key_event(key_event),
            Tab::Templates => todo!("TODO: implement tabs"),
        }
        .unwrap_or_else(|err| {
            self.error_popup(err);
            None
        }) {
            self.events.send(event);
        }
        Ok(())
    }

    fn error_popup(&mut self, err: color_eyre::Report) {
        self.popups.push(Popup::Error(err.to_string()));
    }
}
