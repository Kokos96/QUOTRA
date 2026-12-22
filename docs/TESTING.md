# Regression workflow

Run in Ubuntu with Rust, the Windows GNU target and MinGW-w64 including windres.

~~~sh
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo test --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo check --locked --all-targets --target x86_64-pc-windows-gnu
cargo clippy --locked --all-targets --target x86_64-pc-windows-gnu -- -D warnings
cargo test --locked --no-run --target x86_64-pc-windows-gnu
cargo build --release --locked --target x86_64-pc-windows-gnu
git diff --check
~~~

Copy each executable printed by cargo test --no-run into its own empty Windows test folder. The src/lib.rs harness contains the regression suite. The entry point has no tests. Use PowerShell Start-Process with -WindowStyle Hidden, -WorkingDirectory pointing to that folder, redirected output and error files, -Wait and -PassThru. Check the exit code and test summary. Redirecting parent output exercises ConPTY isolation. The test runner includes native file locking, output limits, timeout and descendant cleanup. Rendering checks cover construction and selected invariants. They do not establish pixel accuracy.

For unattended soak tests use a separate copy of the source and output folder. Remove all real credential and network paths in that copy, substitute fixed Codex responses and an absolute mock CLI executable, disable notifications and hotkeys and suppress window activation. Use a portable marker and independent data. Never assume changing USERPROFILE isolates Windows known folders. Record cumulative CPU, process memory, threads, handles and GUI objects every five seconds. Identify test windows by process ID. Close only the test instance.

Manual acceptance covers real account quotas, CLI flashes during launch, F5 and scheduled refresh, hover, Ctrl+Shift+Q, Escape, theme switching, sleep/resume and clean exit. Never corrupt live data for a recovery test.

For reproducible visual comparisons, build separate baseline and candidate source copies. Freeze UTC clock reads to the same instant in both copies and run the test_render_visual_qa_snapshots filter from each root. Compare the entire target/qa filename set and PNG bytes. Keep the originals unchanged. Run the ordinary suite again without clock substitutions when changing production code. The 23 × 13 × 2 construction matrix is separate from the PNG comparison.
