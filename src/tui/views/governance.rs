use crate::tui::app::App;
use ratatui::{
    layout::{Constraint, Margin, Rect},
    style::{Color, Modifier, Style},
    text::Span,
    widgets::{Block, Borders, Cell, Row, Table},
    Frame,
};

/// Draw the governance rules view — table with name, enforcement level, rule text.
pub fn draw(f: &mut Frame<'_>, app: &App, area: Rect) {
    let inner = area.inner(&Margin {
        horizontal: 1,
        vertical: 1,
    });

    let block = Block::default()
        .title(Span::styled(
            " Governance Rules ",
            Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));

    let header = Row::new(vec!["Name", "Enforcement", "Rule", "Escalation"])
        .style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .height(1);

    let rows: Vec<Row> = app
        .ir
        .governance_rules
        .iter()
        .map(|rule| {
            let enf_color = match rule.enforcement {
                crate::domain::Enforcement::Advisory => Color::Blue,
                crate::domain::Enforcement::Warn => Color::Yellow,
                crate::domain::Enforcement::Block => Color::Red,
                crate::domain::Enforcement::Escalate => Color::Magenta,
            };

            Row::new(vec![
                Cell::from(Span::styled(
                    rule.name.clone(),
                    Style::default().fg(Color::Cyan),
                )),
                Cell::from(Span::styled(
                    format!("{:?}", rule.enforcement),
                    Style::default().fg(enf_color),
                )),
                Cell::from(Span::raw(rule.rule.clone())),
                Cell::from(Span::styled(
                    rule.escalation.clone(),
                    Style::default().fg(Color::Yellow),
                )),
            ])
            .height(1)
        })
        .collect();

    let widths = [
        Constraint::Percentage(25),
        Constraint::Percentage(18),
        Constraint::Percentage(37),
        Constraint::Percentage(20),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(block)
        .column_spacing(2);

    f.render_widget(table, inner);
}
