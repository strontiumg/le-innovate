//! Typed Jev (TypeSafe AI System One) decision-layer contract & deterministic fallback.
//!
//! Jev is strictly a fast typed controller/decision layer (`choice`, `score`, `noul`)
//! for classification, routing, scoring, triage, and confidence signals. It is NOT the
//! research or reasoning brain. Deterministic code always owns arithmetic, permissions,
//! safety rules, budget caps, and 100/100 completion gates.
//!
//! Note: Because this Rust crate has zero external dependencies (no bundled TLS stack),
//! live HTTPS calls to `https://api.typesafe.ai/v1/systemone` are executed via
//! `.agents/skills/le-innovate/scripts/jev_adapter.py` (which uses Python stdlib SSL),
//! while this module provides the typed Rust contract, secret redaction, response
//! validation, deterministic triage/routing, and workflow gate enforcement.

use std::collections::BTreeMap;
use std::env;
use std::fmt;

use crate::error::RuntimeError;

pub const DEFAULT_JEV_ENDPOINT: &str = "https://api.typesafe.ai/v1/systemone";
pub const DEFAULT_JEV_MODEL: &str = "jev-latest";

#[derive(Debug, Clone, PartialEq)]
pub enum JevQuestion {
    Choice {
        instructions: String,
        criteria: BTreeMap<String, String>,
    },
    Score {
        instructions: String,
        criteria: Vec<String>,
    },
    Noul {
        instructions: String,
    },
}

impl JevQuestion {
    pub fn validate(&self) -> Result<(), RuntimeError> {
        match self {
            Self::Choice {
                instructions,
                criteria,
            } => {
                if instructions.trim().is_empty() {
                    return Err(RuntimeError::Validation(
                        "Jev choice instructions must not be empty".to_string(),
                    ));
                }
                if criteria.is_empty() || criteria.len() > 255 {
                    return Err(RuntimeError::Validation(
                        "Jev choice criteria must contain 1..255 options".to_string(),
                    ));
                }
            }
            Self::Score {
                instructions,
                criteria,
            } => {
                if instructions.trim().is_empty() {
                    return Err(RuntimeError::Validation(
                        "Jev score instructions must not be empty".to_string(),
                    ));
                }
                if !(2..=10).contains(&criteria.len()) {
                    return Err(RuntimeError::Validation(
                        "Jev score criteria must contain 2..10 ordered levels".to_string(),
                    ));
                }
            }
            Self::Noul { instructions } => {
                if instructions.trim().is_empty() {
                    return Err(RuntimeError::Validation(
                        "Jev noul instructions must not be empty".to_string(),
                    ));
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum JevAnswer {
    Choice {
        choice: String,
        confidence: Option<f64>,
    },
    Score {
        score: f64,
        confidence: Option<f64>,
    },
    Noul {
        probability: f64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JevStatus {
    Ok,
    PendingIntegration,
    Error,
}

impl JevStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::PendingIntegration => "PENDING_INTEGRATION",
            Self::Error => "ERROR",
        }
    }
}

#[derive(Debug, Clone)]
pub struct JevJudgmentResponse {
    pub status: JevStatus,
    pub source: String,
    pub model: String,
    pub answers: BTreeMap<String, JevAnswer>,
    pub error: Option<String>,
}

pub trait JevClient: Sync {
    fn judge(&self, state: &str, questions: &BTreeMap<String, JevQuestion>) -> JevJudgmentResponse;
}

/// Configuration for optional TypeSafe AI Jev integration; redacts API key on Debug.
#[derive(Clone)]
pub struct TypeSafeJevConfig {
    api_key: String,
    pub endpoint: String,
    pub model: String,
}

impl TypeSafeJevConfig {
    pub fn from_env() -> Result<Option<Self>, RuntimeError> {
        match env::var("TYPESAFE_API_KEY") {
            Ok(key) if !key.trim().is_empty() => Ok(Some(Self::new(
                key,
                DEFAULT_JEV_ENDPOINT.to_string(),
                DEFAULT_JEV_MODEL.to_string(),
            )?)),
            _ => Ok(None),
        }
    }

    pub fn new(api_key: String, endpoint: String, model: String) -> Result<Self, RuntimeError> {
        if api_key.trim().is_empty() {
            return Err(RuntimeError::InvalidConfig(
                "TYPESAFE_API_KEY must not be empty".to_string(),
            ));
        }
        if !endpoint.starts_with("https://") {
            return Err(RuntimeError::InvalidConfig(
                "Jev endpoint must use HTTPS".to_string(),
            ));
        }
        Ok(Self {
            api_key: api_key.trim().to_string(),
            endpoint,
            model,
        })
    }

    pub fn has_api_key(&self) -> bool {
        !self.api_key.is_empty()
    }
}

impl fmt::Debug for TypeSafeJevConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TypeSafeJevConfig")
            .field("api_key", &"[REDACTED]")
            .field("endpoint", &self.endpoint)
            .field("model", &self.model)
            .finish()
    }
}

/// Safe offline default when no live Rust TLS client / key is active.
/// Never synthesizes fake Jev model judgments.
pub struct PendingJevClient;

impl JevClient for PendingJevClient {
    fn judge(
        &self,
        _state: &str,
        questions: &BTreeMap<String, JevQuestion>,
    ) -> JevJudgmentResponse {
        for (qid, question) in questions {
            if let Err(err) = question.validate() {
                return JevJudgmentResponse {
                    status: JevStatus::Error,
                    source: "deterministic_fallback".to_string(),
                    model: "none".to_string(),
                    answers: BTreeMap::new(),
                    error: Some(format!("{qid}: {err}")),
                };
            }
        }
        JevJudgmentResponse {
            status: JevStatus::PendingIntegration,
            source: "deterministic_fallback".to_string(),
            model: "none".to_string(),
            answers: BTreeMap::new(),
            error: Some(
                "Jev live HTTPS transport is not active in zero-dependency Rust core; use Python jev_adapter.py with TYPESAFE_API_KEY or add a TLS crate in Phase 3. No synthetic Jev judgments were generated."
                    .to_string(),
            ),
        }
    }
}

pub fn validate_jev_answers(
    answers: &BTreeMap<String, JevAnswer>,
    questions: &BTreeMap<String, JevQuestion>,
) -> Vec<String> {
    let mut errors = Vec::new();
    for (qid, question) in questions {
        let Some(answer) = answers.get(qid) else {
            errors.push(format!("missing Jev answer for '{qid}'"));
            continue;
        };
        match (question, answer) {
            (JevQuestion::Choice { criteria, .. }, JevAnswer::Choice { choice, confidence }) => {
                if !criteria.contains_key(choice) {
                    errors.push(format!("choice '{choice}' for '{qid}' not in criteria"));
                }
                if let Some(c) = confidence {
                    if !c.is_finite() || !(0.0..=1.0).contains(c) {
                        errors.push(format!("confidence {c} for '{qid}' out of [0, 1]"));
                    }
                }
            }
            (JevQuestion::Score { criteria, .. }, JevAnswer::Score { score, confidence }) => {
                let max = (criteria.len().saturating_sub(1)) as f64;
                if !score.is_finite() || *score < 0.0 || *score > max {
                    errors.push(format!("score {score} for '{qid}' out of [0, {max}]"));
                }
                if let Some(c) = confidence {
                    if !c.is_finite() || !(0.0..=1.0).contains(c) {
                        errors.push(format!("confidence {c} for '{qid}' out of [0, 1]"));
                    }
                }
            }
            (JevQuestion::Noul { .. }, JevAnswer::Noul { probability }) => {
                if !probability.is_finite() || !(0.0..=1.0).contains(probability) {
                    errors.push(format!(
                        "noul probability {probability} for '{qid}' out of [0, 1]"
                    ));
                }
            }
            _ => errors.push(format!("answer primitive type mismatch for '{qid}'")),
        }
    }
    errors
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateDecision {
    pub allow_final_synthesis: bool,
    pub reasons: Vec<String>,
    pub decided_by: &'static str,
}

/// Deterministic workflow gate that never delegates safety/accounting to an LLM or Jev.
pub fn evaluate_deterministic_gate(
    role_count_completed: usize,
    unresolved_critical_objections: usize,
    budget_remaining: f64,
) -> GateDecision {
    let mut reasons = Vec::new();
    if role_count_completed != 100 {
        reasons.push(format!("incomplete_roles:{role_count_completed}/100"));
    }
    if unresolved_critical_objections > 0 {
        reasons.push(format!(
            "unresolved_critical_objections:{unresolved_critical_objections}"
        ));
    }
    if !budget_remaining.is_finite() || budget_remaining < 0.0 {
        reasons.push(format!("budget_exceeded:{budget_remaining}"));
    }
    GateDecision {
        allow_final_synthesis: reasons.is_empty(),
        reasons,
        decided_by: "deterministic_code",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeterministicTriage {
    pub lane: &'static str,
    pub requires_primary_standards: bool,
    pub source: &'static str,
}

/// Transparent rule-based fallback routing (never claims to be a Jev model output).
pub fn deterministic_route_brief(brief: &str) -> DeterministicTriage {
    let lower = brief.to_lowercase();
    let requires_primary_standards = ["safety", "medical", "battery", "tls", "privacy", "water"]
        .iter()
        .any(|kw| lower.contains(kw));
    let lane = if [
        "cache",
        "database",
        "sql",
        "latency",
        "cluster",
        "distributed",
    ]
    .iter()
    .any(|kw| lower.contains(kw))
    {
        "systems_infrastructure"
    } else if ["battery", "thermal", "bridge", "titanium", "robot", "water"]
        .iter()
        .any(|kw| lower.contains(kw))
    {
        "hardware_and_physical_safety"
    } else if ["clinical", "hospital", "vaccine", "mRNA", "patient"]
        .iter()
        .any(|kw| lower.contains(&kw.to_lowercase()))
    {
        "biomedical_and_operations"
    } else {
        "general_interdisciplinary"
    };
    DeterministicTriage {
        lane,
        requires_primary_standards,
        source: "deterministic_fallback",
    }
}
