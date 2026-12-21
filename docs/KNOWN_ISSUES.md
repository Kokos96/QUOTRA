# Known issues for 1.0.1

- Real agy startup and refresh still require desktop observation. ConPTY does not constrain every window another process may create. Test Windows 10 separately. A Windows build with ConPTY support is required.
- The CLI usage format supplies no verified account key. Antigravity history is provider-wide. Use separate portable directories for distinct profiles. Provider visibility controls presentation only.
- Legacy Codex samples without a matching account digest are excluded from current charts and CSV. They remain subject to normal retention. Without an account ID, current quotas can display but Codex history and stale reuse are skipped. Back up existing history before upgrading. A session change is detected on refresh.
- Only one process can own Ctrl+Shift+Q. Registration failure leaves the displayed toggle off. Windows autostart is a shared per-user setting. Portable mode does not isolate the registry or Downloads.
- Some Win32 rendering, shell and persistence failures still lack user-facing diagnostics. A blocked backup rotation can prevent saving a new primary. The updater checks the first ten releases and groups HTTP 403 and 429 together.
- MP-003 inherits repository-wide rustfmt differences and Clippy findings in UI, config and providers. No warning suppressions were added during takeover.
- README identifies MIT but the repository lacks a standalone LICENSE. Confirm the intended license text and attribution before distribution.
