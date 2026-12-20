# Implementation Roadmap — le-innovate v2

| Phase | Scope | Status in This Repo | Exit Gate |
|---|---|---|---|
| **Phase 0 — Baseline & Specification** | Freeze `100_inventive_minds.md` + SHA-256, JSON schemas, report templates, validation scripts, 30–50 benchmark cases, reproducible structural baseline | **Complete (30/30 frozen cases)**; live LLM baseline run pending configured model run | All 100 IDs validate; baseline reproducible |
| **Phase 1 — Core Rust Runtime** | Task graph (DAG + cycle check), immutable catalog loader with pure-Rust FIPS 180-4 SHA-256, bounded-concurrency wave scheduler, retries, cancellation, budget enforcement, append-only JSONL audit log, atomic state persistence, simulated provider, 100/100 completion validator | **Complete (`runtime/`, zero external deps, 8/8 integration tests, clippy-clean)** | Deterministic test harness; partial failures reported accurately |
| **Phase 2 — Research & Evidence Subsystem** | Source connectors, ledger, deduplication, freshness tracking, primary-source preference, contradiction tracking | Planned | Citation-support tests and source audit pass |
| **Phase 3 — Multi-Model & Jev Adapters** | Provider adapters, metadata recording, live TypeSafe Jev client (`choice`/`score`/`noul`) + deterministic fallback | **Contract + fallback ready in Python (`jev_adapter.py`, HTTPS) & Rust (`jev.rs`, zero-dep)**; live API untested without `TYPESAFE_API_KEY`; Rust TLS transport planned | Schema validation, provider failure tests, Jev-vs-rule benchmark |
| **Phase 4 — Deep Reasoning & Adversarial Review** | First-principles/hypothesis workflow, alternative generation, red-team passes, objection disposition, verifier adapters | **Protocol defined**; automated runtime execution planned | Benchmark shows improved evidence & counterargument quality within budget |
| **Phase 5 — Final Synthesizer & Reporting** | Separate Stage I synthesizer, weighted scorecard math, complete Markdown/JSON report generator | **Templates & validator done**; runtime engine planned | No autonomous report passes without all 100 role IDs + separate synthesis |
| **Phase 6 — Benchmarking & Performance** | Regression dashboard, cost/latency comparisons, profiling, optional NEON/AVX-512 local kernels | **CLI evaluator + 30 cases + runtime-dispatched NEON/AVX2/AVX-512F kernel (`simd.rs`) done** (M4 Pro NEON: 3.87× measured); dashboard planned | Measured improvement vs baseline; zero correctness regression |
| **Phase 7 — Portable Packaging** | Skill/CLI packaging for Antigravity, Codex, Claude Code, ChatGPT-compatible hosts; clean-install tests on ARM64 macOS & x86-64 Linux/Windows | **Antigravity skill + ARM64 Rust binary done**; multi-host packaging & x86-64 testing planned | Verified clean installs across targets |

## Immediate Next Milestones

1. Authenticate `gh` (`gh auth login`) and push `main` to a private `le-innovate` GitHub repository.
2. Replace derived `analytical_lens` and `signature_question` fields only if an original hand-authored `agent-catalog.json` is later provided.
3. Build **Phase 2 — Research & Evidence Subsystem** (source ledger, deduplication, freshness, claim-to-source mapping, contradiction tracking) inside `runtime/` and connect live connectors.
4. Execute a real end-to-end LLM benchmark run across the 30 frozen cases and record non-synthetic metrics in `benchmarks/history/`.
