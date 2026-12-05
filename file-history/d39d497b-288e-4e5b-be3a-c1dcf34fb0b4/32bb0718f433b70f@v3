//! Configuration for the fallback proxy

use anyhow::Result;
use figment::{Figment, providers::{Env, Format, Toml}};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

/// Main configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    /// Address to listen on (e.g., "0.0.0.0:8083")
    #[serde(default = "default_listen_addr")]
    pub listen_addr: String,

    /// Primary proxy URL (Alysha's free Claude Code proxy)
    #[serde(default = "default_primary_proxy")]
    pub primary_proxy_url: String,

    /// Fallback endpoint URL (Gemini/Groq/OpenRouter at 127.0.0.1:8082)
    #[serde(default = "default_fallback_url")]
    pub fallback_url: String,

    /// Retry configuration
    #[serde(default)]
    pub retry: RetryConfig,

    /// Model selection strategy for fallbacks
    #[serde(default)]
    pub model_selection: ModelSelectionConfig,

    /// Request timeout
    #[serde(default = "default_request_timeout", with = "duration_secs")]
    pub request_timeout: Duration,

    /// Maximum request body size
    #[serde(default = "default_max_body_size")]
    pub max_body_size: usize,

    /// Enable request/response logging
    #[serde(default = "default_true")]
    pub log_requests: bool,
}

fn default_listen_addr() -> String { "0.0.0.0:8083".to_string() }
fn default_primary_proxy() -> String { "http://127.0.0.1:8080".to_string() }
fn default_fallback_url() -> String { "http://127.0.0.1:8082".to_string() }
fn default_request_timeout() -> Duration { Duration::from_secs(120) }
fn default_max_body_size() -> usize { 50 * 1024 * 1024 } // 50MB
fn default_true() -> bool { true }

mod duration_secs {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::time::Duration;

    pub fn serialize<S>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // Serialize as float seconds for fractional second support
        duration.as_secs_f64().serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Duration, D::Error>
    where
        D: Deserializer<'de>,
    {
        // Accept both integer and float seconds
        let secs = f64::deserialize(deserializer)?;
        Ok(Duration::from_secs_f64(secs))
    }
}

/// Retry behavior configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RetryConfig {
    /// HTTP status codes that trigger a fallback retry
    #[serde(default = "default_retry_codes")]
    pub retry_status_codes: Vec<u16>,

    /// Maximum number of fallback attempts per request
    #[serde(default = "default_max_attempts")]
    pub max_fallback_attempts: u32,

    /// Base delay between retries (exponential backoff)
    #[serde(default = "default_base_delay", with = "duration_secs")]
    pub base_delay: Duration,

    /// Maximum delay between retries
    #[serde(default = "default_max_delay", with = "duration_secs")]
    pub max_delay: Duration,

    /// Jitter factor (0.0 - 1.0) to add randomness to delays
    #[serde(default = "default_jitter")]
    pub jitter: f64,

    /// Whether to retry on network errors (timeouts, connection refused)
    #[serde(default = "default_true")]
    pub retry_network_errors: bool,
}

fn default_retry_codes() -> Vec<u16> {
    vec![429, 500, 502, 503, 504, 529]
}
fn default_max_attempts() -> u32 { 3 }
fn default_base_delay() -> Duration { Duration::from_millis(500) }
fn default_max_delay() -> Duration { Duration::from_secs(30) }
fn default_jitter() -> f64 { 0.1 }

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            retry_status_codes: default_retry_codes(),
            max_fallback_attempts: default_max_attempts(),
            base_delay: default_base_delay(),
            max_delay: default_max_delay(),
            jitter: default_jitter(),
            retry_network_errors: default_true(),
        }
    }
}

/// Model selection strategy for fallback attempts
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ModelSelectionConfig {
    /// Strategy: "round_robin", "priority", "random", "fastest"
    #[serde(default = "default_selection_strategy")]
    pub strategy: String,

    /// Ordered list of model endpoints to try (for priority strategy)
    /// Each entry: "model_name:endpoint_path"
    #[serde(default)]
    pub model_endpoints: Vec<String>,

    /// Whether to stick to the same model for retries of the same request
    #[serde(default = "default_true")]
    pub sticky_model: bool,

    /// Health check interval for fallback models
    #[serde(default = "default_health_interval", with = "duration_secs")]
    pub health_check_interval: Duration,
}

fn default_selection_strategy() -> String { "priority".to_string() }
fn default_health_interval() -> Duration { Duration::from_secs(60) }

impl Default for ModelSelectionConfig {
    fn default() -> Self {
        Self {
            strategy: default_selection_strategy(),
            model_endpoints: vec![
                "gemini:/v1/models/gemini-1.5-pro:generateContent".to_string(),
                "groq:/v1/chat/completions".to_string(),
                "openrouter:/v1/chat/completions".to_string(),
            ],
            sticky_model: default_true(),
            health_check_interval: default_health_interval(),
        }
    }
}

impl Config {
    /// Load configuration from file and environment
    pub fn load() -> Result<Self> {
        let config_path = std::env::var("FALLBACK_CONFIG")
            .unwrap_or_else(|_| "config.toml".to_string());
        let path = PathBuf::from(&config_path);

        let figment = Figment::new()
            .merge(Toml::file(path))
            .merge(Env::prefixed("FALLBACK_"));

        Ok(figment.extract()?)
    }

    /// Check if a status code should trigger a fallback retry
    pub fn should_retry(&self, status: u16) -> bool {
        self.retry.retry_status_codes.contains(&status)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.listen_addr, "0.0.0.0:8083");
        assert_eq!(config.primary_proxy_url, "http://127.0.0.1:8080");
        assert_eq!(config.fallback_url, "http://127.0.0.1:8082");
        assert!(config.should_retry(429));
        assert!(config.should_retry(500));
        assert!(config.should_retry(503));
        assert!(!config.should_retry(400));
        assert!(!config.should_retry(401));
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            listen_addr: default_listen_addr(),
            primary_proxy_url: default_primary_proxy(),
            fallback_url: default_fallback_url(),
            retry: RetryConfig::default(),
            model_selection: ModelSelectionConfig::default(),
            request_timeout: default_request_timeout(),
            max_body_size: default_max_body_size(),
            log_requests: default_true(),
        }
    }
}