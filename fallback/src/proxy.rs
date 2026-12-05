//! Main proxy logic - handles request forwarding and fallback

use anyhow::{Context, Result};
use axum::{
    body::Body,
    extract::{Request, State},
    http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Version},
    response::{IntoResponse, Response},
};
use bytes::Bytes;
use http_body_util::BodyExt;
use hyper::client::conn::http1::Builder as Http1Builder;
use hyper::upgrade::Upgraded;
use hyper_util::rt::TokioIo;
use reqwest::{Client, RequestBuilder};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tracing::{debug, info, warn, error, instrument};

use crate::config::Config;
use crate::models::{ModelEndpoint, ModelRegistry, TrackedModel};
use crate::retry::{RetryPolicy, calculate_delay, is_retryable_error, is_retryable_status};
use crate::health::HealthState;

/// Shared proxy state
#[derive(Clone)]
pub struct FallbackProxy {
    config: Config,
    primary_client: Client,
    fallback_client: Client,
    model_registry: Arc<ModelRegistry>,
    health_state: Arc<HealthState>,
    request_count: Arc<RwLock<u64>>,
    fallback_count: Arc<RwLock<u64>>,
    total_latency_ms: Arc<RwLock<u64>>,
}

impl FallbackProxy {
    /// Create a new fallback proxy
    pub async fn new(config: Config, health_state: Arc<HealthState>) -> Result<Self> {
        // Primary client (Alysha's proxy)
        let primary_client = Client::builder()
            .timeout(config.request_timeout)
            .connect_timeout(Duration::from_secs(10))
            .pool_max_idle_per_host(10)
            .build()?;

        // Fallback client (Gemini/Groq/OpenRouter at 127.0.0.1:8082)
        let fallback_client = Client::builder()
            .timeout(config.request_timeout)
            .connect_timeout(Duration::from_secs(10))
            .pool_max_idle_per_host(10)
            .build()?;

        // Initialize model registry
        let model_registry = Arc::new(ModelRegistry::new(
            config.model_selection.model_endpoints.clone(),
            &config.model_selection.strategy,
            config.model_selection.health_check_interval,
            config.model_selection.sticky_model,
        ));

        // Start background health checks
        model_registry.clone().start_health_checks(
            fallback_client.clone(),
            config.fallback_url.clone(),
        );

        Ok(Self {
            config,
            primary_client,
            fallback_client,
            model_registry,
            health_state,
            request_count: Arc::new(RwLock::new(0)),
            fallback_count: Arc::new(RwLock::new(0)),
            total_latency_ms: Arc::new(RwLock::new(0)),
        })
    }

    /// Handle incoming request - main entry point
    #[instrument(skip(self, req), fields(request_id = %uuid::Uuid::new_v4()))]
    pub async fn handle(&self, req: Request<Body>) -> Response {
        let request_id = uuid::Uuid::new_v4().to_string();
        let start = Instant::now();
        let method = req.method().clone();
        let path = req.uri().path().to_string();
        let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
        let full_path = format!("{}{}", path, query);
        let headers = req.headers().clone();

        // Increment request counter
        *self.request_count.write().await += 1;
        self.health_state.record_request().await;

        // Extract body
        let body_bytes = match Self::extract_body(req).await {
            Ok(b) => b,
            Err(e) => {
                error!("Failed to extract request body: {}", e);
                self.health_state.record_failure(format!("Failed to read request body: {}", e)).await;
                return Self::error_response(StatusCode::BAD_REQUEST, "Failed to read request body");
            }
        };

        // Try primary proxy first
        let primary_result = self.forward_to_primary(&method, &full_path, &headers, &body_bytes, &request_id).await;

        match primary_result {
            Ok(response) => {
                let status = response.status();
                let latency = start.elapsed().as_millis() as u64;
                *self.total_latency_ms.write().await += latency;

                if self.config.should_retry(status.as_u16()) {
                    warn!("Primary proxy returned retryable status {} for {}, trying fallback...", status, request_id);
                    self.handle_fallback(&method, &full_path, &headers, &body_bytes, &request_id, start).await
                } else {
                    self.health_state.record_success().await;
                    debug!("Primary proxy succeeded with status {} for {}", status, request_id);
                    response
                }
            }
            Err(e) => {
                warn!("Primary proxy error for {}: {}. Trying fallback...", request_id, e);
                self.health_state.record_failure(e.to_string()).await;
                self.handle_fallback(&method, &full_path, &headers, &body_bytes, &request_id, start).await
            }
        }
    }

    /// Forward request to primary proxy (Alysha's)
    async fn forward_to_primary(
        &self,
        method: &Method,
        path: &str,
        headers: &HeaderMap,
        body: &Bytes,
        request_id: &str,
    ) -> Result<Response> {
        let url = format!("{}{}", self.config.primary_proxy_url, path);

        let mut req_builder = self.primary_client
            .request(method.clone(), &url)
            .body(body.clone())
            .header("X-Request-ID", request_id);

        // Copy relevant headers from incoming request
        Self::copy_headers(&mut req_builder, headers);

        let response = req_builder.send().await?;
        Self::convert_response(response).await
    }

    /// Handle fallback to alternative models
    async fn handle_fallback(
        &self,
        method: &Method,
        path: &str,
        headers: &HeaderMap,
        body: &Bytes,
        request_id: &str,
        start: Instant,
    ) -> Response {
        *self.fallback_count.write().await += 1;
        self.health_state.record_fallback().await;

        let retry_policy = RetryPolicy {
            max_attempts: self.config.retry.max_fallback_attempts,
            base_delay: self.config.retry.base_delay,
            max_delay: self.config.retry.max_delay,
            jitter: self.config.retry.jitter,
            retryable_status_codes: self.config.retry.retry_status_codes.clone(),
            retry_network_errors: self.config.retry.retry_network_errors,
        };

        // Try each fallback model
        for attempt in 1..=retry_policy.max_attempts {
            let model = self.model_registry.select_model(request_id);

            let Some(model) = model else {
                error!("No healthy fallback models available for {}", request_id);
                return Self::error_response(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "All fallback models unavailable"
                );
            };

            debug!("Fallback attempt {}/{} for {} using model {}", attempt, retry_policy.max_attempts, request_id, model.name);

            let fallback_start = Instant::now();
            let result = self.forward_to_fallback(&model, method, path, headers, body, request_id).await;
            let fallback_latency = fallback_start.elapsed().as_millis() as f64;

            match result {
                Ok(response) => {
                    let status = response.status();

                    if status.is_success() {
                        self.model_registry.record_success(&model.name, fallback_latency);
                        self.health_state.record_fallback_success().await;
                        let total_latency = start.elapsed().as_millis() as u64;
                        *self.total_latency_ms.write().await += total_latency;
                        info!("Fallback succeeded for {} using {} (attempt {}, {:.0}ms)", request_id, model.name, attempt, fallback_latency);
                        return response;
                    } else if retry_policy.max_attempts > 1 && is_retryable_status(&retry_policy, status.as_u16()) {
                        self.model_registry.record_failure(&model.name);
                        warn!("Fallback model {} returned retryable status {} for {} (attempt {})", model.name, status, request_id, attempt);
                    } else {
                        self.model_registry.record_failure(&model.name);
                        error!("Fallback model {} returned non-retryable status {} for {}", model.name, status, request_id);
                    }
                }
                Err(e) => {
                    self.model_registry.record_failure(&model.name);
                    warn!("Fallback model {} error for {} (attempt {}): {}", model.name, request_id, attempt, e);

                    if is_retryable_error(&retry_policy, &e) && attempt < retry_policy.max_attempts {
                        let delay = calculate_delay(&retry_policy, attempt);
                        debug!("Waiting {:.2}s before next fallback attempt", delay.as_secs_f64());
                        tokio::time::sleep(delay).await;
                        continue;
                    }
                }
            }

            // Wait before next attempt (except on last attempt)
            if attempt < retry_policy.max_attempts {
                let delay = calculate_delay(&retry_policy, attempt);
                tokio::time::sleep(delay).await;
            }
        }

        // All fallback attempts exhausted
        let total_latency = start.elapsed().as_millis() as u64;
        *self.total_latency_ms.write().await += total_latency;
        self.health_state.record_fallback_failure().await;
        error!("All fallback attempts exhausted for {}", request_id);

        Self::error_response(
            StatusCode::BAD_GATEWAY,
            "All fallback models failed"
        )
    }

    /// Forward request to a fallback model
    async fn forward_to_fallback(
        &self,
        model: &ModelEndpoint,
        method: &Method,
        path: &str,
        headers: &HeaderMap,
        body: &Bytes,
        request_id: &str,
    ) -> Result<Response> {
        let url = format!("{}{}", self.config.fallback_url, model.path);

        let mut req_builder = self.fallback_client
            .request(method.clone(), &url)
            .body(body.clone())
            .header("X-Request-ID", request_id)
            .header("X-Fallback-Model", &model.name);

        // Copy relevant headers from incoming request
        Self::copy_headers(&mut req_builder, headers);

        // Add model-specific headers if needed
        if model.name == "gemini" {
            // Gemini might need specific formatting
        } else if model.name == "groq" || model.name == "openrouter" {
            // OpenAI-compatible format
        }

        let response = req_builder.send().await?;
        Self::convert_response(response).await
    }

    /// Extract body from Axum request
    async fn extract_body(req: Request<Body>) -> Result<Bytes> {
        let body = req.into_body();
        let bytes = body.collect().await?.to_bytes();
        Ok(bytes)
    }

    /// Copy relevant headers from incoming request to outgoing request builder
    fn copy_headers(req_builder: &mut RequestBuilder, headers: &HeaderMap) {
        // Hop-by-hop headers that should not be forwarded
        const HOP_BY_HOP: &[&str] = &[
            "connection",
            "keep-alive",
            "proxy-authenticate",
            "proxy-authorization",
            "te",
            "trailers",
            "transfer-encoding",
            "upgrade",
            "host",  // Let the client set the correct host
        ];

        for (name, value) in headers {
            let name_str = name.as_str().to_lowercase();
            if !HOP_BY_HOP.contains(&name_str.as_str()) {
                req_builder = req_builder.header(name, value);
            }
        }
    }

    /// Convert reqwest response to Axum response
    async fn convert_response(response: reqwest::Response) -> Result<Response> {
        let status = response.status();
        let headers = response.headers().clone();
        let body_bytes = response.bytes().await?;

        let mut axum_response = Response::builder()
            .status(status)
            .version(Version::HTTP_11);

        // Copy headers (excluding hop-by-hop headers)
        for (name, value) in headers {
            if let Some(name) = name {
                let name_str = name.as_str().to_lowercase();
                if !matches!(name_str.as_str(),
                    "connection" | "keep-alive" | "proxy-authenticate" | "proxy-authorization" |
                    "te" | "trailers" | "transfer-encoding" | "upgrade"
                ) {
                    axum_response = axum_response.header(name, value);
                }
            }
        }

        let response = axum_response.body(Body::from(body_bytes))?;
        Ok(response)
    }

    /// Create an error response
    fn error_response(status: StatusCode, message: &str) -> Response {
        let body = serde_json::json!({
            "error": message,
            "code": status.as_u16()
        });

        Response::builder()
            .status(status)
            .header("Content-Type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    /// Get proxy statistics
    pub async fn stats(&self) -> ProxyStats {
        ProxyStats {
            total_requests: *self.request_count.read().await,
            fallback_requests: *self.fallback_count.read().await,
            avg_latency_ms: {
                let total = *self.total_latency_ms.read().await;
                let count = *self.request_count.read().await;
                if count > 0 { total as f64 / count as f64 } else { 0.0 }
            },
            model_health: self.model_registry.all_models().into_iter()
                .map(|m| (m.endpoint.name, m.health))
                .collect(),
        }
    }
}

/// Proxy statistics
#[derive(Debug, serde::Serialize)]
pub struct ProxyStats {
    pub total_requests: u64,
    pub fallback_requests: u64,
    pub avg_latency_ms: f64,
    pub model_health: HashMap<String, crate::models::ModelHealth>,
}

/// Axum handler wrapper
pub async fn handle_request(
    State((proxy, health_state)): State<(Arc<FallbackProxy>, Arc<HealthState>)>,
    req: Request<Body>,
) -> Response {
    proxy.handle(req).await
}