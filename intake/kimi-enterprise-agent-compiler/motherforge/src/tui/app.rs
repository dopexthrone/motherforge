use crate::ir::AgentSystemIR;
use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::Span,
    widgets::{Block, Borders, Tabs},
    Frame, Terminal,
};
use std::io;

use super::views::{agents, emit, governance, home, report, skills, tools, verification};

/// The 8 application tabs, in display order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppTab {
    Overview = 0,
    Agents = 1,
    Skills = 2,
    Tools = 3,
    Verification = 4,
    Governance = 5,
    Emit = 6,
    Report = 7,
}

impl AppTab {
    /// Total number of tabs.
    pub const COUNT: usize = 8;

    /// Tab titles as displayed in the UI.
    pub const TITLES: &[&str] = &[
        "Overview",
        "Agents",
        "Skills",
        "Tools",
        "Verification",
        "Governance",
        "Emit",
        "Report",
    ];
}

/// Application state. Contains zero business logic — only presentation state.
pub struct App {
    pub tab: usize,
    pub ir: AgentSystemIR,
}

impl App {
    pub fn new(ir: AgentSystemIR) -> Self {
        Self { tab: 0, ir }
    }

    pub fn next_tab(&mut self) {
        self.tab = (self.tab + 1) % AppTab::COUNT;
    }

    pub fn prev_tab(&mut self) {
        self.tab = (self.tab + AppTab::COUNT - 1) % AppTab::COUNT;
    }
}

/// Run the TUI application until the user quits.
pub fn run_app(ir: &AgentSystemIR) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(ir.clone());
    let res = run_loop(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    res
}

fn run_loop<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> Result<()> {
    loop {
        terminal.draw(|f| draw_ui(f, app))?;
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                KeyCode::Right | KeyCode::Tab => app.next_tab(),
                KeyCode::Left | KeyCode::BackTab => app.prev_tab(),
                _ => {}
            }
        }
    }
}

fn draw_ui(f: &mut Frame<'_>, app: &App) {
    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(f.size());

    draw_tabs(f, app, main_layout[0]);

    match app.tab {
        0 => home::draw(f, app, main_layout[1]),
        1 => agents::draw(f, app, main_layout[1]),
        2 => skills::draw(f, app, main_layout[1]),
        3 => tools::draw(f, app, main_layout[1]),
        4 => verification::draw(f, app, main_layout[1]),
        5 => governance::draw(f, app, main_layout[1]),
        6 => emit::draw(f, app, main_layout[1]),
        7 => report::draw(f, app, main_layout[1]),
        _ => {}
    }
}

fn draw_tabs(f: &mut Frame<'_>, app: &App, area: ratatui::layout::Rect) {
    let tab_spans: Vec<Span> = AppTab::TITLES
        .iter()
        .enumerate()
        .map(|(i, t)| {
            if i == app.tab {
                Span::styled(
                    *t,
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                Span::styled(*t, Style::default().fg(Color::Gray))
            }
        })
        .collect();

    let tabs = Tabs::new(tab_spans)
        .block(
            Block::default()
                .title(" MotherForge ")
                .borders(Borders::ALL),
        )
        .select(app.tab)
        .highlight_style(Style::default().fg(Color::Yellow));
    f.render_widget(tabs, area);
}
