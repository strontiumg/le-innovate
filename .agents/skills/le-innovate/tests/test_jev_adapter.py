"""Tests for optional Jev adapter interface and deterministic fallback gates."""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

TESTS_DIR = Path(__file__).resolve().parent
SCRIPTS_DIR = TESTS_DIR.parent / "scripts"
sys.path.insert(0, str(SCRIPTS_DIR))

from jev_adapter import (  # noqa: E402
    JevQuestion,
    PendingJevAdapter,
    TypeSafeJevClient,
    evaluate_deterministic_gate,
    get_jev_client,
    validate_jev_answers,
)


class TestJevAdapter(unittest.TestCase):
    def setUp(self) -> None:
        self.questions = {
            "route": JevQuestion(
                question_type="choice",
                instructions="Select research lane.",
                criteria={"systems": "Distributed/infra", "hardware": "Physical/safety"},
            ),
            "priority": JevQuestion(
                question_type="score",
                instructions="Rate decision urgency.",
                criteria=["Low", "Medium", "High"],
            ),
            "needs_primary_source": JevQuestion(
                question_type="noul",
                instructions="Does this claim require primary-source verification?",
            ),
        }

    def test_default_client_is_pending_offline(self) -> None:
        client = get_jev_client(enable_live=False)
        self.assertIsInstance(client, PendingJevAdapter)
        resp = client.judge("sample state", self.questions)
        self.assertEqual(resp.status, "PENDING_INTEGRATION")
        self.assertEqual(resp.source, "deterministic_fallback")
        self.assertEqual(resp.answers, {})

    def test_validate_jev_answers_accepts_valid_and_rejects_bad(self) -> None:
        valid = {
            "route": {"type": "choice", "choice": "systems"},
            "priority": {"type": "score", "score": 1.5},
            "needs_primary_source": {"type": "noul", "noul": 0.92},
        }
        self.assertEqual(validate_jev_answers(valid, self.questions), [])

        invalid = {
            "route": {"type": "choice", "choice": "unknown_lane"},
            "priority": {"type": "score", "score": 5.0},
            "needs_primary_source": {"type": "noul", "noul": 1.4},
        }
        errors = validate_jev_answers(invalid, self.questions)
        self.assertEqual(len(errors), 3)

    def test_deterministic_gate_enforces_rules(self) -> None:
        passed = evaluate_deterministic_gate(
            role_count_completed=100,
            unresolved_critical_objections=0,
            budget_remaining=10.0,
        )
        self.assertTrue(passed["allow_final_synthesis"])

        blocked = evaluate_deterministic_gate(
            role_count_completed=99,
            unresolved_critical_objections=1,
            budget_remaining=-1.0,
        )
        self.assertFalse(blocked["allow_final_synthesis"])
        self.assertEqual(len(blocked["reasons"]), 3)

    def test_live_client_requires_key_and_https(self) -> None:
        with self.assertRaises(ValueError):
            TypeSafeJevClient(api_key="", endpoint="https://api.typesafe.ai/v1/systemone")
        with self.assertRaises(ValueError):
            TypeSafeJevClient(api_key="dummy-nonsecret", endpoint="http://insecure.example.com")


if __name__ == "__main__":
    unittest.main()
