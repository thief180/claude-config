---
name: vision-tool
description: Analyze images and videos using the global vision-tool MCP server. Use whenever user shares an image/video path, asks "what's in this image", "analyze this screenshot", "describe this photo", "read text from image", or needs visual content understanding. Works globally in any project folder. Add "use mistral" or "use ollama" in prompt to force backend.
---

# Vision Tool Skill

Global image/video analysis via the vision-tool MCP server configured in `~/.claude/settings.json`.

## Available Tools

| Tool | Description | Speed |
|------|-------------|-------|
| `analyze_image` | Analyze any image file (PNG, JPG, JPEG, WebP, GIF) | Mistral ~4s, Ollama ~120s |
| `analyze_video` | Analyze video by extracting keyframes (MP4, MOV, WebM) | Mistral ~4s/frame, Ollama ~120s/frame |

## When to Use

**Automatically trigger this skill when user:**
- Pastes an image/video file path (e.g., `C:\Fotos\1.png`, `./screenshot.jpg`)
- Asks "what's in this image", "analyze this screenshot", "describe this photo"
- Asks to "read text from image", "extract text from screenshot", "OCR this"
- Asks "what's wrong with this UI", "fix the dropdown in this screenshot"
- Shares a design mockup and asks for implementation feedback
- Asks to analyze a chart, diagram, or data visualization image
- Requests video analysis ("summarize this video", "what happens in this clip")

## Backend Selection

### Auto (default) — Server picks best available
```python
analyze_image({"path": "C:\\Fotos\\1.png", "prompt": "Describe this image"})
```

### Force Mistral (fast, ~4s) — Add "use mistral" to prompt
```python
analyze_image({"path": "C:\\Fotos\\1.png", "prompt": "use mistral: Describe this image in detail"})
# or
analyze_image({"path": "C:\\Fotos\\1.png", "prompt": "Analyze with Mistral: What's in this photo?"})
```

### Force Ollama (local, ~120s, no API key) — Add "use ollama" to prompt
```python
analyze_image({"path": "C:\\Fotos\\1.png", "prompt": "use ollama: Describe this image"})
# or
analyze_image({"path": "C:\\Fotos\\1.png", "prompt": "Analyze locally with Ollama: Extract text from this"})
```

## Usage Patterns

### Single Image Analysis
```python
# User pastes: C:\Fotos\1.png
analyze_image({"path": "C:\\Fotos\\1.png", "prompt": "Describe this image in detail"})
```

### Targeted Analysis with Custom Prompt
```python
# User asks: "read the text in this screenshot"
analyze_image({"path": "./screenshot.png", "prompt": "Extract all visible text from this image"})
```

### Force Specific Backend
```python
# Force Mistral for speed
analyze_image({"path": "./photo.jpg", "prompt": "use mistral: Analyze this perfume bottle for Instagram"})

# Force Ollama for privacy/local
analyze_image({"path": "./screenshot.png", "prompt": "use ollama: Find the bug in this UI"})
```

### Video Analysis
```python
# User asks: "summarize this video"
analyze_video({"path": "./demo.mp4", "prompt": "Summarize the key events in this video"})

# Force backend for video
analyze_video({"path": "./clip.mp4", "prompt": "use mistral: What happens in this video?"})
```

## Backend Priority (Auto Mode)

1. **Mistral (ministral-8b-latest)** — Primary, ~4 seconds per image
2. **Ollama (minicpm-v:latest)** — Fallback, ~120 seconds per image (local, no API key needed)

The MCP server automatically selects the best available backend.

## Configuration

Global MCP config in `~/.claude/settings.json`:
```json
{
  "mcpServers": {
    "vision-tool": {
      "command": "python",
      "args": ["C:/projects/instagram/vision-tool/vision_mcp_server.py"],
      "env": {
        "MISTRAL_API_KEY": "mstrl_InUoAQj2gbT2fwPiXb8nYtBr18NQJcHu_367fOZ",
        "OLLAMA_BASE_URL": "http://localhost:11434"
      }
    }
  }
}
```

**Requires restart** of Claude Code after config changes.

## Example Workflows

### UI Bug Analysis (fast with Mistral)
```
User: "C:\Fotos\bug.png — use mistral: the dropdown is cut off, how do I fix it?"
→ analyze_image with prompt: "use mistral: Analyze this UI screenshot. Identify the dropdown issue and suggest CSS fixes."
```

### Perfume Bottle Photography (force Mistral for quality)
```
User: "analyze this perfume photo for Instagram content use mistral"
→ analyze_image with prompt: "use mistral: Analyze this perfume bottle photo for Instagram marketing. Describe lighting, composition, brand visibility, and suggest improvements for social media engagement."
```

### Code from Screenshot (force Ollama for privacy)
```
User: "extract the code from this screenshot use ollama"
→ analyze_image with prompt: "use ollama: Extract all code/text from this screenshot. Return as clean, formatted code blocks."
```

### Private/Sensitive Images (Ollama - no cloud)
```
User: "C:\private\doc.png use ollama: read the text"
→ analyze_image with prompt: "use ollama: Extract all text from this document image"
```

## Error Handling

| Error | Cause | Fix |
|-------|-------|-----|
| "MCP server not found" | vision-tool not in settings.json | Add config + restart Claude Code |
| "Connection refused" | Ollama not running | `ollama serve` or rely on Mistral |
| "Timeout" | Image too large / backend slow | Resize image, or wait for Ollama fallback |
| "Invalid API key" | Mistral key expired | Update MISTRAL_API_KEY in settings.json |
| "Backend not available" | Requested backend down | Try other backend or check server logs |

## Best Practices

1. **Always pass a descriptive prompt** — guides the model to focus on what matters
2. **Use absolute paths** on Windows (`C:\path\to\image.png`)
3. **For videos**, keep clips short (<60s) for faster analysis
4. **Force Mistral** for speed-critical tasks (default auto does this anyway)
5. **Force Ollama** for sensitive/private images (no data leaves machine)
6. **Combine with other skills** — e.g., use with `copywriter` for caption generation from product photos