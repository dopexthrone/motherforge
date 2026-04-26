use crate::tui::app::App;
use ratatui::{
    layout::{Alignment, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

/// Draw the home view — system summary card.
pub fn draw(f: &mut Frame<'_>, app: &App, area: Rect) {
    let inner = area.inner(&Margin {
        horizontal: 1,
        vertical: 1,
    });

    let block = Block::default()
        .title(Span::styled(
            " Pack Home ",
            Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));
    f.render_widget(block, area);

    let system = &app.ir.system;
    let risk_color = risk_color(&system.risk_level);

    let text = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "System: ",
                Style::default()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(&system.name, Style::default().fg(Color::White)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "Purpose: ",
                Style::default()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(&system.purpose),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "Domain: ",
                Style::default()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(&system.domain),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "Risk Level: ",
                Style::default()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{:?}", system.risk_level),
                Style::default().fg(risk_color),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "Agents: ",
                Style::default()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                app.ir.agents.len().to_string(),
                Style::default().fg(Color::Yellow),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "Skills: ",
                Style::default()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                app.ir.skills.len().to_string(),
                Style::default().fg(Color::Yellow),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "Tool Policies: ",
                Style::default()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                app.ir.tool_policies.len().to_string(),
                Style::default().fg(Color::Yellow),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "Verification Rules: ",
                Style::default()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                app.ir.verification_rules.len().to_string(),
                Style::default().fg(Color::Yellow),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "Governance Rules: ",
                Style::default()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                app.ir.governance_rules.len().to_string(),
                Style::default().fg(Color::Yellow),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "Context Sources: ",
                Style::default()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                app.ir.context_sources.len().to_string(),
                Style::default().fg(Color::Yellow),
            ),
        ]),
    ];

    let para = Paragraph::new(text)
        .alignment(Alignment::Left)
        .wrap(Wrap { trim: true });
    f.render_widget(para, inner);
}

fn risk_color(risk: &crate::domain::RiskLevel) -> Color {
    match risk {
        crate::domain::RiskLevel::Low => Color::Green,
        crate::domain::RiskLevel::Medium => Color::Yellow,
        crate::domain::RiskLevel::High => Color::Red,
        crate::domain::RiskLevel::Critical => Color::Magenta,
    }
}
