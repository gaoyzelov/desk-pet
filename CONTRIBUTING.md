# Contributing

Thanks for taking a look at desk-pet.

## Before opening a PR

1. Run the local checks:
   ```powershell
   cargo fmt --all -- --check
   cargo clippy --all-targets --locked -- -D warnings
   cargo test --locked
   ```
2. If you changed dependencies, run `cargo deny check` (CI also runs it) and make
   sure the lockfile still builds with Rust 1.92.
3. Describe the behavior change and the manual smoke test you ran.

## Code style

- Keep `main.rs` as the entry point; library code belongs in `src/lib.rs` modules.
- Prefer small, typed helpers over stringly-typed state.
- Keep networking limited to the documented GitHub update flow. Discuss new endpoints, telemetry, and unattended installation before adding them.
- New runtime `unwrap`/`expect`/panic paths need a justification and a test.

## Assets

- Regenerate the atlas, executable icon and preview with `tools/prepare_assets.ps1`.
- Keep the row order synchronized with `src/clips.rs` and document artwork provenance.
- Do not submit assets of unknown origin.
- Fonts must keep their license text and Reserved Font Name conditions.

## Releases

The updater recognizes only a published stable tag matching the Cargo version.
Stage both the setup and checksum in a draft before publishing. Do not replace
the installer of an already published version. See [update checks](docs/update-plan.md).


Version tags drive publishing: push a `vX.Y.Z` tag that matches the `version` in
`Cargo.toml`, and `.github/workflows/release.yml` builds, packages and attaches
`DeskPet-vX.Y.Z-setup-x64.exe` plus its `.sha256` checksum to the GitHub Release.
Every push and pull request also builds the installer in CI and keeps it as a
workflow artifact. The same installer can be built locally with
`tools/package_installer.ps1` (requires Inno Setup). A portable zip can still be
built with `tools/package_release.ps1`, but it is not published.

## Issues

Bug reports should include the version, Windows version, display scaling, and
relevant lines from `%APPDATA%\desk-pet\config\desk-pet.log` (the log starts with
the version and OS details).
