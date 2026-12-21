# QUOTRA contributor handoff

- Continue the existing Rust application. Communicate with the owner in Ukrainian. Keep public release notes in English.
- Start with Git status, branches, remotes, tags, HEAD and both diffs. Read docs/ROADMAP.md, docs/KNOWN_ISSUES.md and the latest dated validation record under reports. Earlier reports describe earlier binaries.
- Work on the requested branch. Preserve untracked files including the owner's Design Lab ZIP. Stage explicit paths and inspect the cached diff before local commits. Avoid destructive cleanup, history rewrites and automatic stashes.
- Obtain explicit owner approval for push, merge to main, tags, releases and deployment. Never replace a running executable.
- Preserve Win32, tiny-skia and low idle overhead. Avoid speculative rewrites, extra services and web runtimes.
- Keep credentials, raw responses, private paths and real account data out of examples, tests, logs and version control. Portable storage does not isolate provider credentials.
- Follow docs/TESTING.md and docs/RELEASE_PROCESS.md. Report failed gates, mock boundaries and missing manual evidence. Do not suppress warnings to meet a target.
