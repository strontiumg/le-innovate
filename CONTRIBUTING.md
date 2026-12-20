# Contributing to le-innovate

Thank you for contributing to `le-innovate`.

## Ground Rules

1. **Preserve the 100 original roles:** Do not rename, merge, remove, or invent historical facts for `agent-001` through `agent-100`. Changes to `100_inventive_minds.md` are forbidden unless replacing it with an authoritative upstream source.
2. **Never fabricate evidence or metrics:** Unexecuted benchmark dimensions must remain `NOT YET MEASURED`. Do not claim live API tests passed without actually running them.
3. **Keep dependencies minimal:** Scripts under `.agents/skills/le-innovate/scripts/` must run on Python 3.9+ standard library unless a dependency is explicitly approved.
4. **No secrets:** Never commit API keys, `.env` files, tokens, or local machine paths/logs.

## Checks Before Opening a Pull Request

```bash
python3 .agents/skills/le-innovate/scripts/build_catalog.py --check
python3 .agents/skills/le-innovate/scripts/validate_catalog.py
python3 .agents/skills/le-innovate/scripts/validate_reports.py --role-output examples/sample-role-output.json
python3 .agents/skills/le-innovate/scripts/validate_reports.py --report examples/sample-manual-report.md --allow-pending
python3 .agents/skills/le-innovate/scripts/benchmark_runner.py --validate-only
python3 -m unittest discover -s .agents/skills/le-innovate/tests -v
(cd runtime && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test)
```

Add or update tests for every behavior change, schema change, or new validation rule.
