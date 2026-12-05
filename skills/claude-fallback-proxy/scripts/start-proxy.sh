#!/bin/bash
# Claude Fallback Proxy Launcher (Linux/macOS)

set -euo pipefail

PROJECT_PATH="${PROJECT_PATH:-$HOME/projects/fallback}"
CONFIG="${CONFIG:-config.toml}"
RELEASE="${RELEASE:-true}"
BUILD="${BUILD:-true}"

echo "=== Claude Fallback Proxy Launcher ==="
echo "Project: $PROJECT_PATH"
echo "Config:  $CONFIG"

if [[ ! -d "$PROJECT_PATH" ]]; then
    echo "ERROR: Project not found at $PROJECT_PATH" >&2
    exit 1
fi

cd "$PROJECT_PATH"

if [[ "$BUILD" == "true" ]]; then
    echo "Building..."
    CARGO_ARGS=("build")
    [[ "$RELEASE" == "true" ]] && CARGO_ARGS+=("--release")

    if ! cargo "${CARGO_ARGS[@]}"; then
        echo "ERROR: Build failed" >&2
        exit 1
    fi
    echo "Build successful!"
fi

BINARY="target/${RELEASE:-release}/claude-fallback-proxy"
if [[ ! -f "$BINARY" ]]; then
    echo "ERROR: Binary not found at $BINARY. Run with BUILD=true first." >&2
    exit 1
fi

CONFIG_PATH="$PROJECT_PATH/$CONFIG"
[[ ! -f "$CONFIG_PATH" ]] && echo "WARNING: Config not found at $CONFIG_PATH, using defaults"

export FALLBACK_CONFIG="$CONFIG_PATH"
export RUST_LOG="${RUST_LOG:-info,claude_fallback_proxy=debug}"

echo ""
echo "Starting proxy..."
echo "Primary:  http://127.0.0.1:8080 (Alysha's)"
echo "Fallback: http://127.0.0.1:8082 (Gemini/Groq/OpenRouter)"
echo "Listening: http://127.0.0.1:8083"
echo "Health:    http://127.0.0.1:8083/health"
echo "Stats:     http://127.0.0.1:8083/stats"
echo ""
echo "Press Ctrl+C to stop"
echo "Configure Claude Code: export ANTHROPIC_BASE_URL=http://127.0.0.1:8083"
echo ""

exec "$BINARY"