#!/usr/bin/env python3
"""Build agent-catalog.json deterministically from 100_inventive_minds.md.

Preserves exact numbering (agent-001..agent-100), exact names, section titles,
line numbers, SHA-256 checksum, and verbatim documented source basis.
No historical facts are added beyond the source markdown file.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path
from typing import Dict, List, Tuple

SCRIPT_DIR = Path(__file__).resolve().parent
SKILL_DIR = SCRIPT_DIR.parent
DEFAULT_SOURCE = SKILL_DIR / "references" / "100_inventive_minds.md"
DEFAULT_OUTPUT = SKILL_DIR / "references" / "agent-catalog.json"

sys.path.insert(0, str(SCRIPT_DIR))
from _validation import sha256_file  # noqa: E402

GROUP_RE = re.compile(r"^##\s+(.+)$")
ENTRY_RE = re.compile(r"^(\d{1,3})\.\s+\*\*(.+?)\*\*\s+[—–-]\s+(.+)$")


def parse_source_entries(source_path: Path) -> List[Dict[str, object]]:
    """Parse all numbered entries from 100_inventive_minds.md verbatim."""
    lines = source_path.read_text(encoding="utf-8").splitlines()
    current_group = ""
    entries: List[Dict[str, object]] = []

    for line_no, raw_line in enumerate(lines, start=1):
        line = raw_line.strip()
        group_match = GROUP_RE.match(line)
        if group_match:
            heading = group_match.group(1).strip()
            if re.match(r"^\d+[–-]\d+\.", heading):
                current_group = heading
            continue
        entry_match = ENTRY_RE.match(line)
        if not entry_match:
            continue
        order = int(entry_match.group(1))
        name = entry_match.group(2).strip()
        basis = entry_match.group(3).strip()
        if not current_group:
            raise ValueError(f"Entry {order} ({name}) at line {line_no} precedes group heading.")
        first_clause = basis.split(";", 1)[0].rstrip(".")
        entries.append(
            {
                "id": f"agent-{order:03d}",
                "order": order,
                "role_name": name,
                "group": current_group,
                "archetype_disclaimer": (
                    f"Evidence-grounded analytical archetype inspired by documented work "
                    f"attributed to {name}; does not claim to reproduce a historical person's mind."
                ),
                "documented_source_basis": basis,
                "analytical_lens": (
                    f"Analyze the problem through the documented discipline ({current_group}) "
                    f"grounded in: {basis}"
                ),
                "signature_question": (
                    f"Using only principles consistent with '{first_clause}' "
                    f"(as documented for {name}), what mechanism, constraint, or assumption "
                    f"most strongly changes the outcome of this problem?"
                ),
                "lens_status": "DERIVED_FROM_SOURCE_BASIS_PENDING_ORIGINAL_CATALOG",
                "source_line": line_no,
            }
        )
    return entries


def build_catalog(source_path: Path) -> Tuple[Dict[str, object], str]:
    checksum = sha256_file(source_path)
    roles = parse_source_entries(source_path)
    expected_orders = list(range(1, 101))
    actual_orders = [int(r["order"]) for r in roles]
    if actual_orders != expected_orders:
        raise ValueError(
            f"Expected exact sequence 1..100 in {source_path}, found {len(actual_orders)} entries."
        )
    catalog: Dict[str, object] = {
        "schema_version": "2.0.0",
        "catalog_name": "le-innovate-100-analytical-roles",
        "role_count": 100,
        "source_file": source_path.name,
        "source_sha256": checksum,
        "catalog_provenance": {
            "mode": "DERIVED_FROM_100_INVENTIVE_MINDS_MD",
            "original_agent_catalog_found": False,
            "note": (
                "No pre-existing agent-catalog.json was found during workspace recovery. "
                "IDs (agent-001..agent-100), role_name, group, source_line, and "
                "documented_source_basis are preserved verbatim from 100_inventive_minds.md. "
                "analytical_lens and signature_question are mechanically derived strictly from "
                "each verbatim source basis without adding historical facts. Replace this file "
                "only if the original hand-authored agent-catalog.json is later provided."
            ),
        },
        "roles": roles,
    }
    return catalog, checksum


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, default=DEFAULT_SOURCE)
    parser.add_argument("--output", type=Path, default=DEFAULT_OUTPUT)
    parser.add_argument("--check", action="store_true", help="Fail if output differs.")
    args = parser.parse_args()

    catalog, checksum = build_catalog(args.source)
    rendered = json.dumps(catalog, indent=2, ensure_ascii=False) + "\n"

    if args.check:
        if not args.output.exists():
            print(f"ERROR: {args.output} does not exist.", file=sys.stderr)
            return 1
        existing = args.output.read_text(encoding="utf-8")
        if existing != rendered:
            print(f"ERROR: {args.output} is out of sync with {args.source}.", file=sys.stderr)
            return 1
        print(f"OK: {args.output} matches {args.source} (sha256={checksum}).")
        return 0

    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(rendered, encoding="utf-8")
    print(f"Wrote {args.output} with 100 roles (source sha256={checksum}).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
