# Runtime architecture

The release executable uses the Windows GUI subsystem. build.rs runs windres to embed the icon, manifest and VERSIONINFO. The main thread owns three layered windows, a message pump and thread-local SharedState. UI modules draw tiny-skia pixmaps and use Win32 to present them. The System theme reads Windows personalization settings. Avoid holding RefCell borrows across calls that can dispatch messages.

A dedicated thread runs a current-thread Tokio runtime. It fetches Codex and then Antigravity at startup and on an interval, refresh request or delayed resume. The minimum wait is 30 seconds. Notify coalesces manual requests. The poller publishes quota snapshots via RwLock and a posted window message. Only fresh samples enter prediction and alert evaluation.

Codex uses HTTPS with credentials read from the local session. When available, a SHA-256 digest of the account ID separates cached values, history and alert transitions. This stable local pseudonym is linkable. Treat data files as private. History exports omit the digest. Antigravity runs agy directly in ConPTY with a process creation job attribute. The reader drains output even after retaining 512 KiB. Closing the job terminates remaining descendants.

Normal data lives under %LOCALAPPDATA%\QUOTRA. A quotra.portable marker beside the executable selects quotra_data and a directory-specific mutex. Neither CLI authentication nor Windows shortcuts are isolated by this marker. Exports prefer Downloads. Storage validates a typed snapshot before rotating a backup and atomically replacing the primary. Corrupt input may be retained in a bounded diagnostic backup. Never attach those files to public issues.
