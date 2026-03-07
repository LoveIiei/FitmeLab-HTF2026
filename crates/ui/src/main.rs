#![windows_subsystem = "windows"]

slint::include_modules!();

use scraa_core::agent::{AgentOrchestrator, UiEvent};
use scraa_core::gemini::GeminiClient;
use scraa_core::mock_data;
use scraa_core::models::*;
use scraa_core::news_monitor::NewsMonitor;
use scraa_core::persistence::{AnalysisRun, Db};
use scraa_core::state::AppState;
use slint::{Model, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use tokio::sync::mpsc;

fn main() {
    // Load API key
    // let api_key = std::env::var("GEMINI_API_KEY").unwrap_or_else(|_| {
    //     if let Ok(contents) = std::fs::read_to_string(".env") {
    //         for line in contents.lines() {
    //             if let Some(key) = line.strip_prefix("GEMINI_API_KEY=") {
    //                 return key.trim().to_string();
    //             }
    //         }
    //     }
    //     eprintln!("ERROR: Set GEMINI_API_KEY environment variable or create .env file");
    //     std::process::exit(1);
    // });
    let api_key = env!("GEMINI_API_KEY").trim().to_string();
    // Init shared state
    let company = mock_data::create_company();
    let suppliers = mock_data::create_suppliers();
    let inventory = mock_data::create_inventory();
    let state = AppState::new(company, suppliers, inventory).into_shared();

    // Create Tokio runtime for async agent work
    let rt = tokio::runtime::Runtime::new().unwrap();

    // Channels
    let (disruption_tx, mut disruption_rx) = mpsc::unbounded_channel::<Disruption>();
    let (ui_event_tx, ui_event_rx) = mpsc::unbounded_channel::<UiEvent>();
    let ui_event_rx = std::sync::Mutex::new(ui_event_rx);

    // Spawn agent listener in tokio runtime
    let agent_state = state.clone();
    let agent_api_key = api_key.clone();
    let agent_ui_tx = ui_event_tx.clone();

    rt.spawn(async move {
        let gemini = GeminiClient::new(agent_api_key);
        while let Some(disruption) = disruption_rx.recv().await {
            let orchestrator =
                AgentOrchestrator::new(gemini.clone(), agent_state.clone(), agent_ui_tx.clone());
            orchestrator.process_disruption(disruption).await;
        }
    });

    // Spawn news monitor
    let news_ui_tx = ui_event_tx.clone();
    let news_api_key = api_key.clone();
    rt.spawn(async move {
        let monitor = NewsMonitor::new(news_api_key, news_ui_tx);
        monitor.start().await;
    });

    // Open SQLite database — graceful fallback if DB fails
    let db = match Db::open("scraa_data.db") {
        Ok(db) => Some(db),
        Err(e) => {
            eprintln!("WARNING: Database unavailable ({e}). History will not persist.");
            None
        }
    };

    // Create UI
    let ui = MainWindow::new().unwrap();

    // Pre-create VecModel instances for incremental updates
    let actions_model: Rc<VecModel<UiAction>> = Rc::new(VecModel::default());
    let reasoning_model: Rc<VecModel<UiReasoningStep>> = Rc::new(VecModel::default());
    ui.set_actions(ModelRc::from(actions_model.clone()));
    ui.set_reasoning_steps(ModelRc::from(reasoning_model.clone()));

    // History model — load existing runs from DB
    let history_model: Rc<VecModel<UiHistoryEntry>> = Rc::new(VecModel::default());
    let loaded_runs: Vec<AnalysisRun> = if let Some(ref db) = db {
        match db.load_all_runs() {
            Ok(runs) => runs,
            Err(e) => {
                eprintln!("WARNING: Failed to load history: {e}");
                vec![]
            }
        }
    } else {
        vec![]
    };

    for run in &loaded_runs {
        history_model.push(to_ui_history_entry(run));
    }
    ui.set_history_runs(ModelRc::from(history_model.clone()));

    // Compute initial memory insights from loaded history
    apply_memory_insights(&ui, &loaded_runs);

    // Cache full AnalysisRun objects for history replay
    let runs_cache: Rc<RefCell<Vec<AnalysisRun>>> = Rc::new(RefCell::new(loaded_runs));

    // News alerts model
    let news_alerts_model: Rc<VecModel<UiNewsAlert>> = Rc::new(VecModel::default());
    ui.set_news_alerts(ModelRc::from(news_alerts_model.clone()));

    // Pending news disruptions keyed by alert id
    let news_disruptions: Rc<RefCell<HashMap<String, Disruption>>> =
        Rc::new(RefCell::new(HashMap::new()));

    // Store raw MitigationPlan for trade-off re-scoring
    let stored_plan: Rc<RefCell<Option<MitigationPlan>>> = Rc::new(RefCell::new(None));

    // ERP signals model
    let erp_signals_model: Rc<VecModel<UiErpSignal>> = Rc::new(VecModel::default());
    ui.set_erp_signals(ModelRc::from(erp_signals_model.clone()));

    // Buffer recommendations model
    let buffer_model: Rc<VecModel<UiBufferRecommendation>> = Rc::new(VecModel::default());
    ui.set_buffer_recommendations(ModelRc::from(buffer_model.clone()));

    // Reallocation options model
    let reallocation_model: Rc<VecModel<UiReallocationOption>> = Rc::new(VecModel::default());
    ui.set_reallocation_options(ModelRc::from(reallocation_model.clone()));

    // Bias checks model
    let bias_checks_model: Rc<VecModel<UiBiasCheck>> = Rc::new(VecModel::default());
    ui.set_bias_checks(ModelRc::from(bias_checks_model.clone()));

    // Populate disruption presets (keep as Rc<VecModel> for compound selection mutation)
    let presets_model: Rc<VecModel<UiDisruptionPreset>> = Rc::new(VecModel::from(vec![
        UiDisruptionPreset {
            id: "red_sea".into(),
            name: "Red Sea Crisis".into(),
            disruption_type: "Geopolitical".into(),
            severity: "critical".into(),
            affected_region: "Red Sea / Suez".into(),
            selected: false,
        },
        UiDisruptionPreset {
            id: "taiwan".into(),
            name: "Taiwan Strait".into(),
            disruption_type: "Geopolitical".into(),
            severity: "critical".into(),
            affected_region: "Taiwan / East China Sea".into(),
            selected: false,
        },
        UiDisruptionPreset {
            id: "rotterdam".into(),
            name: "Rotterdam Strike".into(),
            disruption_type: "Logistics".into(),
            severity: "high".into(),
            affected_region: "Rotterdam / North Sea".into(),
            selected: false,
        },
        UiDisruptionPreset {
            id: "korea_eq".into(),
            name: "Korea Earthquake".into(),
            disruption_type: "Natural Disaster".into(),
            severity: "high".into(),
            affected_region: "Busan / Korean Peninsula".into(),
            selected: false,
        },
        UiDisruptionPreset {
            id: "insolvency".into(),
            name: "Supplier Insolvency".into(),
            disruption_type: "Supplier Failure".into(),
            severity: "critical".into(),
            affected_region: "ShenZhen / China".into(),
            selected: false,
        },
    ]));
    ui.set_disruption_presets(ModelRc::from(presets_model.clone()));

    // Compound selection tracking
    let compound_ids: Rc<RefCell<HashSet<String>>> = Rc::new(RefCell::new(HashSet::new()));

    // ── Wire toggle-preset-selection ──
    let presets_model_toggle = presets_model.clone();
    let compound_ids_toggle = compound_ids.clone();
    let ui_weak_toggle = ui.as_weak();
    ui.on_toggle_preset_selection(move |id| {
        let Some(ui) = ui_weak_toggle.upgrade() else {
            return;
        };
        let mut selected = compound_ids_toggle.borrow_mut();
        if selected.contains(id.as_str()) {
            selected.remove(id.as_str());
        } else {
            selected.insert(id.to_string());
        }
        // Update each preset's selected bool in the model
        for i in 0..presets_model_toggle.row_count() {
            if let Some(mut p) = presets_model_toggle.row_data(i) {
                p.selected = selected.contains(p.id.as_str());
                presets_model_toggle.set_row_data(i, p);
            }
        }
        ui.set_compound_count(selected.len() as i32);
    });

    // ── Wire analyze-compound (fires both for single selected or multi) ──
    let tx_compound = disruption_tx.clone();
    let actions_model_compound = actions_model.clone();
    let reasoning_model_compound = reasoning_model.clone();
    let erp_model_compound = erp_signals_model.clone();
    let buffer_model_compound = buffer_model.clone();
    let realloc_model_compound = reallocation_model.clone();
    let bias_model_compound = bias_checks_model.clone();
    let stored_plan_compound = stored_plan.clone();
    let compound_ids_analyze = compound_ids.clone();
    let presets_model_analyze = presets_model.clone();
    let runs_cache_compound = runs_cache.clone();
    let ui_weak_compound = ui.as_weak();
    ui.on_analyze_compound(move || {
        let Some(ui) = ui_weak_compound.upgrade() else {
            return;
        };
        let selected: Vec<String> = compound_ids_analyze.borrow().iter().cloned().collect();
        if selected.is_empty() {
            return;
        }

        // Check for repeat risks before clearing
        let warning = compute_repeat_risks(&runs_cache_compound.borrow(), &selected);
        ui.set_repeat_risk_warning(warning.unwrap_or_default().into());

        *stored_plan_compound.borrow_mut() = None;
        clear_results(
            &actions_model_compound,
            &reasoning_model_compound,
            &erp_model_compound,
            &buffer_model_compound,
            &realloc_model_compound,
            &bias_model_compound,
            Some(&ui),
        );

        let disruption = if selected.len() == 1 {
            preset_to_disruption(&selected[0])
        } else {
            create_compound_disruption(&selected)
        };

        // Clear selection after triggering
        compound_ids_analyze.borrow_mut().clear();
        for i in 0..presets_model_analyze.row_count() {
            if let Some(mut p) = presets_model_analyze.row_data(i) {
                p.selected = false;
                presets_model_analyze.set_row_data(i, p);
            }
        }
        ui.set_compound_count(0);

        let _ = tx_compound.send(disruption);
    });

    // ── Wire select-disruption (kept for backward compat — now triggers toggle+analyze) ──
    let ui_weak_sel = ui.as_weak();
    ui.on_select_disruption(move |_id| {
        // This callback is no longer used directly — presets call toggle-preset-selection instead
        let _ = ui_weak_sel.upgrade();
    });

    // ── Wire save-action-edit ──
    let actions_model_edit = actions_model.clone();
    ui.on_save_action_edit(move |action_id, new_detail| {
        for i in 0..actions_model_edit.row_count() {
            if let Some(mut action) = actions_model_edit.row_data(i) {
                if action.id == action_id {
                    action.detail = new_detail.clone();
                    actions_model_edit.set_row_data(i, action);
                    break;
                }
            }
        }
    });

    // ── Wire export-markdown ──
    let ui_weak_export = ui.as_weak();
    let stored_plan_export = stored_plan.clone();
    let actions_model_export = actions_model.clone();
    let buffer_model_export = buffer_model.clone();
    ui.on_export_markdown(move || {
        let Some(ui) = ui_weak_export.upgrade() else {
            return;
        };
        let md = build_markdown_report(
            &ui,
            &stored_plan_export,
            &actions_model_export,
            &buffer_model_export,
        );
        // Try clipboard first, fall back to file
        let result = try_clipboard(&md).or_else(|_| write_report_file(&md));
        match result {
            Ok(msg) => {
                ui.set_export_message(msg.into());
                // Auto-clear the message after a few seconds via a timer
                let ui_weak2 = ui.as_weak();
                let t = slint::Timer::default();
                t.start(
                    slint::TimerMode::SingleShot,
                    std::time::Duration::from_secs(3),
                    move || {
                        if let Some(ui) = ui_weak2.upgrade() {
                            ui.set_export_message("".into());
                        }
                    },
                );
                std::mem::forget(t); // timer must stay alive
            }
            Err(e) => eprintln!("Export failed: {e}"),
        }
    });

    // ── Wire approve/reject ──
    let actions_model_approve = actions_model.clone();
    ui.on_approve_action(move |action_id| {
        update_action_in_model(&actions_model_approve, &action_id, "approved");
    });

    let actions_model_reject = actions_model.clone();
    ui.on_reject_action(move |action_id| {
        update_action_in_model(&actions_model_reject, &action_id, "rejected");
    });

    // ── Wire analyze-news-disruption ──
    let tx_news = disruption_tx.clone();
    let actions_model_news = actions_model.clone();
    let reasoning_model_news = reasoning_model.clone();
    let erp_model_news = erp_signals_model.clone();
    let buffer_model_news = buffer_model.clone();
    let realloc_model_news = reallocation_model.clone();
    let bias_model_news = bias_checks_model.clone();
    let stored_plan_news = stored_plan.clone();
    let ui_weak_news = ui.as_weak();
    let news_disruptions_analyze = news_disruptions.clone();
    let news_alerts_analyze = news_alerts_model.clone();
    ui.on_analyze_news_disruption(move |alert_id| {
        let disruption = {
            let mut map = news_disruptions_analyze.borrow_mut();
            map.remove(alert_id.as_str())
        };
        if let Some(d) = disruption {
            // Remove from alert band
            remove_alert_from_model(&news_alerts_analyze, &alert_id);
            *stored_plan_news.borrow_mut() = None;
            // Clear previous results and trigger agent
            clear_results(
                &actions_model_news,
                &reasoning_model_news,
                &erp_model_news,
                &buffer_model_news,
                &realloc_model_news,
                &bias_model_news,
                ui_weak_news.upgrade().as_ref(),
            );
            let _ = tx_news.send(d);
        }
    });

    // ── Wire dismiss-news-disruption ──
    let news_disruptions_dismiss = news_disruptions.clone();
    let news_alerts_dismiss = news_alerts_model.clone();
    ui.on_dismiss_news_disruption(move |alert_id| {
        news_disruptions_dismiss
            .borrow_mut()
            .remove(alert_id.as_str());
        remove_alert_from_model(&news_alerts_dismiss, &alert_id);
    });

    // ── Wire load-history-run ──
    let runs_cache_load = runs_cache.clone();
    let actions_model_load = actions_model.clone();
    let reasoning_model_load = reasoning_model.clone();
    let erp_model_load = erp_signals_model.clone();
    let buffer_model_load = buffer_model.clone();
    let realloc_model_load = reallocation_model.clone();
    let bias_model_load = bias_checks_model.clone();
    let stored_plan_load = stored_plan.clone();
    let ui_weak_load = ui.as_weak();
    ui.on_load_history_run(move |run_id| {
        let Some(ui) = ui_weak_load.upgrade() else {
            return;
        };
        let cache = runs_cache_load.borrow();
        if let Some(run) = cache.iter().find(|r| r.id == run_id.as_str()) {
            *stored_plan_load.borrow_mut() = Some(run.plan.clone());
            load_run_into_ui(
                &ui,
                run,
                &actions_model_load,
                &reasoning_model_load,
                &erp_model_load,
                &buffer_model_load,
                &realloc_model_load,
                &bias_model_load,
            );
        }
    });

    // ── Wire update-thresholds ──
    let threshold_state = state.clone();
    ui.on_update_thresholds(move |auto_approve, escalate| {
        let auto_approve = auto_approve.clamp(0, 100) as u32;
        let escalate = escalate.clamp(0, 100) as u32;
        match threshold_state.write() {
            Ok(mut state) => {
                state.hitl_thresholds.auto_approve_below = auto_approve;
                state.hitl_thresholds.escalate_above = escalate;
            }
            Err(e) => {
                let mut state = e.into_inner();
                state.hitl_thresholds.auto_approve_below = auto_approve;
                state.hitl_thresholds.escalate_above = escalate;
            }
        }
    });

    // ── Wire update-trade-off-weights ──
    let stored_plan_tradeoff = stored_plan.clone();
    let ui_weak_tradeoff = ui.as_weak();
    ui.on_update_trade_off_weights(move |w_cost, w_speed, w_service| {
        let plan = stored_plan_tradeoff.borrow();
        if let (Some(plan), Some(ui)) = (plan.as_ref(), ui_weak_tradeoff.upgrade()) {
            let scenarios_ui = compute_trade_off_scenarios(plan, w_cost, w_speed, w_service);
            ui.set_scenarios(ModelRc::new(VecModel::from(scenarios_ui)));
        }
    });

    // Capture new models for timer closure
    let reallocation_model_timer = reallocation_model.clone();
    let bias_checks_model_timer = bias_checks_model.clone();
    let runs_cache_timer = runs_cache.clone();

    // ── Poll timer for UI events ──
    let ui_weak = ui.as_weak();
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(50),
        move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };

            let mut rx = ui_event_rx.lock().unwrap();
            while let Ok(event) = rx.try_recv() {
                match event {
                    UiEvent::AgentStatusChanged(status) => {
                        if status.contains("Analyzing")
                            || status.contains("Assessing")
                            || status.contains("Planning")
                            || status.contains("Generating")
                            || status.contains("Updating")
                        {
                            ui.set_agent_running(true);
                        }
                        ui.set_agent_status(status.into());
                    }
                    UiEvent::RiskAssessmentReady(risk) => {
                        ui.set_risk_score(risk.overall_risk_score as i32);
                        ui.set_risk_reasoning(risk.reasoning.into());
                        ui.set_production_days_at_risk(risk.production_days_at_risk as i32);
                        ui.set_revenue_at_risk(
                            format!("EUR {:.0}", risk.revenue_at_risk_eur).into(),
                        );

                        // Compute average supplier health score
                        let avg_health = if risk.affected_suppliers.is_empty() {
                            0
                        } else {
                            let sum: f64 = risk
                                .affected_suppliers
                                .iter()
                                .map(|s| s.reliability_score * 100.0)
                                .sum();
                            (sum / risk.affected_suppliers.len() as f64).round() as i32
                        };
                        ui.set_supplier_health_score(avg_health);

                        let suppliers: Vec<UiAffectedSupplier> = risk
                            .affected_suppliers
                            .iter()
                            .map(|s| UiAffectedSupplier {
                                supplier_name: s.supplier_name.clone().into(),
                                components: s.components_at_risk.join(", ").into(),
                                days_of_stock: s.days_of_stock_remaining as i32,
                                is_sole_source: s.is_sole_source,
                                impact_level: s.impact_level.clone().into(),
                                health_score: (s.reliability_score * 100.0).round() as i32,
                            })
                            .collect();
                        ui.set_affected_suppliers(ModelRc::new(VecModel::from(suppliers)));

                        // Update supply chain graph node states
                        let aff_sup: HashSet<&str> = risk
                            .affected_suppliers
                            .iter()
                            .map(|s| s.supplier_id.as_str())
                            .collect();
                        let aff_comp: HashSet<&str> = risk
                            .affected_suppliers
                            .iter()
                            .flat_map(|s| s.components_at_risk.iter().map(|c| c.as_str()))
                            .collect();
                        ui.set_g_sup1_affected(aff_sup.contains("SUP-001"));
                        ui.set_g_sup2_affected(aff_sup.contains("SUP-002"));
                        ui.set_g_sup3_affected(aff_sup.contains("SUP-003"));
                        ui.set_g_sup4_affected(aff_sup.contains("SUP-004"));
                        ui.set_g_mcu_affected(aff_comp.contains("MCU-3200"));
                        ui.set_g_asic_affected(aff_comp.contains("ASIC-700"));
                        ui.set_g_pwr_affected(aff_comp.contains("PWR-IC-500"));
                        ui.set_g_mos_affected(aff_comp.contains("MOSFET-200N"));
                        ui.set_g_pcb1_affected(aff_comp.contains("PCB-ASM-100"));
                        ui.set_g_pcb2_affected(aff_comp.contains("PCB-ASM-200"));
                        ui.set_g_acc_affected(aff_comp.contains("MEMS-ACC-50"));
                        ui.set_g_gyro_affected(aff_comp.contains("MEMS-GYRO-30"));

                        ui.set_current_tab(0);
                    }
                    UiEvent::MitigationPlanReady(plan) => {
                        // Compute initial trade-off scores with current weights
                        let w_cost = ui.get_cost_weight();
                        let w_speed = ui.get_speed_weight();
                        let w_service = ui.get_service_weight();
                        let scenarios_ui =
                            compute_trade_off_scenarios(&plan, w_cost, w_speed, w_service);
                        ui.set_scenarios(ModelRc::new(VecModel::from(scenarios_ui)));
                        // Store plan for re-scoring
                        *stored_plan.borrow_mut() = Some(plan);
                    }
                    UiEvent::ActionProposed(action) => {
                        actions_model.push(to_ui_action(&action));
                    }
                    UiEvent::ReasoningStepAdded(step) => {
                        reasoning_model.push(UiReasoningStep {
                            step_number: step.step_number as i32,
                            layer: step.layer.into(),
                            input_summary: step.input_summary.into(),
                            output_summary: step.output_summary.into(),
                            confidence: format!("{:.0}%", step.confidence * 100.0).into(),
                            duration_ms: format!("{}", step.duration_ms).into(),
                            llm_prompt: step.llm_prompt.into(),
                            llm_response: step.llm_response.into(),
                        });
                    }
                    UiEvent::AgentComplete => {
                        ui.set_agent_running(false);
                        ui.set_agent_status("Analysis complete".into());
                    }
                    UiEvent::AgentError(err) => {
                        ui.set_agent_running(false);
                        let first_line = err.lines().next().unwrap_or("Unknown error");
                        let truncated: String = first_line.chars().take(80).collect();
                        let short = if truncated.len() < first_line.len() {
                            format!("Error: {truncated}…")
                        } else {
                            format!("Error: {truncated}")
                        };
                        ui.set_agent_status(short.into());
                    }
                    UiEvent::MemoryUpdated(_) => {}
                    UiEvent::RunSaved(run) => {
                        if let Some(ref db) = db {
                            if let Err(e) = db.save_run(&run) {
                                eprintln!("DB save error: {e}");
                            }
                        }
                        history_model.insert(0, to_ui_history_entry(&run));
                        runs_cache_timer.borrow_mut().insert(0, run);
                        update_memory_insights_from_history(&ui, &history_model);
                    }
                    UiEvent::ErpSignalsReady(signals) => {
                        clear_vec_model(&erp_signals_model);
                        for sig in signals {
                            erp_signals_model.push(UiErpSignal {
                                component_id: sig.component_id.into(),
                                component_name: sig.component_name.into(),
                                current_stock: sig.current_stock as i32,
                                daily_consumption: sig.daily_consumption as i32,
                                days_of_stock: sig.days_of_stock as i32,
                                safety_stock_days: sig.safety_stock_days as i32,
                                status: sig.status.into(),
                                reorder_needed: sig.reorder_needed,
                                is_affected: sig.is_affected,
                            });
                        }
                    }
                    UiEvent::BufferRecommendationsReady(recs) => {
                        clear_vec_model(&buffer_model);
                        for rec in recs {
                            buffer_model.push(UiBufferRecommendation {
                                component_id: rec.component_id.into(),
                                component_name: rec.component_name.into(),
                                current_days: rec.current_days as i32,
                                recommended_days: rec.recommended_days as i32,
                                deficit_days: rec.deficit_days,
                                deficit_units: rec.deficit_units,
                                cost_to_fill: format!("EUR {:.0}", rec.cost_to_fill_eur).into(),
                                urgency: rec.urgency.into(),
                            });
                        }
                    }
                    UiEvent::SupplierReallocationReady(opts) => {
                        clear_vec_model(&reallocation_model_timer);
                        for opt in opts {
                            let level = if opt.lead_time_delta_days > 30 {
                                "high"
                            } else if opt.lead_time_delta_days > 14 {
                                "medium"
                            } else {
                                "low"
                            };
                            let delta_str = if opt.lead_time_delta_days >= 0 {
                                format!("+{}d", opt.lead_time_delta_days)
                            } else {
                                format!("{}d", opt.lead_time_delta_days)
                            };
                            reallocation_model_timer.push(UiReallocationOption {
                                component_id: opt.component_id.into(),
                                component_name: opt.component_name.into(),
                                affected_supplier: opt.affected_supplier.into(),
                                is_sole_source: opt.is_sole_source,
                                alternative_name: opt.alternative_name.into(),
                                alternative_type: opt.alternative_type.into(),
                                lead_time_delta_str: delta_str.into(),
                                lead_time_level: level.into(),
                                cost_premium_pct: format!("+{:.0}%", opt.cost_premium_pct).into(),
                                feasibility: opt.feasibility.into(),
                                recommendation: opt.recommendation.into(),
                            });
                        }
                    }
                    UiEvent::BiasValidationReady(validation) => {
                        clear_vec_model(&bias_checks_model_timer);
                        for chk in validation.checks {
                            bias_checks_model_timer.push(UiBiasCheck {
                                name: chk.name.into(),
                                passed: chk.passed,
                                detail: chk.detail.into(),
                            });
                        }
                    }
                    UiEvent::NewsMonitorStatus(status) => {
                        ui.set_news_monitor_status(status.into());
                    }
                    UiEvent::NewsDisruptionDetected(disruption, headline) => {
                        let alert_id = disruption.id.clone();
                        let dtype_str = disruption_type_str(&disruption.disruption_type);
                        let sev_str = severity_str(&disruption.severity);
                        news_disruptions
                            .borrow_mut()
                            .insert(alert_id.clone(), disruption);
                        news_alerts_model.push(UiNewsAlert {
                            id: alert_id.into(),
                            headline: headline.into(),
                            disruption_type: dtype_str.into(),
                            severity: sev_str.into(),
                        });
                    }
                }
            }
        },
    );

    ui.run().unwrap();
}

// ── Helpers ──

fn clear_vec_model<T: Clone + 'static>(model: &Rc<VecModel<T>>) {
    while model.row_count() > 0 {
        model.remove(model.row_count() - 1);
    }
}

fn clear_results(
    actions_model: &Rc<VecModel<UiAction>>,
    reasoning_model: &Rc<VecModel<UiReasoningStep>>,
    erp_signals_model: &Rc<VecModel<UiErpSignal>>,
    buffer_model: &Rc<VecModel<UiBufferRecommendation>>,
    reallocation_model: &Rc<VecModel<UiReallocationOption>>,
    bias_checks_model: &Rc<VecModel<UiBiasCheck>>,
    ui: Option<&MainWindow>,
) {
    clear_vec_model(actions_model);
    clear_vec_model(reasoning_model);
    clear_vec_model(erp_signals_model);
    clear_vec_model(buffer_model);
    clear_vec_model(reallocation_model);
    clear_vec_model(bias_checks_model);
    if let Some(ui) = ui {
        ui.set_risk_score(0);
        ui.set_risk_reasoning(SharedString::default());
        ui.set_production_days_at_risk(0);
        ui.set_revenue_at_risk("EUR 0".into());
        ui.set_supplier_health_score(0);
        ui.set_affected_suppliers(ModelRc::default());
        ui.set_scenarios(ModelRc::default());
        ui.set_agent_running(true);
        ui.set_history_mode_label(SharedString::default());
        // Reset graph node states
        ui.set_g_sup1_affected(false);
        ui.set_g_sup2_affected(false);
        ui.set_g_sup3_affected(false);
        ui.set_g_sup4_affected(false);
        ui.set_g_mcu_affected(false);
        ui.set_g_asic_affected(false);
        ui.set_g_pwr_affected(false);
        ui.set_g_mos_affected(false);
        ui.set_g_pcb1_affected(false);
        ui.set_g_pcb2_affected(false);
        ui.set_g_acc_affected(false);
        ui.set_g_gyro_affected(false);
    }
}

fn apply_memory_insights(ui: &MainWindow, runs: &[AnalysisRun]) {
    if runs.is_empty() {
        return;
    }
    // Count disruption types
    let mut type_counts: HashMap<&str, usize> = HashMap::new();
    let mut total_risk: u32 = 0;
    for run in runs {
        let t = disruption_type_str(&run.disruption.disruption_type);
        *type_counts.entry(t).or_insert(0) += 1;
        total_risk += run.risk.overall_risk_score;
    }
    let common_type = type_counts
        .iter()
        .max_by_key(|(_, c)| *c)
        .map(|(t, _)| *t)
        .unwrap_or("—");
    let avg_risk = total_risk / runs.len() as u32;

    // Most flagged supplier across all affected_suppliers
    let mut supplier_counts: HashMap<&str, usize> = HashMap::new();
    for run in runs {
        for s in &run.risk.affected_suppliers {
            *supplier_counts.entry(s.supplier_name.as_str()).or_insert(0) += 1;
        }
    }
    let top_supplier = supplier_counts
        .iter()
        .max_by_key(|(_, c)| *c)
        .map(|(name, count)| format!("{name} ({count}x)"))
        .unwrap_or_else(|| "—".into());

    ui.set_memory_total_runs(runs.len().to_string().into());
    ui.set_memory_common_type(common_type.into());
    ui.set_memory_avg_risk(format!("{avg_risk}/100").into());
    ui.set_memory_top_supplier(top_supplier.into());
}

fn update_memory_insights_from_history(
    ui: &MainWindow,
    history_model: &Rc<VecModel<UiHistoryEntry>>,
) {
    let count = history_model.row_count();
    if count == 0 {
        return;
    }

    let mut type_counts: HashMap<String, usize> = HashMap::new();
    let mut total_risk: i32 = 0;
    for i in 0..count {
        if let Some(entry) = history_model.row_data(i) {
            *type_counts
                .entry(entry.disruption_type.to_string())
                .or_insert(0) += 1;
            total_risk += entry.risk_score;
        }
    }
    let common_type = type_counts
        .iter()
        .max_by_key(|(_, c)| *c)
        .map(|(t, _)| t.as_str())
        .unwrap_or("—");
    let avg_risk = total_risk / count as i32;

    ui.set_memory_total_runs(count.to_string().into());
    ui.set_memory_common_type(common_type.into());
    ui.set_memory_avg_risk(format!("{avg_risk}/100").into());
    // top_supplier not recomputable from UiHistoryEntry — keep existing value
}

fn remove_alert_from_model(model: &Rc<VecModel<UiNewsAlert>>, alert_id: &SharedString) {
    for i in 0..model.row_count() {
        if let Some(alert) = model.row_data(i) {
            if alert.id == *alert_id {
                model.remove(i);
                break;
            }
        }
    }
}

fn to_ui_action(action: &PlannedAction) -> UiAction {
    let type_str = match action.action_type {
        ActionType::Email => "email",
        ActionType::PurchaseOrder => "purchase_order",
        ActionType::RouteChange => "route_change",
        ActionType::BufferStock => "buffer_stock",
        ActionType::Escalation => "escalation",
    };
    let priority_str = match action.priority {
        Priority::Low => "low",
        Priority::Medium => "medium",
        Priority::High => "high",
        Priority::Critical => "critical",
    };
    let status_str = match action.status {
        ActionStatus::Proposed => "proposed",
        ActionStatus::Approved => "approved",
        ActionStatus::Rejected => "rejected",
        ActionStatus::Executed => "executed",
    };

    UiAction {
        id: action.id.clone().into(),
        action_type: type_str.into(),
        priority: priority_str.into(),
        status: status_str.into(),
        title: action.title.clone().into(),
        detail: action.detail.clone().into(),
        target: action.target.clone().into(),
    }
}

fn to_ui_history_entry(run: &AnalysisRun) -> UiHistoryEntry {
    let recommended_name = run
        .plan
        .scenarios
        .iter()
        .find(|s| s.id == run.plan.recommended_scenario_id)
        .map(|s| s.name.as_str())
        .unwrap_or("—")
        .to_string();

    UiHistoryEntry {
        id: run.id.clone().into(),
        timestamp: run
            .timestamp
            .format("%Y-%m-%d %H:%M UTC")
            .to_string()
            .into(),
        disruption_title: run.disruption.title.clone().into(),
        disruption_type: disruption_type_str(&run.disruption.disruption_type).into(),
        risk_score: run.risk.overall_risk_score as i32,
        actions_count: run.actions.len() as i32,
        recommended_scenario: recommended_name.into(),
    }
}

fn disruption_type_str(dtype: &DisruptionType) -> &'static str {
    match dtype {
        DisruptionType::Geopolitical => "Geopolitical",
        DisruptionType::NaturalDisaster => "Natural Disaster",
        DisruptionType::Logistics => "Logistics",
        DisruptionType::SupplierFailure => "Supplier Failure",
        DisruptionType::Regulatory => "Regulatory",
    }
}

fn severity_str(sev: &Severity) -> &'static str {
    match sev {
        Severity::Low => "low",
        Severity::Medium => "medium",
        Severity::High => "high",
        Severity::Critical => "critical",
    }
}

fn compute_trade_off_scenarios(
    plan: &MitigationPlan,
    w_cost: i32,
    w_speed: i32,
    w_service: i32,
) -> Vec<UiScenario> {
    if plan.scenarios.is_empty() {
        return vec![];
    }

    let max_cost = plan
        .scenarios
        .iter()
        .map(|s| s.estimated_cost_eur)
        .fold(0.0_f64, f64::max)
        .max(1.0);
    let max_delay = plan
        .scenarios
        .iter()
        .map(|s| s.estimated_delay_days)
        .max()
        .unwrap_or(1)
        .max(1) as f64;

    let w_total = (w_cost + w_speed + w_service).max(1) as f64;

    let mut scored: Vec<(UiScenario, i32)> = plan
        .scenarios
        .iter()
        .map(|s| {
            let norm_cost = s.estimated_cost_eur / max_cost;
            let norm_delay = s.estimated_delay_days as f64 / max_delay;
            // Parse service level impact to a 0-1 score
            let service_score = parse_service_level_score(&s.service_level_impact);

            let utility = (w_cost as f64 * (1.0 - norm_cost)
                + w_speed as f64 * (1.0 - norm_delay)
                + w_service as f64 * service_score)
                / w_total;

            let score = (utility * 100.0).round() as i32;

            let ui_s = UiScenario {
                id: s.id.clone().into(),
                name: s.name.clone().into(),
                description: s.description.clone().into(),
                cost: format!("EUR {:.0}", s.estimated_cost_eur).into(),
                delay_days: s.estimated_delay_days as i32,
                service_level: s.service_level_impact.clone().into(),
                is_recommended: s.id == plan.recommended_scenario_id,
                trade_off_score: score,
            };
            (ui_s, score)
        })
        .collect();

    // Sort descending by score
    scored.sort_by(|a, b| b.1.cmp(&a.1));
    scored.into_iter().map(|(s, _)| s).collect()
}

fn parse_service_level_score(impact: &str) -> f64 {
    let lower = impact.to_lowercase();
    if lower.contains("no impact") || lower.contains("none") || lower.contains("minimal") {
        1.0
    } else if lower.contains("low") || lower.contains("minor") {
        0.8
    } else if lower.contains("moderate") || lower.contains("medium") {
        0.5
    } else if lower.contains("high") || lower.contains("significant") || lower.contains("major") {
        0.3
    } else if lower.contains("severe") || lower.contains("critical") {
        0.1
    } else {
        0.5 // default
    }
}

// ── Compound disruption helpers ──

fn preset_to_disruption(id: &str) -> Disruption {
    match id {
        "red_sea" => mock_data::create_red_sea_disruption(),
        "taiwan" => mock_data::create_taiwan_strait_disruption(),
        "rotterdam" => mock_data::create_rotterdam_strike_disruption(),
        "korea_eq" => mock_data::create_korea_earthquake_disruption(),
        "insolvency" => mock_data::create_supplier_insolvency_disruption(),
        _ => mock_data::create_red_sea_disruption(),
    }
}

fn create_compound_disruption(ids: &[String]) -> Disruption {
    use chrono::Utc;
    use scraa_core::persistence::new_run_id;

    let disruptions: Vec<Disruption> = ids.iter().map(|id| preset_to_disruption(id)).collect();

    let titles: Vec<&str> = disruptions.iter().map(|d| d.title.as_str()).collect();
    let combined_title = format!("COMPOUND: {}", titles.join(" + "));

    let all_regions: Vec<String> = {
        let mut seen = HashSet::new();
        disruptions
            .iter()
            .flat_map(|d| d.affected_regions.iter().cloned())
            .filter(|r| seen.insert(r.clone()))
            .collect()
    };

    let max_severity = disruptions
        .iter()
        .map(|d| match d.severity {
            Severity::Critical => 3u8,
            Severity::High => 2,
            Severity::Medium => 1,
            Severity::Low => 0,
        })
        .max()
        .unwrap_or(2);
    let severity = match max_severity {
        3 => Severity::Critical,
        2 => Severity::High,
        1 => Severity::Medium,
        _ => Severity::Low,
    };

    let signals: Vec<String> = disruptions
        .iter()
        .map(|d| format!("[{}]\n{}", d.title, d.raw_signal))
        .collect();

    let combined_signal = format!(
        "COMPOUND DISRUPTION ALERT — Multiple simultaneous supply chain events detected.\n\n\
         {}\n\n\
         CRITICAL ANALYSIS REQUIREMENT: These disruptions occur simultaneously. You MUST analyze:\n\
         1. ROUTE CONFLICTS: Alternative routes blocked by other disruptions (e.g., Cape of Good Hope \
            unavailable if Rotterdam is also affected).\n\
         2. COMPOUNDED EXPOSURE: Suppliers affected by multiple events simultaneously.\n\
         3. MULTIPLICATIVE RISK: Risk score must reflect compound impact, not simple addition.\n\
         4. CASCADING EFFECTS: How one disruption amplifies another.",
        signals.join("\n\n")
    );

    Disruption {
        id: new_run_id(),
        title: combined_title,
        disruption_type: DisruptionType::Geopolitical,
        affected_regions: all_regions,
        severity,
        detected_at: Utc::now(),
        source: "Compound Analysis Engine".into(),
        raw_signal: combined_signal,
    }
}

// ── Repeat-risk warning ──

fn compute_repeat_risks(runs: &[AnalysisRun], selected_ids: &[String]) -> Option<String> {
    if runs.is_empty() {
        return None;
    }

    // Count how often each supplier appeared in past runs
    let mut supplier_counts: HashMap<String, usize> = HashMap::new();
    let mut region_counts: HashMap<String, usize> = HashMap::new();

    for run in runs {
        for s in &run.risk.affected_suppliers {
            *supplier_counts.entry(s.supplier_name.clone()).or_insert(0) += 1;
        }
        for r in &run.disruption.affected_regions {
            *region_counts.entry(r.clone()).or_insert(0) += 1;
        }
    }

    // Also check the regions of the selected disruptions against history
    let selected_disruptions: Vec<Disruption> = selected_ids
        .iter()
        .map(|id| preset_to_disruption(id))
        .collect();
    let selected_regions: HashSet<String> = selected_disruptions
        .iter()
        .flat_map(|d| d.affected_regions.iter().cloned())
        .collect();

    let mut warnings: Vec<String> = Vec::new();

    // Suppliers appearing 2+ times in history that are affected in selected scenarios
    for (name, count) in &supplier_counts {
        if *count >= 2 {
            warnings.push(format!("{} ({count}× flagged)", name));
        }
    }

    // Regions appearing 2+ times that overlap with selected
    for region in &selected_regions {
        if let Some(count) = region_counts.get(region) {
            if *count >= 2 {
                warnings.push(format!("{region} ({count}× disrupted)"));
            }
        }
    }

    if warnings.is_empty() {
        None
    } else {
        warnings.dedup();
        Some(warnings.join(", "))
    }
}

// ── Markdown export ──

fn build_markdown_report(
    ui: &MainWindow,
    stored_plan: &Rc<RefCell<Option<MitigationPlan>>>,
    actions_model: &Rc<VecModel<UiAction>>,
    buffer_model: &Rc<VecModel<UiBufferRecommendation>>,
) -> String {
    use chrono::Utc;
    let now = Utc::now().format("%Y-%m-%d %H:%M UTC").to_string();
    let risk = ui.get_risk_score();
    let risk_emoji = if risk >= 75 {
        "🔴"
    } else if risk >= 50 {
        "🟠"
    } else {
        "🟡"
    };

    let mut md = format!(
        "# SCRAA — Supply Chain Risk Assessment Report\n\n\
         **Generated:** {now}  \n\
         **System:** Supply Chain Resilience Autonomous Agent v0.2\n\n\
         ---\n\n\
         ## Executive Summary\n\n\
         | Metric | Value |\n\
         |--------|-------|\n\
         | Risk Score | {risk}/100 {risk_emoji} |\n\
         | Production Days at Risk | {} days |\n\
         | Revenue at Risk | {} |\n\
         | Supplier Health | {}% |\n\n",
        ui.get_production_days_at_risk(),
        ui.get_revenue_at_risk(),
        ui.get_supplier_health_score(),
    );

    // Affected Suppliers
    let suppliers = ui.get_affected_suppliers();
    if suppliers.row_count() > 0 {
        md.push_str("## Affected Suppliers\n\n");
        md.push_str("| Supplier | Components | Days Stock | Sole Source | Impact |\n");
        md.push_str("|----------|------------|-----------|-------------|--------|\n");
        for i in 0..suppliers.row_count() {
            if let Some(s) = suppliers.row_data(i) {
                let sole = if s.is_sole_source { "⚠ YES" } else { "No" };
                md.push_str(&format!(
                    "| {} | {} | {} | {} | {} |\n",
                    s.supplier_name, s.components, s.days_of_stock, sole, s.impact_level
                ));
            }
        }
        md.push('\n');
    }

    // Mitigation Scenarios
    if let Some(plan) = stored_plan.borrow().as_ref() {
        md.push_str("## Mitigation Scenarios\n\n");
        for s in &plan.scenarios {
            let rec = if s.id == plan.recommended_scenario_id {
                " ✅ **Recommended**"
            } else {
                ""
            };
            md.push_str(&format!(
                "### {}{}\n\n{}\n\n\
                 - **Cost:** EUR {:.0}\n\
                 - **Delay:** {} days\n\
                 - **Service Impact:** {}\n\n",
                s.name,
                rec,
                s.description,
                s.estimated_cost_eur,
                s.estimated_delay_days,
                s.service_level_impact
            ));
            md.push_str("**Actions:**\n");
            for a in &s.actions {
                md.push_str(&format!("- {}\n", a));
            }
            md.push('\n');
        }
        md.push_str(&format!("**AI Reasoning:** {}\n\n", plan.reasoning));
    }

    // Planned Actions
    if actions_model.row_count() > 0 {
        md.push_str("## Planned Actions\n\n");
        for i in 0..actions_model.row_count() {
            if let Some(a) = actions_model.row_data(i) {
                md.push_str(&format!(
                    "### {} [{}] — {}\n\n\
                     **Target:** {}  \n\
                     **Status:** {}  \n\n\
                     {}\n\n---\n\n",
                    a.title,
                    a.priority.to_uppercase(),
                    a.action_type,
                    a.target,
                    a.status,
                    a.detail
                ));
            }
        }
    }

    // Buffer Stock Requirements
    if buffer_model.row_count() > 0 {
        md.push_str("## Buffer Stock Requirements\n\n");
        md.push_str(
            "| Component | Current Days | Recommended | Deficit | Cost to Fill | Urgency |\n",
        );
        md.push_str("|-----------|-------------|-------------|---------|-------------|--------|\n");
        for i in 0..buffer_model.row_count() {
            if let Some(b) = buffer_model.row_data(i) {
                md.push_str(&format!(
                    "| {} | {} | {} | {} days | {} | {} |\n",
                    b.component_name,
                    b.current_days,
                    b.recommended_days,
                    b.deficit_days,
                    b.cost_to_fill,
                    b.urgency
                ));
            }
        }
        md.push('\n');
    }

    md.push_str("---\n\n*Generated by SCRAA — Supply Chain Resilience Autonomous Agent*\n");
    md
}

fn try_clipboard(text: &str) -> Result<String, String> {
    let mut board = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    board.set_text(text).map_err(|e| e.to_string())?;
    Ok("✓ Copied".to_string())
}

fn write_report_file(text: &str) -> Result<String, String> {
    use chrono::Utc;
    let fname = format!("scraa-report-{}.md", Utc::now().format("%Y%m%d-%H%M%S"));
    std::fs::write(&fname, text).map_err(|e| e.to_string())?;
    Ok(format!("✓ {fname}"))
}

fn load_run_into_ui(
    ui: &MainWindow,
    run: &AnalysisRun,
    actions_model: &Rc<VecModel<UiAction>>,
    reasoning_model: &Rc<VecModel<UiReasoningStep>>,
    erp_model: &Rc<VecModel<UiErpSignal>>,
    buffer_model: &Rc<VecModel<UiBufferRecommendation>>,
    realloc_model: &Rc<VecModel<UiReallocationOption>>,
    bias_model: &Rc<VecModel<UiBiasCheck>>,
) {
    // Clear all models
    clear_vec_model(actions_model);
    clear_vec_model(reasoning_model);
    clear_vec_model(erp_model);
    clear_vec_model(buffer_model);
    clear_vec_model(realloc_model);
    clear_vec_model(bias_model);

    // Populate risk assessment
    let risk = &run.risk;
    ui.set_risk_score(risk.overall_risk_score as i32);
    ui.set_risk_reasoning(risk.reasoning.clone().into());
    ui.set_production_days_at_risk(risk.production_days_at_risk as i32);
    ui.set_revenue_at_risk(format!("EUR {:.0}", risk.revenue_at_risk_eur).into());

    let avg_health = if risk.affected_suppliers.is_empty() {
        0
    } else {
        let sum: f64 = risk
            .affected_suppliers
            .iter()
            .map(|s| s.reliability_score * 100.0)
            .sum();
        (sum / risk.affected_suppliers.len() as f64).round() as i32
    };
    ui.set_supplier_health_score(avg_health);

    let suppliers: Vec<UiAffectedSupplier> = risk
        .affected_suppliers
        .iter()
        .map(|s| UiAffectedSupplier {
            supplier_name: s.supplier_name.clone().into(),
            components: s.components_at_risk.join(", ").into(),
            days_of_stock: s.days_of_stock_remaining as i32,
            is_sole_source: s.is_sole_source,
            impact_level: s.impact_level.clone().into(),
            health_score: (s.reliability_score * 100.0).round() as i32,
        })
        .collect();
    ui.set_affected_suppliers(ModelRc::new(VecModel::from(suppliers)));

    // Populate scenarios using neutral weights so all options are visible
    let scenarios_ui = compute_trade_off_scenarios(&run.plan, 5, 5, 5);
    ui.set_scenarios(ModelRc::new(VecModel::from(scenarios_ui)));

    // Populate actions
    for action in &run.actions {
        actions_model.push(to_ui_action(action));
    }

    // Add a single reasoning step summarising the memory entry
    let lessons = if run.memory.lessons_learned.is_empty() {
        "No lessons recorded.".to_string()
    } else {
        run.memory.lessons_learned.join("\n• ")
    };
    reasoning_model.push(UiReasoningStep {
        step_number: 1,
        layer: "Memory Replay".into(),
        input_summary: format!("Historical run: {}", run.disruption.title).into(),
        output_summary: run.memory.mitigation_chosen.clone().into(),
        confidence: "100%".into(),
        duration_ms: "0".into(),
        llm_prompt: "Historical analysis loaded from database.".into(),
        llm_response: format!("Outcome: {}\n\nLessons:\n• {}", run.memory.outcome, lessons).into(),
    });

    // Show history mode badge and update status
    let label = format!(
        "{} — {}",
        run.disruption.title,
        run.timestamp.format("%Y-%m-%d %H:%M UTC")
    );
    ui.set_history_mode_label(label.into());
    ui.set_current_tab(0);
    ui.set_agent_running(false);
    ui.set_agent_status(format!("Viewing historical analysis: {}", run.disruption.title).into());
}

fn update_action_in_model(
    model: &Rc<VecModel<UiAction>>,
    action_id: &SharedString,
    new_status: &str,
) {
    for i in 0..model.row_count() {
        if let Some(mut action) = model.row_data(i) {
            if action.id == *action_id {
                action.status = new_status.into();
                model.set_row_data(i, action);
                break;
            }
        }
    }
}
