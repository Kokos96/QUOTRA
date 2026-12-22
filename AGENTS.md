# QUOTRA contributor handoff

- Continue the existing Rust application. Communicate with the owner in Ukrainian. Keep public release notes in English.
- Start with Git status, branches, remotes, tags, HEAD and both diffs. Read docs/ROADMAP.md, docs/KNOWN_ISSUES.md and the latest dated validation record under reports. Earlier reports describe earlier binaries.
- Work on the requested branch. Preserve untracked files including the owner's Design Lab ZIP. Stage explicit paths and inspect the cached diff before local commits. Avoid destructive cleanup, history rewrites and automatic stashes.
- Obtain explicit owner approval for push, merge to main, tags, releases and deployment. Never replace a running executable.
- Preserve Win32, tiny-skia and low idle overhead. Avoid speculative rewrites, extra services and web runtimes.
- Keep credentials, raw responses, private paths and real account data out of examples, tests, logs and version control. Portable storage does not isolate provider credentials.
- Follow docs/TESTING.md and docs/RELEASE_PROCESS.md. Report failed gates, mock boundaries and missing manual evidence. Do not suppress warnings to meet a target.

- On the foundation branch, keep the package version at 1.0.1 until release preparation. Read reports/v1.0.2/MP-004.1_CHECKPOINT.md before starting a separately authorized phase.
- Keep quota rules independent of UI code. Do not hold state borrows or data locks during rendering, reentrant dispatch or persistence. Run strict Clippy for both targets and the Windows library test harness.
- Isolate Cargo target directories for benchmark and frozen-clock copies. Confirm a production build compiled the repository source. Test shutdown with queued writes and pending CLI calls.
