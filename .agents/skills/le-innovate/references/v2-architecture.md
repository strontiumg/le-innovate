# le-innovate v2 Architecture Reference

> **Status:** This repository delivers the working **Antigravity Agent Skill package** (Phase 0 foundations, schemas, catalog, validation scripts, optional Jev adapter interface, and benchmark harness skeleton). The standalone Rust runtime described below is the **target architecture for Phases 1–7**, not yet implemented here.

## High-Level Data Flow

```text
ProblemBrief -> TaskGraph -> RoleAssignments -> RoleFindings -> ResearchLedger
  -> ProposalSet -> Critiques -> VerificationResults -> SynthesizerInput
  -> DecisionReport -> BenchmarkRecord
```

Every object in the pipeline carries `run_id`, `schema_version`, UTC `timestamp`, `provenance` (content hashes and source pointers), and stable IDs.

## Logical Components

1. **Core runtime (Rust — planned Phase 1):** Task graph, bounded scheduler, parallelism, retries, cancellation, state persistence (SQLite or equivalent local store), budget enforcement, and structured audit log.
2. **Provider adapters (planned Phase 3):** Uniform interface across LLM providers, recording actual model metadata, token usage, latency, and capability limits. Never fabricates provider identities.
3. **Jev decision adapter (`scripts/jev_adapter.py` interface; Rust port planned Phase 3):** Fast typed decision/controller layer using `choice`, `score`, and `noul` primitives for classification, routing, triage, and workflow gate assistance. Not the research engine; deterministic code owns arithmetic, safety, permissions, and budget limits.
4. **Research & retrieval subsystem (planned Phase 2):** Web/source connectors, deduplication, freshness tracking, primary-source preference, contradiction ledger, and claim-to-source mapping.
5. **Role executor (planned Phase 1):** Immutable `agent-catalog.json` loader, SHA-256 verification, strict role isolation, bounded waves, and 100/100 accounting.
6. **Reasoning workflow:** Problem decomposition, falsifiable hypotheses, first-principles analysis, competing alternatives, and explicit uncertainty updates.
7. **Adversarial subsystem (planned Phase 4):** Independent critics, red-team checks, objection disposition (`ACCEPTED`, `REJECTED_WITH_EVIDENCE`, `UNRESOLVED`), and falsification tests.
8. **Verification subsystem (planned Phase 4):** Deterministic calculators, code execution, unit/property tests, static analysis, simulations, and primary-source verification.
9. **Final Synthesizer (planned Phase 5):** Separate stage consuming all 100 role findings, evidence ledger, critiques, and verifications; computes weighted 0–5 scorecard.
10. **Benchmark harness (`scripts/benchmark_runner.py` v0; full dashboard planned Phase 6):** Versioned cases, separated quality dimensions, regression history, and cost/latency telemetry.
11. **Report generator (`scripts/init_report.py` + `validate_reports.py`):** Markdown (`le-innovate.md`) and machine-readable JSON outputs.
12. **Native acceleration (optional, planned Phase 6 only after profiling):** Measured CPU hot paths only (e.g., vector scoring, hashing, deduplication, batch JSON parsing).

## Planned Runtime Interfaces (Rust Traits / Python Protocols)

```text
ModelProvider.generate(request) -> response + provider_metadata
ResearchProvider.search(query) -> source_candidates
SourceVerifier.verify(claim, source) -> support_status
JevClient.judge(state, typed_questions) -> typed_judgments
RoleExecutor.run(role, brief) -> RoleFinding
Verifier.run(test_spec) -> VerificationResult
BenchmarkRunner.evaluate(run, benchmark_set) -> BenchmarkReport
```

Every adapter enforces: explicit timeouts, cancellation hooks, bounded retries with backoff, rate-limit handling, structured error types, and secret redaction.

## Performance & Hardware Targets

Do **not** begin with Assembly. Remote LLM latency and reasoning quality are **not** improved by AVX-512 or SIMD instructions.

1. Measure baseline throughput, p50/p95 latency, token/cost per run, and memory.
2. Optimize orchestration, batching, concurrency, caching, and retrieval first.
3. Profile local CPU hot paths.
4. Implement portable Rust/C++ kernels first.
5. Add SIMD/Assembly only to profiled hotspots, keeping scalar reference parity tests.
6. Separate platform targets:
   - **Apple Silicon (ARM64):** ARM64 NEON, Accelerate, Metal, or Core ML where applicable.
   - **x86-64:** Runtime CPU feature dispatch for AVX2 / AVX-512 on compatible hardware only.

## Conceptual Diagram Alignment

The v2 vision places Jev as a fast decision/routing gate, the 100-role research and reasoning engine at the core, Rust orchestration alongside *optional* profiled SIMD/NEON local kernels, followed by adversarial review + independent verification, the separate Final Synthesizer, and the verified `le-innovate.md` deliverable.
