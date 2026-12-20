#!/usr/bin/env python3
"""Optional Jev structured decision adapter for le-innovate v2.

Jev (TypeSafe AI System One API) is strictly a typed decision/controller layer
for classification, routing, scoring, triage, and workflow gate evaluation.
It is NOT the research brain. Deterministic code always owns arithmetic,
permissions, safety rules, and budget limits.

API reference inspected via public documentation:
- Endpoint: POST https://api.typesafe.ai/v1/systemone
- Auth: Authorization: Bearer <TYPESAFE_API_KEY>
- Primitives: choice, score, noul

Live API calls are NOT executed unless TYPESAFE_API_KEY is explicitly set AND
the caller opts in via enable_live=True. When unconfigured, PendingJevAdapter
explicitly reports PENDING_INTEGRATION and falls back to deterministic rules.
"""

from __future__ import annotations

import json
import os
import time
import urllib.error
import urllib.request
from dataclasses import dataclass, field
from typing import Any, Dict, List, Mapping, Optional, Protocol

DEFAULT_JEV_ENDPOINT = "https://api.typesafe.ai/v1/systemone"
DEFAULT_JEV_MODEL = "jev-latest"
VALID_QUESTION_TYPES = {"choice", "score", "noul"}


@dataclass(frozen=True)
class JevQuestion:
    question_type: str
    instructions: str
    criteria: Any = None

    def to_payload(self) -> Dict[str, Any]:
        if self.question_type not in VALID_QUESTION_TYPES:
            raise ValueError(f"Unsupported Jev question type: {self.question_type!r}")
        if not self.instructions.strip():
            raise ValueError("Jev question instructions must be non-empty.")
        payload: Dict[str, Any] = {
            "type": self.question_type,
            "instructions": self.instructions,
        }
        if self.question_type == "choice":
            if not isinstance(self.criteria, Mapping) or not (1 <= len(self.criteria) <= 255):
                raise ValueError("Jev 'choice' requires a criteria mapping with 1..255 options.")
            payload["criteria"] = dict(self.criteria)
        elif self.question_type == "score":
            if not isinstance(self.criteria, list) or not (2 <= len(self.criteria) <= 10):
                raise ValueError("Jev 'score' requires a criteria list with 2..10 ordered levels.")
            payload["criteria"] = list(self.criteria)
        elif self.criteria is not None:
            payload["criteria"] = self.criteria
        return payload


@dataclass(frozen=True)
class JevJudgmentResponse:
    status: str  # "OK" | "PENDING_INTEGRATION" | "ERROR"
    source: str  # "typesafe_jev_live" | "deterministic_fallback"
    model: str
    answers: Dict[str, Dict[str, Any]]
    usage: Dict[str, Any] = field(default_factory=dict)
    error: Optional[str] = None


class JevClient(Protocol):
    def judge(
        self,
        state: Any,
        typed_questions: Mapping[str, JevQuestion],
    ) -> JevJudgmentResponse: ...


def validate_jev_answers(
    answers: Mapping[str, Any],
    typed_questions: Mapping[str, JevQuestion],
) -> List[str]:
    errors: List[str] = []
    for qid, question in typed_questions.items():
        if qid not in answers:
            errors.append(f"Missing Jev answer for question {qid!r}")
            continue
        ans = answers[qid]
        if not isinstance(ans, Mapping):
            errors.append(f"Jev answer for {qid!r} must be an object.")
            continue
        if ans.get("type") != question.question_type:
            errors.append(
                f"Jev answer type mismatch for {qid!r}: "
                f"expected {question.question_type!r}, got {ans.get('type')!r}"
            )
            continue
        if question.question_type == "choice":
            choice = ans.get("choice")
            if choice not in question.criteria:
                errors.append(f"Jev choice {choice!r} for {qid!r} not in allowed criteria.")
        elif question.question_type == "score":
            score = ans.get("score")
            if not isinstance(score, (int, float)) or isinstance(score, bool):
                errors.append(f"Jev score for {qid!r} must be numeric.")
            elif not (0.0 <= float(score) <= float(len(question.criteria) - 1)):
                errors.append(f"Jev score {score} for {qid!r} out of criteria bounds.")
        elif question.question_type == "noul":
            prob = ans.get("noul")
            if not isinstance(prob, (int, float)) or isinstance(prob, bool):
                errors.append(f"Jev noul value for {qid!r} must be numeric in [0, 1].")
            elif not (0.0 <= float(prob) <= 1.0):
                errors.append(f"Jev noul probability {prob} for {qid!r} out of [0, 1].")
    return errors


def evaluate_deterministic_gate(
    *,
    role_count_completed: int,
    unresolved_critical_objections: int,
    budget_remaining: float,
) -> Dict[str, Any]:
    """Deterministic workflow gate that never depends on external AI APIs."""
    reasons: List[str] = []
    if role_count_completed != 100:
        reasons.append(f"incomplete_roles:{role_count_completed}/100")
    if unresolved_critical_objections > 0:
        reasons.append(f"unresolved_critical_objections:{unresolved_critical_objections}")
    if budget_remaining < 0:
        reasons.append(f"budget_exceeded:{budget_remaining}")
    return {
        "allow_final_synthesis": len(reasons) == 0,
        "reasons": reasons,
        "decided_by": "deterministic_code",
    }


class PendingJevAdapter:
    """Safe default adapter when Jev API credentials or live access are absent."""

    def judge(
        self,
        state: Any,
        typed_questions: Mapping[str, JevQuestion],
    ) -> JevJudgmentResponse:
        # Validate question contracts eagerly even while offline.
        for question in typed_questions.values():
            question.to_payload()
        return JevJudgmentResponse(
            status="PENDING_INTEGRATION",
            source="deterministic_fallback",
            model="none",
            answers={},
            error=(
                "Jev live integration is pending (TYPESAFE_API_KEY not configured "
                "or enable_live=False). No synthetic Jev judgments were generated."
            ),
        )


class TypeSafeJevClient:
    """Opt-in HTTP adapter for TypeSafe AI Jev API (untested live in this repo).

    Never logs or embeds API keys. Uses bounded retries and explicit timeouts.
    """

    def __init__(
        self,
        *,
        api_key: Optional[str] = None,
        endpoint: str = DEFAULT_JEV_ENDPOINT,
        model: str = DEFAULT_JEV_MODEL,
        timeout_seconds: float = 15.0,
        max_retries: int = 2,
    ) -> None:
        resolved_key = api_key if api_key is not None else os.environ.get("TYPESAFE_API_KEY", "")
        if not resolved_key.strip():
            raise ValueError("TYPESAFE_API_KEY is required for TypeSafeJevClient.")
        if not endpoint.startswith("https://"):
            raise ValueError("Jev endpoint must use HTTPS.")
        self._api_key = resolved_key.strip()
        self.endpoint = endpoint
        self.model = model
        self.timeout_seconds = timeout_seconds
        self.max_retries = max(0, max_retries)

    def judge(
        self,
        state: Any,
        typed_questions: Mapping[str, JevQuestion],
    ) -> JevJudgmentResponse:
        payload = {
            "model": self.model,
            "state": state,
            "questions": {qid: q.to_payload() for qid, q in typed_questions.items()},
        }
        body = json.dumps(payload).encode("utf-8")
        req = urllib.request.Request(
            self.endpoint,
            data=body,
            method="POST",
            headers={
                "Authorization": f"Bearer {self._api_key}",
                "Content-Type": "application/json",
            },
        )
        last_error = "unknown error"
        for attempt in range(self.max_retries + 1):
            try:
                with urllib.request.urlopen(req, timeout=self.timeout_seconds) as resp:
                    raw = resp.read().decode("utf-8")
                parsed = json.loads(raw)
                answers = parsed.get("answers", {})
                schema_errors = validate_jev_answers(answers, typed_questions)
                if schema_errors:
                    return JevJudgmentResponse(
                        status="ERROR",
                        source="typesafe_jev_live",
                        model=str(parsed.get("model", self.model)),
                        answers={},
                        error="; ".join(schema_errors),
                    )
                return JevJudgmentResponse(
                    status="OK",
                    source="typesafe_jev_live",
                    model=str(parsed.get("model", self.model)),
                    answers=dict(answers),
                    usage=dict(parsed.get("usage", {})),
                )
            except (urllib.error.HTTPError, urllib.error.URLError, TimeoutError, json.JSONDecodeError) as exc:
                # Never echo Authorization header or API key in errors.
                last_error = f"{type(exc).__name__}: {exc}".replace(self._api_key, "[REDACTED]")
                if attempt < self.max_retries:
                    time.sleep(min(2.0 ** attempt, 4.0))
        return JevJudgmentResponse(
            status="ERROR",
            source="typesafe_jev_live",
            model=self.model,
            answers={},
            error=last_error,
        )


def get_jev_client(*, enable_live: bool = False) -> JevClient:
    """Return live TypeSafeJevClient only when explicitly opted in and keyed."""
    if enable_live and os.environ.get("TYPESAFE_API_KEY", "").strip():
        return TypeSafeJevClient()
    return PendingJevAdapter()
