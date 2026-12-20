//! Zero-dependency core Rust orchestration, Jev decision contract, and SIMD/NEON/AVX-512
//! vector scoring runtime for le-innovate v2.

pub mod audit;
pub mod catalog;
pub mod error;
pub mod jev;
pub mod json;
pub mod provider;
pub mod scheduler;
pub mod simd;

pub use catalog::{sha256_hex, RoleCatalog, RoleProfile, EXPECTED_ROLE_COUNT};
pub use error::RuntimeError;
pub use jev::{
    deterministic_route_brief, evaluate_deterministic_gate, validate_jev_answers,
    DeterministicTriage, GateDecision, JevAnswer, JevClient, JevJudgmentResponse, JevQuestion,
    JevStatus, PendingJevClient, TypeSafeJevConfig,
};
pub use provider::{
    ExecutionMethod, ModelProvider, ProviderRequest, ProviderResponse, SimulatedProvider,
};
pub use scheduler::{
    execute_catalog_run, inspect_persisted_run, validate_completion, CompletionReport, RoleOutcome,
    RoleStatus, RunConfig, RunResult, TaskGraph, TaskNode,
};
pub use simd::{
    active_backend, benchmark_dot_product, cosine_similarity_f32, cosine_similarity_scalar,
    dot_product_f32, dot_product_scalar, weighted_scorecard_batch, SimdBackend,
    SimdBenchmarkResult,
};
