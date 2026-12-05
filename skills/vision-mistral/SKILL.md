---
name: vision-mistral
description: Analyze images and videos using vision-tool with Mistral (mistral-small-latest) as the exclusive vision backend. Use this skill whenever the user provides an image/video file path or asks "what's in this image", "analyze this screenshot", "describe this photo", "read text from image", or any request to understand visual content. This skill ensures vision-tool is configured to use ONLY Mistral's vision model (mistral-small-latest) for fast, reliable analysis without fallback to other providers.
---

# Vision-Mistral Skill

A streamlined wrapper around vision-tool that forces exclusive use of **Mistral's vision model (mistral-small-latest)** for all image and video analysis tasks.

## When to Use

**ALWAYS use this skill when:**
- User provides an image/video file path (e.g., `C:\Fotos\1.png`, `./screenshot.jpg`, `demo.mp4`)
- User asks: "what's in this image", "analyze this screenshot", "describe this photo", "read text from image", "OCR this", "extract text from screenshot"
- User shares a design mockup and asks for implementation feedback
- User asks to analyze a chart, diagram, or data visualization image
- User requests video analysis ("summarize this video", "what happens in this clip")

## How It Works

This skill configures vision-tool to:
1. **Use ONLY Mistral's `mistral-small-latest` model** (vision-capable, fast, free tier)
2. **Disable all other backends** (Gemini, Azure, Groq, HF, Fireworks, ZAI, etc.)
3. **Skip the fallback chain** — no parallel firing, no automatic retries with other providers
4. **Return natural language descriptions** that any text-only model can reason over

## Prerequisites

- **vision-tool installed** at `C:\projects\vision-tool` (or configured path)
- **Mistral API key** configured in vision-tool's config.json (`MISTRAL_API_KEY`)
- **Python 3.8+** with `pillow` installed
- **ffmpeg** (for video analysis)

## Usage

### Direct Python Call (Recommended)

```python
import sys
sys.path.insert(0, r"C:\projects\vision-tool")
from vision_proxy import analyze

# Analyze an image
description = analyze(r"C:\path\to\image.png")
print(description)

# Analyze with custom prompt
description = analyze(r"C:\path\to\image.png", "Extract all visible text and describe the UI layout")
print(description)

# Analyze a video
description = analyze(r"C:\path\to\video.mp4", "Describe the UI flow step by step")
print(description)
```

### CLI (for terminal-based agents)

```bash
python C:\projects\vision-tool\vision_proxy.py "C:\path\to\image.png" "Your custom prompt here"
python C:\projects\vision-tool\vision_proxy.py "C:\path\to\video.mp4" "Describe the key events"
```

### MCP Server (for Claude Desktop, Cursor, VS Code, etc.)

The vision-tool MCP server can be used, but you must ensure config.json has ONLY Mistral key set and DEFAULT_MODEL set to `mistral/mistral-small-latest`.

## Configuration

vision-tool's config.json (at `%APPDATA%\vision-tool\config.json` or local `config.json`) must have:

```json
{
  "MISTRAL_API_KEY": "mstrl_...",
  "DEFAULT_MODEL": "mistral/mistral-small-latest"
}
```

All other API keys should be empty strings.

## Output Format

The `analyze()` function returns a string prefixed with the filename:

```
[image.png]
This image shows a login form with email and password fields. The background is blue with a white card...
```

For videos, it returns descriptions of up to 8 evenly-spaced keyframes.

## Error Handling

- **HTTP 429 (Rate Limited)**: Mistral free tier has rate limits. Wait and retry.
- **HTTP 400/401**: Check API key validity at https://console.mistral.ai/api-keys
- **No backends available**: Verify MISTRAL_API_KEY is set in config.json
- **File not found**: vision-tool searches Desktop, Downloads, Pictures, Documents automatically

## Limitations

- Images downscaled to max 1024px (small text may blur)
- Videos limited to 8 keyframes (fast transitions may be missed)
- No fallback — if Mistral is down, analysis fails
- Free tier rate limits apply

## Integration with Other Skills

This skill can be combined with:
- `copywriter` — for generating captions from product photos
- `impeccable` — for UI review from screenshots
- `firecrawl-scrape` — for analyzing scraped screenshots
- Any skill that needs image understanding

## Example Workflows

### UI Bug Analysis
```
User: "C:\Fotos\bug.png — the dropdown is cut off, how do I fix it?"
→ analyze_image with prompt: "Analyze this UI screenshot. Identify the dropdown issue and suggest CSS fixes."
```

### Code from Screenshot
```
User: "extract the code from this screenshot"
→ analyze_image with prompt: "Extract all code/text from this screenshot. Return as clean, formatted code blocks."
```

### Private/Sensitive Images
```
User: "C:\private\doc.png — read the text"
→ analyze_image with prompt: "Extract all text from this document image"
```

## Implementation Notes

The skill is a thin wrapper — the actual analysis logic lives in `vision_proxy.py`. This skill ensures:
1. Configuration is correct (only Mistral key, correct model)
2. The `analyze()` function is called with appropriate prompts
3. Results are returned in a consistent format

For programmatic use, import `analyze` from `vision_proxy`. For CLI use, call the script directly.