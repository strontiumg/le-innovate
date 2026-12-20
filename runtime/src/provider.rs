//! ModelProvider abstraction and deterministic offline SimulatedProvider.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use crate::catalog::RoleProfile;
use crate::error::RuntimeError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionMethod {
    SimulatedSequential,
    NativeIndependentSubagent,
    ExternalMultiModelWorker,
}

impl ExecutionMethod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SimulatedSequential => "SIMULATED_SEQUENTIAL",
            Self::NativeIndependentSubagent => "NATIVE_INDEPENDENT_SUBAGENT",
            Self::ExternalMultiModelWorker => "EXTERNAL_MULTI_MODEL_WORKER",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProviderRequest {
    pub run_id: String,
    pub brief: String,
    pub role: RoleProfile,
    pub attempt: u32,
}

#[derive(Debug, Clone)]
pub struct ProviderMetadata {
    pub provider: String,
    pub model: String,
    pub verified_identity: bool,
    pub execution_method: ExecutionMethod,
}

#[derive(Debug, Clone)]
pub struct ProviderResponse {
    pub role_id: String,
    pub role_name: String,
    pub summary: String,
    pub cost_units: f64,
    pub metadata: ProviderMetadata,
}

pub trait ModelProvider: Sync {
    fn generate(&self, request: &ProviderRequest) -> Result<ProviderResponse, RuntimeError>;
}

/// Offline provider for deterministic Phase 1 runtime verification.
/// Never claims live LLM reasoning or independent multi-agent execution.
pub struct SimulatedProvider {
    permanent_failures: HashSet<String>,
    transient_failures: Mutex<HashMap<String, u32>>,
    cost_per_call: f64,
}

impl SimulatedProvider {
    pub fn new(
        permanent_failures: HashSet<String>,
        transient_failures: HashMap<String, u32>,
        cost_per_call: f64,
    ) -> Self {
        Self {
            permanent_failures,
            transient_failures: Mutex::new(transient_failures),
            cost_per_call,
        }
    }
}

impl Default for SimulatedProvider {
    fn default() -> Self {
        Self::new(HashSet::new(), HashMap::new(), 1.0)
    }
}

impl ModelProvider for SimulatedProvider {
    fn generate(&self, request: &ProviderRequest) -> Result<ProviderResponse, RuntimeError> {
        let rid = &request.role.id;
        if self.permanent_failures.contains(rid) {
            return Err(RuntimeError::Provider {
                role_id: rid.clone(),
                message: "injected permanent failure".to_string(),
                retryable: false,
            });
        }
        {
            let mut guard = self
                .transient_failures
                .lock()
                .map_err(|_| RuntimeError::Provider {
                    role_id: rid.clone(),
                    message: "provider state lock poisoned".to_string(),
                    retryable: false,
                })?;
            if let Some(remaining) = guard.get_mut(rid) {
                if *remaining > 0 {
                    *remaining -= 1;
                    return Err(RuntimeError::Provider {
                        role_id: rid.clone(),
                        message: format!(
                            "injected transient failure on attempt {}",
                            request.attempt
                        ),
                        retryable: true,
                    });
                }
            }
        }

        let summary = format!(
            "[SIMULATED_SEQUENTIAL] Placeholder pass for {} ({}) grounded in: {}",
            request.role.id, request.role.role_name, request.role.documented_source_basis
        );
        Ok(ProviderResponse {
            role_id: request.role.id.clone(),
            role_name: request.role.role_name.clone(),
            summary,
            cost_units: self.cost_per_call,
            metadata: ProviderMetadata {
                provider: "simulated_local".to_string(),
                model: "deterministic_stub_v1".to_string(),
                verified_identity: false,
                execution_method: ExecutionMethod::SimulatedSequential,
            },
        })
    }
}
