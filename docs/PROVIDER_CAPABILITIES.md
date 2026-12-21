# Provider Capability Matrix

| Provider | Status | Auth / Discovery | Quota Windows | Reset Timer | Notes |
| :--- | :--- | :--- | :---: | :---: | :--- |
| **OpenAI Codex** | `Supported` | Local `~/.codex/auth.json` (`access_token` + `account_id`) | 5-hour + Weekly | Yes | Queries `chatgpt.com/backend-api/wham/usage`; requires matching account scope to reuse data as `Stale` on transient network errors |
| **Google Antigravity** | `Supported` | Official `agy.exe -p "/usage"` (`CI=true`, `cwd=agy_cwd`, `ConPTY + Job Object`) | Gemini 5-hour & Weekly (+ Claude/GPT when active) | Yes | Authentication and any additional windows depend on the installed CLI |
| **Claude Code** | `Planned` | — | — | — | Planned once official local/API quota inspection is verified |
| **Cursor / Copilot / Windsurf** | `Planned` | — | — | — | Modular `QuotaProvider` trait ready for independent adapters |
