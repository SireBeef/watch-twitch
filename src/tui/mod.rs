use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
    style::{Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, List, ListItem, ListState, Paragraph},
};

use crate::twitch::Streamer;

/// What the user picked to launch when the app exits.
pub enum LaunchChoice {
    Stream,
    Chat,
    Both,
}

#[derive(PartialEq)]
enum Mode {
    /// Moving around the list.
    Browsing,
    /// Typing into the `/` filter box.
    Filtering,
    /// Asking what to launch for the selected streamer.
    Prompt,
}

pub struct App {
    streamers: Vec<Streamer>,
    /// Indices into `streamers` that match the current filter, in display order.
    visible: Vec<usize>,
    /// Selection is an index into `visible`, not `streamers`.
    list_state: ListState,
    filter: String,
    mode: Mode,
    running: bool,
    choice: Option<(usize, LaunchChoice)>,
}

impl App {
    pub fn new(streamers: Vec<Streamer>) -> Self {
        let visible = (0..streamers.len()).collect();
        Self {
            streamers,
            visible,
            list_state: ListState::default().with_selected(Some(0)),
            filter: String::new(),
            mode: Mode::Browsing,
            running: true,
            choice: None,
        }
    }

    /// Runs the main loop. Returns the selected streamer and what to launch,
    /// or `None` if the user quit without picking anything.
    pub fn run(
        mut self,
        mut terminal: DefaultTerminal,
    ) -> color_eyre::Result<Option<(Streamer, LaunchChoice)>> {
        while self.running {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_events()?;
        }
        Ok(self
            .choice
            .map(|(idx, choice)| (self.streamers.swap_remove(idx), choice)))
    }

    /// Index into `streamers` of the highlighted row, if any.
    fn selected(&self) -> Option<usize> {
        self.list_state
            .selected()
            .and_then(|i| self.visible.get(i).copied())
    }

    /// Recomputes `visible` from `filter` and resets the selection to the top.
    fn apply_filter(&mut self) {
        let needle = self.filter.to_lowercase();
        self.visible = self
            .streamers
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                needle.is_empty()
                    || s.name.to_lowercase().contains(&needle)
                    || s.login.contains(&needle)
            })
            .map(|(i, _)| i)
            .collect();
        self.list_state.select(if self.visible.is_empty() {
            None
        } else {
            Some(0)
        });
    }

    fn clear_filter(&mut self) {
        self.filter.clear();
        self.apply_filter();
    }

    fn render(&mut self, frame: &mut Frame) {
        match self.mode {
            Mode::Prompt => self.render_prompt(frame),
            Mode::Browsing | Mode::Filtering => self.render_list(frame),
        }
    }

    fn render_list(&mut self, frame: &mut Frame) {
        let [list_area, filter_area, help_area] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(frame.area());

        let items: Vec<ListItem> = self
            .visible
            .iter()
            .map(|&i| {
                let s = &self.streamers[i];
                ListItem::new(Text::from(vec![
                    Line::from(s.name.as_str()).bold(),
                    Line::from(s.game.as_str()).dark_gray(),
                ]))
            })
            .collect();

        let title = format!(
            " Live Twitch Streamers ({}/{}) ",
            self.visible.len(),
            self.streamers.len()
        );
        let list = List::new(items)
            .block(Block::bordered().title(Line::from(title).bold().magenta()))
            .highlight_style(Style::new().magenta())
            .highlight_symbol("│ ");
        frame.render_stateful_widget(list, list_area, &mut self.list_state);

        let filter_line = match self.mode {
            Mode::Filtering => Line::from(vec![
                Span::from("/ ").magenta(),
                Span::from(self.filter.as_str()),
                Span::from("█").magenta(),
            ]),
            _ if !self.filter.is_empty() => Line::from(vec![
                Span::from("filter: ").dark_gray(),
                Span::from(self.filter.as_str()),
            ]),
            _ => Line::default(),
        };
        frame.render_widget(filter_line, filter_area);

        let help = match self.mode {
            Mode::Filtering => "type to filter • enter apply • esc clear",
            _ if !self.filter.is_empty() => {
                "↑/k up • ↓/j down • enter select • / edit filter • esc clear filter • q quit"
            }
            _ => "↑/k up • ↓/j down • enter select • / filter • q quit",
        };
        frame.render_widget(Line::from(help).dark_gray(), help_area);
    }

    fn render_prompt(&self, frame: &mut Frame) {
        let Some(streamer) = self.selected().map(|i| &self.streamers[i]) else {
            return;
        };
        let text = Text::from(vec![
            Line::from(format!("What do you want to launch for {}?", streamer.name)),
            Line::from("[1] Stream"),
            Line::from("[2] Chat"),
            Line::from("[3] Both"),
            Line::from(""),
            Line::from("Press 1, 2, or 3... (esc to go back)").dark_gray(),
        ]);
        frame.render_widget(Paragraph::new(text), frame.area());
    }

    fn handle_events(&mut self) -> color_eyre::Result<()> {
        if let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            self.on_key_event(key);
        }
        Ok(())
    }

    fn on_key_event(&mut self, key: KeyEvent) {
        if key.modifiers == KeyModifiers::CONTROL
            && matches!(key.code, KeyCode::Char('c') | KeyCode::Char('C'))
        {
            self.running = false;
            return;
        }

        match self.mode {
            Mode::Prompt => self.on_prompt_key(key),
            Mode::Filtering => self.on_filter_key(key),
            Mode::Browsing => self.on_browse_key(key),
        }
    }

    fn on_browse_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') => self.running = false,
            KeyCode::Esc if !self.filter.is_empty() => self.clear_filter(),
            KeyCode::Esc => self.running = false,
            KeyCode::Char('/') => self.mode = Mode::Filtering,
            KeyCode::Down | KeyCode::Char('j') => self.list_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.list_state.select_previous(),
            KeyCode::Home | KeyCode::Char('g') => self.list_state.select_first(),
            KeyCode::End | KeyCode::Char('G') => self.list_state.select_last(),
            KeyCode::Enter if self.selected().is_some() => self.mode = Mode::Prompt,
            _ => {}
        }
    }

    fn on_filter_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.clear_filter();
                self.mode = Mode::Browsing;
            }
            KeyCode::Enter => self.mode = Mode::Browsing,
            KeyCode::Down => self.list_state.select_next(),
            KeyCode::Up => self.list_state.select_previous(),
            KeyCode::Backspace => {
                self.filter.pop();
                self.apply_filter();
            }
            KeyCode::Char(c) => {
                self.filter.push(c);
                self.apply_filter();
            }
            _ => {}
        }
    }

    fn on_prompt_key(&mut self, key: KeyEvent) {
        let choice = match key.code {
            KeyCode::Char('1') => LaunchChoice::Stream,
            KeyCode::Char('2') => LaunchChoice::Chat,
            KeyCode::Char('3') => LaunchChoice::Both,
            KeyCode::Esc => {
                self.mode = Mode::Browsing;
                return;
            }
            KeyCode::Char('q') => {
                self.running = false;
                return;
            }
            _ => return,
        };
        self.choice = self.selected().map(|i| (i, choice));
        self.running = false;
    }
}
