use crate::components::{EditorEvent, MultiLineInput, PathInput, SingleLineInput};
use crate::config::{Category, Project, Settings};
use crate::event::AppEvent;
use crate::utils::{THEME, render_title};

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::prelude::{Buffer, Constraint, Layout, Line, Rect, Widget};
use ratatui::widgets::{Block, BorderType, Clear, Padding};

#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
enum State {
    #[default]
    View,
    DefaultFolder,
}

#[derive(Debug)]
pub struct SettingsView {
    state: State,
    default_path: PathInput,
    pub data: Settings,
}

impl SettingsView {
    pub fn new(settings: Settings) -> Self {
        SettingsView {
            state: State::default(),
            default_path: PathInput::new(settings.default_folder.clone()),
            data: settings,
        }
    }
    pub fn handle_key_event(
        &mut self,
        key_event: KeyEvent,
    ) -> color_eyre::Result<Option<AppEvent>> {
        return Ok(Some(AppEvent::NextTab));
    }
}

impl Widget for &mut SettingsView {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let [main, usage] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(area);
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .padding(Padding::uniform(1));
        // let centered_area = area.centered(Constraint::Percentage(80), Constraint::Percentage(80));
        let setting_elements: [Rect; 1] =
            Layout::vertical([Constraint::Length(3)]).areas(block.inner(main));
        self.default_path.render(
            "Project Folder",
            self.state == State::DefaultFolder,
            setting_elements[0],
            buf,
        );

        block.render(main, buf);
        self.render_usage(usage, buf);
    }
}

impl SettingsView {
    fn render_usage(&self, area: Rect, buf: &mut Buffer) {
        let line = if self.state == State::View {
            Line::from("[Enter: Edit]")
        } else {
            Line::from("[Tab: Next] [C-Tab: Prev] [Esc: Cancel] [Enter/C-s: Save]")
        }
        .style(THEME.key_bindings)
        .centered();
        line.render(area, buf);
    }
}
