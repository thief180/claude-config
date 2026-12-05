//! Model endpoints and selection logic for fallback providers

use anyhow::Result;
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

/// Represents a fallback model endpoint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelEndpoint {
    pub name: String,
    pub path: String,
    pub supports_streaming: bool,
    pub max_tokens: Option<u32>,
    pub priority: u32, // Lower = higher priority
}

/// Health status of a model endpoint
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModelHealth {
    Healthy,
    Degraded,
    Unhealthy,
    Unknown,
}

/// Model endpoint with health tracking
#[derive(Debug, Clone)]
pub struct TrackedModel {
    pub endpoint: ModelEndpoint,
    pub health: ModelHealth,
    pub last_check: Option<Instant>,
    pub consecutive_failures: u32,
    pub consecutive_successes: u32,
    pub avg_latency_ms: f64,
}

/// Model selector trait for different strategies
pub trait ModelSelector: Send + Sync {
    fn select(&self, models: &[TrackedModel], request_id: &str) -> Option<ModelEndpoint>;
    fn name(&self) -> &str;
}

/// Round-robin selector
pub struct RoundRobinSelector {
    index: Arc<RwLock<usize>>,
}

impl RoundRobinSelector {
    pub fn new() -> Self {
        Self { index: Arc::new(RwLock::new(0)) }
    }
}

impl ModelSelector for RoundRobinSelector {
    fn select(&self, models: &[TrackedModel], _request_id: &str) -> Option<ModelEndpoint> {
        let healthy: Vec<_> = models.iter()
            .filter(|m| m.health == ModelHealth::Healthy)
            .collect();

        if healthy.is_empty() {
            return None;
        }

        let mut idx = self.index.blocking_write();
        let selected = healthy[*idx % healthy.len()].endpoint.clone();
        *idx = (*idx + 1) % healthy.len();
        Some(selected)
    }

    fn name(&self) -> &str { "round_robin" }
}

/// Priority-based selector (tries highest priority first)
pub struct PrioritySelector;

impl PrioritySelector {
    pub fn new() -> Self { Self }
}

impl ModelSelector for PrioritySelector {
    fn select(&self, models: &[TrackedModel], _request_id: &str) -> Option<ModelEndpoint> {
        let mut healthy: Vec<_> = models.iter()
            .filter(|m| m.health == ModelHealth::Healthy)
            .collect();

        if healthy.is_empty() {
            // Fall back to degraded if no healthy
            healthy = models.iter()
                .filter(|m| m.health == ModelHealth::Degraded)
                .collect();
        }

        if healthy.is_empty() {
            return None;
        }

        // Sort by priority (lower = higher priority), then by avg latency
        healthy.sort_by(|a, b| {
            a.endpoint.priority.cmp(&b.endpoint.priority)
                .then_with(|| a.avg_latency_ms.partial_cmp(&b.avg_latency_ms).unwrap_or(std::cmp::Ordering::Equal))
        });

        Some(healthy[0].endpoint.clone())
    }

    fn name(&self) -> &str { "priority" }
}

/// Random selector
pub struct RandomSelector;

impl RandomSelector {
    pub fn new() -> Self { Self }
}

impl ModelSelector for RandomSelector {
    fn select(&self, models: &[TrackedModel], _request_id: &str) -> Option<ModelEndpoint> {
        use rand::Rng;
        let healthy: Vec<_> = models.iter()
            .filter(|m| m.health == ModelHealth::Healthy)
            .collect();

        if healthy.is_empty() {
            return None;
        }

        let idx = rand::rng().random_range(0..healthy.len());
        Some(healthy[idx].endpoint.clone())
    }

    fn name(&self) -> &str { "random" }
}

/// Fastest selector (based on recent latency)
pub struct FastestSelector;

impl FastestSelector {
    pub fn new() -> Self { Self }
}

impl ModelSelector for FastestSelector {
    fn select(&self, models: &[TrackedModel], _request_id: &str) -> Option<ModelEndpoint> {
        let healthy: Vec<_> = models.iter()
            .filter(|m| m.health == ModelHealth::Healthy)
            .collect();

        if healthy.is_empty() {
            return None;
        }

        healthy.iter()
            .min_by(|a, b| a.avg_latency_ms.partial_cmp(&b.avg_latency_ms).unwrap_or(std::cmp::Ordering::Equal))
            .map(|m| m.endpoint.clone())
    }

    fn name(&self) -> &str { "fastest" }
}

/// Model registry with health tracking
pub struct ModelRegistry {
    models: Arc<DashMap<String, TrackedModel>>,
    selector: Arc<dyn ModelSelector>,
    health_check_interval: Duration,
}

impl ModelRegistry {
    /// Create a new model registry from configuration
    pub fn new(model_endpoints: Vec<String>, strategy: &str, health_check_interval: Duration, sticky: bool) -> Self {
        let models = Arc::new(DashMap::new());

        // Parse model endpoints from config strings
        for (priority, endpoint_str) in model_endpoints.iter().enumerate() {
            if let Some(endpoint) = parse_model_endpoint(endpoint_str, priority as u32) {
                models.insert(endpoint.name.clone(), TrackedModel {
                    endpoint,
                    health: ModelHealth::Unknown,
                    last_check: None,
                    consecutive_failures: 0,
                    consecutive_successes: 0,
                    avg_latency_ms: 0.0,
                });
            }
        }

        let selector: Arc<dyn ModelSelector> = match strategy {
            "round_robin" => Arc::new(RoundRobinSelector::new()),
            "priority" => Arc::new(PrioritySelector::new()),
            "random" => Arc::new(RandomSelector::new()),
            "fastest" => Arc::new(FastestSelector::new()),
            _ => Arc::new(PrioritySelector::new()),
        };

        Self {
            models,
            selector,
            health_check_interval,
        }
    }

    /// Get all tracked models
    pub fn all_models(&self) -> Vec<TrackedModel> {
        self.models.iter().map(|m| m.value().clone()).collect()
    }

    /// Get healthy models
    pub fn healthy_models(&self) -> Vec<TrackedModel> {
        self.models.iter()
            .filter(|m| m.health == ModelHealth::Healthy)
            .map(|m| m.value().clone())
            .collect()
    }

    /// Select a model for a request
    pub fn select_model(&self, request_id: &str) -> Option<ModelEndpoint> {
        let models = self.all_models();
        self.selector.select(&models, request_id)
    }

    /// Record a successful request
    pub fn record_success(&self, model_name: &str, latency_ms: f64) {
        if let Some(mut model) = self.models.get_mut(model_name) {
            model.consecutive_successes += 1;
            model.consecutive_failures = 0;

            // Update rolling average latency
            let alpha = 0.3;
            model.avg_latency_ms = alpha * latency_ms + (1.0 - alpha) * model.avg_latency_ms;

            if model.consecutive_successes >= 2 {
                model.health = ModelHealth::Healthy;
            } else if model.health == ModelHealth::Unhealthy {
                model.health = ModelHealth::Degraded;
            }
        }
    }

    /// Record a failed request
    pub fn record_failure(&self, model_name: &str) {
        if let Some(mut model) = self.models.get_mut(model_name) {
            model.consecutive_failures += 1;
            model.consecutive_successes = 0;

            if model.consecutive_failures >= 3 {
                model.health = ModelHealth::Unhealthy;
                warn!("Model {} marked as unhealthy after {} failures", model_name, model.consecutive_failures);
            } else if model.consecutive_failures >= 1 && model.health == ModelHealth::Healthy {
                model.health = ModelHealth::Degraded;
            }
        }
    }

    /// Perform health checks on all models
    pub async fn health_check_all(&self, client: &reqwest::Client, base_url: &str) {
        for mut model in self.models.iter_mut() {
            let url = format!("{}{}", base_url, model.endpoint.path);
            let start = Instant::now();

            let health = match client.get(&url).timeout(Duration::from_secs(5)).send().await {
                Ok(resp) if resp.status().is_success() => {
                    let latency = start.elapsed().as_millis() as f64;
                    model.avg_latency_ms = 0.3 * latency + 0.7 * model.avg_latency_ms;
                    ModelHealth::Healthy
                }
                Ok(resp) if resp.status().is_server_error() => ModelHealth::Degraded,
                _ => ModelHealth::Unhealthy,
            };

            let was_healthy = model.health == ModelHealth::Healthy;
            model.health = health;
            model.last_check = Some(Instant::now());

            if was_healthy && health != ModelHealth::Healthy {
                warn!("Model {} health changed: {:?} -> {:?}", model.endpoint.name, was_healthy, health);
            } else if !was_healthy && health == ModelHealth::Healthy {
                info!("Model {} recovered: {:?}", model.endpoint.name, health);
            }
        }
    }

    /// Start background health checking
    pub fn start_health_checks(self: Arc<Self>, client: reqwest::Client, base_url: String) {
        let interval = self.health_check_interval;
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(interval);
            loop {
                ticker.tick().await;
                self.health_check_all(&client, &base_url).await;
            }
        });
    }
}

/// Parse a model endpoint string like "gemini:/v1/models/gemini-1.5-pro:generateContent"
fn parse_model_endpoint(s: &str, priority: u32) -> Option<ModelEndpoint> {
    // Format: "name:/path" or "name:/path:extra"
    let parts: Vec<&str> = s.splitn(2, ':').collect();
    if parts.len() < 2 {
        return None;
    }

    let name = parts[0].to_string();
    let path = parts[1].to_string();

    // Determine capabilities based on name/path
    let (supports_streaming, max_tokens) = match name.as_str() {
        "gemini" => (true, Some(8192)),
        "groq" => (true, Some(32768)),
        "openrouter" => (true, Some(128000)),
        _ => (true, Some(4096)),
    };

    Some(ModelEndpoint {
        name,
        path,
        supports_streaming,
        max_tokens,
        priority,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_model_endpoint() {
        let endpoint = parse_model_endpoint("gemini:/v1/models/gemini-pro:generateContent", 0).unwrap();
        assert_eq!(endpoint.name, "gemini");
        assert_eq!(endpoint.path, "/v1/models/gemini-pro:generateContent");
        assert!(endpoint.supports_streaming);
        assert_eq!(endpoint.max_tokens, Some(8192));
    }

    #[test]
    fn test_priority_selector() {
        let selector = PrioritySelector::new();
        let models = vec![
            TrackedModel {
                endpoint: ModelEndpoint { name: "a".into(), path: "/a".into(), supports_streaming: true, max_tokens: None, priority: 10 },
                health: ModelHealth::Healthy,
                last_check: None,
                consecutive_failures: 0,
                consecutive_successes: 0,
                avg_latency_ms: 100.0,
            },
            TrackedModel {
                endpoint: ModelEndpoint { name: "b".into(), path: "/b".into(), supports_streaming: true, max_tokens: None, priority: 5 },
                health: ModelHealth::Healthy,
                last_check: None,
                consecutive_failures: 0,
                consecutive_successes: 0,
                avg_latency_ms: 50.0,
            },
        ];

        let selected = selector.select(&models, "test").unwrap();
        assert_eq!(selected.name, "b"); // Lower priority number = higher priority
    }
}