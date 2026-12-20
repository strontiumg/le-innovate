"""Shared stdlib-only validation helpers for le-innovate.

No third-party dependencies are required. Works on Python 3.9+.
"""

from __future__ import annotations

import hashlib
import json
import math
import re
from pathlib import Path
from typing import Any, Dict, List, Optional, Tuple


# ponytail: intentionally implements the JSON Schema Draft 2020-12 subset used
# by le-innovate schemas (type, const, enum, pattern, min/maxLength,
# minimum/maximum, min/maxItems, uniqueItems, required, properties,
# additionalProperties, items, allOf, anyOf, oneOf, $defs/$ref).
# Upgrade path: delegate to `jsonschema.Draft202012Validator` if installed.


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(65536), b""):
            digest.update(chunk)
    return digest.hexdigest()


def load_json(path: Path) -> Any:
    with path.open("r", encoding="utf-8") as handle:
        return json.load(handle)


def _is_type(value: Any, expected: str) -> bool:
    if expected == "object":
        return isinstance(value, dict)
    if expected == "array":
        return isinstance(value, list)
    if expected == "string":
        return isinstance(value, str)
    if expected == "boolean":
        return isinstance(value, bool)
    if expected == "integer":
        return isinstance(value, int) and not isinstance(value, bool)
    if expected == "number":
        return (
            isinstance(value, (int, float))
            and not isinstance(value, bool)
            and math.isfinite(float(value))
        )
    if expected == "null":
        return value is None
    raise ValueError(f"Unsupported JSON Schema type: {expected!r}")


def _resolve_ref(root_schema: Dict[str, Any], ref: str) -> Dict[str, Any]:
    if not ref.startswith("#/"):
        raise ValueError(f"Only local JSON pointer $ref is supported, got: {ref!r}")
    node: Any = root_schema
    for part in ref[2:].split("/"):
        key = part.replace("~1", "/").replace("~0", "~")
        if not isinstance(node, dict) or key not in node:
            raise ValueError(f"Unresolvable $ref: {ref!r}")
        node = node[key]
    if not isinstance(node, dict):
        raise ValueError(f"$ref target is not a schema object: {ref!r}")
    return node


def validate_json_schema(
    instance: Any,
    schema: Dict[str, Any],
    *,
    root_schema: Optional[Dict[str, Any]] = None,
    path: str = "$",
) -> List[str]:
    """Validate `instance` against a JSON Schema subset; return error strings."""
    root = root_schema if root_schema is not None else schema
    errors: List[str] = []

    if "$ref" in schema:
        target = _resolve_ref(root, schema["$ref"])
        errors.extend(validate_json_schema(instance, target, root_schema=root, path=path))

    if "allOf" in schema:
        for idx, sub in enumerate(schema["allOf"]):
            errors.extend(
                validate_json_schema(instance, sub, root_schema=root, path=f"{path}[allOf:{idx}]")
            )

    if "anyOf" in schema:
        if not any(
            not validate_json_schema(instance, sub, root_schema=root, path=path)
            for sub in schema["anyOf"]
        ):
            errors.append(f"{path}: value did not match anyOf branches")

    if "oneOf" in schema:
        matches = sum(
            1
            for sub in schema["oneOf"]
            if not validate_json_schema(instance, sub, root_schema=root, path=path)
        )
        if matches != 1:
            errors.append(f"{path}: value matched {matches} oneOf branches (expected 1)")

    if "const" in schema:
        expected_const = schema["const"]
        if instance != expected_const or type(instance) is bool != (type(expected_const) is bool):
            errors.append(f"{path}: expected const {expected_const!r}, got {instance!r}")

    if "enum" in schema:
        if not any(
            instance == item and (isinstance(instance, bool) == isinstance(item, bool))
            for item in schema["enum"]
        ):
            errors.append(f"{path}: value {instance!r} not in enum {schema['enum']!r}")

    if "type" in schema:
        expected_types = schema["type"] if isinstance(schema["type"], list) else [schema["type"]]
        if not any(_is_type(instance, t) for t in expected_types):
            errors.append(f"{path}: expected type {expected_types}, got {type(instance).__name__}")
            return errors

    if isinstance(instance, str):
        if "minLength" in schema and len(instance) < schema["minLength"]:
            errors.append(f"{path}: length {len(instance)} < minLength {schema['minLength']}")
        if "maxLength" in schema and len(instance) > schema["maxLength"]:
            errors.append(f"{path}: length {len(instance)} > maxLength {schema['maxLength']}")
        if "pattern" in schema and re.search(schema["pattern"], instance) is None:
            errors.append(f"{path}: string {instance!r} does not match pattern {schema['pattern']!r}")

    if isinstance(instance, (int, float)) and not isinstance(instance, bool):
        if "minimum" in schema and instance < schema["minimum"]:
            errors.append(f"{path}: value {instance} < minimum {schema['minimum']}")
        if "maximum" in schema and instance > schema["maximum"]:
            errors.append(f"{path}: value {instance} > maximum {schema['maximum']}")

    if isinstance(instance, list):
        if "minItems" in schema and len(instance) < schema["minItems"]:
            errors.append(f"{path}: array length {len(instance)} < minItems {schema['minItems']}")
        if "maxItems" in schema and len(instance) > schema["maxItems"]:
            errors.append(f"{path}: array length {len(instance)} > maxItems {schema['maxItems']}")
        if schema.get("uniqueItems"):
            seen: List[str] = []
            for item in instance:
                encoded = json.dumps(item, sort_keys=True, ensure_ascii=False)
                if encoded in seen:
                    errors.append(f"{path}: duplicate array item {item!r}")
                    break
                seen.append(encoded)
        if "items" in schema and isinstance(schema["items"], dict):
            for idx, item in enumerate(instance):
                errors.extend(
                    validate_json_schema(
                        item, schema["items"], root_schema=root, path=f"{path}[{idx}]"
                    )
                )

    if isinstance(instance, dict):
        for req in schema.get("required", []):
            if req not in instance:
                errors.append(f"{path}: missing required property {req!r}")
        properties = schema.get("properties", {})
        additional = schema.get("additionalProperties", True)
        for key, value in instance.items():
            if key in properties:
                errors.extend(
                    validate_json_schema(
                        value, properties[key], root_schema=root, path=f"{path}.{key}"
                    )
                )
            elif additional is False:
                errors.append(f"{path}: unexpected additional property {key!r}")
            elif isinstance(additional, dict):
                errors.extend(
                    validate_json_schema(
                        value, additional, root_schema=root, path=f"{path}.{key}"
                    )
                )

    return errors


def parse_yaml_frontmatter(markdown_text: str) -> Tuple[Dict[str, str], List[str]]:
    """Parse simple YAML frontmatter (single-line values and `>-` / `|` blocks).

    Returns (fields, errors).
    """
    errors: List[str] = []
    if not markdown_text.startswith("---\n"):
        return {}, ["Missing opening YAML frontmatter delimiter '---' on line 1."]
    end_idx = markdown_text.find("\n---\n", 4)
    if end_idx == -1:
        return {}, ["Missing closing YAML frontmatter delimiter '---'."]
    block = markdown_text[4:end_idx]
    lines = block.splitlines()
    fields: Dict[str, str] = {}
    i = 0
    while i < len(lines):
        line = lines[i]
        if not line.strip() or line.lstrip().startswith("#"):
            i += 1
            continue
        match = re.match(r"^([A-Za-z0-9_-]+):\s*(.*)$", line)
        if not match:
            errors.append(f"Invalid YAML frontmatter line: {line!r}")
            i += 1
            continue
        key, raw_val = match.group(1), match.group(2).strip()
        if raw_val in {">", ">-", "|", "|-"}:
            folded: List[str] = []
            i += 1
            while i < len(lines) and (lines[i].startswith("  ") or not lines[i].strip()):
                folded.append(lines[i].strip())
                i += 1
            sep = " " if raw_val.startswith(">") else "\n"
            fields[key] = sep.join(part for part in folded if part).strip()
            continue
        if (raw_val.startswith('"') and raw_val.endswith('"')) or (
            raw_val.startswith("'") and raw_val.endswith("'")
        ):
            raw_val = raw_val[1:-1]
        fields[key] = raw_val
        i += 1
    return fields, errors
