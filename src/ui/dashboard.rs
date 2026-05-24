use std::io;
use std::sync::Arc;
use std::time::Duration;

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame, Terminal,
};
use tokio::sync::{broadcast, Mutex};

use crate::state::EwState;
use super::{signal_view, threat_panel, fleet_panel};

#[derive(Debug, Clone)]
pub enum UiEvent {
    StageStart { cycle: u32, stage: String, message: String },
    ThreatsUpdated { total: usize, novel: usize },
    WaveformsGenerated { count: usize },
    DeploymentComplete { version: String, success: usize, total: usize },
    CycleComplete { cycle: u32, elapsed_ms: u64, threats: usize, waveforms: usize },
    MissionComplete,
}

pub async fn run_dashboard(
    state: Arc<Mutex<EwState>>,
    mut ui_rx: broadcast::Receiver<UiEvent>,
) -> anyhow::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut events: Vec<UiEvent> = Vec::new();
    let mut running = true;

    while running {
        // Poll for keyboard events
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') {
                    running = false;
                }
            }
        }

        // Collect UI events
        while let Ok(ev) = ui_rx.try_recv() {
            match &ev {
                UiEvent::MissionComplete => {
                    events.push(ev);
                    // Keep running to show final state
                }
                _ => {
                    events.push(ev);
                }
            }
            // Keep last 50 events
            if events.len() > 50 {
                events.drain(0..events.len() - 50);
            }
        }

        // Render
        let st = state.lock().await;
        terminal.draw(|f| render_frame(f, &st, &events))?;

        if st.mission_complete {
            // Wait for user to press 'q'
            loop {
                if event::poll(Duration::from_millis(100))? {
                    if let Event::Key(key) = event::read()? {
                        if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') {
                            running = false;
                            break;
                        }
                    }
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

fn render_frame(f: &mut Frame, state: &EwState, events: &[UiEvent]) {
    let size = f.area();

    // Main layout: header + body + status bar
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Header
            Constraint::Min(10),   // Body (4 quadrants)
            Constraint::Length(3), // Status bar
        ])
        .split(size);

    render_header(f, main_chunks[0], state);

    // Body: 2x2 grid
    let body_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(main_chunks[1]);

    let top_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(body_rows[0]);

    let bottom_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(body_rows[1]);

    // Quadrant 1: Signal Environment
    signal_view::render(f, top_cols[0], state);

    // Quadrant 2: Threat Analysis
    threat_panel::render(f, top_cols[1], state);

    // Quadrant 3: Countermeasure Status
    render_cm_panel(f, bottom_cols[0], state, events);

    // Quadrant 4: Fleet Deployment
    fleet_panel::render(f, bottom_cols[1], state);

    // Status bar
    render_status_bar(f, main_chunks[2], state);
}

fn render_header(f: &mut Frame, area: Rect, state: &EwState) {
    let cycle_info = if state.mission_complete {
        "MISSION COMPLETE".to_string()
    } else {
        format!("Cycle {}/{}", state.cycle + 1, state.max_cycles)
    };

    let sim_hours = state.sim_time_seconds / 3600.0;
    let sim_min = (state.sim_time_seconds % 3600.0) / 60.0;

    let header = Paragraph::new(Line::from(vec![
        Span::styled(" EW-SENTINEL ", Style::default().fg(Color::Black).bg(Color::Green).add_modifier(Modifier::BOLD)),
        Span::raw("  "),
        Span::styled(&cycle_info, Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::raw("  |  "),
        Span::styled(
            format!("SimTime: {:02.0}h {:02.0}m", sim_hours, sim_min),
            Style::default().fg(Color::Cyan),
        ),
        Span::raw("  |  "),
        Span::styled(
            format!("Emitters: {}", state.active_emitter_count),
            Style::default().fg(Color::White),
        ),
        Span::raw("  |  "),
        Span::styled(
            format!("Pulses: {}", state.total_pulses_generated),
            Style::default().fg(Color::White),
        ),
    ]))
    .block(Block::default().borders(Borders::ALL).title(" Intelligent Electronic Warfare System "));

    f.render_widget(header, area);
}

fn render_cm_panel(f: &mut Frame, area: Rect, state: &EwState, events: &[UiEvent]) {
    let mut lines: Vec<Line> = Vec::new();

    // Current package version
    if let Some(ref ver) = state.current_package_version {
        lines.push(Line::from(vec![
            Span::styled("Active Package: ", Style::default().fg(Color::Gray)),
            Span::styled(ver.to_string(), Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
        ]));
    } else {
        lines.push(Line::from(Span::styled("No package deployed", Style::default().fg(Color::DarkGray))));
    }

    lines.push(Line::from(""));

    // Recent events related to CM
    let cm_events: Vec<&UiEvent> = events.iter().rev().take(8).collect();
    for ev in cm_events {
        match ev {
            UiEvent::WaveformsGenerated { count } => {
                lines.push(Line::from(vec![
                    Span::styled(" GEN ", Style::default().fg(Color::Black).bg(Color::Magenta)),
                    Span::raw(format!(" {} waveforms generated", count)),
                ]));
            }
            UiEvent::StageStart { stage, message, .. } if stage == "CM-GEN" => {
                lines.push(Line::from(vec![
                    Span::styled(" CM  ", Style::default().fg(Color::Black).bg(Color::Blue)),
                    Span::raw(format!(" {}", message)),
                ]));
            }
            UiEvent::CycleComplete { cycle, elapsed_ms, threats, waveforms } => {
                lines.push(Line::from(vec![
                    Span::styled(" OK  ", Style::default().fg(Color::Black).bg(Color::Green)),
                    Span::raw(format!(" C{}: {}ms | {} threats -> {} waveforms", cycle, elapsed_ms, threats, waveforms)),
                ]));
            }
            _ => {}
        }
    }

    // Pipeline log from state
    if lines.len() < 3 {
        for event in state.event_log.iter().rev().take(5) {
            lines.push(Line::from(vec![
                Span::styled(format!("[{}] ", event.stage), Style::default().fg(Color::DarkGray)),
                Span::raw(&event.message),
            ]));
        }
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" COUNTERMEASURE STATUS ")
        .border_style(Style::default().fg(Color::Magenta));

    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: true });

    f.render_widget(paragraph, area);
}

fn render_status_bar(f: &mut Frame, area: Rect, state: &EwState) {
    let status = if state.mission_complete {
        Line::from(vec![
            Span::styled(" COMPLETE ", Style::default().fg(Color::Black).bg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::raw("  Press 'q' to exit  |  "),
            Span::styled(
                format!("Total deployments: {} | Novel threats: {}",
                    state.deployment_history.len(), state.novel_threat_count),
                Style::default().fg(Color::White),
            ),
        ])
    } else {
        let stage = state.event_log.last()
            .map(|e| e.stage.as_str())
            .unwrap_or("INIT");

        Line::from(vec![
            Span::styled(format!(" {} ", stage), Style::default().fg(Color::Black).bg(Color::Yellow)),
            Span::raw("  Press 'q' to quit  |  "),
            Span::styled(
                format!("PDWs/cycle: {} | Tracks: {} | Deployments: {}",
                    state.pdw_count_this_cycle,
                    state.threat_tracks.len(),
                    state.deployment_history.iter().filter(|d| d.success).count()),
                Style::default().fg(Color::White),
            ),
        ])
    };

    let bar = Paragraph::new(status)
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(bar, area);
}

/// Run without TUI - just print summary to stdout
pub async fn run_headless(
    state: Arc<Mutex<EwState>>,
    mut ui_rx: broadcast::Receiver<UiEvent>,
) -> anyhow::Result<()> {
    println!("\n=== EW-SENTINEL Headless Mode ===\n");

    loop {
        match ui_rx.recv().await {
            Ok(UiEvent::StageStart { cycle, stage, message }) => {
                println!("[Cycle {:>2}] [{:<8}] {}", cycle + 1, stage, message);
            }
            Ok(UiEvent::ThreatsUpdated { total, novel }) => {
                println!("           [THREATS ] {} identified ({} novel)", total, novel);
            }
            Ok(UiEvent::WaveformsGenerated { count }) => {
                println!("           [WAVEGEN ] {} waveforms generated", count);
            }
            Ok(UiEvent::DeploymentComplete { version, success, total }) => {
                println!("           [DEPLOY  ] {} -> {}/{} aircraft updated", version, success, total);
            }
            Ok(UiEvent::CycleComplete { cycle, elapsed_ms, threats, waveforms }) => {
                println!("           [DONE    ] Cycle {} in {}ms ({} threats, {} waveforms)\n",
                    cycle + 1, elapsed_ms, threats, waveforms);
            }
            Ok(UiEvent::MissionComplete) => {
                let st = state.lock().await;
                println!("\n=== MISSION COMPLETE ===");
                println!("Total cycles: {}", st.cycle + 1);
                println!("Total pulses processed: {}", st.total_pulses_generated);
                println!("Total threats tracked: {}", st.threat_tracks.len());
                println!("Novel threats detected: {}", st.novel_threat_count);
                println!("Successful deployments: {}/{}",
                    st.deployment_history.iter().filter(|d| d.success).count(),
                    st.deployment_history.len());
                if let Some(ref ver) = st.current_package_version {
                    println!("Final package version: {}", ver);
                }
                println!("\nFleet Status:");
                for ac in &st.fleet {
                    let ver = ac.ew_suite.active_package_version.as_ref()
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "N/A".to_string());
                    println!("  {} ({}) - {} | EW: {} | Techniques: {}",
                        ac.callsign, ac.aircraft_type, ac.mission_status,
                        ver,
                        ac.ew_suite.available_techniques.iter()
                            .map(|t| t.to_string())
                            .collect::<Vec<_>>()
                            .join(", "));
                }
                break;
            }
            Err(_) => break,
        }
    }
    Ok(())
}
