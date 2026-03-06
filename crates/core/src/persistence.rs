use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::models::{Disruption, MemoryEntry, MitigationPlan, PlannedAction, RiskAssessment};

#[derive(Debug, Clone)]
pub struct AnalysisRun {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub disruption: Disruption,
    pub risk: RiskAssessment,
    pub plan: MitigationPlan,
    pub actions: Vec<PlannedAction>,
    pub memory: MemoryEntry,
}

pub struct Db {
    conn: Connection,
}

impl Db {
    pub fn open(path: &str) -> Result<Self, String> {
        let conn = Connection::open(path).map_err(|e| format!("DB open failed: {e}"))?;

        // WAL mode for better concurrent read/write performance
        conn.execute_batch("PRAGMA journal_mode=WAL;")
            .map_err(|e| format!("WAL mode failed: {e}"))?;

        // Enforce foreign keys and secure defaults
        conn.execute_batch("PRAGMA foreign_keys=ON; PRAGMA secure_delete=ON;")
            .map_err(|e| format!("PRAGMA setup failed: {e}"))?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS analysis_runs (
                id TEXT PRIMARY KEY,
                timestamp TEXT NOT NULL,
                disruption_json TEXT NOT NULL,
                risk_json TEXT NOT NULL,
                plan_json TEXT NOT NULL,
                actions_json TEXT NOT NULL,
                memory_json TEXT NOT NULL
            );",
        )
        .map_err(|e| format!("Schema creation failed: {e}"))?;
        Ok(Self { conn })
    }

    pub fn save_run(&self, run: &AnalysisRun) -> Result<(), String> {
        let disruption_json =
            serde_json::to_string(&run.disruption).map_err(|e| format!("Serialize disruption: {e}"))?;
        let risk_json =
            serde_json::to_string(&run.risk).map_err(|e| format!("Serialize risk: {e}"))?;
        let plan_json =
            serde_json::to_string(&run.plan).map_err(|e| format!("Serialize plan: {e}"))?;
        let actions_json =
            serde_json::to_string(&run.actions).map_err(|e| format!("Serialize actions: {e}"))?;
        let memory_json =
            serde_json::to_string(&run.memory).map_err(|e| format!("Serialize memory: {e}"))?;

        self.conn
            .execute(
                "INSERT OR REPLACE INTO analysis_runs \
                 (id, timestamp, disruption_json, risk_json, plan_json, actions_json, memory_json) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    run.id,
                    run.timestamp.to_rfc3339(),
                    disruption_json,
                    risk_json,
                    plan_json,
                    actions_json,
                    memory_json,
                ],
            )
            .map_err(|e| format!("Insert failed: {e}"))?;
        Ok(())
    }

    pub fn load_all_runs(&self) -> Result<Vec<AnalysisRun>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, timestamp, disruption_json, risk_json, plan_json, actions_json, memory_json \
                 FROM analysis_runs ORDER BY timestamp DESC",
            )
            .map_err(|e| format!("Prepare failed: {e}"))?;

        let rows: Vec<(String, String, String, String, String, String, String)> = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                ))
            })
            .map_err(|e| format!("Query failed: {e}"))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("Row read failed: {e}"))?;

        let mut runs = Vec::with_capacity(rows.len());
        for (id, timestamp_str, disruption_json, risk_json, plan_json, actions_json, memory_json) in
            rows
        {
            let timestamp = timestamp_str
                .parse::<DateTime<Utc>>()
                .unwrap_or_else(|_| Utc::now());

            // Skip corrupted rows instead of failing the entire load
            let disruption: Disruption = match serde_json::from_str(&disruption_json) {
                Ok(v) => v,
                Err(e) => { eprintln!("Skipping run {id}: bad disruption JSON: {e}"); continue; }
            };
            let risk: RiskAssessment = match serde_json::from_str(&risk_json) {
                Ok(v) => v,
                Err(e) => { eprintln!("Skipping run {id}: bad risk JSON: {e}"); continue; }
            };
            let plan: MitigationPlan = match serde_json::from_str(&plan_json) {
                Ok(v) => v,
                Err(e) => { eprintln!("Skipping run {id}: bad plan JSON: {e}"); continue; }
            };
            let actions: Vec<PlannedAction> = match serde_json::from_str(&actions_json) {
                Ok(v) => v,
                Err(e) => { eprintln!("Skipping run {id}: bad actions JSON: {e}"); continue; }
            };
            let memory: MemoryEntry = match serde_json::from_str(&memory_json) {
                Ok(v) => v,
                Err(e) => { eprintln!("Skipping run {id}: bad memory JSON: {e}"); continue; }
            };
            runs.push(AnalysisRun {
                id,
                timestamp,
                disruption,
                risk,
                plan,
                actions,
                memory,
            });
        }

        Ok(runs)
    }
}

/// Generate a new unique ID for an analysis run.
pub fn new_run_id() -> String {
    Uuid::new_v4().to_string()
}
