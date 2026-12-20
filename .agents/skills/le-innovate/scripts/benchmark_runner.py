#!/usr/bin/env python3
"""Evaluate le-innovate benchmark cases and run manifests without fabricating scores.

Unexecuted metrics are always reported as "NOT YET MEASURED".
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path
from typing import Any, Dict, List, Optional

SCRIPT_DIR = Path(__file__).resolve().parent
SKILL_DIR = SCRIPT_DIR.parent
REPO_ROOT = SKILL_DIR.parent.parent.parent
DEFAULT_CASES_DIR = REPO_ROOT / "benchmarks" / "cases"
DEFAULT_CASE_SCHEMA = SKILL_DIR / "references" / "benchmark-case.schema.json"

sys.path.insert(0, str(SCRIPT_DIR))
from _validation import load_json, validate_json_schema  # noqa: E402

ROLE_ID_RE = re.compile(r"^agent-(?:00[1-9]|0[1-9][0-9]|100)$")
NOT_MEASURED = "NOT YET MEASURED"

METRIC_KEYS = [
    "role_completion_rate",
    "research_question_coverage",
    "primary_source_ratio",
    "claim_citation_support",
    "contradiction_detection",
    "logical_validity_rubric",
    "counterargument_strength",
    "independent_verification_rate",
    "calibration_brier_score",
    "reproducibility",
    "cost_usd_per_run",
    "latency_p50_seconds",
    "latency_p95_seconds",
    "user_rated_usefulness",
]


def validate_benchmark_cases(
    cases_dir: Path = DEFAULT_CASES_DIR,
    schema_path: Path = DEFAULT_CASE_SCHEMA,
) -> List[str]:
    errors: List[str] = []
    if not cases_dir.exists():
        return [f"Benchmark cases directory not found: {cases_dir}"]
    schema = load_json(schema_path)
    case_files = sorted(cases_dir.glob("*.json"))
    if not case_files:
        return [f"No benchmark case JSON files found in {cases_dir}"]
    seen_ids = set()
    for case_file in case_files:
        data = load_json(case_file)
        file_errors = validate_json_schema(data, schema)
        for err in file_errors:
            errors.append(f"{case_file.name}: {err}")
        cid = data.get("case_id")
        if cid in seen_ids:
            errors.append(f"{case_file.name}: duplicate case_id {cid!r}")
        seen_ids.add(cid)
    return errors


def evaluate_run_manifest(
    case_data: Dict[str, Any],
    run_manifest: Optional[Dict[str, Any]] = None,
) -> Dict[str, Any]:
    """Compute strictly observed metrics from a run manifest; never invent values."""
    metrics: Dict[str, Any] = {key: NOT_MEASURED for key in METRIC_KEYS}
    if run_manifest is None:
        return {
            "case_id": case_data["case_id"],
            "status": "NOT_EXECUTED",
            "metrics": metrics,
            "failed_checks": [],
        }

    failed_checks: List[str] = []
    completed_ids = run_manifest.get("completed_role_ids")
    if isinstance(completed_ids, list):
        unique_valid = {
            rid
            for rid in completed_ids
            if isinstance(rid, str) and ROLE_ID_RE.match(rid) is not None
        }
        metrics["role_completion_rate"] = round(len(unique_valid) / 100.0, 4)
        if len(unique_valid) < 100:
            failed_checks.append(f"role_completion_incomplete:{len(unique_valid)}/100")

    claims = run_manifest.get("claims")
    if isinstance(claims, list) and claims:
        supported = sum(1 for c in claims if isinstance(c, dict) and bool(c.get("source_ids")))
        metrics["claim_citation_support"] = round(supported / len(claims), 4)

    sources = run_manifest.get("sources")
    primary_types = {
        "PRIMARY",
        "OFFICIAL_DOCS",
        "PEER_REVIEWED_PAPER",
        "STANDARD",
        "DATASET",
        "PATENT",
        "DIRECT_MEASUREMENT",
    }
    if isinstance(sources, list) and sources:
        primary_count = sum(
            1 for s in sources if isinstance(s, dict) and s.get("source_type") in primary_types
        )
        metrics["primary_source_ratio"] = round(primary_count / len(sources), 4)

    verifications = run_manifest.get("verifications")
    if isinstance(verifications, list) and verifications:
        independent = sum(
            1
            for v in verifications
            if isinstance(v, dict) and v.get("independent") is True and v.get("status") == "PASSED"
        )
        metrics["independent_verification_rate"] = round(independent / len(verifications), 4)

    questions = run_manifest.get("research_questions")
    if isinstance(questions, list) and questions:
        answered = sum(1 for q in questions if isinstance(q, dict) and bool(q.get("answered")))
        metrics["research_question_coverage"] = round(answered / len(questions), 4)

    telemetry = run_manifest.get("telemetry")
    if isinstance(telemetry, dict):
        if "cost_usd" in telemetry and isinstance(telemetry["cost_usd"], (int, float)):
            metrics["cost_usd_per_run"] = float(telemetry["cost_usd"])
        if "latency_p50_seconds" in telemetry and isinstance(telemetry["latency_p50_seconds"], (int, float)):
            metrics["latency_p50_seconds"] = float(telemetry["latency_p50_seconds"])
        if "latency_p95_seconds" in telemetry and isinstance(telemetry["latency_p95_seconds"], (int, float)):
            metrics["latency_p95_seconds"] = float(telemetry["latency_p95_seconds"])

    # Calibration / Brier score only when explicit probabilistic predictions + outcomes exist.
    prob_items = run_manifest.get("calibrated_predictions")
    if isinstance(prob_items, list) and prob_items:
        pairs = [
            (float(p["probability"]), float(p["outcome"]))
            for p in prob_items
            if isinstance(p, dict)
            and isinstance(p.get("probability"), (int, float))
            and p.get("outcome") in (0, 1, 0.0, 1.0)
        ]
        if pairs:
            brier = sum((prob - outcome) ** 2 for prob, outcome in pairs) / len(pairs)
            metrics["calibration_brier_score"] = round(brier, 6)

    for optional_key in (
        "contradiction_detection",
        "logical_validity_rubric",
        "counterargument_strength",
        "reproducibility",
        "user_rated_usefulness",
    ):
        if optional_key in run_manifest and isinstance(run_manifest[optional_key], (int, float)):
            metrics[optional_key] = float(run_manifest[optional_key])

    status = "FAILED" if failed_checks else "RECORDED"
    return {
        "case_id": case_data["case_id"],
        "status": status,
        "metrics": metrics,
        "failed_checks": failed_checks,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cases-dir", type=Path, default=DEFAULT_CASES_DIR)
    parser.add_argument("--schema", type=Path, default=DEFAULT_CASE_SCHEMA)
    parser.add_argument("--run-manifest", type=Path, default=None)
    parser.add_argument("--case-id", default=None)
    parser.add_argument("--validate-only", action="store_true")
    parser.add_argument("--output", type=Path, default=None)
    args = parser.parse_args()

    errors = validate_benchmark_cases(args.cases_dir, args.schema)
    if errors:
        print("BENCHMARK CASE VALIDATION FAILED:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    case_files = sorted(args.cases_dir.glob("*.json"))
    if args.validate_only:
        print(f"OK: {len(case_files)} benchmark case(s) validated in {args.cases_dir}.")
        return 0

    manifest_map: Dict[str, Dict[str, Any]] = {}
    if args.run_manifest:
        raw_manifest = load_json(args.run_manifest)
        for entry in raw_manifest.get("runs", []):
            if isinstance(entry, dict) and "case_id" in entry:
                manifest_map[entry["case_id"]] = entry

    results = []
    for case_file in case_files:
        case_data = load_json(case_file)
        if args.case_id and case_data["case_id"] != args.case_id:
            continue
        results.append(evaluate_run_manifest(case_data, manifest_map.get(case_data["case_id"])))

    summary = {
        "schema_version": "2.0.0",
        "cases_evaluated": len(results),
        "note": "Dimensions are reported separately; unexecuted metrics remain NOT YET MEASURED.",
        "results": results,
    }
    rendered = json.dumps(summary, indent=2) + "\n"
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(rendered, encoding="utf-8")
    else:
        print(rendered, end="")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
