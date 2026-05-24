mod config;
mod state;
mod models;
mod signal_env;
mod receiver;
mod threat_analysis;
mod countermeasure;
mod deployer;
mod ml;
mod pipeline;
mod ui;

use anyhow::Result;
use clap::Parser;
use tokio::sync::broadcast;

use config::{Args, Scenario};
use pipeline::loop_runner;
use threat_analysis::threat_library::ThreatLibrary;
use ui::dashboard::{self, UiEvent};

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Initialize logging
    if args.debug {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .init();
    } else {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .with_target(false)
            .init();
    }

    tracing::info!("EW-Sentinel v{}", env!("CARGO_PKG_VERSION"));

    // Load scenario
    let scenario_data = std::fs::read_to_string(&args.scenario)
        .map_err(|e| anyhow::anyhow!("Failed to load scenario '{}': {}", args.scenario, e))?;
    let scenario: Scenario = serde_json::from_str(&scenario_data)
        .map_err(|e| anyhow::anyhow!("Failed to parse scenario: {}", e))?;

    tracing::info!("Scenario: {} ({} emitter groups, {} aircraft)",
        scenario.name, scenario.emitters.len(), scenario.friendly_aircraft.len());

    // Load threat library
    let threat_lib = ThreatLibrary::load(&args.threat_library)
        .map_err(|e| anyhow::anyhow!("Failed to load threat library '{}': {}", args.threat_library, e))?;

    tracing::info!("Threat library v{}: {} entries, {} classes",
        threat_lib.version, threat_lib.entries.len(), threat_lib.class_count);

    // Create UI event channel
    let (ui_tx, ui_rx) = broadcast::channel::<UiEvent>(256);

    // Override max_cycles from CLI if different from scenario
    let max_cycles = if args.max_cycles != 10 {
        args.max_cycles
    } else {
        scenario.max_cycles
    };

    let mut scenario = scenario;
    scenario.max_cycles = max_cycles;

    // Start the EW loop
    let state = loop_runner::run_ew_loop(
        scenario,
        threat_lib,
        args.seed,
        args.time_compression,
        ui_tx,
    ).await?;

    // Run UI
    if args.no_dashboard {
        dashboard::run_headless(state, ui_rx).await?;
    } else {
        dashboard::run_dashboard(state, ui_rx).await?;
    }

    Ok(())
}
