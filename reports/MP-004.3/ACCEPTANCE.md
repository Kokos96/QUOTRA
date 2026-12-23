# v1.0.2 · owner acceptance and integration plan

Local candidate only. Identify it by the EXE digest in the repository SHA256SUMS.txt. Earlier 1.0.2 builds have different digests. No public release approval is implied.

## Owner acceptance

- [ ] Confirm the running executable matches the candidate. Compare the five-hour and weekly readings and reset times with both official provider views for the same accounts. Report unsupported or unknown values as such.
- [ ] Confirm that switching apps, Win+D, returning from fullscreen and normal use leave the widget accessible without stealing focus. Check Quick View, the panel, refresh and normal exit. Report any Terminal flash with local time and CLI version.
- [ ] Confirm the preferred style and settings survive relaunch. Check history and CSV if needed, first protecting any existing Downloads export. Portable mode shares provider sessions and system shortcuts.
- [ ] Record PASS, FAIL or NOT VERIFIED for applicable scenarios and acknowledge the working-set deviation and untested environments. Keep screenshots and logs free of account identifiers. Acceptance and publication approval are separate decisions.

## Next authorized operations only

1. Recheck local and remote refs, both worktrees and hashes. Record the full final hotfix SHA after the documentation commit. Stop for unexpected divergence. Preserve the owner's untracked Design Lab ZIP and frozen packages.
2. With specific push approval only, run `git push origin HEAD:refs/heads/hotfix/mp-005-h1-terminal` from the clean hotfix worktree after confirming HEAD equals the recorded SHA. The push filter in .github/workflows/ci.yml triggers the workflow. No extra dispatch is necessary. Match the push run to the exact head SHA and branch. If absent, inspect workflow availability before considering dispatch.
3. Wait for ubuntu-24.04, windows-2025 and audit. All three must succeed. Record the run URL, SHA, audit findings and checksummed CI artifact. Validate that package against its own manifest. Never mix hosted and owner-tested binaries. A fix requires new evidence on the resulting SHA. Earlier foundation CI does not cover H1–H3.
4. Only with separate integration permission, verify foundation is still a direct ancestor and advance it with a fast-forward only in its own worktree. Preserve a0545f2 and the previous packages. Do not perform an implicit push. If the refs diverge, review the changes and agree a revised integration plan. If source, build inputs or workflow change, rebuild, retest and repeat acceptance as applicable.
5. Keep main, tags and releases untouched until authorized. Verify the eventual main revision and its CI before publication. After explicit design authorization, base a separate feature/v1.1.0-design-revolution worktree on the accepted integrated revision containing H1–H3. Do not reuse design/quotra-revolution or create a branch from the old candidate.
