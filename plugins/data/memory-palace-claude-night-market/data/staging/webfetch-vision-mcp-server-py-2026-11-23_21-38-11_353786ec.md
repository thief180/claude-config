---
queue_entry_id: "2026-11-23_21-38-11_353786ec"
created_at: 2026-11-23T21:38:11.105770+00:00
session_type: "auto_capture"
source_type: "webfetch"
topic: "Vision Mcp Server.Py"
status: "pending_review"
priority: "medium"
url: "https://raw.githubusercontent.com/farhanic017/vision-tool/main/vision_mcp_server.py"
content_hash: "sha256:aa0ee807e670b459"
content_length: 961
auto_generated: true
---

# Vision Mcp Server.Py

## Source

- **URL**: https://raw.githubusercontent.com/farhanic017/vision-tool/main/vision_mcp_server.py
- **Fetched**: 2026-11-23 21:38:11 UTC
- **Content Length**: 961 characters

## Fetch Context

**Prompt used**: Get the full vision_mcp_server.py content to see MCP server configuration and any mistral pixel references

## Content Preview

```
Based on the provided code, this is an **MCP server** exposing `vision_proxy.py` as tools for image/video analysis. Key details:

**Tools exposed:**
- `analyze_image(path, prompt?, model?)` — "Analyse an image file and return a description prefixed with the filename"
- `analyze_video(path, prompt?, model?)` — "Analyse a video file by extracting keyframes and returning a description prefixed with the filename"

**Supported models** (from schema examples):
- `ollama/llava:latest`
- `openrouter/goo...
```

## Full Content

<details>
<summary>Click to expand full content (961 chars)</summary>

Based on the provided code, this is an **MCP server** exposing `vision_proxy.py` as tools for image/video analysis. Key details:

**Tools exposed:**
- `analyze_image(path, prompt?, model?)` — "Analyse an image file and return a description prefixed with the filename"
- `analyze_video(path, prompt?, model?)` — "Analyse a video file by extracting keyframes and returning a description prefixed with the filename"

**Supported models** (from schema examples):
- `ollama/llava:latest`
- `openrouter/google/gemini-2.5-flash`
- `openai/gpt-4o-mini`
- `anthropic/claude-sonnet-4-5`
- `cohere/command-a-vision-07-2025`

**No "mistral pixel" references** appear in this file. The server runs via stdio (default) or HTTP (`--http 3789`), implements JSON-RPC 2.0, and includes a background capability refresh on startup.

**License:** GPL-3.0 — "This program is free software. You may NOT remove this notice, re-distribute as your own work, or sell without attribution."

</details>

## Evaluation Scores (Auto-Generated)

| Criterion | Score | Source |
|-----------|-------|--------|
| Authority | 0.30 | domain rank (raw.githubusercontent.com) |
| Connectivity | 1.00 | 2 of 2 in largest cluster |

Scored on structural signals only. Novelty and applicability need a
judgment call this hook cannot make; run knowledge-intake for those.

## Next Actions

- [ ] Review content for accuracy and relevance
- [ ] Score using knowledge-intake rubric
- [ ] Decide on permanent storage location
- [ ] Extract reusable patterns if applicable
- [ ] Archive or delete if not valuable
