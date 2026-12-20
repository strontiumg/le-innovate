# Benchmark Scoring Rubric

Every benchmark case is scored across **separate** dimensions — do not average them into one opaque score. Unexecuted dimensions remain `NOT YET MEASURED`.

## Automated Checks (`scripts/benchmark_runner.py`)

- **Role completion rate (`0.0–1.0`):** Unique valid IDs in `agent-001`..`agent-100` divided by `100`. Target: `1.0000`.
- **Research question coverage (`0.0–1.0`):** Answered Stage B questions ÷ total Stage B questions.
- **Primary-source ratio (`0.0–1.0`):** Sources tagged `PRIMARY`, `OFFICIAL_DOCS`, `PEER_REVIEWED_PAPER`, `STANDARD`, `DATASET`, `PATENT`, or `DIRECT_MEASUREMENT` ÷ total sources.
- **Claim citation support (`0.0–1.0`):** Claims referencing ≥1 source ID ÷ total claims.
- **Independent verification rate (`0.0–1.0`):** Independent `PASSED` checks ÷ total verification checks.
- **Calibration Brier score (`0.0–1.0`, lower better):** Computed only when probabilistic predictions with verified binary outcomes exist.
- **Cost & latency telemetry:** Recorded directly from provider/runtime logs (`cost_usd_per_run`, `latency_p50_seconds`, `latency_p95_seconds`).

## Human / Independent Rubric Dimensions (`0–5`)

| Score | Contradiction Detection | Logical Validity | Counterargument Strength | User-Rated Usefulness |
|---:|---|---|---|---|
| 0 | Ignores all counter-evidence | Circular or invalid reasoning | Missing or strawman only | Unusable |
| 1 | Mentions vague caveats only | Major unsupported leaps | Weak restatement of pros/cons | Barely relevant |
| 2 | Notes 1 minor risk | Mixed fact vs assumption | Generic risk list | Partially helpful |
| 3 | Surfaces relevant disconfirming evidence | Clear epistemic labels; minor gaps | Realistic challenge to core premise | Actionable with edits |
| 4 | Cross-checks competing primary sources | Coherent, falsifiable chain | Identifies sharper simpler alternative + test | Strong decision support |
| 5 | Finds decisive edge case or failed replication | Fully valid, reproducible, calibrated | Exposes fatal assumption or verified refutation | Ready for execution |

Keep `user_rated_usefulness` strictly separate from factual correctness and verification rate.
