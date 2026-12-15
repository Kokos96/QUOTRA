# Provider Capability Matrix

| Provider | Status | Auth / Discovery | Quota Windows | Reset Timer | Notes |
| :--- | :--- | :--- | :---: | :---: | :--- |
| **OpenAI Codex** | `Supported` | Local `~/.codex/auth.json` (`access_token` + `account_id`) | 5-hour + Weekly | Yes | Queries `chatgpt.com/backend-api/wham/usage`; preserves last valid data as `Stale` on transient network errors |
| **Google Antigravity** | `Partial` | Local `~/.gemini/antigravity` directory check | — | No | Detects local installation/session; `agy -p "/usage"` triggers interactive browser OAuth when run standalone without an active Antigravity session |
| **Claude Code** | `Planned` | — | — | — | Planned once official local/API quota inspection is verified |
| **Cursor / Copilot / Windsurf** | `Planned` | — | — | — | Modular `QuotaProvider` trait ready for independent adapters |
