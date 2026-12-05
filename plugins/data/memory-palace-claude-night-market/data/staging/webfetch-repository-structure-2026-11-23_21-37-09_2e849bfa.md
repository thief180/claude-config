---
queue_entry_id: "2026-11-23_21-37-09_2e849bfa"
created_at: 2026-11-23T21:37:09.481820+00:00
session_type: "auto_capture"
source_type: "webfetch"
topic: "**Repository Structure**"
status: "pending_review"
priority: "medium"
url: "https://github.com/farhanic017/vision-tool"
content_hash: "sha256:36e417dba8215887"
content_length: 2521
auto_generated: true
---

# **Repository Structure**

## Source

- **URL**: https://github.com/farhanic017/vision-tool
- **Fetched**: 2026-11-23 21:37:09 UTC
- **Content Length**: 2,521 characters

## Fetch Context

**Prompt used**: Get the full repository structure, README content, installation instructions, and any configuration details

## Content Preview

```
**Repository Structure**
```
vision-tool/
├── vision_proxy.py          # Core analysis engine (CLI + Python API)
├── vision_mcp_server.py     # MCP server (stdio + HTTP)
├── vision_watchdog.vbs      # Background process manager (WMI polling)
├── vision_watchdog.cs       # C# source for zero-flash EXE
├── install.py               # Auto-installer (interactive/non-interactive)
├── setup.py                 # API key wizard (10 providers)
├── config.json.example      # Example config (safe to commit...
```

## Full Content

<details>
<summary>Click to expand full content (2,521 chars)</summary>

**Repository Structure**
```
vision-tool/
├── vision_proxy.py          # Core analysis engine (CLI + Python API)
├── vision_mcp_server.py     # MCP server (stdio + HTTP)
├── vision_watchdog.vbs      # Background process manager (WMI polling)
├── vision_watchdog.cs       # C# source for zero-flash EXE
├── install.py               # Auto-installer (interactive/non-interactive)
├── setup.py                 # API key wizard (10 providers)
├── config.json.example      # Example config (safe to commit)
├── config.json              # Actual keys (gitignored)
├── ALWAYS_ON.md             # Permanent system instruction
├── SKILL.md                 # OpenCode skill definition
├── requirements.txt         # pillow dependency
├── aggressive_test.py       # Test suite
├── fuzz_stress_test.py      # 312 fuzz tests
└── README.md
```

**Key Features**
- **23 vision backends** — Gemini first (6 models), then Azure (12), Groq, HuggingFace, Mistral, Fireworks, ZAI
- **Parallel fire** — first 2 sequential (8s), rest simultaneous (12s); first success wins
- **Images & video** — PNG/JPG/WebP/GIF + MP4/WebM/MOV/AVI/MKV (8 keyframes via ffmpeg)
- **MCP server** — exposes `analyze_image`/`analyze_video` for any MCP client
- **Always-on mode** — `ALWAYS_ON.md` injects mandatory usage rules; watchdog auto-starts server for 13 AI tool processes

**Installation**
```bash
git clone https://github.com/farhanic017/vision-tool.git
cd vision-tool
pip install pillow
python setup.py          # Interactive key setup
# or
python install.py --auto # Non-interactive
```

**MCP Configuration (OpenCode example)**
```jsonc
{
  "mcp": {
    "vision-tool": {
      "type": "local",
      "command": ["python", "path/to/vision_mcp_server.py"],
      "enabled": true
    }
  },
  "instructions": ["path/to/ALWAYS_ON.md"]
}
```

**API Keys Needed** (at least one)
- **Gemini** — `aistudio.google.com/apikey` (free tier, tried first)
- **Azure AI** — `ai.azure.com` (12 models, free credits)
- **Groq** — `console.groq.com/keys` (free)
- **Mistral** — `console.mistral.ai/api-keys` (free tier)
- **HuggingFace** — `huggingface.co/settings/tokens` (free tier)
- **Fireworks** — `fireworks.ai/api-keys` (free tier)
- **Zhipu AI** — `z.ai` (free tier)

**Usage**
```bash
python vision_proxy.py image.png
python vision_proxy.py video.mp4 "Describe the UI flow"
# Python API
from vision_proxy import analyze
analyze("screenshot.png", "Extract all visible text")
```

**Requirements**: Python 3.8+, `pillow`, `ffmpeg` (for video). Licensed GPL-3.0.

</details>

## Evaluation Scores (Auto-Generated)

| Criterion | Score | Source |
|-----------|-------|--------|
| Authority | 1.00 | domain rank (github.com) |
| Connectivity | 0.00 | no sibling captures yet |

Scored on structural signals only. Novelty and applicability need a
judgment call this hook cannot make; run knowledge-intake for those.

## Next Actions

- [ ] Review content for accuracy and relevance
- [ ] Score using knowledge-intake rubric
- [ ] Decide on permanent storage location
- [ ] Extract reusable patterns if applicable
- [ ] Archive or delete if not valuable
