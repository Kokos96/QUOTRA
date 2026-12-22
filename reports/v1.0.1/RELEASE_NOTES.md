# QUOTRA v1.0.1 — Reliability & Stability Update

## Overview

QUOTRA shows Codex and Google Antigravity quota information on the Windows taskbar. This maintenance release focuses on how the widget handles incomplete responses, interrupted saves and background CLI processes.

## What's Fixed

- Missing or invalid usage percentages no longer imply a full quota. Valid windows remain available in partial responses.
- A weekly Codex limit explicitly returned in the primary slot stays weekly. The taskbar uses five-hour readings. A dash indicates an unavailable value and a tilde marks a cached estimate in percentage views.
- The update checker distinguishes an empty release list from an up-to-date installation and ignores draft and prerelease entries.

## Reliability Improvements

The Antigravity CLI runs in a Windows pseudoconsole. QUOTRA assigns its process to a job at creation, retains up to 512 KiB of output and closes the job when the command completes or times out. Settings reflects shortcut registration conflicts.

## Data Integrity

Configuration, quota cache and history use atomic file replacement. QUOTRA validates the previous file against its expected structure before rotating a backup. It can recover from a readable backup if the primary file is missing or damaged.

## Privacy Improvements

Crash logs omit panic payloads and source paths. CLI error text is no longer copied verbatim into cached diagnostics. QUOTRA uses a local SHA-256 digest of the Codex account ID to separate readings. This persistent identifier is omitted from CSV exports. Keep local data and backups private.

## Windows Compatibility

The download is a native x64 Windows GUI executable with a PerMonitorV2 manifest. Automated runtime checks used Windows 11 x64. Windows 10 requires ConPTY support and was not tested in this cycle.

## Installation

1. Back up existing QUOTRA data and exit the previous instance.
2. Download quotra.exe or extract QUOTRA-v1.0.1-windows-x64.zip into a writable folder.
3. Verify the download and start quotra.exe. Codex requires a local signed-in session. Antigravity requires a configured agy CLI.

## Portable Mode

Before launch, create an empty file named quotra.portable beside quotra.exe. QUOTRA stores its settings, cache and history under quotra_data. Provider credentials, the Windows shortcut and autostart remain outside that isolation.

## SHA-256 Verification

Run the matching command in PowerShell and compare the complete hash with SHA256SUMS.txt.

~~~powershell
Get-FileHash .\quotra.exe -Algorithm SHA256
Get-FileHash .\QUOTRA-v1.0.1-windows-x64.zip -Algorithm SHA256
~~~

## Known Limitations

- Automated CLI tests used synthetic data. The owner verified live quota readings. Intermittent terminal flashes were not reproduced with the mock CLI.
- Existing Codex history without a matching account digest is excluded from active charts and exports. Without an account ID, fresh values can display but Codex history recording and stale reuse are skipped.
- Antigravity history is grouped by provider. Use separate data folders when switching accounts.
- Only one process can own Ctrl+Shift+Q at a time.
