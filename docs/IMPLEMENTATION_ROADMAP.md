# Implementation Roadmap — le-innovate v2

| Phase | Scope | Status in This Repo | Exit Gate |
|---|---|---|---|
| **Phase 0 — Baseline & Specification** | Freeze `100_inventive_minds.md` + SHA-256, JSON schemas, report templates, validation scripts, 6 seed benchmark cases (target: 30–50) | **Mostly complete** (catalog checksum, schemas, scripts, tests done; 30–50 benchmark expansion and v1 baseline run pending) | All 100 IDs validate; baseline reproducible |
| **Phase 1 — Core Rust Runtime** | Task graph, immutable catalog loader, bounded scheduler, retries, SQLite persistence, audit log, simulated mode, 100/100 validator | Planned | Deterministic test harness; partial failures accurately reported |
| **Phase 2 — Research & Evidence Subsystem** | Source connectors, ledger, deduplication, freshness tracking, primary-source preference, contradiction tracking | Planned | Citation-support tests and source audit pass |
| **Phase 3 — Multi-Model & Jev Adapters** | Provider adapters, metadata recording, live TypeSafe Jev client (`choice`/`score`/`noul`) + deterministic fallback | **Interface ready (Python)**; live calls unverified without API keys | Schema validation, provider failure tests, Jev-vs-rule benchmark |
| **Phase 4 — Deep Reasoning & Adversarial Review** | First-principles/hypothesis workflow, alternative generation, red-team passes, objection disposition, verifier adapters | **Protocol defined**; automated runtime execution planned | Benchmark shows improved evidence & counterargument quality within budget |
| **Phase 5 — Final Synthesizer & Reporting** | Separate Stage I synthesizer, weighted scorecard math, complete Markdown/JSON report generator | **Templates & validator done**; runtime engine planned | No autonomous report passes without all 100 role IDs + separate synthesis |
| **Phase 6 — Benchmarking & Performance** | Regression dashboard, cost/latency comparisons, profiling, optional NEON/AVX-512 local kernels | **CLI evaluator skeleton done**; dashboard & profiling planned | Measured improvement vs baseline; zero correctness regression |
| **Phase 7 — Portable Packaging** | Skill/CLI packaging for Antigravity, Codex, Claude Code, ChatGPT-compatible hosts; clean-install tests on ARM64 macOS & x86-64 Linux/Windows | **Antigravity skill layout done**; multi-host packaging planned | Verified clean installs across targets |

## Immediate Next Milestones

1. If an original hand-authored `agent-catalog.json` exists elsewhere, import it to replace the derived `analytical_lens` and `signature_question` fields while keeping exact IDs `agent-001`..`agent-100`.
2. Expand `benchmarks/cases/` from 6 seed cases to 30–50 version-frozen cases.
3. Run and commit a real baseline evaluation in `benchmarks/history/`.
4. Scaffold the Phase 1 Rust runtime crate once Phase 0 exit gate is fully closed.
