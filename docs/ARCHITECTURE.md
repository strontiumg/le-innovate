# Architecture Overview — le-innovate v2

`le-innovate` is delivered first as a portable **Google Antigravity Agent Skill** backed by deterministic validation scripts, JSON schemas, report templates, an optional Jev adapter interface, and a benchmark harness. A standalone Rust orchestration runtime is specified as the target architecture for future phases.

## Two-Layer Delivery Model

1. **Implemented Today (Antigravity Skill Package):**
   - Skill discovery entry point: `.agents/skills/le-innovate/SKILL.md`
   - Immutable 100-role catalog derived verbatim from `100_inventive_minds.md` with SHA-256 verification
   - Machine-readable JSON Schema Draft 2020-12 definitions (`agent-catalog.schema.json`, `role-output-schema.json`, `benchmark-case.schema.json`)
   - Stdlib-only Python tooling (`build_catalog.py`, `validate_catalog.py`, `init_report.py`, `validate_reports.py`, `jev_adapter.py`, `benchmark_runner.py`)
   - Manual and autonomous Markdown report templates enforcing 100/100 role accounting and weighted scorecard arithmetic
   - 6 seed benchmark cases + scoring rubric + unexecuted baseline template
2. **Implemented Today — Phase 1 Core Rust Runtime (`runtime/`):**
   - Zero-dependency safe Rust (`edition = "2021"`, `rust-version = "1.88"`, zero `unsafe`, zero external crates)
   - Modules: `error.rs`, `json.rs` (strict RFC 8259 parser with nesting cap), `catalog.rs` (pure-Rust FIPS 180-4 SHA-256 verification + immutable `agent-001`..`agent-100` loader), `provider.rs` (`ModelProvider` trait + `SimulatedProvider`), `audit.rs` (append-only JSONL log + atomic temp-file/sync/rename persistence), `scheduler.rs` (Kahn DAG waves, bounded `std::thread::scope` concurrency, bounded retries, cancellation, budget caps, 100/100 completion validator), and CLI binary `le-innovate-runtime`
3. **Planned Standalone Extensions (Phases 2–7, Not Yet Implemented):**
   - Persistent SQLite evidence ledger, live research connectors, live multi-model provider adapters, live Jev Rust adapter, independent verifier runners, regression dashboard, and profiled optional native acceleration.

## Logical Architecture

```text
Orchestration Layer (Antigravity host today; Rust runtime planned)
  ├── Role Executor (immutable 100-role catalog, isolation, 100/100 accounting)
  ├── Research and Retrieval (primary sources first, contradiction tracking)
  ├── Model Provider Adapters (optional multi-model; single-model disclosed today)
  ├── Jev Decision Adapter (typed choice/score/noul controller; pending live key)
  ├── Evidence Ledger (provenance, dates, source types, claim links)
  ├── Adversarial Review (separate critic, objection disposition)
  ├── Verification Engine (deterministic checks, tests, primary-source verification)
  ├── Final Synthesizer (separate Stage I, weighted 0–5 scorecard)
  ├── Benchmark Harness (separate dimensions, NOT YET MEASURED when unexecuted)
  └── Report Generator (verified le-innovate.md + JSON outputs)
```

## Conceptual v2 System Flow

```text
Jev — fast decision layer (optional; classification, routing, scoring, triage)
  ↓
Research and reasoning engine (100 analytical roles, deep research, evidence)
  ↓
Rust orchestration (planned: scheduling, retries, state) | Optional SIMD/NEON local kernels (profile first)
  ↓
Adversarial review and independent verification
  ↓
Final Synthesizer (separate stage: compare, resolve contradictions, rank, select)
  ↓
Verified le-innovate.md (evidence, reasoning, alternatives, implementation, confidence)
```

## Data Flow & Auditability

```text
ProblemBrief -> TaskGraph -> RoleAssignments -> RoleFindings -> ResearchLedger
  -> ProposalSet -> Critiques -> VerificationResults -> SynthesizerInput
  -> DecisionReport -> BenchmarkRecord
```

Every structured object carries `schema_version`, `run_id`, UTC `timestamp`, and provenance metadata.

## Performance & Hardware Strategy

- Remote LLM latency and reasoning quality are **not** accelerated by AVX-512, AVX2, or NEON.
- Do not start with Assembly. Establish baselines first, optimize orchestration/caching/batching, profile local CPU hot paths, and write portable Rust/C++ before adding SIMD.
- Separate architecture targets:
  - **Apple Silicon (ARM64):** NEON, Accelerate, Metal, or Core ML where measured worthwhile.
  - **x86-64:** Runtime CPU feature dispatch for AVX2/AVX-512 on compatible hardware only, verified against scalar reference parity.

See [v2-architecture.md](../.agents/skills/le-innovate/references/v2-architecture.md) for adapter interface signatures.
