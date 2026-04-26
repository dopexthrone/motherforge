use crate::tui::app::App;
use ratatui::{
    layout::{Alignment, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

/// Draw the integrity report view — counts and status summary.
pub fn draw(f: &mut Frame<'_>, app: &App, area: Rect) {
    let inner = area.inner(&Margin {
        horizontal: 1,
        vertical: 1,
    });

    let block = Block::default()
        .title(Span::styled(
            " Integrity Report ",
            Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));
    f.render_widget(block, area);

    let lines: Vec<Line> = vec![
        Line::from(""),
        section_header("Entity Counts"),
        count_line("Agents", app.ir.agents.len()),
        count_line("Skills", app.ir.skills.len()),
        count_line("Tool Policies", app.ir.tool_policies.len()),
        count_line("Verification Rules", app.ir.verification_rules.len()),
        count_line("Governance Rules", app.ir.governance_rules.len()),
        count_line("Context Sources", app.ir.context_sources.len()),
        Line::from(""),
        section_header("Compilation Status"),
        Line::from(Span::styled(
            "  Run 'motherforge validate <pack>' to generate an integrity report.",
            Style::default().fg(Color::DarkGray),
        )),
        Line::from(""),
        section_header("Quick Reference"),
        Line::from(vec![
            Span::raw("  "),
            Span::styled("init", Style::default().fg(Color::Cyan)),
            Span::raw("      - Initialize a new workspace"),
        ]),
        Line::from(vec![
            Span::raw("  "),
            Span::styled("new-pack", Style::default().fg(Color::Cyan)),
            Span::raw("  - Create a new agent pack"),
        ]),
        Line::from(vec![
            Span::raw("  "),
            Span::styled("compile", Style::default().fg(Color::Cyan)),
            Span::raw("   - Compile a pack to IR"),
        ]),
        Line::from(vec![
            Span::raw("  "),
            Span::styled("validate", Style::default().fg(Color::Cyan)),
            Span::raw("  - Validate a pack"),
        ]),
        Line::from(vec![
            Span::raw("  "),
            Span::styled("emit", Style::default().fg(Color::Cyan)),
            Span::raw("      - Emit to an engine target"),
        ]),
        Line::from(vec![
            Span::raw("  "),
            Span::styled("self-pack", Style::default().fg(Color::Cyan)),
            Span::raw(" - Generate self-hosting pack"),
        ]),
    ];

    let para = Paragraph::new(lines)
        .alignment(Alignment::Left)
        .wrap(Wrap { trim: true });
    f.render_widget(para, inner);
}

fn section_header(title: &str) -> Line<'_> {
    Line::from(Span::styled(
        format!(" {} ", title),
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
            .add_modifier(Modifier::UNDERLINED),
    ))
}

fn count_line(label: &str, count: usize) -> Line<'_> {
    Line::from(vec![
        Span::styled(
            format!("  {}: ", label),
            Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(count.to_string(), Style::default().fg(Color::Yellow)),
    ])
}
