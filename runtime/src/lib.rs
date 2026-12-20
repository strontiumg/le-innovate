//! Phase 1 zero-dependency core Rust orchestration runtime for le-innovate v2.

pub mod audit;
pub mod catalog;
pub mod error;
pub mod json;
pub mod provider;
pub mod scheduler;

pub use catalog::{sha256_hex, RoleCatalog, RoleProfile, EXPECTED_ROLE_COUNT};
pub use error::RuntimeError;
pub use provider::{
    ExecutionMethod, ModelProvider, ProviderRequest, ProviderResponse, SimulatedProvider,
};
pub use scheduler::{
    execute_catalog_run, inspect_persisted_run, validate_completion, CompletionReport, RoleOutcome,
    RoleStatus, RunConfig, RunResult, TaskGraph, TaskNode,
};
