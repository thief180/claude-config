//! Health checks and metrics

use axum::{Json, response::IntoResponse, extract::State};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tracing::info;

/// Shared health state
#[derive(Clone)]
pub struct HealthState {
    start_time: Instant,
    total_requests: Arc<RwLock<u64>>,
    successful_requests: Arc<RwLock<u64>>,
    failed_requests: Arc<RwLock<u64>>,
    fallback_attempts: Arc<RwLock<u64>>,
    fallback_successes: Arc<RwLock<u64>>,
    fallback_failures: Arc<RwLock<u64>>,
    last_error: Arc<RwLock<Option<String>>>,
}

impl HealthState {
    pub fn new() -> Self {
        Self {
            start_time: Instant::now(),
            total_requests: Arc::new(RwLock::new(0)),
            successful_requests: Arc::new(RwLock::new(0)),
            failed_requests: Arc::new(RwLock::new(0)),
            fallback_attempts: Arc::new(RwLock::new(0)),
            fallback_successes: Arc::new(RwLock::new(0)),
            fallback_failures: Arc::new(RwLock::new(0)),
            last_error: Arc::new(RwLock::new(None)),
        }
    }

    pub async fn record_request(&self) {
        *self.total_requests.write().await += 1;
    }

    pub async fn record_success(&self) {
        *self.successful_requests.write().await += 1;
    }

    pub async fn record_failure(&self, error: String) {
        *self.failed_requests.write().await += 1;
        *self.last_error.write().await = Some(error);
    }

    pub async fn record_fallback(&self) {
        *self.fallback_attempts.write().await += 1;
    }

    pub async fn record_fallback_success(&self) {
        *self.fallback_successes.write().await += 1;
    }

    pub async fn record_fallback_failure(&self) {
        *self.fallback_failures.write().await += 1;
    }

    pub async fn get_stats(&self) -> HealthStats {
        HealthStats {
            uptime_seconds: self.start_time.elapsed().as_secs(),
            total_requests: *self.total_requests.read().await,
            successful_requests: *self.successful_requests.read().await,
            failed_requests: *self.failed_requests.read().await,
            fallback_attempts: *self.fallback_attempts.read().await,
            fallback_successes: *self.fallback_successes.read().await,
            fallback_failures: *self.fallback_failures.read().await,
            success_rate: {
                let total = *self.total_requests.read().await;
                let success = *self.successful_requests.read().await;
                if total > 0 { success as f64 / total as f64 } else { 0.0 }
            },
            fallback_success_rate: {
                let attempts = *self.fallback_attempts.read().await;
                let successes = *self.fallback_successes.read().await;
                if attempts > 0 { successes as f64 / attempts as f64 } else { 0.0 }
            },
            last_error: self.last_error.read().await.clone(),
        }
    }
}

/// Health check response
#[derive(Debug, Serialize, Deserialize)]
pub struct HealthStats {
    pub uptime_seconds: u64,
    pub total_requests: u64,
    pub successful_requests: u64,
    pub failed_requests: u64,
    pub fallback_attempts: u64,
    pub fallback_successes: u64,
    pub fallback_failures: u64,
    pub success_rate: f64,
    pub fallback_success_rate: f64,
    pub last_error: Option<String>,
}

/// Health check endpoint
pub async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "claude-fallback-proxy",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

/// Readiness check endpoint
pub async fn readiness_check(
    State(health_state): State<Arc<HealthState>>,
) -> impl IntoResponse {
    let stats = health_state.get_stats().await;

    // Consider ready if we have some capacity (not overwhelmed)
    let is_ready = stats.success_rate > 0.0 || stats.total_requests < 100;

    if is_ready {
        (axum::http::StatusCode::OK, Json(serde_json::json!({
            "ready": true,
            "stats": stats
        })))
    } else {
        (axum::http::StatusCode::SERVICE_UNAVAILABLE, Json(serde_json::json!({
            "ready": false,
            "stats": stats
        })))
    }
}

/// Detailed stats endpoint
pub async fn stats_endpoint(
    State(health_state): State<Arc<HealthState>>,
) -> impl IntoResponse {
    let stats = health_state.get_stats().await;
    Json(stats)
}