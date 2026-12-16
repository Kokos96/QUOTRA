# Provider Capability Matrix

| Provider | Status | Auth / Discovery | Quota Windows | Reset Timer | Notes |
| :--- | :--- | :--- | :---: | :---: | :--- |
| **OpenAI Codex** | `Supported` | Local `~/.codex/auth.json` (`access_token` + `account_id`) | 5-hour + Weekly | Yes | Queries `chatgpt.com/backend-api/wham/usage`; preserves last valid data as `Stale` on transient network errors |
| **Google Antigravity** | `Supported` | Official `agy.exe -p "/usage"` (`CI=true`, `cwd=%USERPROFILE%`, `CREATE_NO_WINDOW`) | Gemini 5-hour & Weekly (+ Claude/GPT when active) | Yes | Uses Windows Credential Manager silent auth; never opens a browser or console window |
| **Claude Code** | `Planned` | — | — | — | Planned once official local/API quota inspection is verified |
| **Cursor / Copilot / Windsurf** | `Planned` | — | — | — | Modular `QuotaProvider` trait ready for independent adapters |
