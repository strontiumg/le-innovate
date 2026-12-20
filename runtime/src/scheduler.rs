//! DAG task graph, bounded-concurrency wave scheduler, retries, and 100/100 validator.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use crate::audit::{unix_timestamp_secs, write_atomic_json, AuditLog};
use crate::catalog::{RoleCatalog, RoleProfile, EXPECTED_ROLE_COUNT};
use crate::error::RuntimeError;
use crate::json::{parse_json, JsonValue};
use crate::provider::{ModelProvider, ProviderRequest};

#[derive(Debug, Clone)]
pub struct TaskNode {
    pub id: String,
    pub depends_on: Vec<String>,
}

/// Directed acyclic graph validated with Kahn's algorithm.
#[derive(Debug, Clone)]
pub struct TaskGraph {
    nodes: BTreeMap<String, Vec<String>>,
}

impl TaskGraph {
    pub fn from_nodes(raw_nodes: Vec<TaskNode>) -> Result<Self, RuntimeError> {
        let mut nodes = BTreeMap::new();
        for node in raw_nodes {
            if node.id.trim().is_empty() {
                return Err(RuntimeError::InvalidGraph("empty task id".to_string()));
            }
            if nodes.insert(node.id.clone(), node.depends_on).is_some() {
                return Err(RuntimeError::InvalidGraph(format!(
                    "duplicate task id '{}'",
                    node.id
                )));
            }
        }
        for (id, deps) in &nodes {
            for dep in deps {
                if !nodes.contains_key(dep) {
                    return Err(RuntimeError::InvalidGraph(format!(
                        "task '{id}' depends on unknown task '{dep}'"
                    )));
                }
            }
        }
        let graph = Self { nodes };
        let _ = graph.topological_waves()?;
        Ok(graph)
    }

    pub fn independent_roles_graph(catalog: &RoleCatalog) -> Self {
        let nodes = catalog
            .roles()
            .iter()
            .map(|r| (r.id.clone(), Vec::new()))
            .collect();
        Self { nodes }
    }

    /// Returns deterministic parallelizable waves; errors on cycles.
    pub fn topological_waves(&self) -> Result<Vec<Vec<String>>, RuntimeError> {
        let mut indegree: BTreeMap<String, usize> = BTreeMap::new();
        let mut dependents: HashMap<String, Vec<String>> = HashMap::new();

        for (id, deps) in &self.nodes {
            indegree.insert(id.clone(), 0);
            let mut seen = HashSet::new();
            for dep in deps {
                if seen.insert(dep.as_str()) {
                    *indegree.entry(id.clone()).or_insert(0) += 1;
                    dependents.entry(dep.clone()).or_default().push(id.clone());
                }
            }
        }

        let mut ready: VecDeque<String> = indegree
            .iter()
            .filter_map(|(id, &deg)| if deg == 0 { Some(id.clone()) } else { None })
            .collect();
        let mut waves = Vec::new();
        let mut visited = 0usize;

        while !ready.is_empty() {
            let mut current_wave: Vec<String> = ready.drain(..).collect();
            current_wave.sort();
            visited += current_wave.len();
            let mut next_ready = Vec::new();
            for done in &current_wave {
                if let Some(children) = dependents.get(done) {
                    for child in children {
                        if let Some(deg) = indegree.get_mut(child) {
                            *deg -= 1;
                            if *deg == 0 {
                                next_ready.push(child.clone());
                            }
                        }
                    }
                }
            }
            next_ready.sort();
            ready.extend(next_ready);
            waves.push(current_wave);
        }

        if visited != self.nodes.len() {
            return Err(RuntimeError::InvalidGraph(
                "task graph contains a dependency cycle".to_string(),
            ));
        }
        Ok(waves)
    }
}

#[derive(Debug, Clone)]
pub struct RunConfig {
    pub run_id: String,
    pub max_concurrency: usize,
    pub max_retries: u32,
    pub max_budget_units: Option<f64>,
    pub estimated_role_cost_units: f64,
}

impl RunConfig {
    pub fn validate(&self) -> Result<(), RuntimeError> {
        if self.run_id.trim().is_empty() {
            return Err(RuntimeError::InvalidConfig(
                "run_id must not be empty".to_string(),
            ));
        }
        if self.max_concurrency == 0 {
            return Err(RuntimeError::InvalidConfig(
                "max_concurrency must be >= 1".to_string(),
            ));
        }
        if self.estimated_role_cost_units < 0.0 || !self.estimated_role_cost_units.is_finite() {
            return Err(RuntimeError::InvalidConfig(
                "estimated_role_cost_units must be finite and >= 0".to_string(),
            ));
        }
        if let Some(cap) = self.max_budget_units {
            if cap < 0.0 || !cap.is_finite() {
                return Err(RuntimeError::InvalidConfig(
                    "max_budget_units must be finite and >= 0".to_string(),
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoleStatus {
    Succeeded,
    Failed,
    SkippedCancelled,
    SkippedBudget,
}

impl RoleStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Succeeded => "SUCCEEDED",
            Self::Failed => "FAILED",
            Self::SkippedCancelled => "SKIPPED_CANCELLED",
            Self::SkippedBudget => "SKIPPED_BUDGET",
        }
    }
}

#[derive(Debug, Clone)]
pub struct RoleOutcome {
    pub role_id: String,
    pub role_name: String,
    pub status: RoleStatus,
    pub attempts: u32,
    pub execution_method: String,
    pub provider: String,
    pub model: String,
    pub cost_units: f64,
    pub summary: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionReport {
    pub is_complete: bool,
    pub expected_count: usize,
    pub succeeded_count: usize,
    pub missing_role_ids: Vec<String>,
    pub duplicate_role_ids: Vec<String>,
    pub unknown_role_ids: Vec<String>,
    pub failed_role_ids: Vec<String>,
    pub skipped_role_ids: Vec<String>,
    pub mismatched_role_names: Vec<String>,
}

pub fn validate_completion(outcomes: &[RoleOutcome], catalog: &RoleCatalog) -> CompletionReport {
    let expected: BTreeMap<&str, &str> = catalog
        .roles()
        .iter()
        .map(|r| (r.id.as_str(), r.role_name.as_str()))
        .collect();

    let mut seen_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut succeeded = HashSet::new();
    let mut unknown = Vec::new();
    let mut failed = Vec::new();
    let mut skipped = Vec::new();
    let mut mismatched = Vec::new();

    for out in outcomes {
        *seen_counts.entry(out.role_id.clone()).or_insert(0) += 1;
        match expected.get(out.role_id.as_str()) {
            None => unknown.push(out.role_id.clone()),
            Some(&expected_name) => {
                if out.role_name != expected_name {
                    mismatched.push(format!(
                        "{}: expected '{}', got '{}'",
                        out.role_id, expected_name, out.role_name
                    ));
                }
            }
        }
        match out.status {
            RoleStatus::Succeeded => {
                succeeded.insert(out.role_id.clone());
            }
            RoleStatus::Failed => failed.push(out.role_id.clone()),
            RoleStatus::SkippedCancelled | RoleStatus::SkippedBudget => {
                skipped.push(out.role_id.clone());
            }
        }
    }

    let duplicate_role_ids: Vec<String> = seen_counts
        .into_iter()
        .filter_map(|(id, count)| if count > 1 { Some(id) } else { None })
        .collect();

    let missing_role_ids: Vec<String> = expected
        .keys()
        .filter(|&&id| !succeeded.contains(id))
        .map(|&id| id.to_string())
        .collect();

    unknown.sort();
    failed.sort();
    skipped.sort();
    mismatched.sort();

    let is_complete = expected.len() == EXPECTED_ROLE_COUNT
        && succeeded.len() == EXPECTED_ROLE_COUNT
        && missing_role_ids.is_empty()
        && duplicate_role_ids.is_empty()
        && unknown.is_empty()
        && failed.is_empty()
        && skipped.is_empty()
        && mismatched.is_empty();

    CompletionReport {
        is_complete,
        expected_count: expected.len(),
        succeeded_count: succeeded.len(),
        missing_role_ids,
        duplicate_role_ids,
        unknown_role_ids: unknown,
        failed_role_ids: failed,
        skipped_role_ids: skipped,
        mismatched_role_names: mismatched,
    }
}

#[derive(Debug, Clone)]
pub struct RunResult {
    pub run_id: String,
    pub source_sha256: String,
    pub started_unix: u64,
    pub finished_unix: u64,
    pub total_cost_units: f64,
    pub outcomes: Vec<RoleOutcome>,
    pub completion: CompletionReport,
}

impl RunResult {
    pub fn to_json(&self) -> JsonValue {
        let mut obj = BTreeMap::new();
        obj.insert(
            "schema_version".to_string(),
            JsonValue::String("2.0.0".to_string()),
        );
        obj.insert("run_id".to_string(), JsonValue::String(self.run_id.clone()));
        obj.insert(
            "source_sha256".to_string(),
            JsonValue::String(self.source_sha256.clone()),
        );
        obj.insert(
            "started_unix".to_string(),
            JsonValue::Number(self.started_unix as f64),
        );
        obj.insert(
            "finished_unix".to_string(),
            JsonValue::Number(self.finished_unix as f64),
        );
        obj.insert(
            "total_cost_units".to_string(),
            JsonValue::Number(self.total_cost_units),
        );
        obj.insert(
            "is_complete".to_string(),
            JsonValue::Bool(self.completion.is_complete),
        );
        obj.insert(
            "succeeded_count".to_string(),
            JsonValue::Number(self.completion.succeeded_count as f64),
        );
        obj.insert(
            "expected_count".to_string(),
            JsonValue::Number(self.completion.expected_count as f64),
        );
        obj.insert(
            "missing_role_ids".to_string(),
            str_vec_json(&self.completion.missing_role_ids),
        );
        obj.insert(
            "failed_role_ids".to_string(),
            str_vec_json(&self.completion.failed_role_ids),
        );
        obj.insert(
            "skipped_role_ids".to_string(),
            str_vec_json(&self.completion.skipped_role_ids),
        );
        obj.insert(
            "duplicate_role_ids".to_string(),
            str_vec_json(&self.completion.duplicate_role_ids),
        );
        obj.insert(
            "mismatched_role_names".to_string(),
            str_vec_json(&self.completion.mismatched_role_names),
        );

        let outcomes_json = self
            .outcomes
            .iter()
            .map(|o| {
                let mut m = BTreeMap::new();
                m.insert("role_id".to_string(), JsonValue::String(o.role_id.clone()));
                m.insert(
                    "role_name".to_string(),
                    JsonValue::String(o.role_name.clone()),
                );
                m.insert(
                    "status".to_string(),
                    JsonValue::String(o.status.as_str().to_string()),
                );
                m.insert("attempts".to_string(), JsonValue::Number(o.attempts as f64));
                m.insert(
                    "execution_method".to_string(),
                    JsonValue::String(o.execution_method.clone()),
                );
                m.insert(
                    "provider".to_string(),
                    JsonValue::String(o.provider.clone()),
                );
                m.insert("model".to_string(), JsonValue::String(o.model.clone()));
                m.insert("cost_units".to_string(), JsonValue::Number(o.cost_units));
                m.insert("summary".to_string(), JsonValue::String(o.summary.clone()));
                m.insert(
                    "error".to_string(),
                    match &o.error {
                        Some(err) => JsonValue::String(err.clone()),
                        None => JsonValue::Null,
                    },
                );
                JsonValue::Object(m)
            })
            .collect();
        obj.insert("outcomes".to_string(), JsonValue::Array(outcomes_json));
        JsonValue::Object(obj)
    }
}

fn str_vec_json(items: &[String]) -> JsonValue {
    JsonValue::Array(items.iter().cloned().map(JsonValue::String).collect())
}

/// Execute all 100 catalog roles in bounded waves with retries, cancellation, budget
/// enforcement, append-only audit logging, and atomic state persistence.
pub fn execute_catalog_run(
    catalog: &RoleCatalog,
    provider: &dyn ModelProvider,
    brief: &str,
    config: &RunConfig,
    out_dir: &Path,
    cancel_flag: &AtomicBool,
) -> Result<RunResult, RuntimeError> {
    config.validate()?;
    let started_unix = unix_timestamp_secs();
    let audit_path = out_dir.join("audit.jsonl");
    let state_path = out_dir.join("run-state.json");
    let audit = Mutex::new(AuditLog::open(&audit_path, &config.run_id)?);

    {
        let mut log = audit
            .lock()
            .map_err(|_| RuntimeError::Validation("audit log lock poisoned".to_string()))?;
        log.record(
            "run_started",
            None,
            &format!(
                "roles={} max_concurrency={} max_retries={}",
                catalog.roles().len(),
                config.max_concurrency,
                config.max_retries
            ),
            None,
        )?;
    }

    let role_map: HashMap<&str, &RoleProfile> =
        catalog.roles().iter().map(|r| (r.id.as_str(), r)).collect();
    let graph = TaskGraph::independent_roles_graph(catalog);
    let waves = graph.topological_waves()?;

    let mut outcomes: Vec<RoleOutcome> = Vec::with_capacity(catalog.roles().len());
    let mut spent_budget = 0.0_f64;

    for wave in waves {
        for chunk in wave.chunks(config.max_concurrency) {
            let chunk_outcomes: Vec<Result<RoleOutcome, RuntimeError>> = std::thread::scope(|s| {
                let mut handles = Vec::with_capacity(chunk.len());
                for role_id in chunk {
                    let role = role_map.get(role_id.as_str()).copied();
                    let audit_ref = &audit;
                    let budget_exceeded = config
                        .max_budget_units
                        .is_some_and(|cap| spent_budget + config.estimated_role_cost_units > cap);
                    if let Some(cap) = config.max_budget_units {
                        if !budget_exceeded {
                            let _ = cap;
                            spent_budget += config.estimated_role_cost_units;
                        }
                    }

                    handles.push(s.spawn(move || {
                        let role = role.ok_or_else(|| {
                            RuntimeError::Catalog(format!("missing role '{role_id}' in catalog"))
                        })?;
                        run_single_role(
                            role,
                            provider,
                            brief,
                            config,
                            cancel_flag,
                            budget_exceeded,
                            audit_ref,
                        )
                    }));
                }
                handles
                    .into_iter()
                    .map(|h| match h.join() {
                        Ok(res) => res,
                        Err(_) => Err(RuntimeError::Validation(
                            "worker thread panicked".to_string(),
                        )),
                    })
                    .collect()
            });

            for res in chunk_outcomes {
                outcomes.push(res?);
            }

            // Persist incremental checkpoint after every bounded batch.
            let intermediate_completion = validate_completion(&outcomes, catalog);
            let checkpoint = RunResult {
                run_id: config.run_id.clone(),
                source_sha256: catalog.source_sha256().to_string(),
                started_unix,
                finished_unix: unix_timestamp_secs(),
                total_cost_units: outcomes.iter().map(|o| o.cost_units).sum(),
                outcomes: outcomes.clone(),
                completion: intermediate_completion,
            };
            write_atomic_json(&state_path, &checkpoint.to_json())?;
        }
    }

    outcomes.sort_by(|a, b| a.role_id.cmp(&b.role_id));
    let completion = validate_completion(&outcomes, catalog);
    let total_cost_units = outcomes.iter().map(|o| o.cost_units).sum();
    let finished_unix = unix_timestamp_secs();

    let result = RunResult {
        run_id: config.run_id.clone(),
        source_sha256: catalog.source_sha256().to_string(),
        started_unix,
        finished_unix,
        total_cost_units,
        outcomes,
        completion,
    };

    write_atomic_json(&state_path, &result.to_json())?;
    {
        let mut log = audit
            .lock()
            .map_err(|_| RuntimeError::Validation("audit log lock poisoned".to_string()))?;
        log.record(
            "run_finished",
            None,
            &format!(
                "is_complete={} succeeded={}/{} failed={} skipped={}",
                result.completion.is_complete,
                result.completion.succeeded_count,
                result.completion.expected_count,
                result.completion.failed_role_ids.len(),
                result.completion.skipped_role_ids.len()
            ),
            None,
        )?;
    }

    Ok(result)
}

fn run_single_role(
    role: &RoleProfile,
    provider: &dyn ModelProvider,
    brief: &str,
    config: &RunConfig,
    cancel_flag: &AtomicBool,
    budget_exceeded: bool,
    audit: &Mutex<AuditLog>,
) -> Result<RoleOutcome, RuntimeError> {
    if cancel_flag.load(Ordering::Acquire) {
        log_event(
            audit,
            "role_skipped_cancelled",
            Some(&role.id),
            "cancelled before start",
            None,
        )?;
        return Ok(RoleOutcome {
            role_id: role.id.clone(),
            role_name: role.role_name.clone(),
            status: RoleStatus::SkippedCancelled,
            attempts: 0,
            execution_method: "NOT_EXECUTED".to_string(),
            provider: "none".to_string(),
            model: "none".to_string(),
            cost_units: 0.0,
            summary: String::new(),
            error: Some("run cancelled".to_string()),
        });
    }

    if budget_exceeded {
        log_event(
            audit,
            "role_skipped_budget",
            Some(&role.id),
            "budget cap reached",
            None,
        )?;
        return Ok(RoleOutcome {
            role_id: role.id.clone(),
            role_name: role.role_name.clone(),
            status: RoleStatus::SkippedBudget,
            attempts: 0,
            execution_method: "NOT_EXECUTED".to_string(),
            provider: "none".to_string(),
            model: "none".to_string(),
            cost_units: 0.0,
            summary: String::new(),
            error: Some("budget limit reached".to_string()),
        });
    }

    let max_attempts = config.max_retries.saturating_add(1);
    let mut last_error = String::new();
    for attempt in 1..=max_attempts {
        if cancel_flag.load(Ordering::Acquire) {
            log_event(
                audit,
                "role_skipped_cancelled",
                Some(&role.id),
                "cancelled before retry",
                Some(attempt),
            )?;
            return Ok(RoleOutcome {
                role_id: role.id.clone(),
                role_name: role.role_name.clone(),
                status: RoleStatus::SkippedCancelled,
                attempts: attempt - 1,
                execution_method: "NOT_EXECUTED".to_string(),
                provider: "none".to_string(),
                model: "none".to_string(),
                cost_units: 0.0,
                summary: String::new(),
                error: Some("run cancelled".to_string()),
            });
        }

        log_event(
            audit,
            "role_attempt",
            Some(&role.id),
            "invoking provider",
            Some(attempt),
        )?;
        let req = ProviderRequest {
            run_id: config.run_id.clone(),
            brief: brief.to_string(),
            role: role.clone(),
            attempt,
        };
        match provider.generate(&req) {
            Ok(resp) => {
                log_event(audit, "role_succeeded", Some(&role.id), "ok", Some(attempt))?;
                return Ok(RoleOutcome {
                    role_id: resp.role_id,
                    role_name: resp.role_name,
                    status: RoleStatus::Succeeded,
                    attempts: attempt,
                    execution_method: resp.metadata.execution_method.as_str().to_string(),
                    provider: resp.metadata.provider,
                    model: resp.metadata.model,
                    cost_units: resp.cost_units,
                    summary: resp.summary,
                    error: None,
                });
            }
            Err(RuntimeError::Provider {
                message, retryable, ..
            }) => {
                last_error = message;
                if retryable && attempt < max_attempts {
                    log_event(
                        audit,
                        "role_retry",
                        Some(&role.id),
                        &last_error,
                        Some(attempt),
                    )?;
                    continue;
                }
                break;
            }
            Err(other) => {
                last_error = other.to_string();
                break;
            }
        }
    }

    log_event(
        audit,
        "role_failed",
        Some(&role.id),
        &last_error,
        Some(max_attempts),
    )?;
    Ok(RoleOutcome {
        role_id: role.id.clone(),
        role_name: role.role_name.clone(),
        status: RoleStatus::Failed,
        attempts: max_attempts,
        execution_method: "FAILED_EXECUTION".to_string(),
        provider: "none".to_string(),
        model: "none".to_string(),
        cost_units: 0.0,
        summary: String::new(),
        error: Some(last_error),
    })
}

fn log_event(
    audit: &Mutex<AuditLog>,
    event: &str,
    role_id: Option<&str>,
    detail: &str,
    attempt: Option<u32>,
) -> Result<(), RuntimeError> {
    let mut log = audit
        .lock()
        .map_err(|_| RuntimeError::Validation("audit log lock poisoned".to_string()))?;
    log.record(event, role_id, detail, attempt)
}

/// Inspect a persisted `run-state.json` and return (is_complete, summary_string).
pub fn inspect_persisted_run(run_dir: &Path) -> Result<(bool, String), RuntimeError> {
    let state_path = run_dir.join("run-state.json");
    let raw = std::fs::read_to_string(&state_path)?;
    let parsed = parse_json(&raw)?;
    let obj = parsed.as_object().ok_or_else(|| {
        RuntimeError::Validation("run-state.json must be a JSON object".to_string())
    })?;
    let run_id = obj
        .get("run_id")
        .and_then(JsonValue::as_str)
        .ok_or_else(|| RuntimeError::Validation("missing run_id".to_string()))?;
    let is_complete = obj
        .get("is_complete")
        .and_then(JsonValue::as_bool)
        .ok_or_else(|| RuntimeError::Validation("missing is_complete".to_string()))?;
    let succeeded = obj
        .get("succeeded_count")
        .and_then(JsonValue::as_u64)
        .ok_or_else(|| RuntimeError::Validation("missing succeeded_count".to_string()))?;
    let expected = obj
        .get("expected_count")
        .and_then(JsonValue::as_u64)
        .ok_or_else(|| RuntimeError::Validation("missing expected_count".to_string()))?;
    let summary =
        format!("run_id={run_id} is_complete={is_complete} succeeded={succeeded}/{expected}");
    Ok((is_complete, summary))
}
