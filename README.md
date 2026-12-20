# le-innovate

**Evidence-driven 100-role innovation and research skill for Google Antigravity.**

`le-innovate` structures complex problem-solving around **100 immutable analytical archetypes** (`agent-001` through `agent-100`) derived verbatim from `100_inventive_minds.md`, paired with exhaustive primary-source research, optional multi-model and Jev decision gates, adversarial review, independent verification, a separate Final Synthesizer stage, and a non-fabricated benchmark framework.

> **Quality objective:** Better decisions supported by evidence, logic, and verification — never more text.

---

## What Works Now vs. Pending vs. Roadmap

| Area | Status | Notes |
|---|---|---|
| Antigravity skill (`.agents/skills/le-innovate/SKILL.md`) | **Working** | Valid YAML frontmatter, progressive-disclosure references |
| 100-role catalog preservation (`agent-001`..`agent-100`) | **Working** | Derived strictly verbatim from recovered `100_inventive_minds.md` (SHA-256 verified); see recovery note below |
| JSON Schemas (`agent-catalog`, `role-output`, `benchmark-case`) | **Working** | Draft 2020-12 schemas + stdlib-only validator |
| Report scaffolding & validation (`init_report.py`, `validate_reports.py`) | **Working** | Enforces 100/100 role IDs, exact names, manual controls, autonomous Stage I sections, and weighted scorecard arithmetic |
| Automated test suite (`unittest`, zero third-party deps) | **Working** | Python 3.9+ stdlib |
| Benchmark harness & 30 frozen cases | **Working (cases validated)** | 30/30 cases pass schema checks; structural baseline recorded; all 14 live LLM quality scores remain **`NOT YET MEASURED`** |
| Phase 1 Core Rust runtime (`runtime/`) | **Working (offline/simulated)** | Zero external crates, FIPS 180-4 SHA-256 verification, DAG waves, bounded concurrency/retries, cancellation, budget caps, JSONL audit log, atomic checkpoints, 100/100 validator |
| Jev structured decision adapter (`jev_adapter.py`) | **Interface ready / Pending live key** | Targets TypeSafe AI System One API (`choice`, `score`, `noul`); defaults to `PENDING_INTEGRATION` + deterministic fallback |
| Multi-model provider execution | **Host-dependent / Planned** | Uses distinct providers only when configured; single-model disclosed explicitly otherwise |
| Research connectors, SQLite ledger & optional SIMD/NEON kernels | **Roadmap (Phases 2–7)** | Specified in `docs/ARCHITECTURE.md` and `docs/IMPLEMENTATION_ROADMAP.md`, not yet built |

### Catalog Recovery Note

During workspace recovery, `100_inventive_minds.md` was found intact (SHA-256 `9c5bbf7c6e1df211994d51273120eeb2912624e05496df3bc8c284708de994a4`), containing all 100 numbered figures verbatim. No pre-existing `agent-catalog.json` or earlier `le-innovate` skill files were found on disk. `agent-catalog.json` is therefore reproducibly generated from `100_inventive_minds.md` by `scripts/build_catalog.py`: IDs, names, section groups, line numbers, and `documented_source_basis` are preserved verbatim, while `analytical_lens` and `signature_question` are mechanically derived from each entry's verbatim basis without adding historical facts.

---

## Architecture Overview

```text
User Problem
  -> Stage A: Problem Contract
  -> Stage B: Problem Decomposition
  -> Stage C: 100 Independent Role First Passes (agent-001..agent-100)
  -> Stage D: Exhaustive Research (primary sources first)
  -> Stage E: Multi-Model Review (if configured)
  -> Stage F: Jev Structured Decision Gates (if configured; else deterministic fallback)
  -> Stage G: Adversarial Review (separate critic)
  -> Stage H: Independent Verification
  -> Stage I: Final Synthesizer (AUTONOMOUS mode, separate stage)
  -> Benchmark & Validation Check
  -> Verified le-innovate.md
```

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the future Rust orchestration runtime, optional Apple Silicon ARM64/NEON and x86-64 AVX-512/AVX2 strategy (profile first; SIMD never accelerates remote LLM reasoning), and adapter contracts.

---

## Operating Modes

- **MANUAL (default):** Displays all 100 role findings with per-role `Accept` / `Reject` / `Review` / `Request further research` controls so you steer shortlisting and follow-up research.
- **AUTONOMOUS:** Displays all 100 role findings, executes research, review, and verification stages, and then runs the separate **Stage I — Final Synthesizer** using this weighted 0–5 scorecard:

| Dimension | Weight |
|---|---:|
| Problem fit | 25% |
| Evidence and reasoning | 30% |
| Feasibility | 15% |
| User constraints | 15% |
| Risk and reversibility | 10% |
| Novelty and useful differentiation | 5% |

Proposals are **never** ranked by role vote counts or historical prestige.

---

## Installation in Google Antigravity

### Option 1 — Open this repository directly

Antigravity automatically discovers workspace skills under `.agents/skills/*/SKILL.md`. Open this repository folder in Antigravity and invoke `le-innovate`.

### Option 2 — Install into another workspace

Copy or symlink `.agents/skills/le-innovate/` into your target project's `.agents/skills/` directory:

```bash
mkdir -p /path/to/your-project/.agents/skills
cp -R .agents/skills/le-innovate /path/to/your-project/.agents/skills/le-innovate
```

### Option 3 — Install globally (all workspaces on this machine)

```bash
mkdir -p ~/.gemini/config/skills
cp -R .agents/skills/le-innovate ~/.gemini/config/skills/le-innovate
```

---

## Usage Examples

Validate the 100-role catalog and SHA-256 checksum:

```bash
python3 .agents/skills/le-innovate/scripts/validate_catalog.py
```

Initialize a MANUAL or AUTONOMOUS report containing all 100 role sections:

```bash
python3 .agents/skills/le-innovate/scripts/init_report.py \
  --mode MANUAL \
  --title "Design zero-downtime cache failover" \
  --execution-method SIMULATED_SEQUENTIAL \
  --output run-outputs/le-innovate.md
```

Validate a draft report (`--allow-pending` permits unfilled placeholders) or a finalized report (strict):

```bash
python3 .agents/skills/le-innovate/scripts/validate_reports.py \
  --report run-outputs/le-innovate.md --allow-pending

python3 .agents/skills/le-innovate/scripts/validate_reports.py \
  --role-output examples/sample-role-output.json
```

Validate benchmark cases and inspect unexecuted metric output:

```bash
python3 .agents/skills/le-innovate/scripts/benchmark_runner.py --validate-only
python3 .agents/skills/le-innovate/scripts/benchmark_runner.py
```

Run the automated Python test suite (no external dependencies required):

```bash
python3 -m unittest discover -s .agents/skills/le-innovate/tests -v
```

Build, test, and run the Phase 1 zero-dependency Rust runtime (`runtime/`, Rust 1.88+):

```bash
cd runtime
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release

./target/release/le-innovate-runtime verify-catalog \
  --catalog ../.agents/skills/le-innovate/references/agent-catalog.json \
  --source ../.agents/skills/le-innovate/references/100_inventive_minds.md

./target/release/le-innovate-runtime simulate \
  --catalog ../.agents/skills/le-innovate/references/agent-catalog.json \
  --source ../.agents/skills/le-innovate/references/100_inventive_minds.md \
  --brief "Design zero-downtime cache failover" \
  --out-dir ../run-outputs/sim-001 \
  --max-concurrency 10 \
  --max-retries 2
```

---

## Configuration (Optional Integrations)

All core scripts work offline with **Python 3.9+ standard library only**.

Copy `.env.example` to `.env` (never commit `.env`) only if configuring optional external APIs:

- `TYPESAFE_API_KEY`: Optional key for TypeSafe AI Jev (`POST https://api.typesafe.ai/v1/systemone`). Without it (or without `enable_live=True`), `scripts/jev_adapter.py` uses `PendingJevAdapter` and deterministic gate checks.
- `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY`: Placeholders for planned/external multi-model adapters.

---

## Current Limitations

- No pre-existing `agent-catalog.json` was available, so `analytical_lens` and `signature_question` are derived strictly from the verbatim sentences in `100_inventive_minds.md`.
- `TypeSafeJevClient` has **not** been executed against the live TypeSafe API in this environment.
- Live multi-model adapters, SQLite evidence ledger, research connectors, and optional SIMD/NEON kernels (Phases 2–7) are designed in documentation, not yet implemented.
- All 30 frozen benchmark cases validate structurally, but no end-to-end LLM run scores have been recorded yet (`NOT YET MEASURED`). The Phase 1 Rust runtime `SimulatedProvider` only validates orchestration mechanics, retries, cancellation, budget enforcement, persistence, and 100/100 completion accounting.
- Single-model Antigravity sessions running sequentially must label role findings `SIMULATED_SEQUENTIAL`, not independent multi-agent dispatches.

---

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Implementation Roadmap](docs/IMPLEMENTATION_ROADMAP.md)
- [Benchmarking Guide](docs/BENCHMARKING.md)
- [Security & Reliability Policy](docs/SECURITY.md)
- [Contributing](CONTRIBUTING.md)
- [Changelog](CHANGELOG.md)
