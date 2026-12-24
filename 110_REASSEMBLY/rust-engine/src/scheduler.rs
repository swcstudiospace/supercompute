//! Backend selection for REASSEMBLY computations
//! Task orchestration lives in the `task-scheduler` crate.
//! Author: Oveshen Govender | SupercomputeR

use anyhow::Result;
use crate::backends::ComputeBackend;
use crate::types::SchedulingPolicy;

// Task orchestration API lives in the reassembly-task-scheduler crate;
// re-export it here so existing `crate::scheduler` callers keep working.
pub use reassembly_task_scheduler::*;

// ═══════════════════════════════════════════════════════════════
//                    ADAPTIVE SCHEDULER
// ═══════════════════════════════════════════════════════════════

/// Adaptive scheduler for backend selection
pub struct AdaptiveScheduler {
    policy: SchedulingPolicy,
}

impl AdaptiveScheduler {
    pub fn new(policy: SchedulingPolicy) -> Self {
        Self { policy }
    }
    
    /// Evaluate backend fitness for a computation
    pub async fn evaluate_backend(
        &self,
        backend: &dyn ComputeBackend,
        computation: &crate::Computation,
    ) -> Result<f64> {
        if !backend.is_available() {
            return Ok(0.0);
        }
        
        // Score based on policy
        let score = match self.policy {
            SchedulingPolicy::RoundRobin => 1.0,
            SchedulingPolicy::LeastLoaded => {
                // In production, would check actual load
                1.0
            }
            SchedulingPolicy::Fastest => {
                // Score based on backend type speed
                match backend.backend_type() {
                    crate::types::BackendType::Cuda => 10.0,
                    crate::types::BackendType::Rocm => 9.0,
                    crate::types::BackendType::Metal => 8.0,
                    crate::types::BackendType::Vulkan => 7.0,
                    crate::types::BackendType::OpenCL => 6.0,
                    crate::types::BackendType::Web3 => 5.0,
                    crate::types::BackendType::Cpu => 3.0,
                    crate::types::BackendType::Quantum => 15.0,
                }
            }
            SchedulingPolicy::Adaptive => {
                // Adaptive scoring based on computation characteristics
                self.adaptive_score(backend, computation)
            }
            SchedulingPolicy::CostOptimized => {
                // Score inversely proportional to cost
                match backend.backend_type() {
                    crate::types::BackendType::Cpu => 10.0,
                    crate::types::BackendType::Web3 => 1.0,
                    _ => 5.0,
                }
            }
        };
        
        Ok(score)
    }
    
    fn adaptive_score(&self, backend: &dyn ComputeBackend, computation: &crate::Computation) -> f64 {
        // Simple heuristic based on input size
        let size_mb = computation.input.len() as f64 / (1024.0 * 1024.0);
        
        if size_mb > 100.0 {
            // Large computations favor GPU
            match backend.backend_type() {
                crate::types::BackendType::Cuda | 
                crate::types::BackendType::Rocm |
                crate::types::BackendType::Metal => 10.0,
                _ => 3.0,
            }
        } else {
            // Small computations might be better on CPU
            match backend.backend_type() {
                crate::types::BackendType::Cpu => 8.0,
                _ => 5.0,
            }
        }
    }
}