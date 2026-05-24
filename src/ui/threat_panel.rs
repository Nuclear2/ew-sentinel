use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

use crate::models::threat::ThreatLevel;
use crate::state::EwState;

pub fn render(f: &mut Frame, area: Rect, state: &EwState) {
    let mut lines: Vec<Line> = Vec::new();

    // Summary
    let novel = state.novel_threat_count;
    let total = state.threat_tracks.len();
    let known = total.saturating_sub(novel);

    lines.push(Line::from(vec![
        Span::styled("Known: ", Style::default().fg(Color::Gray)),
        Span::styled(format!("{}", known), Style::default().fg(Color::Green)),
        Span::raw("  |  "),
        Span::styled("Novel: ", Style::default().fg(Color::Gray)),
        Span::styled(
            format!("{}", novel),
            Style::default().fg(if novel > 0 { Color::Red } else { Color::Green })
                .add_modifier(if novel > 0 { Modifier::BOLD } else { Modifier::empty() }),
        ),
        Span::raw("  |  "),
        Span::styled("Total: ", Style::default().fg(Color::Gray)),
        Span::styled(format!("{}", total), Style::default().fg(Color::White)),
    ]));

    lines.push(Line::from(""));

    // Table header
    lines.push(Line::from(vec![
        Span::styled(
            format!("{:<12} {:<8} {:<6} {:>5} {:>6} {:<6}",
                "Track", "Type", "Mod", "Conf", "Range", "Level"),
            Style::default().fg(Color::DarkGray).add_modifier(Modifier::UNDERLINED),
        ),
    ]));

    // Sort threats by level (highest first), take top entries that fit
    let max_rows = (area.height as usize).saturating_sub(6);
    let mut sorted_tracks: Vec<_> = state.threat_tracks.iter().collect();
    sorted_tracks.sort_by(|a, b| b.threat_level.cmp(&a.threat_level));

    for track in sorted_tracks.iter().take(max_rows) {
        let level_color = match track.threat_level {
            ThreatLevel::Lethal => Color::Red,
            ThreatLevel::Critical => Color::LightRed,
            ThreatLevel::High => Color::Yellow,
            ThreatLevel::Medium => Color::White,
            ThreatLevel::Low => Color::DarkGray,
        };

        let novel_marker = if track.classification.is_novel { "*" } else { " " };
        let track_id = if track.track_id.len() > 10 {
            &track.track_id[..10]
        } else {
            &track.track_id
        };

        let name = if track.classification.threat_name.len() > 6 {
            &track.classification.threat_name[..6]
        } else {
            &track.classification.threat_name
        };

        lines.push(Line::from(vec![
            Span::styled(
                format!("{}{:<11}", novel_marker, track_id),
                Style::default().fg(if track.classification.is_novel { Color::Red } else { Color::White }),
            ),
            Span::styled(
                format!(" {:<7}", name),
                Style::default().fg(Color::Cyan),
            ),
            Span::styled(
                format!(" {:<5}", track.classification.modulation),
                Style::default().fg(Color::White),
            ),
            Span::styled(
                format!(" {:>4.0}%", track.classification.confidence * 100.0),
                Style::default().fg(if track.classification.confidence > 0.7 { Color::Green } else { Color::Yellow }),
            ),
            Span::styled(
                format!(" {:>5.0}km", track.estimated_range_km),
                Style::default().fg(Color::White),
            ),
            Span::styled(
                format!(" {}", track.threat_level),
                Style::default().fg(level_color).add_modifier(Modifier::BOLD),
            ),
        ]));
    }

    if state.threat_tracks.is_empty() {
        lines.push(Line::from(Span::styled(
            "  [Scanning...]",
            Style::default().fg(Color::DarkGray),
        )));
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" THREAT ANALYSIS (CNN) ")
        .border_style(Style::default().fg(Color::Red));

    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false });

    f.render_widget(paragraph, area);
}
