---
queue_entry_id: "2026-11-23_21-38-44_dc3b3c88"
created_at: 2026-11-23T21:38:44.857769+00:00
session_type: "auto_capture"
source_type: "webfetch"
topic: "Installation"
status: "pending_review"
priority: "medium"
url: "https://raw.githubusercontent.com/farhanic017/vision-tool/main/setup.py"
content_hash: "sha256:679c3b7e73f9115d"
content_length: 1677
auto_generated: true
---

# Installation

## Source

- **URL**: https://raw.githubusercontent.com/farhanic017/vision-tool/main/setup.py
- **Fetched**: 2026-11-23 21:38:44 UTC
- **Content Length**: 1,677 characters

## Fetch Context

**Prompt used**: Get the setup.py and config.json.example content for installation details and all supported providers

## Content Preview

```
Based on the provided `setup.py`, here's the installation and provider information:

## Installation
Run `python setup.py` for interactive first-time setup, or `python setup.py --add-key` to add keys later. Config is saved to `config.json` (gitignored, permissions locked to user).

## Supported Providers (17 total)
From `PROVIDER_LABELS` and `PROVIDER_CONFIG_KEYS`:

| Provider | Config Key | Key Format |
|----------|------------|------------|
| Google Gemini | `GEMINI_API_KEY` | `AIza...` |
| Op...
```

## Full Content

<details>
<summary>Click to expand full content (1,677 chars)</summary>

Based on the provided `setup.py`, here's the installation and provider information:

## Installation
Run `python setup.py` for interactive first-time setup, or `python setup.py --add-key` to add keys later. Config is saved to `config.json` (gitignored, permissions locked to user).

## Supported Providers (17 total)
From `PROVIDER_LABELS` and `PROVIDER_CONFIG_KEYS`:

| Provider | Config Key | Key Format |
|----------|------------|------------|
| Google Gemini | `GEMINI_API_KEY` | `AIza...` |
| OpenRouter | `OPENROUTER_API_KEY` | `sk-or-...` |
| Cloudflare Workers AI | `CLOUDFLARE_API_KEY` | `cfut_...` |
| Azure AI Foundry | `AZUREAI_API_KEY` + `AZUREAI_ENDPOINT` | — |
| OpenAI | `OPENAI_API_KEY` | `sk-...` |
| Anthropic | `ANTHROPIC_API_KEY` | `sk-ant-...` |
| Together AI | `TOGETHER_API_KEY` | — |
| DeepInfra | `DEEPINFRA_API_KEY` | — |
| Cohere | `COHERE_API_KEY` | — |
| xAI | `XAI_API_KEY` | — |
| Mistral AI | `MISTRAL_API_KEY` | — |
| Groq | `GROQ_API_KEY` | `gsk_...` |
| HuggingFace | `HF_TOKEN` | `hf_...` |
| Fireworks AI | `FIREWORKS_API_KEY` | `fw_...` |
| Zhipu AI (Z.AI) | `ZAI_API_KEY` | — |

## Auto-Detection
The script also detects local vision models without API keys:
- **Ollama** (via `OLLAMA_HOST`, default `http://127.0.0.1:11434`)
- **LM Studio** (via `LMSTUDIO_BASE_URL`, default `http://127.0.0.1:1234/v1`)

It tests each provider with a tiny base64 PNG to verify vision capability before saving.

## Config Structure
Keys are merged from environment variables, existing config files, and scanned client configs (OpenCode, Continue, VS Code, Claude Desktop, etc.). Saved with `0o600` permissions (Windows: `icacls` grant user full control).

</details>

## Evaluation Scores (Auto-Generated)

| Criterion | Score | Source |
|-----------|-------|--------|
| Authority | 0.30 | domain rank (raw.githubusercontent.com) |
| Connectivity | 1.00 | 3 of 3 in largest cluster |

Scored on structural signals only. Novelty and applicability need a
judgment call this hook cannot make; run knowledge-intake for those.

## Next Actions

- [ ] Review content for accuracy and relevance
- [ ] Score using knowledge-intake rubric
- [ ] Decide on permanent storage location
- [ ] Extract reusable patterns if applicable
- [ ] Archive or delete if not valuable
