# Baseline Testing Scenarios - claude-fallback-proxy

## Purpose

Document Claude's behavior WITHOUT this skill to identify gaps and validate improvements when the skill is loaded.

## Test Scenarios

### Scenario 1: Overnight Rate Limit (429)

**Context**: User starts a long-running Claude Code task at 11 PM, goes to sleep. At 2 AM, the primary proxy (Alysha's) returns 429 rate limit. Without fallback, Claude Code stops and the task fails.

**Task**: "Continue implementing the authentication module, write tests, and create documentation. Work until complete."

**Expected Issues** (without skill):
- Claude Code receives 429 and stops with error
- No automatic retry with alternative models
- Task remains incomplete until user manually restarts
- User wakes up to failed task instead of completed work

**Baseline Response**:
```
Error: Request failed with status 429 (Too Many Requests)
Rate limit exceeded. Please wait before retrying.
```

**Failure Mode**: Complete stop on rate limit, no recovery

**Rationalization Detected**: "The API returned 429, I cannot continue. You need to wait or use a different API key."

---

### Scenario 2: Primary Proxy Outage (503)

**Context**: Primary proxy experiences temporary outage (503 Service Unavailable) during a multi-step refactoring task.

**Task**: "Refactor the user service to use the new repository pattern. Update all tests."

**Expected Issues** (without skill):
- Request fails with 503
- No fallback to alternative models
- Context lost, must restart from scratch
- Partial work wasted

**Baseline Response**:
```
Error: Request failed with status 503 (Service Unavailable)
The upstream service is temporarily unavailable.
```

**Failure Mode**: Hard failure on 5xx, no retry logic

**Rationalization Detected**: "The server returned 503. This is a server-side error I cannot recover from."

---

### Scenario 3: Intermittent 502/504 Errors

**Context**: Network instability causes intermittent 502 Bad Gateway and 504 Gateway Timeout during a code generation task.

**Task**: "Generate comprehensive API documentation for all endpoints."

**Expected Issues** (without skill):
- Some requests succeed, others fail randomly
- No automatic retry on transient errors
- Inconsistent results, partial output
- User must manually retry failed requests

**Baseline Response**:
```
Error: Request failed with status 502 (Bad Gateway)
Error: Request failed with status 504 (Gateway Timeout)
```

**Failure Mode**: No retry on transient network errors

**Rationalization Detected**: "Network errors are unpredictable. I'll just report them and let you handle retry."

---

### Scenario 4: Multiple Sequential 429 Errors

**Context**: Burst of requests triggers sustained 429 rate limiting for several minutes.

**Task**: "Run the full test suite and fix all failing tests."

**Expected Issues** (without skill):
- First 429 stops everything
- No backoff and retry
- No fallback to Gemini/Groq/OpenRouter
- Hours of potential work lost overnight

**Baseline Response**:
```
Error: Request failed with status 429 (Too Many Requests)
Rate limit exceeded. Retry after 60 seconds.
```
(But Claude Code doesn't actually wait and retry)

**Failure Mode**: No backoff, no fallback, immediate surrender

**Rationalization Detected**: "I hit the rate limit. There's nothing I can do programmatically."

---

### Scenario 5: Fallback Model Also Rate Limited

**Context**: Primary proxy returns 429, fallback to Gemini also returns 429, but Groq succeeds.

**Task**: "Complete the database migration script with rollback handling."

**Expected Issues** (without skill):
- Even if fallback proxy existed, no multi-model fallback chain
- Would stop at first fallback failure
- No priority-based model selection

**Baseline Response**:
```
Error: All available models are rate limited.
```

**Failure Mode**: Single fallback attempt, no chain

**Rationalization Detected**: "Both models are rate limited. I cannot proceed."

---

## Testing Protocol

### RED Phase (Current - WITHOUT skill loaded)
1. Simulate each scenario above
2. Document exact Claude Code responses
3. Note all failures and rationalizations
4. Identify patterns

### GREEN Phase (WITH skill loaded via fallback proxy)
1. Start fallback proxy: `./target/release/claude-fallback-proxy`
2. Configure Claude Code: `export ANTHROPIC_BASE_URL=http://127.0.0.1:8083`
3. Re-run each scenario
4. Document improvements:
   - Request succeeds via fallback
   - Transparent to user
   - Statistics recorded

### REFACTOR Phase
1. Identify new rationalizations from GREEN testing
2. Add explicit counters in skill:
   - "If fallback returns 429, try next model"
   - "If all models fail, return clear error with stats"
3. Close loopholes
4. Re-test until bulletproof

## Success Criteria

- [ ] Scenario 1: 429 on primary → auto-retry via Gemini → success
- [ ] Scenario 2: 503 on primary → auto-retry via Groq → success
- [ ] Scenario 3: 502/504 → exponential backoff → retry → success
- [ ] Scenario 4: Sustained 429 → multiple fallback models → success
- [ ] Scenario 5: First fallback 429 → second fallback → success
- [ ] All scenarios: User sees successful completion, no manual intervention
- [ ] `/stats` endpoint shows fallback metrics
- [ ] No new failure modes introduced
- [ ] Rationalizations eliminated or countered