use crate::tui::app::App;
use ratatui::{
    layout::{Alignment, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

/// Draw the pack overview view — purpose, risk, authority, engines, success criteria.
pub fn draw(f: &mut Frame<'_>, app: &App, area: Rect) {
    let inner = area.inner(&Margin {
        horizontal: 1,
        vertical: 1,
    });

    let block = Block::default()
        .title(Span::styled(
            " Pack Overview ",
            Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));
    f.render_widget(block, area);

    let system = &app.ir.system;
    let risk_color = match system.risk_level {
        crate::domain::RiskLevel::Low => Color::Green,
        crate::domain::RiskLevel::Medium => Color::Yellow,
        crate::domain::RiskLevel::High => Color::Red,
        crate::domain::RiskLevel::Critical => Color::Magenta,
    };

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(""));

    lines.push(section_header("System"));
    lines.push(kv_line("Name", &system.name));
    lines.push(kv_line("Purpose", &system.purpose));
    lines.push(kv_line("Domain", &system.domain));

    lines.push(Line::from(""));
    lines.push(section_header("Risk Assessment"));
    lines.push(Line::from(vec![
        Span::styled("Level: ", label_style()),
        Span::styled(
            format!("{:?}", system.risk_level),
            Style::default().fg(risk_color),
        ),
    ]));

    lines.push(Line::from(""));
    lines.push(section_header("Authority Boundary"));
    lines.push(Line::from(Span::raw(&system.authority_boundary)));

    lines.push(Line::from(""));
    lines.push(section_header("Target Engines"));
    if system.target_engines.is_empty() {
        lines.push(Line::from(Span::styled(
            "  (none specified)",
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        for engine in &system.target_engines {
            lines.push(Line::from(Span::styled(
                format!("  - {:?}", engine),
                Style::default().fg(Color::Cyan),
            )));
        }
    }

    lines.push(Line::from(""));
    lines.push(section_header("Success Criteria"));
    if system.success_criteria.is_empty() {
        lines.push(Line::from(Span::styled(
            "  (none specified)",
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        for criterion in &system.success_criteria {
            lines.push(Line::from(Span::styled(
                format!("  - {}", criterion),
                Style::default().fg(Color::White),
            )));
        }
    }

    if !system.operators.is_empty() {
        lines.push(Line::from(""));
        lines.push(section_header("Operators"));
        for op in &system.operators {
            lines.push(Line::from(Span::styled(
                format!("  - {}", op),
                Style::default().fg(Color::White),
            )));
        }
    }

    let para = Paragraph::new(lines)
        .alignment(Alignment::Left)
        .wrap(Wrap { trim: true });
    f.render_widget(para, inner);
}

fn label_style() -> Style {
    Style::default()
        .fg(Color::Blue)
        .add_modifier(Modifier::BOLD)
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

fn kv_line<'a>(key: &'a str, value: &'a str) -> Line<'a> {
    Line::from(vec![
        Span::styled(format!("{}: ", key), label_style()),
        Span::raw(value),
    ])
}
