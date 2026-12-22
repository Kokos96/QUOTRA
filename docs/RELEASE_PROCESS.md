# Windows x64 release

1. Confirm the branch, review the diff against the published tag and run docs/TESTING.md. Align Cargo.toml, Cargo.lock, assets/resources.rc, assets/quotra.manifest, README and CHANGELOG.
2. Use the locked toolchain and remap private source paths during compilation in WSL.

~~~sh
RUSTFLAGS="--remap-path-prefix=$HOME=/build" cargo build --release --locked --target x86_64-pc-windows-gnu
~~~

3. Stage target/x86_64-pc-windows-gnu/release/quotra.exe in a new distribution directory. Keep active installations intact. Inspect the PE subsystem, imports, icon, manifest, DPI declaration, VERSIONINFO and embedded strings. Check for test fixtures and personal paths.
4. Prepare RELEASE_NOTES.md. Distribute a ZIP containing only quotra.exe. Run the following inside staging and copy the resulting manifest to the repository root.

~~~sh
sha256sum quotra.exe QUOTRA-v1.0.2-windows-x64.zip > SHA256SUMS.txt
sha256sum -c SHA256SUMS.txt
~~~

5. Compare ZIP contents byte for byte with the loose EXE. Verify hashes again on Windows. Keep the notes outside the archive to avoid circular checksums. A rebuild can change PE timestamps and hashes.
6. Stop for owner approval. After explicit release authorization, recheck remote refs and releases, publish the approved commit and assets, then verify downloads and updater behavior. Never replace an existing release without separate authorization.
