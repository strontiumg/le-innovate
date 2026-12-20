"""Tests for benchmark case schemas and non-fabricated metric evaluation."""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

TESTS_DIR = Path(__file__).resolve().parent
SKILL_DIR = TESTS_DIR.parent
REPO_ROOT = SKILL_DIR.parent.parent.parent
SCRIPTS_DIR = SKILL_DIR / "scripts"
sys.path.insert(0, str(SCRIPTS_DIR))

from _validation import load_json  # noqa: E402
from benchmark_runner import (  # noqa: E402
    NOT_MEASURED,
    evaluate_run_manifest,
    validate_benchmark_cases,
)


class TestBenchmark(unittest.TestCase):
    def test_seed_benchmark_cases_valid(self) -> None:
        errors = validate_benchmark_cases(
            REPO_ROOT / "benchmarks" / "cases",
            SKILL_DIR / "references" / "benchmark-case.schema.json",
        )
        self.assertEqual(errors, [])

    def test_unexecuted_case_reports_not_yet_measured(self) -> None:
        case = load_json(REPO_ROOT / "benchmarks" / "cases" / "bench-001-distributed-cache.json")
        result = evaluate_run_manifest(case, None)
        self.assertEqual(result["status"], "NOT_EXECUTED")
        self.assertTrue(all(v == NOT_MEASURED for v in result["metrics"].values()))

    def test_synthetic_run_manifest_computes_exact_metrics(self) -> None:
        case = load_json(REPO_ROOT / "benchmarks" / "cases" / "bench-001-distributed-cache.json")
        manifest = {
            "case_id": case["case_id"],
            "completed_role_ids": [f"agent-{i:03d}" for i in range(1, 100)] + ["agent-000"],
            "sources": [
                {"source_type": "PEER_REVIEWED_PAPER"},
                {"source_type": "SECONDARY"},
            ],
            "claims": [
                {"source_ids": ["SRC-1"]},
                {"source_ids": []},
            ],
            "verifications": [
                {"independent": True, "status": "PASSED"},
                {"independent": False, "status": "PASSED"},
            ],
            "calibrated_predictions": [
                {"probability": 0.8, "outcome": 1},
                {"probability": 0.2, "outcome": 0},
            ],
            "telemetry": {
                "cost_usd": 1.25,
                "latency_p50_seconds": 12.5,
                "latency_p95_seconds": 28.0,
            },
        }
        result = evaluate_run_manifest(case, manifest)
        # agent-000 must NOT count toward valid role completion!
        self.assertEqual(result["status"], "FAILED")
        self.assertEqual(result["metrics"]["role_completion_rate"], 0.99)
        self.assertEqual(result["metrics"]["primary_source_ratio"], 0.5)
        self.assertEqual(result["metrics"]["claim_citation_support"], 0.5)
        self.assertEqual(result["metrics"]["independent_verification_rate"], 0.5)
        self.assertEqual(result["metrics"]["calibration_brier_score"], 0.04)
        self.assertEqual(result["metrics"]["cost_usd_per_run"], 1.25)
        self.assertEqual(result["metrics"]["user_rated_usefulness"], NOT_MEASURED)


if __name__ == "__main__":
    unittest.main()
