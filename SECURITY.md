# Security

DeskPet does not use the network, telemetry, or automatic updates. It runs with
the current user's privileges and only writes local configuration/log files.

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
