use crate::tui::app::App;
use ratatui::{
    layout::{Alignment, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

/// Draw the emit targets view — list of available engines and usage.
pub fn draw(f: &mut Frame<'_>, _app: &App, area: Rect) {
    let inner = area.inner(&Margin {
        horizontal: 1,
        vertical: 1,
    });

    let block = Block::default()
        .title(Span::styled(
            " Emit Targets ",
            Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));
    f.render_widget(block, area);

    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            "Available Engine Targets",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("  codex", Style::default().fg(Color::Cyan)),
            Span::raw("    — OpenAI Codex / GPT-4 engine"),
        ]),
        Line::from(vec![
            Span::styled("  claude", Style::default().fg(Color::Cyan)),
            Span::raw("   — Anthropic Claude engine"),
        ]),
        Line::from(vec![
            Span::styled("  kimi", Style::default().fg(Color::Cyan)),
            Span::raw("     — Moonshot Kimi engine"),
        ]),
        Line::from(vec![
            Span::styled("  cursor", Style::default().fg(Color::Cyan)),
            Span::raw("   — Cursor IDE engine"),
        ]),
        Line::from(vec![
            Span::styled("  generic", Style::default().fg(Color::Cyan)),
            Span::raw("  — Generic / engine-agnostic output"),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Usage",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "  motherforge emit <engine> <pack>",
            Style::default().fg(Color::White),
        )),
        Line::from(""),
        Line::from(Span::styled("Examples:", Style::default().fg(Color::Blue))),
        Line::from(Span::styled(
            "  motherforge emit claude my-agent-system",
            Style::default().fg(Color::DarkGray),
        )),
        Line::from(Span::styled(
            "  motherforge emit codex my-agent-system",
            Style::default().fg(Color::DarkGray),
        )),
        Line::from(Span::styled(
            "  motherforge emit kimi my-agent-system",
            Style::default().fg(Color::DarkGray),
        )),
    ];

    let para = Paragraph::new(lines)
        .alignment(Alignment::Left)
        .wrap(Wrap { trim: true });
    f.render_widget(para, inner);
}
