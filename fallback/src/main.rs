//! Claude Fallback Proxy
//!
//! A proxy that sits between Claude Code and the primary proxy (Alysha's).
//! On retryable errors (429, 500, 502, 503, 504, 529), it automatically
//! retries the request via alternative models (Gemini, Groq, OpenRouter)
//! available at 127.0.0.1:8082.

mod config;
mod proxy;
mod retry;
mod models;
mod health;

use anyhow::Result;
use axum::{Router, routing::get};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::signal;
use tracing::{info, warn, error};

use config::Config;
use proxy::FallbackProxy;
use health::HealthState;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    // Load configuration
    let config = Config::load()?;
    info!("Starting Claude Fallback Proxy v{}", env!("CARGO_PKG_VERSION"));
    info!("Primary proxy: {}", config.primary_proxy_url);
    info!("Fallback endpoint: {}", config.fallback_url);
    info!("Listening on: {}", config.listen_addr);

    // Create shared state
    let health_state = Arc::new(HealthState::new());
    let proxy = Arc::new(FallbackProxy::new(config.clone(), health_state.clone()).await?);

    // Build HTTP router
    let app = Router::new()
        .route("/health", get(health::health_check))
        .route("/ready", get(health::readiness_check))
        .fallback(proxy::handle_request)
        .with_state((proxy, health_state));

    // Bind to address
    let addr: SocketAddr = config.listen_addr.parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    info!("Claude Fallback Proxy listening on http://{}", addr);

    // Run server with graceful shutdown
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    info!("Claude Fallback Proxy stopped gracefully");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c().await.expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => info!("Received Ctrl+C, shutting down..."),
        _ = terminate => info!("Received SIGTERM, shutting down..."),
    }
}