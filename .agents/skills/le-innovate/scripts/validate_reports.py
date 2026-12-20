#!/usr/bin/env python3
"""Validate le-innovate role output JSON files and Markdown reports."""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path
from typing import Dict, List, Optional, Tuple

SCRIPT_DIR = Path(__file__).resolve().parent
SKILL_DIR = SCRIPT_DIR.parent
DEFAULT_CATALOG = SKILL_DIR / "references" / "agent-catalog.json"
DEFAULT_ROLE_SCHEMA = SKILL_DIR / "references" / "role-output-schema.json"

sys.path.insert(0, str(SCRIPT_DIR))
from _validation import load_json, validate_json_schema  # noqa: E402

ROLE_HEADER_RE = re.compile(r"^###\s+(agent-(?:00[1-9]|0[1-9][0-9]|100))\s+[—–-]\s+(.+?)\s*$", re.MULTILINE)
MODE_RE = re.compile(r"^\-\s+\*\*Mode:\*\*\s*(MANUAL|AUTONOMOUS)\s*$", re.MULTILINE)
EXEC_METHOD_RE = re.compile(
    r"^\-\s+\*\*Execution method:\*\*\s*(NATIVE_INDEPENDENT_SUBAGENT|EXTERNAL_MULTI_MODEL_WORKER|SIMULATED_SEQUENTIAL|PENDING_EXECUTION)\s*$",
    re.MULTILINE,
)

SCORECARD_WEIGHTS: Dict[str, float] = {
    "Problem fit": 0.25,
    "Evidence and reasoning": 0.30,
    "Feasibility": 0.15,
    "User constraints": 0.15,
    "Risk and reversibility": 0.10,
    "Novelty and useful differentiation": 0.05,
}

AUTONOMOUS_REQUIRED_HEADINGS = [
    "## Stage I — Final Synthesizer",
    "### Weighted Scorecard",
    "### Strongest Candidate Solutions",
    "### Consensus",
    "### Dissent",
    "### Contradictions",
    "### Evidence Gaps",
    "### Final Recommendation",
    "### Rejected Alternatives",
    "### Implementation Steps",
    "### Risks and Rollback Plan",
    "### Decision Triggers",
]

MANUAL_REQUIRED_HEADINGS = [
    "## User Review and Decision Controls",
]


def load_role_map(catalog_path: Path) -> Dict[str, str]:
    catalog = load_json(catalog_path)
    return {role["id"]: role["role_name"] for role in catalog["roles"]}


def validate_role_output(
    role_output_path: Path,
    schema_path: Path = DEFAULT_ROLE_SCHEMA,
    catalog_path: Path = DEFAULT_CATALOG,
) -> List[str]:
    instance = load_json(role_output_path)
    schema = load_json(schema_path)
    errors = validate_json_schema(instance, schema)
    if errors:
        return errors

    role_map = load_role_map(catalog_path)
    rid = instance["role_id"]
    if rid not in role_map:
        errors.append(f"Unknown role_id {rid!r} not in catalog.")
    elif instance["role_name"] != role_map[rid]:
        errors.append(
            f"role_name mismatch for {rid}: expected {role_map[rid]!r}, "
            f"got {instance['role_name']!r}"
        )
    return errors


def _validate_scorecard_table(text: str) -> List[str]:
    errors: List[str] = []
    # Match rows: | Dimension | Weight% | Raw (0-5) | Weighted | Rationale |
    row_re = re.compile(
        r"^\|\s*([^|]+?)\s*\|\s*(\d+(?:\.\d+)?)%\s*\|\s*([^|]+?)\s*\|\s*([^|]+?)\s*\|",
        re.MULTILINE,
    )
    rows: Dict[str, Tuple[float, str, str]] = {}
    total_row: Optional[Tuple[str, str]] = None

    for dim, weight_str, raw_str, weighted_str in row_re.findall(text):
        dim_clean = dim.strip()
        if dim_clean in {"Dimension", "---"} or set(dim_clean) <= {"-"}:
            continue
        if dim_clean.lower().startswith("total"):
            total_row = (weight_str.strip(), weighted_str.strip())
            continue
        rows[dim_clean] = (float(weight_str), raw_str.strip(), weighted_str.strip())

    for expected_dim, expected_weight in SCORECARD_WEIGHTS.items():
        if expected_dim not in rows:
            errors.append(f"Weighted scorecard missing dimension: {expected_dim!r}")
            continue
        actual_weight_pct, raw_str, weighted_str = rows[expected_dim]
        if abs((actual_weight_pct / 100.0) - expected_weight) > 1e-6:
            errors.append(
                f"Scorecard weight mismatch for {expected_dim!r}: "
                f"expected {expected_weight * 100:.0f}%, got {actual_weight_pct:.2f}%"
            )
        if not raw_str.startswith("[PENDING") and not weighted_str.startswith("[PENDING"):
            try:
                raw_val = float(raw_str)
                weighted_val = float(weighted_str)
            except ValueError:
                errors.append(
                    f"Scorecard numeric parse error for {expected_dim!r}: "
                    f"raw={raw_str!r}, weighted={weighted_str!r}"
                )
                continue
            if not (0.0 <= raw_val <= 5.0):
                errors.append(f"Scorecard raw score out of 0..5 range for {expected_dim!r}: {raw_val}")
            expected_weighted = raw_val * expected_weight
            if abs(weighted_val - expected_weighted) > 0.011:
                errors.append(
                    f"Scorecard weighted value mismatch for {expected_dim!r}: "
                    f"expected {expected_weighted:.3f} ({raw_val} * {expected_weight}), "
                    f"got {weighted_val:.3f}"
                )

    if total_row is not None:
        _, total_str = total_row
        if not total_str.startswith("[PENDING"):
            numeric_rows = []
            all_filled = True
            for expected_dim, expected_weight in SCORECARD_WEIGHTS.items():
                if expected_dim not in rows:
                    all_filled = False
                    break
                _, raw_str, _ = rows[expected_dim]
                if raw_str.startswith("[PENDING"):
                    all_filled = False
                    break
                try:
                    numeric_rows.append(float(raw_str) * expected_weight)
                except ValueError:
                    all_filled = False
                    break
            if all_filled:
                try:
                    reported_total = float(total_str)
                except ValueError:
                    errors.append(f"Scorecard total is not numeric: {total_str!r}")
                else:
                    expected_total = sum(numeric_rows)
                    if abs(reported_total - expected_total) > 0.02:
                        errors.append(
                            f"Scorecard total mismatch: expected {expected_total:.3f} / 5.00, "
                            f"got {reported_total:.3f}"
                        )
    return errors


def validate_markdown_report(
    report_path: Path,
    catalog_path: Path = DEFAULT_CATALOG,
    *,
    mode_override: Optional[str] = None,
    allow_pending: bool = False,
) -> List[str]:
    errors: List[str] = []
    text = report_path.read_text(encoding="utf-8")
    role_map = load_role_map(catalog_path)

    mode = mode_override
    if mode is None:
        mode_match = MODE_RE.search(text)
        if not mode_match:
            return ["Report missing '- **Mode:** MANUAL|AUTONOMOUS' metadata line."]
        mode = mode_match.group(1)

    matches = ROLE_HEADER_RE.findall(text)
    seen_ids: List[str] = []
    for rid, rname in matches:
        seen_ids.append(rid)
        expected_name = role_map.get(rid)
        if expected_name is None:
            errors.append(f"Unknown role ID in report: {rid}")
        elif rname.strip() != expected_name:
            errors.append(
                f"Role name mismatch for {rid}: expected {expected_name!r}, got {rname.strip()!r}"
            )

    expected_ids = [f"agent-{i:03d}" for i in range(1, 101)]
    if len(seen_ids) != len(set(seen_ids)):
        dupes = sorted({rid for rid in seen_ids if seen_ids.count(rid) > 1})
        errors.append(f"Duplicate role sections found: {dupes}")
    missing = sorted(set(expected_ids) - set(seen_ids))
    if missing:
        errors.append(f"Missing {len(missing)} role section(s): {missing[:10]}{'...' if len(missing) > 10 else ''}")

    exec_methods = EXEC_METHOD_RE.findall(text)
    if len(exec_methods) < 100:
        errors.append(
            f"Expected at least 100 valid 'Execution method:' lines, found {len(exec_methods)}."
        )

    if mode == "MANUAL":
        for heading in MANUAL_REQUIRED_HEADINGS:
            if heading not in text:
                errors.append(f"MANUAL report missing required heading: {heading!r}")
        if "User review decision:" not in text:
            errors.append("MANUAL report missing per-role user review decision controls.")
    elif mode == "AUTONOMOUS":
        for heading in AUTONOMOUS_REQUIRED_HEADINGS:
            if heading not in text:
                errors.append(f"AUTONOMOUS report missing required heading: {heading!r}")
        errors.extend(_validate_scorecard_table(text))
    else:
        errors.append(f"Unsupported mode: {mode!r}")

    if not allow_pending:
        if "[PENDING" in text:
            errors.append("Report contains unresolved '[PENDING' placeholders (use --allow-pending for templates).")
        if "PENDING_EXECUTION" in exec_methods:
            errors.append("Report contains 'PENDING_EXECUTION' role entries (use --allow-pending for templates).")

    return errors


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--report", type=Path, help="Path to Markdown report.")
    group.add_argument("--role-output", type=Path, help="Path to single role output JSON.")
    parser.add_argument("--mode", choices=["MANUAL", "AUTONOMOUS"], default=None)
    parser.add_argument("--allow-pending", action="store_true")
    parser.add_argument("--catalog", type=Path, default=DEFAULT_CATALOG)
    parser.add_argument("--role-schema", type=Path, default=DEFAULT_ROLE_SCHEMA)
    args = parser.parse_args()

    if args.role_output:
        errors = validate_role_output(args.role_output, args.role_schema, args.catalog)
        target = args.role_output
    else:
        errors = validate_markdown_report(
            args.report,
            args.catalog,
            mode_override=args.mode,
            allow_pending=args.allow_pending,
        )
        target = args.report

    if errors:
        print(f"VALIDATION FAILED for {target}:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print(f"OK: {target} passed validation.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
