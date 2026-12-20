# Changelog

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
