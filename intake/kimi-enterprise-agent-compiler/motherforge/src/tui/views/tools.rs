use crate::tui::app::App;
use ratatui::{
    layout::{Constraint, Margin, Rect},
    style::{Color, Modifier, Style},
    text::Span,
    widgets::{Block, Borders, Cell, Row, Table},
    Frame,
};

/// Draw the tool policies view — table with tool name, permission, approval required.
pub fn draw(f: &mut Frame<'_>, app: &App, area: Rect) {
    let inner = area.inner(&Margin {
        horizontal: 1,
        vertical: 1,
    });

    let block = Block::default()
        .title(Span::styled(
            " Tool Policies ",
            Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));

    let header = Row::new(vec![
        "Tool",
        "Permission",
        "Allowed",
        "Approval Required",
        "Audit",
    ])
    .style(
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    )
    .height(1);

    let rows: Vec<Row> = app
        .ir
        .tool_policies
        .iter()
        .map(|policy| {
            let perm_color = match policy.permission_level {
                crate::domain::PermissionLevel::Deny => Color::Red,
                crate::domain::PermissionLevel::Read => Color::Green,
                crate::domain::PermissionLevel::Write => Color::Yellow,
                crate::domain::PermissionLevel::Shell => Color::Red,
                crate::domain::PermissionLevel::Network => Color::Red,
                crate::domain::PermissionLevel::Browser => Color::Yellow,
                crate::domain::PermissionLevel::Delete => Color::Red,
                crate::domain::PermissionLevel::Secret => Color::Magenta,
                crate::domain::PermissionLevel::Database => Color::Yellow,
                crate::domain::PermissionLevel::Email => Color::Yellow,
                crate::domain::PermissionLevel::Payment => Color::Magenta,
                crate::domain::PermissionLevel::Deploy => Color::Magenta,
            };

            let allowed_str = if policy.allowed {
                Span::styled("Yes", Style::default().fg(Color::Green))
            } else {
                Span::styled("No", Style::default().fg(Color::Red))
            };

            let approval_str = if policy.human_approval_required {
                Span::styled("Required", Style::default().fg(Color::Yellow))
            } else {
                Span::styled("—", Style::default().fg(Color::DarkGray))
            };

            let audit_str = if policy.audit_required {
                Span::styled("Yes", Style::default().fg(Color::Cyan))
            } else {
                Span::styled("—", Style::default().fg(Color::DarkGray))
            };

            Row::new(vec![
                Cell::from(Span::styled(
                    policy.tool_name.clone(),
                    Style::default().fg(Color::Cyan),
                )),
                Cell::from(Span::styled(
                    format!("{:?}", policy.permission_level),
                    Style::default().fg(perm_color),
                )),
                Cell::from(allowed_str),
                Cell::from(approval_str),
                Cell::from(audit_str),
            ])
            .height(1)
        })
        .collect();

    let widths = [
        Constraint::Percentage(25),
        Constraint::Percentage(25),
        Constraint::Percentage(15),
        Constraint::Percentage(20),
        Constraint::Percentage(15),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(block)
        .column_spacing(2);

    f.render_widget(table, inner);
}
