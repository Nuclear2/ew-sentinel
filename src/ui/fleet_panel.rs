use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

use crate::state::EwState;

pub fn render(f: &mut Frame, area: Rect, state: &EwState) {
    let mut lines: Vec<Line> = Vec::new();

    // Fleet summary
    let total_ac = state.fleet.len();
    let updated = state.fleet.iter()
        .filter(|ac| ac.ew_suite.active_package_version.is_some())
        .count();

    lines.push(Line::from(vec![
        Span::styled("Fleet: ", Style::default().fg(Color::Gray)),
        Span::styled(format!("{}/{} updated", updated, total_ac),
            Style::default().fg(if updated == total_ac { Color::Green } else { Color::Yellow })),
    ]));

    lines.push(Line::from(""));

    // Aircraft table header
    lines.push(Line::from(Span::styled(
        format!("{:<12} {:<7} {:<7} {:<14} {:<4}",
            "Callsign", "Type", "Status", "EW Version", "Tech"),
        Style::default().fg(Color::DarkGray).add_modifier(Modifier::UNDERLINED),
    )));

    for ac in &state.fleet {
        let ver = ac.ew_suite.active_package_version.as_ref()
            .map(|v| format!("v{}.{}.{}", v.major, v.minor, v.patch))
            .unwrap_or_else(|| "---".to_string());

        let status_color = match ac.ew_suite.receiver_status {
            crate::models::aircraft::SubsystemStatus::Operational => Color::Green,
            crate::models::aircraft::SubsystemStatus::Degraded => Color::Yellow,
            crate::models::aircraft::SubsystemStatus::Offline => Color::Red,
            crate::models::aircraft::SubsystemStatus::Updating => Color::Cyan,
        };

        let tech_count = ac.ew_suite.available_techniques.len();

        lines.push(Line::from(vec![
            Span::styled(
                format!(" {:<11}", ac.callsign),
                Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" {:<6}", ac.aircraft_type),
                Style::default().fg(Color::Cyan),
            ),
            Span::styled(
                format!(" {:<6}", ac.mission_status),
                Style::default().fg(status_color),
            ),
            Span::styled(
                format!(" {:<13}", ver),
                Style::default().fg(if ver == "---" { Color::DarkGray } else { Color::Green }),
            ),
            Span::styled(
                format!(" {}", tech_count),
                Style::default().fg(Color::White),
            ),
        ]));

        // Show available techniques
        if !ac.ew_suite.available_techniques.is_empty() {
            let techs: String = ac.ew_suite.available_techniques.iter()
                .map(|t| t.to_string())
                .collect::<Vec<_>>()
                .join(" ");
            lines.push(Line::from(vec![
                Span::raw("            "),
                Span::styled(techs, Style::default().fg(Color::DarkGray)),
            ]));
        }
    }

    lines.push(Line::from(""));

    // Recent deployment history
    lines.push(Line::from(Span::styled(
        "Recent Deployments:",
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
    )));

    for record in state.deployment_history.iter().rev().take(4) {
        let ac_callsign = state.fleet.iter()
            .find(|ac| ac.id == record.aircraft_id)
            .map(|ac| ac.callsign.as_str())
            .unwrap_or("???");

        let (icon, color) = if record.success {
            ("OK", Color::Green)
        } else {
            ("!!", Color::Red)
        };

        lines.push(Line::from(vec![
            Span::styled(format!(" [{}] ", icon), Style::default().fg(color)),
            Span::styled(format!("{}: ", ac_callsign), Style::default().fg(Color::White)),
            Span::raw(&record.message),
        ]));
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" FLEET DEPLOYMENT (OTA) ")
        .border_style(Style::default().fg(Color::Yellow));

    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: true });

    f.render_widget(paragraph, area);
}
