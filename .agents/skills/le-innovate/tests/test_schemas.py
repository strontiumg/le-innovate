"""Tests for JSON schemas and the stdlib schema validator."""

from __future__ import annotations

import copy
import sys
import unittest
from pathlib import Path

TESTS_DIR = Path(__file__).resolve().parent
SKILL_DIR = TESTS_DIR.parent
REPO_ROOT = SKILL_DIR.parent.parent.parent
SCRIPTS_DIR = SKILL_DIR / "scripts"
sys.path.insert(0, str(SCRIPTS_DIR))

from _validation import load_json, validate_json_schema  # noqa: E402


class TestSchemas(unittest.TestCase):
    def setUp(self) -> None:
        self.role_schema = load_json(SKILL_DIR / "references" / "role-output-schema.json")
        self.sample_role = load_json(REPO_ROOT / "examples" / "sample-role-output.json")

    def test_sample_role_output_valid(self) -> None:
        self.assertEqual(validate_json_schema(self.sample_role, self.role_schema), [])

    def test_rejects_agent_000_and_agent_101(self) -> None:
        for bad_id in ("agent-000", "agent-101", "role-001"):
            sample = copy.deepcopy(self.sample_role)
            sample["role_id"] = bad_id
            errors = validate_json_schema(sample, self.role_schema)
            self.assertTrue(errors, f"Expected error for {bad_id}")

    def test_rejects_missing_required_and_extra_field(self) -> None:
        sample = copy.deepcopy(self.sample_role)
        del sample["falsification_test"]
        sample["unexpected_key"] = True
        errors = validate_json_schema(sample, self.role_schema)
        self.assertTrue(any("falsification_test" in e for e in errors))
        self.assertTrue(any("unexpected_key" in e for e in errors))

    def test_rejects_out_of_range_confidence(self) -> None:
        sample = copy.deepcopy(self.sample_role)
        sample["confidence"]["score"] = 1.5
        errors = validate_json_schema(sample, self.role_schema)
        self.assertTrue(any("maximum" in e for e in errors))

    def test_rejects_invalid_execution_method(self) -> None:
        sample = copy.deepcopy(self.sample_role)
        sample["execution_method"] = "MAGIC_SWARM"
        errors = validate_json_schema(sample, self.role_schema)
        self.assertTrue(any("enum" in e for e in errors))

    def test_all_schema_files_parse_as_draft_2020_12(self) -> None:
        for name in (
            "agent-catalog.schema.json",
            "role-output-schema.json",
            "benchmark-case.schema.json",
        ):
            schema = load_json(SKILL_DIR / "references" / name)
            self.assertEqual(
                schema["$schema"], "https://json-schema.org/draft/2020-12/schema"
            )


if __name__ == "__main__":
    unittest.main()
