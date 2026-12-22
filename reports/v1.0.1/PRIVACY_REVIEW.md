# QUOTRA v1.0.1 — PRIVACY REVIEW

- **Scope**: Authorization headers, Codex `.codex/auth.json` reads, Antigravity CLI invocation, error strings, `crash.log`, `cache.json`, `history.json`, CSV export, `config.json`, Git working tree, and release artifacts.
- **Findings & Mitigations**:
  - `src/providers/codex.rs`: Reads `access_token` and `account_id` in memory only for HTTPS Bearer header to `chatgpt.com/backend-api/wham/usage`. Neither value is stored in `QuotaInfo`, `cache.json`, `history.json`, or CSV exports.
  - `src/privacy.rs`: Added `sanitize_sensitive()` redacting `Bearer`, `Authorization:`, `Cookie:`, `Set-Cookie:`, `access_token`, `refresh_token`, `id_token`, `session_token`, `api_key`, `account_id`, JWTs (`eyJ...`), and common API key prefixes (`sk-`, `ghp_`, `AIza`, `ya29.`), plus 240-char truncation.
  - `src/main.rs`: `panic::set_hook` now passes panic text through `sanitize_sensitive()` before writing to `crash.log`.
  - `src/providers/antigravity.rs`: Error messages from `stderr` are sanitized before surfacing; no credentials or third-party auth files are modified.
  - Telemetry: None present.
  - Git / Release Artifacts: No tokens, `.env`, user config, or personal paths included.
- **Status**: PASS (synthetic unit tests verified).
