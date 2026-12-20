"""Tests for the 100-role catalog and SKILL.md frontmatter."""

from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path

TESTS_DIR = Path(__file__).resolve().parent
SKILL_DIR = TESTS_DIR.parent
SCRIPTS_DIR = SKILL_DIR / "scripts"
sys.path.insert(0, str(SCRIPTS_DIR))

from _validation import load_json, parse_yaml_frontmatter, sha256_file  # noqa: E402
from build_catalog import build_catalog  # noqa: E402
from validate_catalog import validate_catalog  # noqa: E402


class TestCatalogAndSkill(unittest.TestCase):
    def test_skill_frontmatter_valid(self) -> None:
        skill_md = (SKILL_DIR / "SKILL.md").read_text(encoding="utf-8")
        fields, errors = parse_yaml_frontmatter(skill_md)
        self.assertEqual(errors, [])
        self.assertEqual(fields.get("name"), "le-innovate")
        self.assertTrue(len(fields.get("description", "")) >= 30)

    def test_catalog_validates_exact_100_roles(self) -> None:
        catalog_path = SKILL_DIR / "references" / "agent-catalog.json"
        schema_path = SKILL_DIR / "references" / "agent-catalog.schema.json"
        source_path = SKILL_DIR / "references" / "100_inventive_minds.md"

        errors = validate_catalog(catalog_path, schema_path, source_path)
        self.assertEqual(errors, [])

        catalog = load_json(catalog_path)
        self.assertEqual(catalog["role_count"], 100)
        ids = [r["id"] for r in catalog["roles"]]
        self.assertEqual(ids, [f"agent-{i:03d}" for i in range(1, 101)])
        self.assertEqual(catalog["roles"][0]["role_name"], "Nikola Tesla")
        self.assertEqual(catalog["roles"][99]["role_name"], "Jonas Salk")
        self.assertFalse(catalog["catalog_provenance"]["original_agent_catalog_found"])

    def test_catalog_matches_reproducible_build(self) -> None:
        source_path = SKILL_DIR / "references" / "100_inventive_minds.md"
        catalog_path = SKILL_DIR / "references" / "agent-catalog.json"
        rebuilt, checksum = build_catalog(source_path)
        self.assertEqual(checksum, sha256_file(source_path))
        self.assertEqual(
            catalog_path.read_text(encoding="utf-8"),
            json.dumps(rebuilt, indent=2, ensure_ascii=False) + "\n",
        )

    def test_catalog_validator_rejects_tampered_role_name(self) -> None:
        catalog_path = SKILL_DIR / "references" / "agent-catalog.json"
        schema_path = SKILL_DIR / "references" / "agent-catalog.schema.json"
        source_path = SKILL_DIR / "references" / "100_inventive_minds.md"
        data = load_json(catalog_path)
        data["roles"][0]["role_name"] = "Renamed Figure"

        with tempfile.TemporaryDirectory() as tmp:
            bad = Path(tmp) / "bad-catalog.json"
            bad.write_text(json.dumps(data), encoding="utf-8")
            errors = validate_catalog(bad, schema_path, source_path)
            self.assertTrue(any("role_name changed" in e for e in errors))

    def test_catalog_validator_rejects_bad_checksum(self) -> None:
        catalog_path = SKILL_DIR / "references" / "agent-catalog.json"
        schema_path = SKILL_DIR / "references" / "agent-catalog.schema.json"
        source_path = SKILL_DIR / "references" / "100_inventive_minds.md"
        data = load_json(catalog_path)
        data["source_sha256"] = "0" * 64

        with tempfile.TemporaryDirectory() as tmp:
            bad = Path(tmp) / "bad-sha.json"
            bad.write_text(json.dumps(data), encoding="utf-8")
            errors = validate_catalog(bad, schema_path, source_path)
            self.assertTrue(any("SHA-256 mismatch" in e for e in errors))


if __name__ == "__main__":
    unittest.main()
