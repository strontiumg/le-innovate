# Changelog

## 2.2.0 — 2026-12-20

### Added
- **Multi-architecture SIMD kernel (`runtime/src/simd.rs`):** Added runtime-dispatched `f32` dot product, cosine similarity, and Stage I weighted scorecard batching supporting **x86-64 `AVX-512F`**, **x86-64 `AVX2`**, **ARM64 `NEON`**, and portable scalar fallback with explicit `// SAFETY:` invariants and scalar-vs-SIMD parity tests across tail lengths `1..1536`. Measured **3.87×** speedup on Apple M4 Pro NEON (`dim=1536`, `50k` iterations; `scalar_ms=56.154`, `simd_ms=14.519`, `max_abs_diff=2.86e-5`), archived in `benchmarks/history/simd-m4-pro-v2.2.0.json`. Note: SIMD accelerates local numeric scoring only — never remote LLM latency.
- **Rust Jev decision-layer contract (`runtime/src/jev.rs`):** Added typed `choice`/`score`/`noul` primitives, `JevClient` trait, `PendingJevClient` safe offline default, `TypeSafeJevConfig` with `Debug` API-key redaction and HTTPS-only check, answer validation, deterministic workflow gate, and transparent fallback routing. Live HTTPS transport remains in Python `scripts/jev_adapter.py` pending an approved Rust TLS crate.
- **New CLI commands & CI checks:** Added `jev-status`, `simd-info`, and `bench-simd` to `le-innovate-runtime` and wired them into `.github/workflows/ci.yml` on both `ubuntu-latest` (x86-64) and `macos-latest` (ARM64). Bumped Rust MSRV to `1.89` for stabilized `std::arch::x86_64` AVX-512F intrinsics.
- Updated `assets/architecture-diagram.svg`, `README.md`, `docs/ARCHITECTURE.md`, and `pyproject.toml`.

## 2.1.0 — 2026-12-20

### Added
- **Open-source public release:** Added MIT `LICENSE`, GitHub Actions CI workflow (`.github/workflows/ci.yml`) across Ubuntu and macOS for both Python and Rust, issue templates (`.github/ISSUE_TEMPLATE/`), and POSIX cross-IDE installer (`install.sh`) supporting Google Antigravity, Claude Code, OpenAI Codex CLI, Cursor, `.agents/skills/`, and custom target paths.
- **Visual identity & diagrams (`assets/`):** Added studio optical hero visual (`hero-photo.jpg`), 100-ray vector banner (`hero-banner.svg`), prism brand emblem (`le-innovate-icon.svg`), system architecture diagram (`architecture-diagram.svg`), Stages A–I pipeline diagram (`workflow-pipeline.svg`), and 4-cluster 100-role atlas (`roles-atlas.svg`). Redesigned `README.md` for desktop and mobile readability with collapsible sections and honest status badges.
- **Phase 0 benchmark suite complete (30/30 frozen cases):** Added `bench-007` through `bench-030` across storage, post-quantum TLS, solar desalination, reproducible builds, edge ML, long-duration grid storage, live DB migrations, urban cooling, precision agriculture, clinical trials, robotics, ransomware response, browser DSP, differential privacy, semiconductor yield, bridge fatigue, LEO optical comms, vaccine cold-chain, scientific reproducibility, recyclable packaging, smart-escrow formal methods, urban routing, additive manufacturing, and flood early warning.
- **Phase 1 zero-dependency Rust runtime (`runtime/`):** Implemented `le-innovate-runtime` (`edition = "2021"`, `rust-version = "1.88"`, zero external crates, zero `unsafe`) with strict RFC 8259 JSON parser, pure-Rust FIPS 180-4 SHA-256 verification, immutable 100-role catalog loader, Kahn DAG task graph with cycle detection, bounded-concurrency wave scheduler (`std::thread::scope`), bounded retries, cancellation flag, budget cap enforcement, append-only JSONL audit log, atomic JSON run-state checkpointing, `SimulatedProvider`, 100/100 completion validator, CLI (`verify-catalog`, `simulate`, `check-run`), and 8 integration tests.
- Added `benchmarks/history/phase0-phase1-structural-baseline.json` recording real deterministic structural checks and offline stub orchestration timing while keeping all 14 live LLM quality metrics `NOT YET MEASURED`.
- Updated `.gitignore` for `/runtime/target/` and refreshed `README.md`, `CONTRIBUTING.md`, `docs/ARCHITECTURE.md`, `docs/BENCHMARKING.md`, `docs/IMPLEMENTATION_ROADMAP.md`, and `references/benchmark-protocol.md`.

## 2.0.0 — 2026-12-20

### Added
- Built Google Antigravity skill at `.agents/skills/le-innovate/SKILL.md` with valid YAML frontmatter and progressive-disclosure references (`orchestration-protocol.md`, `report-format.md`, `v2-architecture.md`, `benchmark-protocol.md`).
- Preserved recovered `100_inventive_minds.md` verbatim (SHA-256 `9c5bbf7c6e1df211994d51273120eeb2912624e05496df3bc8c284708de994a4`) and generated deterministic `agent-catalog.json` (`agent-001`..`agent-100`).
- Added JSON Schema Draft 2020-12 definitions: `agent-catalog.schema.json`, `role-output-schema.json`, `benchmark-case.schema.json`.
- Added manual and autonomous report templates enforcing 100/100 role accounting, per-role review controls, and separate Stage I Final Synthesizer with weighted 0–5 scorecard.
- Added zero-dependency Python 3.9+ scripts: `_validation.py`, `build_catalog.py`, `validate_catalog.py`, `init_report.py`, `validate_reports.py`, `jev_adapter.py`, `benchmark_runner.py`.
- Added 6 seed benchmark cases (`bench-001`..`bench-006`), scoring rubric, and unexecuted baseline template (`NOT YET MEASURED`).
- Added docs (`ARCHITECTURE.md`, `IMPLEMENTATION_ROADMAP.md`, `BENCHMARKING.md`, `SECURITY.md`), `README.md`, `CONTRIBUTING.md`, `.env.example`, `.gitignore`, `pyproject.toml`, and `examples/`.
- Added stdlib `unittest` test suite covering catalog integrity, JSON schemas, report & scorecard validation, Jev adapter fallback/validation, and benchmark evaluation.

### Recovery Notes
- No pre-existing `agent-catalog.json` or earlier `le-innovate` skill files were found on disk. `analytical_lens` and `signature_question` fields are mechanically derived from verbatim `100_inventive_minds.md` descriptions without invented historical facts.
- Live Jev API calls, multi-model external providers, and the planned Rust runtime are not executed or implemented in this release.
