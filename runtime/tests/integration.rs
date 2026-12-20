//! Integration tests for le-innovate Phase 1 core Rust runtime.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use le_innovate_runtime::json::parse_json;
use le_innovate_runtime::{
    active_backend, benchmark_dot_product, cosine_similarity_f32, cosine_similarity_scalar,
    deterministic_route_brief, dot_product_f32, dot_product_scalar, evaluate_deterministic_gate,
    execute_catalog_run, inspect_persisted_run, sha256_hex, validate_completion,
    validate_jev_answers, weighted_scorecard_batch, ExecutionMethod, JevAnswer, JevClient,
    JevQuestion, JevStatus, ModelProvider, PendingJevClient, ProviderRequest, ProviderResponse,
    RoleCatalog, RoleOutcome, RoleStatus, RunConfig, RuntimeError, SimulatedProvider, TaskGraph,
    TaskNode, TypeSafeJevConfig, EXPECTED_ROLE_COUNT,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("runtime crate must live inside repo root")
        .to_path_buf()
}

fn catalog_paths() -> (PathBuf, PathBuf) {
    let refs = repo_root()
        .join(".agents")
        .join("skills")
        .join("le-innovate")
        .join("references");
    (
        refs.join("agent-catalog.json"),
        refs.join("100_inventive_minds.md"),
    )
}

fn unique_temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "le_innovate_test_{label}_{nanos}_{}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn sha256_matches_fips_vectors() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn json_parser_handles_surrogates_and_rejects_bad_inputs() {
    let val = parse_json(r#"{"emoji":"\uD83D\uDE00","ok":true,"n":42}"#).expect("valid json");
    let obj = val.as_object().expect("object");
    assert_eq!(obj.get("emoji").and_then(|v| v.as_str()), Some("😀"));
    assert_eq!(obj.get("ok").and_then(|v| v.as_bool()), Some(true));
    assert_eq!(obj.get("n").and_then(|v| v.as_u64()), Some(42));

    assert!(parse_json(r#"{"a":1} trailing"#).is_err());
    let deep = "[".repeat(80) + &"]".repeat(80);
    assert!(parse_json(&deep).is_err());
}

#[test]
fn loads_real_100_role_catalog_and_rejects_tampered_source() {
    let (catalog_path, source_path) = catalog_paths();
    let catalog = RoleCatalog::load_and_verify(&catalog_path, &source_path).expect("valid catalog");
    assert_eq!(catalog.roles().len(), EXPECTED_ROLE_COUNT);
    assert_eq!(
        catalog.source_sha256(),
        "9c5bbf7c6e1df211994d51273120eeb2912624e05496df3bc8c284708de994a4"
    );
    assert_eq!(catalog.roles()[0].id, "agent-001");
    assert_eq!(catalog.roles()[0].role_name, "Nikola Tesla");
    assert_eq!(catalog.roles()[99].id, "agent-100");
    assert_eq!(catalog.roles()[99].role_name, "Jonas Salk");

    let tmp = unique_temp_dir("tamper");
    let bad_source = tmp.join("100_inventive_minds.md");
    fs::write(&bad_source, "tampered content").expect("write bad source");
    let err = RoleCatalog::load_and_verify(&catalog_path, &bad_source).expect_err("must reject");
    assert!(err.to_string().contains("SHA-256 mismatch"));
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn task_graph_orders_waves_and_rejects_cycles() {
    let graph = TaskGraph::from_nodes(vec![
        TaskNode {
            id: "A".into(),
            depends_on: vec![],
        },
        TaskNode {
            id: "B".into(),
            depends_on: vec!["A".into()],
        },
        TaskNode {
            id: "C".into(),
            depends_on: vec!["A".into()],
        },
        TaskNode {
            id: "D".into(),
            depends_on: vec!["B".into(), "C".into()],
        },
    ])
    .expect("valid dag");
    let waves = graph.topological_waves().expect("waves");
    assert_eq!(
        waves,
        vec![
            vec!["A".to_string()],
            vec!["B".to_string(), "C".to_string()],
            vec!["D".to_string()],
        ]
    );

    let cycle = TaskGraph::from_nodes(vec![
        TaskNode {
            id: "X".into(),
            depends_on: vec!["Y".into()],
        },
        TaskNode {
            id: "Y".into(),
            depends_on: vec!["X".into()],
        },
    ]);
    assert!(cycle.is_err());
}

#[test]
fn executes_full_100_role_simulated_run_with_audit_and_persistence() {
    let (catalog_path, source_path) = catalog_paths();
    let catalog = RoleCatalog::load_and_verify(&catalog_path, &source_path).expect("catalog");
    let provider = SimulatedProvider::default();
    let tmp = unique_temp_dir("full100");
    let cfg = RunConfig {
        run_id: "int-full-100".into(),
        max_concurrency: 8,
        max_retries: 2,
        max_budget_units: Some(100.0),
        estimated_role_cost_units: 1.0,
    };
    let cancel = AtomicBool::new(false);
    let result = execute_catalog_run(&catalog, &provider, "Test brief", &cfg, &tmp, &cancel)
        .expect("run ok");

    assert!(result.completion.is_complete);
    assert_eq!(result.completion.succeeded_count, 100);
    assert_eq!(result.total_cost_units, 100.0);

    let (is_complete, summary) = inspect_persisted_run(&tmp).expect("inspect");
    assert!(is_complete);
    assert!(summary.contains("succeeded=100/100"));

    let audit_text = fs::read_to_string(tmp.join("audit.jsonl")).expect("audit");
    assert!(audit_text.contains("\"event\":\"run_started\""));
    assert!(audit_text.contains("\"event\":\"run_finished\""));
    assert_eq!(
        audit_text
            .lines()
            .filter(|l| l.contains("\"role_succeeded\""))
            .count(),
        100
    );
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn retries_transient_failure_and_reports_permanent_partial_failure() {
    let (catalog_path, source_path) = catalog_paths();
    let catalog = RoleCatalog::load_and_verify(&catalog_path, &source_path).expect("catalog");

    let mut permanent = HashSet::new();
    permanent.insert("agent-013".to_string());
    let mut transient = HashMap::new();
    transient.insert("agent-007".to_string(), 2u32);

    let provider = SimulatedProvider::new(permanent, transient, 1.0);
    let tmp = unique_temp_dir("partial");
    let cfg = RunConfig {
        run_id: "int-partial".into(),
        max_concurrency: 10,
        max_retries: 2,
        max_budget_units: None,
        estimated_role_cost_units: 1.0,
    };
    let cancel = AtomicBool::new(false);
    let result = execute_catalog_run(&catalog, &provider, "Partial test", &cfg, &tmp, &cancel)
        .expect("run ok");

    assert!(!result.completion.is_complete);
    assert_eq!(result.completion.succeeded_count, 99);
    assert_eq!(result.completion.failed_role_ids, vec!["agent-013"]);
    assert_eq!(result.completion.missing_role_ids, vec!["agent-013"]);

    let agent_007 = result
        .outcomes
        .iter()
        .find(|o| o.role_id == "agent-007")
        .expect("agent-007");
    assert_eq!(agent_007.status, RoleStatus::Succeeded);
    assert_eq!(agent_007.attempts, 3);

    let (is_complete, _) = inspect_persisted_run(&tmp).expect("inspect");
    assert!(!is_complete);

    let audit_text = fs::read_to_string(tmp.join("audit.jsonl")).expect("audit");
    assert_eq!(
        audit_text
            .lines()
            .filter(|l| l.contains("\"role_retry\""))
            .count(),
        2
    );
    let _ = fs::remove_dir_all(&tmp);
}

struct CancellingProvider {
    seen: AtomicUsize,
    cancel: std::sync::Arc<AtomicBool>,
    log: Mutex<Vec<String>>,
}

impl ModelProvider for CancellingProvider {
    fn generate(&self, request: &ProviderRequest) -> Result<ProviderResponse, RuntimeError> {
        let count = self.seen.fetch_add(1, Ordering::SeqCst);
        self.log.lock().expect("lock").push(request.role.id.clone());
        if count >= 4 {
            self.cancel.store(true, Ordering::Release);
        }
        Ok(ProviderResponse {
            role_id: request.role.id.clone(),
            role_name: request.role.role_name.clone(),
            summary: "ok".into(),
            cost_units: 1.0,
            metadata: le_innovate_runtime::provider::ProviderMetadata {
                provider: "test".into(),
                model: "stub".into(),
                verified_identity: false,
                execution_method: ExecutionMethod::SimulatedSequential,
            },
        })
    }
}

#[test]
fn cancellation_and_budget_limits_preserve_partial_results() {
    let (catalog_path, source_path) = catalog_paths();
    let catalog = RoleCatalog::load_and_verify(&catalog_path, &source_path).expect("catalog");

    // Cancellation test
    let cancel_flag = std::sync::Arc::new(AtomicBool::new(false));
    let cancel_provider = CancellingProvider {
        seen: AtomicUsize::new(0),
        cancel: std::sync::Arc::clone(&cancel_flag),
        log: Mutex::new(Vec::new()),
    };
    let tmp_cancel = unique_temp_dir("cancel");
    let cfg_cancel = RunConfig {
        run_id: "int-cancel".into(),
        max_concurrency: 1,
        max_retries: 0,
        max_budget_units: None,
        estimated_role_cost_units: 1.0,
    };
    let cancelled = execute_catalog_run(
        &catalog,
        &cancel_provider,
        "Cancel test",
        &cfg_cancel,
        &tmp_cancel,
        &cancel_flag,
    )
    .expect("run ok");
    assert!(!cancelled.completion.is_complete);
    assert_eq!(cancelled.completion.succeeded_count, 5);
    assert_eq!(cancelled.completion.skipped_role_ids.len(), 95);
    let _ = fs::remove_dir_all(&tmp_cancel);

    // Budget test
    let tmp_budget = unique_temp_dir("budget");
    let cfg_budget = RunConfig {
        run_id: "int-budget".into(),
        max_concurrency: 4,
        max_retries: 0,
        max_budget_units: Some(12.0),
        estimated_role_cost_units: 1.0,
    };
    let no_cancel = AtomicBool::new(false);
    let budgeted = execute_catalog_run(
        &catalog,
        &SimulatedProvider::default(),
        "Budget test",
        &cfg_budget,
        &tmp_budget,
        &no_cancel,
    )
    .expect("run ok");
    assert!(!budgeted.completion.is_complete);
    assert_eq!(budgeted.completion.succeeded_count, 12);
    assert_eq!(budgeted.completion.skipped_role_ids.len(), 88);
    let _ = fs::remove_dir_all(&tmp_budget);
}

#[test]
fn validator_flags_renamed_and_duplicate_roles() {
    let (catalog_path, source_path) = catalog_paths();
    let catalog = RoleCatalog::load_and_verify(&catalog_path, &source_path).expect("catalog");

    let mut outcomes: Vec<RoleOutcome> = catalog
        .roles()
        .iter()
        .map(|r| RoleOutcome {
            role_id: r.id.clone(),
            role_name: r.role_name.clone(),
            status: RoleStatus::Succeeded,
            attempts: 1,
            execution_method: "SIMULATED_SEQUENTIAL".into(),
            provider: "stub".into(),
            model: "stub".into(),
            cost_units: 1.0,
            summary: "ok".into(),
            error: None,
        })
        .collect();
    outcomes[0].role_name = "Wrong Name".into();
    outcomes.push(outcomes[1].clone());

    let report = validate_completion(&outcomes, &catalog);
    assert!(!report.is_complete);
    assert_eq!(report.duplicate_role_ids, vec!["agent-002"]);
    assert_eq!(report.mismatched_role_names.len(), 1);
}

#[test]
fn simd_matches_scalar_across_tail_lengths_and_scorecard() {
    let _backend = active_backend();
    for dim in [1usize, 3, 4, 7, 8, 15, 16, 17, 33, 255, 1023, 1536] {
        let a: Vec<f32> = (0..dim).map(|i| ((i as f32) * 0.17).sin()).collect();
        let b: Vec<f32> = (0..dim).map(|i| ((i as f32) * 0.23).cos()).collect();
        let scalar = dot_product_scalar(&a, &b).expect("scalar dot");
        let simd = dot_product_f32(&a, &b).expect("simd dot");
        let tol = 1e-4_f32 * (1.0 + scalar.abs());
        assert!(
            (scalar - simd).abs() <= tol,
            "dim={dim}: scalar={scalar}, simd={simd}, tol={tol}"
        );

        let cos_s = cosine_similarity_scalar(&a, &b).expect("cos scalar");
        let cos_v = cosine_similarity_f32(&a, &b).expect("cos simd");
        assert!(
            (cos_s - cos_v).abs() <= 1e-4,
            "dim={dim}: cos_s={cos_s}, cos_v={cos_v}"
        );
    }

    assert!(dot_product_f32(&[1.0, 2.0], &[1.0]).is_err());
    assert_eq!(
        cosine_similarity_f32(&[0.0, 0.0], &[1.0, 2.0]).expect("zero"),
        0.0
    );

    // Exact Stage I 6-dimension weighted scorecard parity check:
    // weights = [0.25, 0.30, 0.15, 0.15, 0.10, 0.05]
    let weights = [0.25_f32, 0.30, 0.15, 0.15, 0.10, 0.05];
    let scores = [
        4.0_f32, 3.5, 4.0, 4.5, 3.0, 3.0, // expected 3.775
        5.0, 5.0, 5.0, 5.0, 5.0, 5.0, // expected 5.000
    ];
    let totals = weighted_scorecard_batch(&scores, &weights, 2).expect("batch");
    assert!((totals[0] - 3.775).abs() < 1e-4);
    assert!((totals[1] - 5.000).abs() < 1e-4);

    let bench = benchmark_dot_product(257, 200).expect("bench");
    assert!(bench.max_abs_diff < 1e-3);
}

#[test]
fn jev_contract_offline_fallback_validation_and_redaction() {
    let mut criteria = BTreeMap::new();
    criteria.insert(
        "systems".to_string(),
        "Distributed infrastructure".to_string(),
    );
    criteria.insert("hardware".to_string(), "Physical safety".to_string());

    let mut questions = BTreeMap::new();
    questions.insert(
        "lane".to_string(),
        JevQuestion::Choice {
            instructions: "Select domain lane".to_string(),
            criteria,
        },
    );
    questions.insert(
        "priority".to_string(),
        JevQuestion::Score {
            instructions: "Rate urgency".to_string(),
            criteria: vec!["Low".into(), "Med".into(), "High".into()],
        },
    );
    questions.insert(
        "needs_spec".to_string(),
        JevQuestion::Noul {
            instructions: "Requires primary standard?".to_string(),
        },
    );

    let pending = PendingJevClient.judge("cache failover", &questions);
    assert_eq!(pending.status, JevStatus::PendingIntegration);
    assert_eq!(pending.source, "deterministic_fallback");
    assert!(pending.answers.is_empty());

    let mut valid_answers = BTreeMap::new();
    valid_answers.insert(
        "lane".to_string(),
        JevAnswer::Choice {
            choice: "systems".to_string(),
            confidence: Some(0.91),
        },
    );
    valid_answers.insert(
        "priority".to_string(),
        JevAnswer::Score {
            score: 1.5,
            confidence: Some(0.84),
        },
    );
    valid_answers.insert(
        "needs_spec".to_string(),
        JevAnswer::Noul { probability: 0.72 },
    );
    assert!(validate_jev_answers(&valid_answers, &questions).is_empty());

    let mut bad_answers = BTreeMap::new();
    bad_answers.insert(
        "lane".to_string(),
        JevAnswer::Choice {
            choice: "invalid".to_string(),
            confidence: Some(1.4),
        },
    );
    bad_answers.insert(
        "priority".to_string(),
        JevAnswer::Score {
            score: 9.0,
            confidence: None,
        },
    );
    bad_answers.insert(
        "needs_spec".to_string(),
        JevAnswer::Noul { probability: -0.1 },
    );
    assert_eq!(validate_jev_answers(&bad_answers, &questions).len(), 4);

    let cfg = TypeSafeJevConfig::new(
        "dummy-secret-token-value".to_string(),
        "https://api.typesafe.ai/v1/systemone".to_string(),
        "jev-latest".to_string(),
    )
    .expect("valid cfg");
    let dbg = format!("{cfg:?}");
    assert!(!dbg.contains("dummy-secret-token-value"));
    assert!(dbg.contains("[REDACTED]"));
    assert!(TypeSafeJevConfig::new(
        "dummy".to_string(),
        "http://insecure.example.com".to_string(),
        "jev-latest".to_string(),
    )
    .is_err());

    let gate_ok = evaluate_deterministic_gate(100, 0, 5.0);
    assert!(gate_ok.allow_final_synthesis);
    let gate_block = evaluate_deterministic_gate(98, 2, -1.0);
    assert!(!gate_block.allow_final_synthesis);
    assert_eq!(gate_block.reasons.len(), 3);

    let triage = deterministic_route_brief("Battery thermal safety under nail penetration");
    assert_eq!(triage.lane, "hardware_and_physical_safety");
    assert!(triage.requires_primary_standards);
    assert_eq!(triage.source, "deterministic_fallback");
}
