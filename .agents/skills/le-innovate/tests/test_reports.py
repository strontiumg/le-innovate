"""Tests for report scaffolding and validation (manual, autonomous, scorecard math)."""

from __future__ import annotations

import re
import sys
import tempfile
import unittest
from pathlib import Path

TESTS_DIR = Path(__file__).resolve().parent
SKILL_DIR = TESTS_DIR.parent
REPO_ROOT = SKILL_DIR.parent.parent.parent
SCRIPTS_DIR = SKILL_DIR / "scripts"
sys.path.insert(0, str(SCRIPTS_DIR))

from init_report import render_report  # noqa: E402
from validate_reports import validate_markdown_report, validate_role_output  # noqa: E402


class TestReports(unittest.TestCase):
    def test_sample_role_output_matches_catalog_name(self) -> None:
        sample = REPO_ROOT / "examples" / "sample-role-output.json"
        self.assertEqual(validate_role_output(sample), [])

    def test_sample_manual_report_example_valid_with_allow_pending(self) -> None:
        report = REPO_ROOT / "examples" / "sample-manual-report.md"
        self.assertEqual(validate_markdown_report(report, allow_pending=True), [])
        strict_errors = validate_markdown_report(report, allow_pending=False)
        self.assertTrue(any("[PENDING" in e for e in strict_errors))

    def test_initialized_autonomous_report_and_completed_scorecard(self) -> None:
        draft = render_report(
            mode="AUTONOMOUS",
            title="Synthetic Validation Fixture",
            run_id="test-auto-001",
            execution_method="SIMULATED_SEQUENTIAL",
            model_strategy="SINGLE_MODEL_UNCONFIGURED_MULTI_MODEL",
        )
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "auto.md"
            path.write_text(draft, encoding="utf-8")
            self.assertEqual(validate_markdown_report(path, allow_pending=True), [])

            # Fill scorecard with exact valid math and remove remaining [PENDING markers.
            completed = (
                draft.replace(
                    "| Problem fit | 25% | [PENDING] | [PENDING] | [PENDING] |",
                    "| Problem fit | 25% | 4.0 | 1.000 | Fits objective |",
                )
                .replace(
                    "| Evidence and reasoning | 30% | [PENDING] | [PENDING] | [PENDING] |",
                    "| Evidence and reasoning | 30% | 3.5 | 1.050 | Backed by primary docs |",
                )
                .replace(
                    "| Feasibility | 15% | [PENDING] | [PENDING] | [PENDING] |",
                    "| Feasibility | 15% | 4.0 | 0.600 | Uses existing stack |",
                )
                .replace(
                    "| User constraints | 15% | [PENDING] | [PENDING] | [PENDING] |",
                    "| User constraints | 15% | 4.5 | 0.675 | Fits budget |",
                )
                .replace(
                    "| Risk and reversibility | 10% | [PENDING] | [PENDING] | [PENDING] |",
                    "| Risk and reversibility | 10% | 3.0 | 0.300 | Rollback tested |",
                )
                .replace(
                    "| Novelty and useful differentiation | 5% | [PENDING] | [PENDING] | [PENDING] |",
                    "| Novelty and useful differentiation | 5% | 3.0 | 0.150 | Useful edge |",
                )
                .replace(
                    "| **Total** | **100%** | — | [PENDING] | Out of 5.000 |",
                    "| **Total** | **100%** | — | 3.775 | Out of 5.000 |",
                )
            )
            completed = re.sub(
                r"\[PENDING[^\]]*\]", "Completed synthetic fixture entry", completed
            )
            path.write_text(completed, encoding="utf-8")
            self.assertEqual(validate_markdown_report(path, allow_pending=False), [])

            # Tamper scorecard arithmetic -> must fail.
            bad_math = completed.replace("1.000 | Fits objective", "2.000 | Fits objective")
            path.write_text(bad_math, encoding="utf-8")
            errors = validate_markdown_report(path, allow_pending=False)
            self.assertTrue(any("weighted value mismatch" in e for e in errors))

    def test_rejects_missing_and_renamed_role(self) -> None:
        draft = render_report(
            mode="MANUAL",
            title="Tamper Check",
            run_id="test-manual-002",
            execution_method="SIMULATED_SEQUENTIAL",
            model_strategy="SINGLE_MODEL_UNCONFIGURED_MULTI_MODEL",
        )
        broken = draft.replace("### agent-001 — Nikola Tesla", "### agent-001 — Someone Else")
        broken = broken.replace("### agent-100 — Jonas Salk", "### Removed Role")
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "bad.md"
            path.write_text(broken, encoding="utf-8")
            errors = validate_markdown_report(path, allow_pending=True)
            self.assertTrue(any("Role name mismatch" in e for e in errors))
            self.assertTrue(any("Missing 1 role" in e for e in errors))

    def test_rejects_autonomous_without_final_synthesizer(self) -> None:
        draft = render_report(
            mode="AUTONOMOUS",
            title="No Synthesizer",
            run_id="test-auto-003",
            execution_method="SIMULATED_SEQUENTIAL",
            model_strategy="SINGLE_MODEL_UNCONFIGURED_MULTI_MODEL",
        )
        broken = draft.replace("## Stage I — Final Synthesizer", "## Summary")
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "nosynth.md"
            path.write_text(broken, encoding="utf-8")
            errors = validate_markdown_report(path, allow_pending=True)
            self.assertTrue(any("Stage I — Final Synthesizer" in e for e in errors))


if __name__ == "__main__":
    unittest.main()
