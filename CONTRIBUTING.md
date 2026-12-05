# Contributing

Thanks for taking a look at desk-pet.

## Before opening a PR

1. Run the local checks:
   ```powershell
   cargo fmt --all -- --check
   cargo clippy --all-targets --locked -- -D warnings
   cargo test --locked
   ```
2. Describe the behavior change and the manual smoke test you ran.

## Code style

- Keep `main.rs` as the entry point; library code belongs in `src/lib.rs` modules.
- Prefer small, typed helpers over stringly-typed state.
- Do not add network access, telemetry, or automatic updates without prior discussion.
- New runtime `unwrap`/`expect`/panic paths need a justification and a test.

## Assets

- Gum Bot and Mimic are CC0; keep their source/license files with derived sheets.
- Last Tick is license-restricted. Do not add it to new distributions or remove its
  takedown notice without the rights holder's permission.
- Do not submit assets of unknown origin.
- Fonts must keep their license text and Reserved Font Name conditions.

## Releases

Version tags drive publishing: push a `vX.Y.Z` tag that matches the `version` in
`Cargo.toml`, and `.github/workflows/release.yml` builds, packages and attaches
`desk-pet-vX.Y.Z-windows-x64.zip` to the GitHub Release. The same package can be
built locally with `tools/package_release.ps1`.

## Issues

Bug reports should include the version, Windows version, display scaling, and
relevant lines from `%APPDATA%\desk-pet\config\desk-pet.log` (the log starts with
the version and OS details).
