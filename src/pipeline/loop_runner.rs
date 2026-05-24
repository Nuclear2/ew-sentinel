use anyhow::Result;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::sync::Arc;
use tokio::sync::{broadcast, Mutex};

use crate::config::Scenario;
use crate::countermeasure::{noise_jammer, deceptive_jammer, drfm, technique_selector};
use crate::deployer::{ota_manager, package_builder};
use crate::models::countermeasure::CmTechnique;
use crate::models::signal::IqCapture;
use crate::receiver::{digitizer::Digitizer, fft, pdw_extractor::PdwExtractor};
use crate::signal_env::SignalEnvironment;
use crate::state::EwState;
use crate::threat_analysis::{classifier::ThreatClassifier, cnn::SignalCnn, threat_library::ThreatLibrary};
use crate::countermeasure::waveform_generator::WaveformGenerator;
use crate::ui::dashboard::UiEvent;

pub async fn run_ew_loop(
    scenario: Scenario,
    threat_lib: ThreatLibrary,
    seed: u64,
    time_compression: f64,
    ui_tx: broadcast::Sender<UiEvent>,
) -> Result<Arc<Mutex<EwState>>> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);

    // Initialize all components
    let mut sig_env = SignalEnvironment::from_scenario(&scenario, &threat_lib, &mut rng);
    let digitizer = Digitizer::new();
    let cnn = SignalCnn::new(threat_lib.class_count, &mut rng);
    let waveform_gen = WaveformGenerator::new(&mut rng);

    // Initialize fleet from scenario
    let fleet: Vec<_> = scenario.friendly_aircraft.iter()
        .map(|ac| ac.to_aircraft())
        .collect();
    let aircraft_ids: Vec<String> = fleet.iter().map(|ac| ac.id.clone()).collect();

    let max_cycles = scenario.max_cycles;
    let cycle_duration_us = scenario.cycle_duration_sim_minutes * 60.0 * 1e6;

    let state = Arc::new(Mutex::new(EwState::new(max_cycles, time_compression, fleet)));

    let state_clone = state.clone();

    // Run the main loop
    tokio::spawn(async move {
        let mut sim_time_us = 0.0;
        let mut prev_version = None;

        for cycle in 0..max_cycles {
            let cycle_start = std::time::Instant::now();

            // ──── Stage 1: Signal Environment Generation ────
            let _ = ui_tx.send(UiEvent::StageStart {
                cycle,
                stage: "SIGINT".to_string(),
                message: format!("Scanning {} emitters...", sig_env.active_count()),
            });

            let mut all_captures: Vec<IqCapture> = Vec::new();
            let pulses_per_cycle = 20; // Generate N pulse windows per cycle
            let time_step = cycle_duration_us / pulses_per_cycle as f64;

            for _ in 0..pulses_per_cycle {
                sim_time_us += time_step;
                let captures = sig_env.tick(sim_time_us, &mut rng);
                all_captures.extend(captures);
            }

            {
                let mut st = state_clone.lock().await;
                st.cycle = cycle;
                st.sim_time_seconds = sim_time_us / 1e6;
                st.active_emitter_count = sig_env.active_count();
                st.total_pulses_generated += all_captures.len() as u64;
                st.add_event("SIGENV", &format!("Generated {} pulses from {} emitters",
                    all_captures.len(), sig_env.active_count()));
            }

            // ──── Stage 2: SIGINT Receiver Processing ────
            let _ = ui_tx.send(UiEvent::StageStart {
                cycle,
                stage: "RECV".to_string(),
                message: format!("Processing {} captures...", all_captures.len()),
            });

            let processed = digitizer.process(&all_captures, &mut rng);

            let mut pdws = Vec::new();
            let mut spectrograms = Vec::new();

            for capture in &processed {
                let pdw = PdwExtractor::extract(capture, sim_time_us, &mut rng);
                pdws.push(pdw);

                let spec = fft::compute_spectrogram(capture, 64, 16);
                spectrograms.push(spec);
            }

            {
                let mut st = state_clone.lock().await;
                st.pdw_count_this_cycle = pdws.len();
                st.add_event("RECV", &format!("Extracted {} PDWs, {} spectrograms",
                    pdws.len(), spectrograms.len()));
            }

            // ──── Stage 3: Threat Analysis ────
            let _ = ui_tx.send(UiEvent::StageStart {
                cycle,
                stage: "ANALYSIS".to_string(),
                message: format!("Classifying {} signals...", pdws.len()),
            });

            let classifier = ThreatClassifier::new(&cnn, &threat_lib);
            let mut threat_tracks = Vec::new();
            let mut novel_count = 0;

            for (pdw, spec) in pdws.iter().zip(spectrograms.iter()) {
                let track = classifier.analyze(pdw, spec, cycle);
                if track.classification.is_novel {
                    novel_count += 1;
                }
                threat_tracks.push(track);
            }

            {
                let mut st = state_clone.lock().await;
                st.threat_tracks = threat_tracks.clone();
                st.novel_threat_count = novel_count;
                st.add_event("ANALYSIS", &format!("{} threats identified ({} novel)",
                    threat_tracks.len(), novel_count));
            }

            let _ = ui_tx.send(UiEvent::ThreatsUpdated {
                total: threat_tracks.len(),
                novel: novel_count,
            });

            // ──── Stage 4: Countermeasure Generation ────
            let _ = ui_tx.send(UiEvent::StageStart {
                cycle,
                stage: "CM-GEN".to_string(),
                message: format!("Generating countermeasures for {} threats...", threat_tracks.len()),
            });

            let mut all_waveforms = Vec::new();

            for (track_idx, track) in threat_tracks.iter().enumerate() {
                let techniques = technique_selector::select_techniques(track, &threat_lib);

                for technique in &techniques {
                    let pdw = track.pdw_history.last().unwrap();
                    let capture = if track_idx < processed.len() {
                        &processed[track_idx]
                    } else {
                        &processed[0]
                    };

                    let waveform = match technique {
                        CmTechnique::BarrageNoise => {
                            noise_jammer::generate_barrage_noise(
                                pdw.bandwidth_mhz, pdw.frequency_mhz,
                                pdw.pulse_width_us * 10.0, pdw.amplitude_dbm + 6.0,
                                100.0, &mut rng,
                            )
                        }
                        CmTechnique::SpotNoise => {
                            noise_jammer::generate_spot_noise(
                                pdw.frequency_mhz, pdw.bandwidth_mhz,
                                pdw.pulse_width_us * 5.0, pdw.amplitude_dbm + 10.0,
                                100.0, &mut rng,
                            )
                        }
                        CmTechnique::DeceptiveRGPO => {
                            deceptive_jammer::generate_rgpo(pdw, 50.0, pdw.pulse_width_us * 20.0, 100.0)
                        }
                        CmTechnique::DeceptiveVGPO => {
                            deceptive_jammer::generate_vgpo(pdw, 1000.0, pdw.pulse_width_us * 20.0, 100.0)
                        }
                        CmTechnique::DrfmRepeat => {
                            drfm::generate_drfm_repeat(capture, 3, 5.0, 100.0)
                        }
                        CmTechnique::DrfmModulated => {
                            drfm::generate_drfm_modulated(capture, 1000.0, 0.5, 100.0)
                        }
                        _ => {
                            // Fallback: use AI waveform generator
                            waveform_gen.generate(track, *technique)
                        }
                    };

                    all_waveforms.push(waveform);
                }
            }

            {
                let mut st = state_clone.lock().await;
                st.add_event("CM-GEN", &format!("Generated {} jamming waveforms", all_waveforms.len()));
            }

            let _ = ui_tx.send(UiEvent::WaveformsGenerated {
                count: all_waveforms.len(),
            });

            // ──── Stage 5: Package Build & OTA Deploy ────
            let _ = ui_tx.send(UiEvent::StageStart {
                cycle,
                stage: "DEPLOY".to_string(),
                message: "Building deployment package...".to_string(),
            });

            let package = package_builder::build_deployment_package(
                &threat_tracks,
                &all_waveforms,
                prev_version.as_ref(),
                cycle,
                &aircraft_ids,
            );

            prev_version = Some(package.version.clone());

            let records = {
                let mut st = state_clone.lock().await;
                let records = ota_manager::OtaManager::push_to_fleet(
                    &mut st.fleet,
                    &package,
                    &mut rng,
                );
                st.current_package_version = Some(package.version.clone());
                st.deployment_history.extend(records.clone());
                st.add_event("DEPLOY", &format!("Deployed {} to {} aircraft ({}/{}  success)",
                    package.version,
                    records.len(),
                    records.iter().filter(|r| r.success).count(),
                    records.len(),
                ));
                records
            };

            let success_count = records.iter().filter(|r| r.success).count();
            let _ = ui_tx.send(UiEvent::DeploymentComplete {
                version: package.version.to_string(),
                success: success_count,
                total: records.len(),
            });

            // ──── Cycle Complete ────
            let elapsed = cycle_start.elapsed();
            let _ = ui_tx.send(UiEvent::CycleComplete {
                cycle,
                elapsed_ms: elapsed.as_millis() as u64,
                threats: threat_tracks.len(),
                waveforms: all_waveforms.len(),
            });

            {
                let mut st = state_clone.lock().await;
                st.add_event("CYCLE", &format!("Cycle {} complete in {:?}", cycle, elapsed));
            }

            // Small delay for TUI rendering
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }

        // Mark mission complete
        {
            let mut st = state_clone.lock().await;
            st.mission_complete = true;
            st.add_event("MISSION", "Mission complete - all cycles processed");
        }

        let _ = ui_tx.send(UiEvent::MissionComplete);
    });

    Ok(state)
}
