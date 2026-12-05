//! Retry logic with exponential backoff and jitter

use anyhow::Result;
use rand::Rng;
use std::time::Duration;
use tracing::{debug, warn};

/// Retry policy configuration
#[derive(Debug, Clone)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base_delay: Duration,
    pub max_delay: Duration,
    pub jitter: f64,
    pub retryable_status_codes: Vec<u16>,
    pub retry_network_errors: bool,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            base_delay: Duration::from_millis(500),
            max_delay: Duration::from_secs(30),
            jitter: 0.1,
            retryable_status_codes: vec![429, 500, 502, 503, 504, 529],
            retry_network_errors: true,
        }
    }
}

/// Calculate delay with exponential backoff and jitter
pub fn calculate_delay(policy: &RetryPolicy, attempt: u32) -> Duration {
    let exp_delay = policy.base_delay * 2_u32.pow(attempt.saturating_sub(1));
    let capped = exp_delay.min(policy.max_delay);

    // Add jitter: delay * (1 ± jitter)
    let jitter_factor = 1.0 + (rand::rng().random::<f64>() * 2.0 - 1.0) * policy.jitter;
    Duration::from_millis((capped.as_millis() as f64 * jitter_factor) as u64)
}

/// Check if an error is retryable
pub fn is_retryable_error(policy: &RetryPolicy, error: &anyhow::Error) -> bool {
    if !policy.retry_network_errors {
        return false;
    }

    // Check for network-related errors
    let error_str = error.to_string().to_lowercase();
    let network_keywords = [
        "connection refused",
        "connection reset",
        "connection timed out",
        "timeout",
        "dns",
        "resolve",
        "econnrefused",
        "etimedout",
        "econnreset",
        "enotconn",
        "ehostunreach",
        "enetunreach",
        "broken pipe",
        "unexpected eof",
    ];

    network_keywords.iter().any(|kw| error_str.contains(kw))
}

/// Check if a status code is retryable
pub fn is_retryable_status(policy: &RetryPolicy, status: u16) -> bool {
    policy.retryable_status_codes.contains(&status)
}

/// Execute a function with retry logic
pub async fn with_retry<F, Fut, T>(
    policy: &RetryPolicy,
    mut operation: F,
) -> Result<T>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<T>>,
{
    let mut last_error = None;

    for attempt in 1..=policy.max_attempts {
        debug!("Attempt {}/{}", attempt, policy.max_attempts);

        match operation().await {
            Ok(result) => {
                if attempt > 1 {
                    debug!("Succeeded on attempt {}", attempt);
                }
                return Ok(result);
            }
            Err(e) => {
                last_error = Some(e);

                // Check if we should retry
                let should_retry = if attempt < policy.max_attempts {
                    // We need to inspect the error to determine retryability
                    // This is a simplified check - in practice you'd check the actual response
                    true
                } else {
                    false
                };

                if !should_retry {
                    break;
                }

                let delay = calculate_delay(policy, attempt);
                warn!("Attempt {} failed: {}. Retrying in {:.2}s...", attempt, last_error.as_ref().unwrap(), delay.as_secs_f64());
                tokio::time::sleep(delay).await;
            }
        }
    }

    Err(last_error.unwrap_or_else(|| anyhow::anyhow!("Max retries exceeded")))
}

/// Execute with retry, checking response status codes
pub async fn with_retry_status<F, Fut, T, E>(
    policy: &RetryPolicy,
    mut operation: F,
    is_retryable_response: impl Fn(&T) -> bool,
) -> Result<T, E>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<T, E>>,
    E: std::fmt::Debug + std::error::Error + Send + Sync + 'static,
{
    let mut last_error = None;

    for attempt in 1..=policy.max_attempts {
        debug!("Attempt {}/{}", attempt, policy.max_attempts);

        match operation().await {
            Ok(result) => {
                if is_retryable_response(&result) && attempt < policy.max_attempts {
                    warn!("Response indicates retryable condition (attempt {}/{})", attempt, policy.max_attempts);
                    let delay = calculate_delay(policy, attempt);
                    tokio::time::sleep(delay).await;
                    continue;
                }
                if attempt > 1 {
                    debug!("Succeeded on attempt {}", attempt);
                }
                return Ok(result);
            }
            Err(e) => {
                last_error = Some(e);

                if attempt < policy.max_attempts && is_retryable_error(policy, &anyhow::Error::from(last_error.as_ref().unwrap())) {
                    let delay = calculate_delay(policy, attempt);
                    warn!("Attempt {} failed: {:?}. Retrying in {:.2}s...", attempt, last_error.as_ref().unwrap(), delay.as_secs_f64());
                    tokio::time::sleep(delay).await;
                    continue;
                }
                break;
            }
        }
    }

    Err(last_error.unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_calculate_delay() {
        let policy = RetryPolicy {
            max_attempts: 3,
            base_delay: Duration::from_millis(100),
            max_delay: Duration::from_secs(10),
            jitter: 0.0,
            retryable_status_codes: vec![],
            retry_network_errors: false,
        };

        // Attempt 1: base_delay * 2^0 = 100ms
        let d1 = calculate_delay(&policy, 1);
        assert!((d1.as_millis() as i64 - 100).abs() <= 10);

        // Attempt 2: base_delay * 2^1 = 200ms
        let d2 = calculate_delay(&policy, 2);
        assert!((d2.as_millis() as i64 - 200).abs() <= 20);

        // Attempt 3: base_delay * 2^2 = 400ms
        let d3 = calculate_delay(&policy, 3);
        assert!((d3.as_millis() as i64 - 400).abs() <= 40);
    }

    #[test]
    fn test_is_retryable_status() {
        let policy = RetryPolicy::default();
        assert!(is_retryable_status(&policy, 429));
        assert!(is_retryable_status(&policy, 500));
        assert!(is_retryable_status(&policy, 503));
        assert!(is_retryable_status(&policy, 529));
        assert!(!is_retryable_status(&policy, 400));
        assert!(!is_retryable_status(&policy, 401));
        assert!(!is_retryable_status(&policy, 404));
    }
}