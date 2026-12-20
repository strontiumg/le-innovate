//! CLI entry point for le-innovate core Rust orchestration, Jev contract, and SIMD runtime.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

use le_innovate_runtime::{
    active_backend, benchmark_dot_product, deterministic_route_brief, evaluate_deterministic_gate,
    execute_catalog_run, inspect_persisted_run, JevClient, JevQuestion, PendingJevClient,
    RoleCatalog, RunConfig, RuntimeError, SimulatedProvider, TypeSafeJevConfig,
};

fn usage() -> &'static str {
    "Usage:
  le-innovate-runtime verify-catalog --catalog <agent-catalog.json> --source <100_inventive_minds.md>
  le-innovate-runtime simulate --catalog <path> --source <path> --brief <text> --out-dir <dir> \\
      [--run-id <id>] [--max-concurrency <N>] [--max-retries <N>] \\
      [--fail-roles <id1,id2>] [--transient-fails <id1:count,id2:count>]
  le-innovate-runtime check-run --run-dir <dir>
  le-innovate-runtime jev-status [--brief <text>]
  le-innovate-runtime simd-info
  le-innovate-runtime bench-simd [--dim <N>] [--iters <M>]"
}

fn next_arg(args: &[String], idx: &mut usize, flag: &str) -> Result<String, RuntimeError> {
    *idx += 1;
    args.get(*idx)
        .cloned()
        .ok_or_else(|| RuntimeError::InvalidConfig(format!("missing value for {flag}")))
}

fn parse_csv_set(raw: &str) -> HashSet<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn parse_transient_map(raw: &str) -> Result<HashMap<String, u32>, RuntimeError> {
    let mut map = HashMap::new();
    for part in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let (id, count_str) = part.split_once(':').ok_or_else(|| {
            RuntimeError::InvalidConfig(format!(
                "invalid --transient-fails entry '{part}' (expected id:count)"
            ))
        })?;
        let count = count_str.trim().parse::<u32>().map_err(|_| {
            RuntimeError::InvalidConfig(format!("invalid retry count '{count_str}' for '{id}'"))
        })?;
        map.insert(id.trim().to_string(), count);
    }
    Ok(map)
}

fn run_cli(args: &[String]) -> Result<ExitCode, RuntimeError> {
    let Some(cmd) = args.first() else {
        eprintln!("{}", usage());
        return Ok(ExitCode::from(2));
    };

    match cmd.as_str() {
        "verify-catalog" => {
            let mut catalog_path: Option<PathBuf> = None;
            let mut source_path: Option<PathBuf> = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--catalog" => {
                        catalog_path = Some(PathBuf::from(next_arg(args, &mut i, "--catalog")?))
                    }
                    "--source" => {
                        source_path = Some(PathBuf::from(next_arg(args, &mut i, "--source")?))
                    }
                    other => {
                        return Err(RuntimeError::InvalidConfig(format!(
                            "unknown flag '{other}'"
                        )));
                    }
                }
                i += 1;
            }
            let catalog_path = catalog_path
                .ok_or_else(|| RuntimeError::InvalidConfig("--catalog is required".to_string()))?;
            let source_path = source_path
                .ok_or_else(|| RuntimeError::InvalidConfig("--source is required".to_string()))?;
            let catalog = RoleCatalog::load_and_verify(&catalog_path, &source_path)?;
            println!(
                "OK: verified {}/{} roles (schema={}, source_sha256={})",
                catalog.roles().len(),
                le_innovate_runtime::EXPECTED_ROLE_COUNT,
                catalog.schema_version(),
                catalog.source_sha256()
            );
            Ok(ExitCode::SUCCESS)
        }
        "simulate" => {
            let mut catalog_path: Option<PathBuf> = None;
            let mut source_path: Option<PathBuf> = None;
            let mut out_dir: Option<PathBuf> = None;
            let mut brief = String::new();
            let mut run_id = "sim-run-001".to_string();
            let mut max_concurrency = 10usize;
            let mut max_retries = 2u32;
            let mut permanent_failures = HashSet::new();
            let mut transient_failures = HashMap::new();

            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--catalog" => {
                        catalog_path = Some(PathBuf::from(next_arg(args, &mut i, "--catalog")?))
                    }
                    "--source" => {
                        source_path = Some(PathBuf::from(next_arg(args, &mut i, "--source")?))
                    }
                    "--brief" => brief = next_arg(args, &mut i, "--brief")?,
                    "--out-dir" => {
                        out_dir = Some(PathBuf::from(next_arg(args, &mut i, "--out-dir")?))
                    }
                    "--run-id" => run_id = next_arg(args, &mut i, "--run-id")?,
                    "--max-concurrency" => {
                        let raw = next_arg(args, &mut i, "--max-concurrency")?;
                        max_concurrency = raw.parse::<usize>().map_err(|_| {
                            RuntimeError::InvalidConfig(format!(
                                "invalid --max-concurrency '{raw}'"
                            ))
                        })?;
                    }
                    "--max-retries" => {
                        let raw = next_arg(args, &mut i, "--max-retries")?;
                        max_retries = raw.parse::<u32>().map_err(|_| {
                            RuntimeError::InvalidConfig(format!("invalid --max-retries '{raw}'"))
                        })?;
                    }
                    "--fail-roles" => {
                        permanent_failures =
                            parse_csv_set(&next_arg(args, &mut i, "--fail-roles")?);
                    }
                    "--transient-fails" => {
                        transient_failures =
                            parse_transient_map(&next_arg(args, &mut i, "--transient-fails")?)?;
                    }
                    other => {
                        return Err(RuntimeError::InvalidConfig(format!(
                            "unknown flag '{other}'"
                        )));
                    }
                }
                i += 1;
            }
            let catalog_path = catalog_path
                .ok_or_else(|| RuntimeError::InvalidConfig("--catalog is required".to_string()))?;
            let source_path = source_path
                .ok_or_else(|| RuntimeError::InvalidConfig("--source is required".to_string()))?;
            let out_dir = out_dir
                .ok_or_else(|| RuntimeError::InvalidConfig("--out-dir is required".to_string()))?;
            if brief.trim().is_empty() {
                return Err(RuntimeError::InvalidConfig(
                    "--brief must be non-empty".to_string(),
                ));
            }

            let catalog = RoleCatalog::load_and_verify(&catalog_path, &source_path)?;
            let provider = SimulatedProvider::new(permanent_failures, transient_failures, 1.0);
            let cfg = RunConfig {
                run_id,
                max_concurrency,
                max_retries,
                max_budget_units: None,
                estimated_role_cost_units: 1.0,
            };
            let cancel = AtomicBool::new(false);
            let result = execute_catalog_run(&catalog, &provider, &brief, &cfg, &out_dir, &cancel)?;
            println!(
                "RUN {}: is_complete={} succeeded={}/{} failed={:?} skipped={:?} state={}",
                result.run_id,
                result.completion.is_complete,
                result.completion.succeeded_count,
                result.completion.expected_count,
                result.completion.failed_role_ids,
                result.completion.skipped_role_ids,
                out_dir.join("run-state.json").display()
            );
            if result.completion.is_complete {
                Ok(ExitCode::SUCCESS)
            } else {
                Ok(ExitCode::from(1))
            }
        }
        "check-run" => {
            let mut run_dir: Option<PathBuf> = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--run-dir" => {
                        run_dir = Some(PathBuf::from(next_arg(args, &mut i, "--run-dir")?))
                    }
                    other => {
                        return Err(RuntimeError::InvalidConfig(format!(
                            "unknown flag '{other}'"
                        )));
                    }
                }
                i += 1;
            }
            let run_dir = run_dir
                .ok_or_else(|| RuntimeError::InvalidConfig("--run-dir is required".to_string()))?;
            let (is_complete, summary) = inspect_persisted_run(&run_dir)?;
            println!("{summary}");
            if is_complete {
                Ok(ExitCode::SUCCESS)
            } else {
                Ok(ExitCode::from(1))
            }
        }
        "jev-status" => {
            let mut brief = "Evaluate distributed cache failover".to_string();
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--brief" => brief = next_arg(args, &mut i, "--brief")?,
                    other => {
                        return Err(RuntimeError::InvalidConfig(format!(
                            "unknown flag '{other}'"
                        )));
                    }
                }
                i += 1;
            }
            let cfg = TypeSafeJevConfig::from_env()?;
            let mut questions = BTreeMap::new();
            questions.insert(
                "primary_source_needed".to_string(),
                JevQuestion::Noul {
                    instructions: "Does this problem require primary standards or specs?"
                        .to_string(),
                },
            );
            let client = PendingJevClient;
            let resp = client.judge(&brief, &questions);
            let triage = deterministic_route_brief(&brief);
            let gate = evaluate_deterministic_gate(100, 0, 1.0);
            println!(
                "jev_env_key_present={} rust_client_status={} source={} fallback_lane={} primary_standards_required={} gate_allow_example={}",
                cfg.is_some(),
                resp.status.as_str(),
                resp.source,
                triage.lane,
                triage.requires_primary_standards,
                gate.allow_final_synthesis
            );
            Ok(ExitCode::SUCCESS)
        }
        "simd-info" => {
            let backend = active_backend();
            println!(
                "target_arch={} active_simd_backend={} note=local_vector_scoring_only_not_llm_latency",
                std::env::consts::ARCH,
                backend.as_str()
            );
            Ok(ExitCode::SUCCESS)
        }
        "bench-simd" => {
            let mut dim = 1536usize;
            let mut iters = 5000usize;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--dim" => {
                        let raw = next_arg(args, &mut i, "--dim")?;
                        dim = raw.parse::<usize>().map_err(|_| {
                            RuntimeError::InvalidConfig(format!("invalid --dim '{raw}'"))
                        })?;
                    }
                    "--iters" => {
                        let raw = next_arg(args, &mut i, "--iters")?;
                        iters = raw.parse::<usize>().map_err(|_| {
                            RuntimeError::InvalidConfig(format!("invalid --iters '{raw}'"))
                        })?;
                    }
                    other => {
                        return Err(RuntimeError::InvalidConfig(format!(
                            "unknown flag '{other}'"
                        )));
                    }
                }
                i += 1;
            }
            let res = benchmark_dot_product(dim, iters)?;
            println!(
                "arch={} backend={} dim={} iters={} scalar_ms={:.3} simd_ms={:.3} speedup={:.2}x max_abs_diff={:.2e}",
                std::env::consts::ARCH,
                res.backend.as_str(),
                res.dim,
                res.iterations,
                res.scalar_ms,
                res.simd_ms,
                res.speedup,
                res.max_abs_diff
            );
            Ok(ExitCode::SUCCESS)
        }
        "--help" | "-h" | "help" => {
            println!("{}", usage());
            Ok(ExitCode::SUCCESS)
        }
        other => Err(RuntimeError::InvalidConfig(format!(
            "unknown subcommand '{other}'\n{}",
            usage()
        ))),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run_cli(&args) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::from(1)
        }
    }
}
