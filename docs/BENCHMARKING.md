# Benchmarking Guide — le-innovate v2

Benchmarking evaluates decision rigor across **separate, non-collapsed dimensions**. This repository ships:

- Schema: `.agents/skills/le-innovate/references/benchmark-case.schema.json`
- Runner: `.agents/skills/le-innovate/scripts/benchmark_runner.py`
- Protocol: `.agents/skills/le-innovate/references/benchmark-protocol.md`
- Rubric: `benchmarks/rubrics/scoring-rubric.md`
- Seed/frozen cases (30): `benchmarks/cases/bench-001-*.json` through `bench-030-*.json`
- Unexecuted baseline template: `benchmarks/history/baseline-template.json`
- Recorded Phase 0/1 structural baseline: `benchmarks/history/phase0-phase1-structural-baseline.json` (deterministic checks and offline Rust stub overhead only; all live LLM metrics remain `NOT YET MEASURED`)

## Current Measurement Status

All end-to-end benchmark metrics are currently **`NOT YET MEASURED`**. Unit tests verify the harness math and failure handling on synthetic test inputs without recording them as production benchmark scores.

## Running Commands

Validate all benchmark case definitions:

```bash
python3 .agents/skills/le-innovate/scripts/benchmark_runner.py --validate-only
```

Emit an unexecuted benchmark report (marks every metric `NOT YET MEASURED`):

```bash
python3 .agents/skills/le-innovate/scripts/benchmark_runner.py
```

Evaluate a recorded run manifest JSON:

```bash
python3 .agents/skills/le-innovate/scripts/benchmark_runner.py \
  --run-manifest benchmarks/history/<run-file>.json \
  --output benchmarks/history/<eval-file>.json
```

## Expanding Beyond 30 Cases (Target: 30–50)

1. Add new JSON files under `benchmarks/cases/` matching `^bench-[0-9]{3}-[a-z0-9-]+\.json$`.
2. Include explicit `problem_contract`, `expected_subproblems`, `required_evidence_types`, `known_failure_traps`, `budget`, and `scoring_checks`.
3. Run `--validate-only` before committing.
4. Keep historical failed runs and regressions intact inside `benchmarks/history/`.
