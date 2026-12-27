# Security

DeskPet runs as the current user and sends no telemetry. At startup it checks
the public GitHub release metadata over HTTPS unless disabled. The manual
menu action uses the same endpoint. This exposes normal network metadata such
as the IP address, user agent, and a release ETag to GitHub. No machine ID,
local settings, desktop content or system activity is sent.

Only after user confirmation can the client fetch a release installer. Downloads
are confined to the built-in repository and GitHub HTTPS asset hosts. The
expected file size, GitHub asset SHA-256 digest, release checksum and the
locked local file must agree before an install prompt is shown. An independent
confirmation is required to start the installer. No downloads are launched
from saved metadata or arbitrary release URLs.

The digest and checksum share the same release publisher. They detect corruption
and mismatched artifacts but cannot protect against compromise of the release
account or build process. The installer is not yet Authenticode-signed. Do not
publish untrusted builds or share a release token with the app.

## Reporting

- For a vulnerability, use [GitHub Security Advisories](https://github.com/gaoyzelov/desk-pet/security/advisories)
  if available; otherwise open an issue with a minimal reproduction.
- For a copyright/asset takedown request, open a GitHub issue and identify the file.
  We will remove the material promptly after verification.
- Do not include personal paths or unrelated data from logs in public reports.

## Scope notes

- Settings live in `%APPDATA%\desk-pet\`.
- Enabling autostart writes `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\desk-pet`.
- The installer and exe are currently unsigned; verify downloads against the
  release `.sha256` file before running them.
