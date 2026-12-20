<div align="center">

<img src="assets/hero-photo.jpg" alt="le-innovate — 100 analytical lenses converging through a precision optical prism into one verified beam" width="100%" />

<br />

<img src="assets/le-innovate-icon.svg" alt="le-innovate emblem" width="76" height="76" />

# le-innovate

**Evidence-driven 100-role innovation & research skill for AI agents and AI IDEs.**

*Better decisions backed by primary sources, adversarial review, independent verification, and zero fabricated metrics — never more text.*

[![License: MIT](https://img.shields.io/badge/License-MIT-10b981.svg)](LICENSE)
[![CI](https://github.com/strontiumg/le-innovate/actions/workflows/ci.yml/badge.svg)](https://github.com/strontiumg/le-innovate/actions/workflows/ci.yml)
[![Roles](https://img.shields.io/badge/Roles-100%20Immutable-6366f1.svg)](.agents/skills/le-innovate/references/agent-catalog.json)
[![Benchmarks](https://img.shields.io/badge/Benchmarks-30%20Frozen%20Cases-06b6d4.svg)](benchmarks/cases)
[![Rust Core](https://img.shields.io/badge/Rust%20Core-Zero%20Deps%20(1.89%2B)-f59e0b.svg)](runtime)
[![Python](https://img.shields.io/badge/Python-3.9%2B%20Stdlib-3b82f6.svg)](.agents/skills/le-innovate/scripts)

[Install](#-install-in-your-ai-agent-or-ide) · [How It Works](#-architecture) · [100 Roles](#-the-100-analytical-archetypes) · [Status](#-capability-matrix) · [Docs](#-documentation)

</div>

---

## Why le-innovate?

Most AI brainstorming collapses into one agreeable answer with weak sourcing. **`le-innovate`** enforces disciplined, auditable engineering reasoning:

| Pillar | What It Enforces |
| :--- | :--- |
| **100 Isolated Roles** | `agent-001` through `agent-100` run against the exact same frozen brief with zero cross-contamination on the first pass. |
| **Evidence First** | Primary sources, specs, papers, standards, datasets, patents, and direct checks precede commentary. |
| **Separate Critique & Verification** | Critics, verifiers, Jev decision gates, and the Stage I Final Synthesizer stay strictly outside the 100 roles. |
| **Radical Honesty** | Simulated runs are labelled `SIMULATED_SEQUENTIAL`, missing API keys stay `PENDING_INTEGRATION`, and unexecuted metrics remain `NOT YET MEASURED`. |
| **Zero-Dependency Tooling** | Python 3.9+ stdlib validation scripts and a zero-crate Rust Phase 1 orchestration runtime (`runtime/`). |

---

## 🚀 Install in Your AI Agent or IDE

Clone once, then run [`install.sh`](install.sh) to copy `.agents/skills/le-innovate/` into your preferred host:

```bash
git clone https://github.com/strontiumg/le-innovate.git
cd le-innovate
```

| Host / AI IDE | Command | Destination |
| :--- | :--- | :--- |
| **Google Antigravity** (global) | `./install.sh --host antigravity-global` | `~/.gemini/config/skills/le-innovate` |
| **Google Antigravity** (workspace) | `./install.sh --host antigravity --dest /path/to/project` | `<project>/.agents/skills/le-innovate` |
| **Claude Code** | `./install.sh --host claude-code --dest /path/to/project` | `<project>/.claude/skills/le-innovate` |
| **OpenAI Codex CLI** | `./install.sh --host codex --dest /path/to/project` | `<project>/.codex/skills/le-innovate` |
| **Cursor** | `./install.sh --host cursor --dest /path/to/project` | `<project>/.cursor/skills/le-innovate` |
| **Generic `.agents/skills/` host** | `./install.sh --host agents --dest /path/to/project` | `<project>/.agents/skills/le-innovate` |
| **Any custom path / IDE** | `./install.sh --target /your/skills/le-innovate` | Custom directory |

> **Compatibility note:** Google Antigravity discovers `.agents/skills/*/SKILL.md` natively. For IDEs or chat hosts without native `SKILL.md` discovery (e.g., Windsurf, Copilot Chat, web chats), attach or reference `SKILL.md` and `references/orchestration-protocol.md` directly in your workspace instructions.

### Invoke Inside Your Agent

- **Manual mode (default):** *"Use `le-innovate` in MANUAL mode to analyze `<problem>`. Show all 100 role findings with review controls."*
- **Autonomous mode:** *"Use `le-innovate` in AUTONOMOUS mode to analyze `<problem>`, complete research, adversarial review, verification, and the separate Stage I Final Synthesizer scorecard."*

---

## 🏗 Architecture

<p align="center">
  <img src="assets/architecture-diagram.svg" alt="le-innovate v2 system architecture diagram showing live, interface-ready, and planned layers" width="100%" />
</p>

### Execution Pipeline

<p align="center">
  <img src="assets/workflow-pipeline.svg" alt="le-innovate Stages A through I execution pipeline" width="100%" />
</p>

### Operating Modes & Weighted Scorecard

- **`MANUAL` (default):** Displays all 100 role findings with per-role `Accept` / `Reject` / `Review` / `Request further research` controls.
- **`AUTONOMOUS`:** Displays all 100 role findings, finishes research/critique/verification, and executes the separate **Stage I — Final Synthesizer** using this `0–5` weighted scorecard (proposals are **never** ranked by role vote counts or prestige):

| Dimension | Weight |
| :--- | ---: |
| Problem fit | 25% |
| Evidence and reasoning | 30% |
| Feasibility | 15% |
| User constraints | 15% |
| Risk and reversibility | 10% |
| Novelty and useful differentiation | 5% |

---

## 🧠 The 100 Analytical Archetypes

<p align="center">
  <img src="assets/roles-atlas.svg" alt="Atlas of the 100 immutable analytical archetypes grouped into 4 clusters of 25" width="100%" />
</p>

<details>
<summary><strong>Catalog Recovery & Provenance Details (SHA-256)</strong></summary>

<br />

- Canonical source preserved verbatim at [`.agents/skills/le-innovate/references/100_inventive_minds.md`](.agents/skills/le-innovate/references/100_inventive_minds.md)
- SHA-256: `9c5bbf7c6e1df211994d51273120eeb2912624e05496df3bc8c284708de994a4`
- No pre-existing `agent-catalog.json` existed during workspace recovery. `scripts/build_catalog.py` deterministically derives [`agent-catalog.json`](.agents/skills/le-innovate/references/agent-catalog.json) with verbatim IDs (`agent-001`..`agent-100`), names, groups, line numbers, and `documented_source_basis`. `analytical_lens` and `signature_question` are mechanically derived from each verbatim basis without adding historical facts.
- Profiles are evidence-grounded analytical archetypes inspired by documented work — they do not claim to reproduce historical minds.

</details>

---

## 📊 Capability Matrix

Honest status of every layer — working today vs. interface ready vs. roadmap:

| Layer | Status | Details |
| :--- | :--- | :--- |
| **Antigravity Skill (`SKILL.md`)** | **Live** | Valid YAML frontmatter + progressive-disclosure references |
| **100-Role Immutable Catalog** | **Live** | `agent-001`–`agent-100`, SHA-256 verified |
| **JSON Schemas (Draft 2020-12)** | **Live** | `agent-catalog`, `role-output`, `benchmark-case` + stdlib validator |
| **Report Scaffolding & Math Gate** | **Live** | Enforces 100/100 IDs, Stage I headings, and scorecard arithmetic |
| **Python Test Suite** | **Live** | 23 stdlib `unittest` checks (Python 3.9+) |
| **Benchmark Suite (30 Cases)** | **Schema-Verified** | 30/30 frozen cases valid; live LLM scores remain `NOT YET MEASURED` |
| **Rust Core (`runtime/`)** | **Live (Offline Stub)** | Zero external crates, Rust 1.89+, FIPS 180-4 SHA-256, Kahn DAG waves, retries, cancellation, budget caps, JSONL audit, atomic state, 10 integration tests |
| **SIMD / AVX-512F / AVX2 / NEON** | **Live (Local Kernel)** | Runtime-dispatched vector scoring (`runtime/src/simd.rs`); **3.87×** speedup on Apple M4 Pro NEON (`dim=1536`, `50k` iters); x86-64 AVX-512F/AVX2 compiled & dispatched at runtime (never accelerates remote LLMs) |
| **Jev Decision Layer** | **Contract + Fallback Ready** | Typed `choice`/`score`/`noul` + validation + deterministic gate in **both** Python (`scripts/jev_adapter.py`, HTTPS client) and Rust (`runtime/src/jev.rs`); live API untested without `TYPESAFE_API_KEY` |
| **Live Multi-Model Workers** | **Host-Dependent** | Activated only when credentials are configured |
| **Phases 2–7 Extensions** | **Planned** | Research connectors, SQLite ledger, Rust TLS client for live Jev, regression dashboard |

---

## ⚡ Quick Verification & CLI Commands

<details>
<summary><strong>Python Validation & Tests (Zero Dependencies)</strong></summary>

```bash
# Verify reproducible 100-role catalog and SHA-256
python3 .agents/skills/le-innovate/scripts/build_catalog.py --check
python3 .agents/skills/le-innovate/scripts/validate_catalog.py

# Initialize a report with all 100 role sections
python3 .agents/skills/le-innovate/scripts/init_report.py \
  --mode MANUAL \
  --title "Design zero-downtime cache failover" \
  --execution-method SIMULATED_SEQUENTIAL \
  --output run-outputs/le-innovate.md

# Validate report and role output JSON
python3 .agents/skills/le-innovate/scripts/validate_reports.py \
  --report run-outputs/le-innovate.md --allow-pending
python3 .agents/skills/le-innovate/scripts/validate_reports.py \
  --role-output examples/sample-role-output.json

# Validate all 30 benchmark cases & inspect unexecuted metrics
python3 .agents/skills/le-innovate/scripts/benchmark_runner.py --validate-only
python3 .agents/skills/le-innovate/scripts/benchmark_runner.py

# Run unit tests
python3 -m unittest discover -s .agents/skills/le-innovate/tests -v
```

</details>

<details>
<summary><strong>Rust Runtime, Jev Status & SIMD / AVX-512 Commands (Rust 1.89+, Zero External Crates)</strong></summary>

```bash
cd runtime
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release

# Check active SIMD backend (AVX-512F / AVX2 / NEON / Scalar) and benchmark parity
./target/release/le-innovate-runtime simd-info
./target/release/le-innovate-runtime bench-simd --dim 1536 --iters 50000

# Inspect Jev decision-layer contract & deterministic routing fallback
./target/release/le-innovate-runtime jev-status --brief "Battery thermal runaway safety standard"

# Verify immutable 100-role catalog via pure-Rust FIPS 180-4 SHA-256
./target/release/le-innovate-runtime verify-catalog \
  --catalog ../.agents/skills/le-innovate/references/agent-catalog.json \
  --source ../.agents/skills/le-innovate/references/100_inventive_minds.md

# Run deterministic 100-role wave simulation with audit log & atomic checkpoints
./target/release/le-innovate-runtime simulate \
  --catalog ../.agents/skills/le-innovate/references/agent-catalog.json \
  --source ../.agents/skills/le-innovate/references/100_inventive_minds.md \
  --brief "Design zero-downtime cache failover" \
  --out-dir ../run-outputs/sim-001 \
  --max-concurrency 10 \
  --max-retries 2
```

</details>

<details>
<summary><strong>Optional Environment Variables (`.env.example`)</strong></summary>

All core tooling works **100% offline**. Copy `.env.example` to `.env` (gitignored — never commit secrets) only if configuring external services:

- `TYPESAFE_API_KEY` — Optional key for TypeSafe AI Jev (`POST https://api.typesafe.ai/v1/systemone`). Unset keeps `PendingJevAdapter` and deterministic gate fallbacks active.
- `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY` — Placeholders for planned/external multi-model adapters.

</details>

---

## Visual Brand Kit

<p align="center">
  <img src="assets/hero-banner.svg" alt="le-innovate precision vector hero banner featuring 100 converging optical rays" width="100%" />
</p>

All visuals live under [`assets/`](assets): `hero-photo.jpg`, `hero-banner.svg`, `le-innovate-icon.svg`, `architecture-diagram.svg`, `workflow-pipeline.svg`, and `roles-atlas.svg`.

---

## Current Limitations

- `analytical_lens` and `signature_question` fields are mechanically derived from verbatim entries in `100_inventive_minds.md` (no original hand-authored `agent-catalog.json` existed).
- `TypeSafeJevClient` has **not** been tested against the live TypeSafe API in this repo.
- Live LLM benchmark quality scores across the 30 frozen cases remain **`NOT YET MEASURED`**.
- The Phase 1 Rust runtime `SimulatedProvider` verifies orchestration mechanics, retries, cancellation, budget caps, persistence, and 100/100 accounting — not live model quality.
- Single-model sessions running sequentially must label findings `SIMULATED_SEQUENTIAL`.

---

## 📚 Documentation

| Document | Description |
| :--- | :--- |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Two-layer architecture, data flow, and Apple Silicon / x86-64 performance rules |
| [docs/IMPLEMENTATION_ROADMAP.md](docs/IMPLEMENTATION_ROADMAP.md) | Phase 0–7 exit gates and next milestones |
| [docs/BENCHMARKING.md](docs/BENCHMARKING.md) | 30-case suite, rubric, and non-fabricated baseline protocol |
| [docs/SECURITY.md](docs/SECURITY.md) | Secret handling, untrusted input policy, and reliability boundaries |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Ground rules and PR verification checklist |
| [CHANGELOG.md](CHANGELOG.md) | Release history |

---

## License

Released under the [MIT License](LICENSE) — free to use, modify, distribute, and install in your own AI agents, IDEs, and workflows.

<div align="center">
  <sub>Built with zero-dependency craft · Verified by CI · Open for all</sub>
</div>
