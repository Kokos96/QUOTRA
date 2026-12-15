# Provider Capability Matrix

| Provider | Status | Auth / Discovery | Quota Windows | Reset Timer | Notes |
| :--- | :--- | :--- | :---: | :---: | :--- |
| **OpenAI Codex** | `Supported` | Local `~/.codex/auth.json` (`access_token` + `account_id`) | 5-hour + Weekly | Yes | Queries `chatgpt.com/backend-api/wham/usage`; preserves last valid data as `Stale` on transient network errors |
| **Google Antigravity** | `Partial` | Local `~/.gemini/antigravity` directory check | — | — | Detects active local installation/session; no public standalone quota API exposed yet |
| **Claude Code** | `Planned` | — | — | — | Planned once official local/API quota inspection is verified |
| **Cursor / Copilot / Windsurf** | `Planned` | — | — | — | Modular `QuotaProvider` trait ready for independent adapters |
