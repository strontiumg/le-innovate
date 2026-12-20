#!/usr/bin/env python3
"""Validate agent-catalog.json integrity against schema and 100_inventive_minds.md."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path
from typing import List

SCRIPT_DIR = Path(__file__).resolve().parent
SKILL_DIR = SCRIPT_DIR.parent
DEFAULT_CATALOG = SKILL_DIR / "references" / "agent-catalog.json"
DEFAULT_SCHEMA = SKILL_DIR / "references" / "agent-catalog.schema.json"
DEFAULT_SOURCE = SKILL_DIR / "references" / "100_inventive_minds.md"

sys.path.insert(0, str(SCRIPT_DIR))
from _validation import load_json, sha256_file, validate_json_schema  # noqa: E402
from build_catalog import parse_source_entries  # noqa: E402


def validate_catalog(
    catalog_path: Path = DEFAULT_CATALOG,
    schema_path: Path = DEFAULT_SCHEMA,
    source_path: Path = DEFAULT_SOURCE,
) -> List[str]:
    errors: List[str] = []

    if not catalog_path.exists():
        return [f"Catalog file not found: {catalog_path}"]
    if not schema_path.exists():
        return [f"Schema file not found: {schema_path}"]
    if not source_path.exists():
        return [f"Source file not found: {source_path}"]

    catalog = load_json(catalog_path)
    schema = load_json(schema_path)
    errors.extend(validate_json_schema(catalog, schema))
    if errors:
        return errors

    actual_sha = sha256_file(source_path)
    if catalog["source_sha256"] != actual_sha:
        errors.append(
            f"Source SHA-256 mismatch: catalog has {catalog['source_sha256']}, "
            f"{source_path.name} has {actual_sha}"
        )

    roles = catalog["roles"]
    expected_ids = [f"agent-{i:03d}" for i in range(1, 101)]
    actual_ids = [r["id"] for r in roles]
    if len(set(actual_ids)) != 100:
        errors.append(f"Expected 100 unique role IDs, found {len(set(actual_ids))}")
    if actual_ids != expected_ids:
        missing = sorted(set(expected_ids) - set(actual_ids))
        extra = sorted(set(actual_ids) - set(expected_ids))
        if missing:
            errors.append(f"Missing role IDs: {missing}")
        if extra:
            errors.append(f"Unexpected role IDs: {extra}")
        if not missing and not extra:
            errors.append("Role IDs are not ordered strictly agent-001 through agent-100.")

    expected_orders = list(range(1, 101))
    actual_orders = [r["order"] for r in roles]
    if actual_orders != expected_orders:
        errors.append("Role 'order' values are not strictly 1..100.")

    source_entries = parse_source_entries(source_path)
    if len(source_entries) != 100:
        errors.append(
            f"Expected 100 entries in {source_path.name}, parsed {len(source_entries)}"
        )
        return errors

    for role, src in zip(roles, source_entries):
        rid = src["id"]
        if role["id"] != rid:
            errors.append(f"{rid}: id mismatch (got {role['id']!r})")
        if role["role_name"] != src["role_name"]:
            errors.append(
                f"{rid}: role_name changed from {src['role_name']!r} to {role['role_name']!r}"
            )
        if role["group"] != src["group"]:
            errors.append(f"{rid}: group changed from {src['group']!r} to {role['group']!r}")
        if role["documented_source_basis"] != src["documented_source_basis"]:
            errors.append(f"{rid}: documented_source_basis does not match {source_path.name}")
        if role["source_line"] != src["source_line"]:
            errors.append(
                f"{rid}: source_line mismatch (expected {src['source_line']}, "
                f"got {role['source_line']})"
            )

    return errors


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--catalog", type=Path, default=DEFAULT_CATALOG)
    parser.add_argument("--schema", type=Path, default=DEFAULT_SCHEMA)
    parser.add_argument("--source", type=Path, default=DEFAULT_SOURCE)
    args = parser.parse_args()

    errors = validate_catalog(args.catalog, args.schema, args.source)
    if errors:
        print("CATALOG VALIDATION FAILED:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print(f"OK: {args.catalog} passed schema, ordering, ID, and source-checksum checks (100/100).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
