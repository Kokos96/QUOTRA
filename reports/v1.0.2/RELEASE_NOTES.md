# QUOTRA v1.0.2 — Foundation Update

## What changed

Codex and Antigravity now refresh independently. A slow provider no longer holds up the other reading. Repeated refresh requests are combined while a request is in flight. Each provider has its own timeout and retry delay. Codex respects HTTP Retry-After when supplied.

The taskbar continues to use the five-hour window. Missing readings remain unknown. A failed request can reuse a matching cached reading as stale. QUOTRA rejects a result if the Codex account changes during the request.

## Storage and shutdown

Settings, history and exports run on a background writer. A normal exit waits for queued writes and initiates cleanup of active CLI work. CSV and configuration exports use atomic replacement. The existing settings format, 23 styles and provider lineup are unchanged.

## Performance

In two isolated Windows 11 x64 runs of about 613 seconds each, average idle working set fell from 24.40 to 16.60 MiB and private memory from 14.25 to 6.61 MiB. Idle CPU fell from 0.112% to 0.016% of one logical core. During 60 scripted flyout cycles, CPU rose from 19.14% to 19.41% and p95 opening time from 20.43 to 22.30 ms.

These are development measurements with hidden windows, synthetic providers and no scheduled fetches during idle. They exclude live network and CLI overhead. The release source includes the measurement protocol in reports/v1.0.2/PERFORMANCE.md.

## Install or upgrade from v1.0.1

1. Close QUOTRA normally and back up the data directory. The default is %LOCALAPPDATA%\QUOTRA. Portable installations use quotra_data beside the executable.
2. Download quotra.exe or QUOTRA-v1.0.2-windows-x64.zip and SHA256SUMS.txt from the same release.
3. Run the corresponding PowerShell command and compare the complete hash with the matching entry. If it differs, do not launch the file.

~~~powershell
Get-FileHash .\quotra.exe -Algorithm SHA256
Get-FileHash .\QUOTRA-v1.0.2-windows-x64.zip -Algorithm SHA256
~~~

4. Extract the ZIP if needed. Place the executable in a writable folder. For portable mode keep the existing quotra.portable marker and quotra_data directory next to it.
5. Start QUOTRA and confirm your selections and readings. No manual schema conversion is required.

## Known limitations

- Windows 11 x64 was tested. Windows 10 requires ConPTY and remains unverified.
- Antigravity history is shared across accounts in the same data directory. Use separate portable folders for separate histories.
- Portable mode does not isolate provider credentials, global shortcuts or Windows autostart.
- A slow or locked disk can delay export completion or shutdown. Wait for the process to exit before moving files.
