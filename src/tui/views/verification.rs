use crate::tui::app::App;
use ratatui::{
    layout::{Constraint, Margin, Rect},
    style::{Color, Modifier, Style},
    text::Span,
    widgets::{Block, Borders, Cell, Row, Table},
    Frame,
};

/// Draw the verification rules view — table with name, severity, check type.
pub fn draw(f: &mut Frame<'_>, app: &App, area: Rect) {
    let inner = area.inner(&Margin {
        horizontal: 1,
        vertical: 1,
    });

    let block = Block::default()
        .title(Span::styled(
            " Verification Rules ",
            Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));

    let header = Row::new(vec![
        "Name",
        "Severity",
        "Check Type",
        "Deterministic",
        "Applies To",
    ])
    .style(
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    )
    .height(1);

    let rows: Vec<Row> = app
        .ir
        .verification_rules
        .iter()
        .map(|rule| {
            let sev_color = match rule.severity {
                crate::domain::Severity::Info => Color::Blue,
                crate::domain::Severity::Warning => Color::Yellow,
                crate::domain::Severity::Error => Color::Red,
                crate::domain::Severity::Critical => Color::Magenta,
            };

            let det_str = if rule.deterministic {
                Span::styled("Yes", Style::default().fg(Color::Green))
            } else {
                Span::styled("No", Style::default().fg(Color::DarkGray))
            };

            let applies = if rule.applies_to.is_empty() {
                "*".to_string()
            } else {
                rule.applies_to.join(", ")
            };

            Row::new(vec![
                Cell::from(Span::styled(
                    rule.name.clone(),
                    Style::default().fg(Color::Cyan),
                )),
                Cell::from(Span::styled(
                    format!("{:?}", rule.severity),
                    Style::default().fg(sev_color),
                )),
                Cell::from(Span::styled(
                    format!("{:?}", rule.check_type),
                    Style::default().fg(Color::White),
                )),
                Cell::from(det_str),
                Cell::from(Span::raw(applies)),
            ])
            .height(1)
        })
        .collect();

    let widths = [
        Constraint::Percentage(25),
        Constraint::Percentage(15),
        Constraint::Percentage(20),
        Constraint::Percentage(15),
        Constraint::Percentage(25),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(block)
        .column_spacing(2);

    f.render_widget(table, inner);
}
