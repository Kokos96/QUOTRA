# QUOTRA v1.0.1 — TEST RESULTS

## Host Tests (`cargo test --locked --all-targets`)
- **Total**: 22 tests
- **Passed**: 22
- **Failed**: 0
- **Ignored**: 0
- **Duration**: 1.99s

### Test Breakdown
- Existing (8): config backward compat, history record/prune, notification deduplication/restore, antigravity valid parse, codex dual windows, codex exhausted, theme quota thresholds, visual QA snapshot render.
- New (14):
  - Codex: valid zero usage (`100%`), missing/null `used_percent` (not `100%`), out-of-range + partial preservation + no weekly 5h substitution, missing `rate_limit` + malformed JSON.
  - Antigravity: ConPTY ANSI + space-expanded columns, empty/garbage error + partial out-of-range rejection.
  - Storage: atomic save/reload with zero `.tmp` residue, corrupted JSON `.corrupt.bak` + `.bak` recovery, empty/missing fallback, 8-thread concurrent saves.
  - Updater: SemVer comparison matrix, empty/draft/prerelease/invalid JSON handling.
  - Privacy: Bearer/JWT/API key redaction, `access_token`/`account_id` redaction + truncation.

## Windows Cross-Compilation & Quality Gates
- `cargo check --locked --all-targets`: **PASS**
- `cargo check --locked --all-targets --target x86_64-pc-windows-gnu`: **PASS**
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-gnu`: **PASS** (0 new warnings in added/modified modules; 22 pre-existing stylistic clippy warnings in legacy UI files)
- `cargo build --release --locked --target x86_64-pc-windows-gnu`: **PASS**
- `git diff --check`: **PASS**

## Windows Native Runtime Tests
- **Status**: NOT EXECUTED automatically in WSL host test runner; see `MANUAL_QA.md` for Windows runtime checklist.
