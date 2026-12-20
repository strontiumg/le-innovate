//! Multi-architecture SIMD vector scoring engine with runtime CPU dispatch.
//!
//! Backends:
//! - x86 / x86-64: runtime-dispatched AVX-512F -> AVX2 -> Scalar fallback
//! - aarch64 (Apple Silicon): ARM64 NEON -> Scalar fallback
//! - other architectures: portable Scalar
//!
//! Scope honesty: SIMD/AVX-512/NEON accelerates ONLY local numeric hot paths
//! (weighted scorecards, vector similarity, deduplication). Remote LLM latency
//! and reasoning quality are NOT improved by AVX-512.

use std::time::Instant;

use crate::error::RuntimeError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimdBackend {
    Avx512F,
    Avx2,
    Neon,
    Scalar,
}

impl SimdBackend {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Avx512F => "x86_64-avx512f",
            Self::Avx2 => "x86_64-avx2",
            Self::Neon => "aarch64-neon",
            Self::Scalar => "scalar",
        }
    }
}

/// Detect the highest verified SIMD backend available on the current CPU at runtime.
pub fn active_backend() -> SimdBackend {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        if std::is_x86_feature_detected!("avx512f") {
            return SimdBackend::Avx512F;
        }
        if std::is_x86_feature_detected!("avx2") {
            return SimdBackend::Avx2;
        }
        SimdBackend::Scalar
    }
    #[cfg(target_arch = "aarch64")]
    {
        if std::arch::is_aarch64_feature_detected!("neon") {
            return SimdBackend::Neon;
        }
        SimdBackend::Scalar
    }
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64")))]
    {
        SimdBackend::Scalar
    }
}

/// Portable scalar reference dot product (source of truth for parity checks).
pub fn dot_product_scalar(a: &[f32], b: &[f32]) -> Result<f32, RuntimeError> {
    if a.len() != b.len() {
        return Err(RuntimeError::Validation(format!(
            "vector length mismatch: {} vs {}",
            a.len(),
            b.len()
        )));
    }
    Ok(a.iter().zip(b.iter()).map(|(x, y)| x * y).sum())
}

/// Dispatched dot product selecting AVX-512F, AVX2, NEON, or scalar automatically.
pub fn dot_product_f32(a: &[f32], b: &[f32]) -> Result<f32, RuntimeError> {
    if a.len() != b.len() {
        return Err(RuntimeError::Validation(format!(
            "vector length mismatch: {} vs {}",
            a.len(),
            b.len()
        )));
    }
    match active_backend() {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        SimdBackend::Avx512F => {
            // SAFETY: `active_backend()` verified `avx512f` support via runtime CPU detection,
            // and `a.len() == b.len()` was validated immediately above.
            Ok(unsafe { dot_product_avx512f(a, b) })
        }
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        SimdBackend::Avx2 => {
            // SAFETY: `active_backend()` verified `avx2` support via runtime CPU detection,
            // and `a.len() == b.len()` was validated immediately above.
            Ok(unsafe { dot_product_avx2(a, b) })
        }
        #[cfg(target_arch = "aarch64")]
        SimdBackend::Neon => {
            // SAFETY: `active_backend()` verified `neon` support via runtime CPU detection,
            // and `a.len() == b.len()` was validated immediately above.
            Ok(unsafe { dot_product_neon(a, b) })
        }
        _ => dot_product_scalar(a, b),
    }
}

pub fn cosine_similarity_scalar(a: &[f32], b: &[f32]) -> Result<f32, RuntimeError> {
    let dot = dot_product_scalar(a, b)?;
    let na = dot_product_scalar(a, a)?;
    let nb = dot_product_scalar(b, b)?;
    if na == 0.0 || nb == 0.0 {
        return Ok(0.0);
    }
    Ok(dot / (na.sqrt() * nb.sqrt()))
}

pub fn cosine_similarity_f32(a: &[f32], b: &[f32]) -> Result<f32, RuntimeError> {
    let dot = dot_product_f32(a, b)?;
    let na = dot_product_f32(a, a)?;
    let nb = dot_product_f32(b, b)?;
    if na == 0.0 || nb == 0.0 {
        return Ok(0.0);
    }
    Ok(dot / (na.sqrt() * nb.sqrt()))
}

/// Compute weighted scores across `candidate_count` candidates of dimension `weights.len()`.
pub fn weighted_scorecard_batch(
    score_matrix: &[f32],
    weights: &[f32],
    candidate_count: usize,
) -> Result<Vec<f32>, RuntimeError> {
    let dims = weights.len();
    let expected = dims
        .checked_mul(candidate_count)
        .ok_or_else(|| RuntimeError::Validation("score matrix size overflow".to_string()))?;
    if score_matrix.len() != expected {
        return Err(RuntimeError::Validation(format!(
            "score matrix length mismatch: expected {expected} ({candidate_count}x{dims}), got {}",
            score_matrix.len()
        )));
    }
    if dims == 0 {
        return Ok(vec![0.0; candidate_count]);
    }
    let mut out = Vec::with_capacity(candidate_count);
    for row in score_matrix.chunks_exact(dims) {
        out.push(dot_product_f32(row, weights)?);
    }
    Ok(out)
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "avx512f")]
unsafe fn dot_product_avx512f(a: &[f32], b: &[f32]) -> f32 {
    #[cfg(target_arch = "x86")]
    use std::arch::x86::{
        _mm512_add_ps, _mm512_loadu_ps, _mm512_mul_ps, _mm512_setzero_ps, _mm512_storeu_ps,
    };
    #[cfg(target_arch = "x86_64")]
    use std::arch::x86_64::{
        _mm512_add_ps, _mm512_loadu_ps, _mm512_mul_ps, _mm512_setzero_ps, _mm512_storeu_ps,
    };

    let (a_chunks, a_tail) = a.as_chunks::<16>();
    let (b_chunks, b_tail) = b.as_chunks::<16>();
    let mut acc = _mm512_setzero_ps();
    for (ac, bc) in a_chunks.iter().zip(b_chunks.iter()) {
        // SAFETY: `ac` and `bc` are each guaranteed to hold exactly 16 contiguous `f32` values.
        let va = _mm512_loadu_ps(ac.as_ptr());
        let vb = _mm512_loadu_ps(bc.as_ptr());
        acc = _mm512_add_ps(acc, _mm512_mul_ps(va, vb));
    }
    let mut lanes = [0.0f32; 16];
    // SAFETY: `lanes` holds exactly 16 initialized `f32` elements.
    _mm512_storeu_ps(lanes.as_mut_ptr(), acc);
    let mut sum: f32 = lanes.iter().sum();
    for (&x, &y) in a_tail.iter().zip(b_tail.iter()) {
        sum += x * y;
    }
    sum
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn dot_product_avx2(a: &[f32], b: &[f32]) -> f32 {
    #[cfg(target_arch = "x86")]
    use std::arch::x86::{
        _mm256_add_ps, _mm256_loadu_ps, _mm256_mul_ps, _mm256_setzero_ps, _mm256_storeu_ps,
    };
    #[cfg(target_arch = "x86_64")]
    use std::arch::x86_64::{
        _mm256_add_ps, _mm256_loadu_ps, _mm256_mul_ps, _mm256_setzero_ps, _mm256_storeu_ps,
    };

    let (a_chunks, a_tail) = a.as_chunks::<8>();
    let (b_chunks, b_tail) = b.as_chunks::<8>();
    let mut acc = _mm256_setzero_ps();
    for (ac, bc) in a_chunks.iter().zip(b_chunks.iter()) {
        // SAFETY: `ac` and `bc` are each guaranteed to hold exactly 8 contiguous `f32` values.
        let va = _mm256_loadu_ps(ac.as_ptr());
        let vb = _mm256_loadu_ps(bc.as_ptr());
        acc = _mm256_add_ps(acc, _mm256_mul_ps(va, vb));
    }
    let mut lanes = [0.0f32; 8];
    // SAFETY: `lanes` holds exactly 8 initialized `f32` elements.
    _mm256_storeu_ps(lanes.as_mut_ptr(), acc);
    let mut sum: f32 = lanes.iter().sum();
    for (&x, &y) in a_tail.iter().zip(b_tail.iter()) {
        sum += x * y;
    }
    sum
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn dot_product_neon(a: &[f32], b: &[f32]) -> f32 {
    use std::arch::aarch64::{vaddvq_f32, vdupq_n_f32, vfmaq_f32, vld1q_f32};

    let (a_chunks, a_tail) = a.as_chunks::<4>();
    let (b_chunks, b_tail) = b.as_chunks::<4>();
    let mut acc = vdupq_n_f32(0.0);
    for (ac, bc) in a_chunks.iter().zip(b_chunks.iter()) {
        // SAFETY: `ac` and `bc` are each guaranteed to hold exactly 4 contiguous `f32` values.
        let va = vld1q_f32(ac.as_ptr());
        let vb = vld1q_f32(bc.as_ptr());
        acc = vfmaq_f32(acc, va, vb);
    }
    let mut sum = vaddvq_f32(acc);
    for (&x, &y) in a_tail.iter().zip(b_tail.iter()) {
        sum += x * y;
    }
    sum
}

#[derive(Debug, Clone)]
pub struct SimdBenchmarkResult {
    pub backend: SimdBackend,
    pub dim: usize,
    pub iterations: usize,
    pub scalar_ms: f64,
    pub simd_ms: f64,
    pub speedup: f64,
    pub max_abs_diff: f32,
}

/// Measure scalar vs active SIMD backend on deterministic synthetic vectors.
pub fn benchmark_dot_product(
    dim: usize,
    iterations: usize,
) -> Result<SimdBenchmarkResult, RuntimeError> {
    if dim == 0 || iterations == 0 {
        return Err(RuntimeError::InvalidConfig(
            "dim and iterations must be >= 1".to_string(),
        ));
    }
    let a: Vec<f32> = (0..dim)
        .map(|i| ((i % 97) as f32 - 48.0) * 0.03125)
        .collect();
    let b: Vec<f32> = (0..dim).map(|i| ((i % 89) as f32 - 44.0) * 0.025).collect();

    let scalar_ref = dot_product_scalar(&a, &b)?;
    let simd_ref = dot_product_f32(&a, &b)?;
    let max_abs_diff = (scalar_ref - simd_ref).abs();

    let t0 = Instant::now();
    let mut sink_scalar = 0.0f32;
    for _ in 0..iterations {
        sink_scalar += dot_product_scalar(std::hint::black_box(&a), std::hint::black_box(&b))?;
    }
    let scalar_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t1 = Instant::now();
    let mut sink_simd = 0.0f32;
    for _ in 0..iterations {
        sink_simd += dot_product_f32(std::hint::black_box(&a), std::hint::black_box(&b))?;
    }
    let simd_ms = t1.elapsed().as_secs_f64() * 1000.0;

    let _ = std::hint::black_box((sink_scalar, sink_simd));
    let speedup = if simd_ms > 0.0 {
        scalar_ms / simd_ms
    } else {
        0.0
    };

    Ok(SimdBenchmarkResult {
        backend: active_backend(),
        dim,
        iterations,
        scalar_ms,
        simd_ms,
        speedup,
        max_abs_diff,
    })
}
