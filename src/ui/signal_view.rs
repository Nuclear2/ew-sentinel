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

    // Signal environment summary
    lines.push(Line::from(vec![
        Span::styled("Active Emitters: ", Style::default().fg(Color::Gray)),
        Span::styled(
            format!("{}", state.active_emitter_count),
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  |  "),
        Span::styled("PDWs: ", Style::default().fg(Color::Gray)),
        Span::styled(
            format!("{}", state.pdw_count_this_cycle),
            Style::default().fg(Color::Yellow),
        ),
    ]));

    lines.push(Line::from(""));

    // Simulated spectrum display using bar chart characters
    lines.push(Line::from(Span::styled(
        "  Spectrum Waterfall (freq ->)",
        Style::default().fg(Color::DarkGray),
    )));

    // Generate spectrum bars from event log data
    let bar_chars = ['_', '.', '-', '=', '#', '@'];
    let n_bins = (area.width as usize).saturating_sub(4).min(60);

    // Create a simple spectrum visualization
    if state.pdw_count_this_cycle > 0 {
        for row in 0..4 {
            let mut bar = String::with_capacity(n_bins + 2);
            bar.push_str("  ");
            for col in 0..n_bins {
                // Create a pattern based on threat data
                let idx = if state.threat_tracks.len() > 0 {
                    let track_idx = col * state.threat_tracks.len() / n_bins;
                    let track_idx = track_idx.min(state.threat_tracks.len() - 1);
                    let conf = state.threat_tracks[track_idx].classification.confidence;
                    let level = ((conf * 5.0) as usize + row).min(bar_chars.len() - 1);
                    level
                } else {
                    (col + row) % 2
                };
                bar.push(bar_chars[idx]);
            }

            let color = match row {
                0 => Color::Red,
                1 => Color::Yellow,
                2 => Color::Green,
                _ => Color::DarkGray,
            };
            lines.push(Line::from(Span::styled(bar, Style::default().fg(color))));
        }
    } else {
        lines.push(Line::from(Span::styled(
            "  [No signal data]",
            Style::default().fg(Color::DarkGray),
        )));
    }

    lines.push(Line::from(""));

    // Recent SIGINT events
    lines.push(Line::from(Span::styled(
        "  Recent Intercepts:",
        Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
    )));

    for event in state.event_log.iter().rev()
        .filter(|e| e.stage == "SIGENV" || e.stage == "RECV")
        .take(3)
    {
        lines.push(Line::from(vec![
            Span::styled(
                format!("  [{}] ", event.timestamp),
                Style::default().fg(Color::DarkGray),
            ),
            Span::raw(&event.message),
        ]));
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" SIGNAL ENVIRONMENT ")
        .border_style(Style::default().fg(Color::Cyan));

    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: true });

    f.render_widget(paragraph, area);
}
