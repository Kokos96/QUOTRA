# QUOTRA v1.0.1 — RELEASE VERIFICATION

## GitHub Release Audit (Read-Only, 2026-12-21)
- Repository: `https://github.com/Kokos96/QUOTRA` (public)
- Existing Git tags: `v1.0.0`
- `GET /repos/Kokos96/QUOTRA/releases`: `[]` (0 published releases)
- `GET /repos/Kokos96/QUOTRA/releases/latest`: `HTTP/2 404`
- Conclusion: Tag `v1.0.0` exists, but no GitHub Release object or downloadable `quotra.exe` asset has been published yet.

## Local Release Candidate Artifacts (`dist/v1.0.1/`)
- `dist/v1.0.1/quotra.exe` — `2,826,752 bytes` (`2.70 MiB`), Windows x64 (`x86_64-pc-windows-gnu`), `rustc 1.100.1`
- `dist/v1.0.1/SHA256SUMS.txt` — `cd2ecbe9542c394df8efbfd6a910ccb109ba5848ef12f74370481de66c7b7a41  quotra.exe`
- `dist/v1.0.1/RELEASE_NOTES.md` — prepared release description
- Checksum verification (`sha256sum -c SHA256SUMS.txt`): **OK**

## Publication Instructions (Owner Action Only)
1. Merge `hotfix/v1.0.1-reliability` into `main` after owner review.
2. Push `main` and create/push tag `v1.0.1`.
3. Open `https://github.com/Kokos96/QUOTRA/releases/new`, choose tag `v1.0.1`, paste `dist/v1.0.1/RELEASE_NOTES.md`, and attach `dist/v1.0.1/quotra.exe` and `dist/v1.0.1/SHA256SUMS.txt`.
4. Verify download URL and Windows `Get-FileHash .\quotra.exe -Algorithm SHA256`.
