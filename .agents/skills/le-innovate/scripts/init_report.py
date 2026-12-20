#!/usr/bin/env python3
"""Initialize a manual or autonomous le-innovate report with all 100 role IDs."""

from __future__ import annotations

import argparse
import sys
import uuid
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Dict, List

SCRIPT_DIR = Path(__file__).resolve().parent
SKILL_DIR = SCRIPT_DIR.parent
DEFAULT_CATALOG = SKILL_DIR / "references" / "agent-catalog.json"
DEFAULT_TEMPLATES = SKILL_DIR / "templates"

sys.path.insert(0, str(SCRIPT_DIR))
from _validation import load_json  # noqa: E402


def render_roles_block(roles: List[Dict[str, Any]], mode: str, execution_method: str) -> str:
    blocks: List[str] = []
    for role in roles:
        controls = ""
        if mode == "MANUAL":
            controls = (
                "\n- **User review decision:** `[ ] Accept` | `[ ] Reject` | "
                "`[ ] Review` | `[ ] Request further research`\n"
                "- **User notes:** [PENDING]\n"
            )
        block = (
            f"### {role['id']} — {role['role_name']}\n\n"
            f"- **Group:** {role['group']}\n"
            f"- **Execution method:** {execution_method}\n"
            f"- **Applicability:** [PENDING: HIGH | MEDIUM | LOW | NOT_APPLICABLE]\n"
            f"- **Applicability rationale:** [PENDING]\n"
            f"- **Relevant problem decomposition:** [PENDING]\n"
            f"- **Hypotheses and falsifiable predictions:** [PENDING]\n"
            f"- **Research questions:** [PENDING]\n"
            f"- **Sources and source dates:** [PENDING]\n"
            f"- **Documented analytical perspective:** {role['documented_source_basis']}\n"
            f"- **Core insight:** [PENDING]\n"
            f"- **Facts / Assumptions / Inferences:** [PENDING]\n"
            f"- **Proposed solutions and implementation steps:** [PENDING]\n"
            f"- **Benefits and trade-offs:** [PENDING]\n"
            f"- **Strongest counterargument:** [PENDING]\n"
            f"- **Failure modes:** [PENDING]\n"
            f"- **Falsification test:** [PENDING]\n"
            f"- **Validation results:** [PENDING]\n"
            f"- **Confidence and basis:** [PENDING: 0.00–1.00 and rationale]\n"
            f"- **Final role recommendation:** [PENDING]{controls}"
        )
        blocks.append(block)
    return "\n\n".join(blocks)


def render_report(
    *,
    mode: str,
    title: str,
    run_id: str,
    execution_method: str,
    model_strategy: str,
    catalog_path: Path = DEFAULT_CATALOG,
    templates_dir: Path = DEFAULT_TEMPLATES,
) -> str:
    catalog = load_json(catalog_path)
    roles = catalog["roles"]
    template_name = (
        "manual-report.template.md" if mode == "MANUAL" else "autonomous-report.template.md"
    )
    template = (templates_dir / template_name).read_text(encoding="utf-8")
    timestamp = datetime.now(timezone.utc).replace(microsecond=0).isoformat()
    roles_block = render_roles_block(roles, mode, execution_method)

    replacements = {
        "{{TITLE}}": title,
        "{{RUN_ID}}": run_id,
        "{{TIMESTAMP}}": timestamp,
        "{{MODE}}": mode,
        "{{EXECUTION_METHOD}}": execution_method,
        "{{MODEL_STRATEGY}}": model_strategy,
        "{{CATALOG_SHA256}}": catalog["source_sha256"],
        "{{ROLE_SECTIONS}}": roles_block,
    }
    output = template
    for key, val in replacements.items():
        output = output.replace(key, val)
    return output


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mode", choices=["MANUAL", "AUTONOMOUS"], default="MANUAL")
    parser.add_argument("--title", default="Untitled Problem")
    parser.add_argument("--run-id", default="")
    parser.add_argument(
        "--execution-method",
        choices=[
            "PENDING_EXECUTION",
            "SIMULATED_SEQUENTIAL",
            "NATIVE_INDEPENDENT_SUBAGENT",
            "EXTERNAL_MULTI_MODEL_WORKER",
        ],
        default="PENDING_EXECUTION",
    )
    parser.add_argument(
        "--model-strategy",
        default="SINGLE_MODEL_UNCONFIGURED_MULTI_MODEL",
    )
    parser.add_argument("--catalog", type=Path, default=DEFAULT_CATALOG)
    parser.add_argument("--templates", type=Path, default=DEFAULT_TEMPLATES)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()

    run_id = args.run_id or f"run-{datetime.now(timezone.utc).strftime('%Y%m%dT%H%M%SZ')}-{uuid.uuid4().hex[:8]}"
    rendered = render_report(
        mode=args.mode,
        title=args.title,
        run_id=run_id,
        execution_method=args.execution_method,
        model_strategy=args.model_strategy,
        catalog_path=args.catalog,
        templates_dir=args.templates,
    )
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(rendered, encoding="utf-8")
    print(f"Initialized {args.mode} report ({run_id}) with 100 role sections at {args.output}.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
