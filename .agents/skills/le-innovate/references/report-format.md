# le-innovate v2 — Report Format Specification

Reports are written as UTF-8 Markdown (`le-innovate.md` by default) and paired with optional per-role JSON artifacts conforming to [role-output-schema.json](./role-output-schema.json).

## Common Header Metadata

Every report begins with structured metadata lines parsed by `scripts/validate_reports.py`:

```markdown
- **Run ID:** run-20261220T120000Z-a1b2c3d4
- **Schema version:** 2.0.0
- **Timestamp (UTC):** 2026-12-20T12:00:00+00:00
- **Mode:** MANUAL | AUTONOMOUS
- **Default execution method:** SIMULATED_SEQUENTIAL | NATIVE_INDEPENDENT_SUBAGENT | EXTERNAL_MULTI_MODEL_WORKER | PENDING_EXECUTION
- **Model strategy:** SINGLE_MODEL_UNCONFIGURED_MULTI_MODEL | MULTI_MODEL_CONFIGURED
- **Jev integration status:** PENDING_INTEGRATION | LIVE_TYPE_SAFE_JEV
- **Catalog source SHA-256:** 9c5bbf7c6e1df211994d51273120eeb2912624e05496df3bc8c284708de994a4
- **Research depth:** EXHAUSTIVE
```

## Required Sections by Mode

| Section | MANUAL | AUTONOMOUS |
|---|---|---|
| Metadata header & disclosures | Required | Required |
| Stage A — Problem Contract | Required | Required |
| Stage B — Problem Decomposition | Required | Required |
| Stage C — All 100 Independent Role First Passes (`### agent-001 — ...` through `### agent-100 — ...`) | Required (100/100) | Required (100/100) |
| Stage D — Exhaustive Research & Evidence Ledger | Required | Required |
| Stage E — Multi-Model Review (or single-model disclosure) | Required | Required |
| Stage F — Jev Decision Gates (or `PENDING_INTEGRATION` disclosure) | Required | Required |
| Stage G — Adversarial Review | Required | Required |
| Stage H — Independent Verification | Required | Required |
| User Review and Decision Controls (plus per-role checkboxes) | Required | Optional |
| Stage I — Final Synthesizer (separate stage) | Omitted (unless requested) | Required |
| Benchmark & Validation Summary | Required | Required |

## Exact Role Heading Contract

Each of the 100 roles must use its exact catalog ID and verbatim name:

```markdown
### agent-001 — Nikola Tesla
```

Every role section must include these fields (matching `role-output-schema.json`):

1. `Group`
2. `Execution method`
3. `Applicability` (`HIGH` | `MEDIUM` | `LOW` | `NOT_APPLICABLE`)
4. `Applicability rationale`
5. `Relevant problem decomposition`
6. `Hypotheses and falsifiable predictions`
7. `Research questions`
8. `Sources and source dates`
9. `Documented analytical perspective`
10. `Core insight`
11. `Facts / Assumptions / Inferences` (plus estimates/speculation when used)
12. `Proposed solutions and implementation steps`
13. `Benefits and trade-offs`
14. `Strongest counterargument`
15. `Failure modes`
16. `Falsification test`
17. `Validation results`
18. `Confidence and basis`
19. `Final role recommendation`

In `MANUAL` mode, also include per-role decision controls:

```markdown
- **User review decision:** `[ ] Accept` | `[ ] Reject` | `[ ] Review` | `[ ] Request further research`
- **User notes:** ...
```

## Weighted Scorecard (Stage I — Final Synthesizer)

Score every candidate solution from `0` to `5` on each dimension:

| Dimension | Weight | Raw (0–5) | Weighted (raw × weight) | Rationale |
|---|---:|---:|---:|---|
| Problem fit | 25% | 4.0 | 1.000 | Explains fit to objective |
| Evidence and reasoning | 30% | 3.5 | 1.050 | Cites primary sources & logic |
| Feasibility | 15% | 4.0 | 0.600 | Engineering/operational reality |
| User constraints | 15% | 4.5 | 0.675 | Budget, timeline, environment |
| Risk and reversibility | 10% | 3.0 | 0.300 | Blast radius & rollback ease |
| Novelty and useful differentiation | 5% | 3.0 | 0.150 | Non-obvious verified advantage |
| **Total** | **100%** | — | **3.775** | Out of 5.000 |

`validate_reports.py` checks every dimension name, weight percentage, `0..5` raw bound, per-row multiplication (`±0.011`), and total sum (`±0.02`).

## Required Synthesizer Subsections

Autonomous reports must include:

- `## Stage I — Final Synthesizer`
- `### Weighted Scorecard`
- `### Strongest Candidate Solutions`
- `### Consensus`
- `### Dissent`
- `### Contradictions`
- `### Evidence Gaps`
- `### Final Recommendation`
- `### Rejected Alternatives`
- `### Implementation Steps`
- `### Risks and Rollback Plan`
- `### Decision Triggers`

## Placeholder Rule

Uncompleted templates and drafts use `[PENDING` / `PENDING_EXECUTION` markers and pass validation only with `--allow-pending`. Finalized reports must have zero unresolved `[PENDING` placeholders and zero `PENDING_EXECUTION` role entries.
