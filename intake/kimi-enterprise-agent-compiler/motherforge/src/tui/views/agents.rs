use crate::tui::app::App;
use ratatui::{
    layout::{Constraint, Margin, Rect},
    style::{Color, Modifier, Style},
    text::Span,
    widgets::{Block, Borders, Cell, Row, Table},
    Frame,
};

/// Draw the agents view — table of agents with name, role, purpose, forbidden count.
pub fn draw(f: &mut Frame<'_>, app: &App, area: Rect) {
    let inner = area.inner(&Margin {
        horizontal: 1,
        vertical: 1,
    });

    let block = Block::default()
        .title(Span::styled(
            " Agents ",
            Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));

    let header = Row::new(vec!["Name", "Role", "Purpose", "Forbidden Actions"])
        .style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .height(1);

    let rows: Vec<Row> = app
        .ir
        .agents
        .iter()
        .map(|agent| {
            let forbidden_count = agent.forbidden_actions.len();
            let forbidden_style = if forbidden_count > 0 {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default().fg(Color::DarkGray)
            };

            Row::new(vec![
                Cell::from(Span::styled(
                    agent.name.clone(),
                    Style::default().fg(Color::Cyan),
                )),
                Cell::from(Span::raw(agent.role.clone())),
                Cell::from(Span::raw(agent.purpose.clone())),
                Cell::from(Span::styled(forbidden_count.to_string(), forbidden_style)),
            ])
            .height(1)
        })
        .collect();

    let widths = [
        Constraint::Percentage(25),
        Constraint::Percentage(20),
        Constraint::Percentage(35),
        Constraint::Percentage(20),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(block)
        .column_spacing(2);

    f.render_widget(table, inner);
}
