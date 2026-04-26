use crate::tui::app::App;
use ratatui::{
    layout::{Constraint, Margin, Rect},
    style::{Color, Modifier, Style},
    text::Span,
    widgets::{Block, Borders, Cell, Row, Table},
    Frame,
};

/// Draw the skills view — table with name, trigger, invocation mode.
pub fn draw(f: &mut Frame<'_>, app: &App, area: Rect) {
    let inner = area.inner(&Margin {
        horizontal: 1,
        vertical: 1,
    });

    let block = Block::default()
        .title(Span::styled(
            " Skills ",
            Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));

    let header = Row::new(vec!["Name", "Trigger", "Invocation Mode"])
        .style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .height(1);

    let rows: Vec<Row> = app
        .ir
        .skills
        .iter()
        .map(|skill| {
            let mode_color = match skill.invocation_mode {
                crate::domain::InvocationMode::Autonomous => Color::Green,
                crate::domain::InvocationMode::Triggered => Color::Cyan,
                crate::domain::InvocationMode::Scheduled => Color::Blue,
                crate::domain::InvocationMode::HumanGated => Color::Yellow,
                crate::domain::InvocationMode::ReviewRequired => Color::Magenta,
            };

            Row::new(vec![
                Cell::from(Span::styled(
                    skill.name.clone(),
                    Style::default().fg(Color::Cyan),
                )),
                Cell::from(Span::raw(skill.trigger.clone())),
                Cell::from(Span::styled(
                    format!("{:?}", skill.invocation_mode),
                    Style::default().fg(mode_color),
                )),
            ])
            .height(1)
        })
        .collect();

    let widths = [
        Constraint::Percentage(35),
        Constraint::Percentage(40),
        Constraint::Percentage(25),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(block)
        .column_spacing(2);

    f.render_widget(table, inner);
}
