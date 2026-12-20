# le-innovate v2 — Benchmark Protocol

## Purpose

Measure whether changes to prompts, orchestration, retrieval, models, or Jev routing genuinely improve decision quality, evidence support, verification, and reliability — without collapsing distinct quality dimensions into one opaque number.

## Integrity Rule

**Never fabricate benchmark scores.** Any metric without executed run evidence must be recorded as `NOT YET MEASURED`.

## Quality Dimensions (Reported Separately)

| Metric key | Meaning | Unit / Range |
|---|---|---|
| `role_completion_rate` | Fraction of `agent-001`..`agent-100` completed uniquely | `0.0–1.0` |
| `research_question_coverage` | Fraction of Stage B questions answered with documented checks | `0.0–1.0` |
| `primary_source_ratio` | Primary/official/standard/peer-reviewed/dataset/patent/direct sources ÷ total sources | `0.0–1.0` |
| `claim_citation_support` | Fraction of substantive claims linked to ≥1 source ID | `0.0–1.0` |
| `contradiction_detection` | Rubric score for surfacing genuine disconfirming evidence | `0.0–5.0` or `NOT YET MEASURED` |
| `logical_validity_rubric` | Rubric score for sound inference and epistemic separation | `0.0–5.0` or `NOT YET MEASURED` |
| `counterargument_strength` | Rubric score for non-strawman adversarial challenges | `0.0–5.0` or `NOT YET MEASURED` |
| `independent_verification_rate` | Independent passed checks ÷ total verification checks | `0.0–1.0` |
| `calibration_brier_score` | Mean squared error `(p - y)^2` when probabilistic predictions and verified outcomes exist | `0.0–1.0` (lower is better) |
| `reproducibility` | Consistency across repeated runs under identical budget/seeds | `0.0–1.0` or `NOT YET MEASURED` |
| `cost_usd_per_run` | Actual recorded API/compute spend when telemetry exists | USD or `NOT YET MEASURED` |
| `latency_p50_seconds` | Median end-to-end wall-clock duration | seconds or `NOT YET MEASURED` |
| `latency_p95_seconds` | 95th-percentile end-to-end wall-clock duration | seconds or `NOT YET MEASURED` |
| `user_rated_usefulness` | Human usefulness rating kept separate from factual correctness | `0.0–5.0` or `NOT YET MEASURED` |

## Frozen 30-Case Suite (Expandable to 50 Cases)

This repository ships **30 frozen benchmark cases** in `benchmarks/cases/` (`bench-001` through `bench-030`) spanning distributed systems, safety engineering, public infrastructure, AI reliability, healthcare operations, supply chains, storage, cryptography, clean energy, build reproducibility, edge ML, urban cooling, agronomy, biomedical research, robotics, cybersecurity, DSP, privacy, semiconductors, structural engineering, aerospace telecom, cold-chain logistics, scientific reproducibility, materials, formal methods, routing, additive manufacturing, and flood warning. To expand toward 50 cases:

1. Add cases using `references/benchmark-case.schema.json`.
2. Balance across domains (engineering, software, science, hardware, policy/operations, economics, failure-analysis) and difficulty (`LOW`, `MEDIUM`, `HIGH`, `FRONTIER`).
3. Include explicit `known_failure_traps` (e.g., popularity bias, missing primary spec, ignoring hard cost constraints).
4. Freeze case versions before comparing v1 vs v2; never edit an existing case silently without bumping its metadata/history.
5. Validate every new case with `python3 .agents/skills/le-innovate/scripts/benchmark_runner.py --validate-only`.

## Regression Comparison Procedure

1. Run baseline version and candidate version on the exact same frozen `case_id` list and comparable `budget`.
2. Store outputs and run manifests in `benchmarks/history/<version>-<date>.json`.
3. Preserve failed runs and regressions permanently — never delete unfavorable results.
4. Require zero drop in `role_completion_rate` (must remain `1.0`) and report every metric delta separately.
