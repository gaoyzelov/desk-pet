# Changelog

## [0.1.1] - 2026-12-05

### Added

- High-DPI scaling for speech bubbles, particle sizes/physics, and particle anchors.
- Full release packaging helper (`tools/package_release.ps1`).

### Changed

- Bubbles and particles are re-rendered/re-scaled when the pet size or DPI changes.
- Version bumped to 0.1.1.

## [0.1.0] - 2026-12-05

### Added

- Gum Bot, Mimic, and Last Tick selectable pets with per-pet speech and synthesized voices.
- Single-instance recall when the exe is launched again.
- Tray pet submenu, size/volume submenus, pet-aware tooltip, and redesigned app icon.
- Windows CI for CPU/GPU format, lint, test, and release builds.
- Project notices, contribution/security docs, and README preview.

### Changed

- Code license changed to Apache-2.0 only.
- About dialog simplified to version, author, repository, and license.
- Last Tick is archived in the public repository per the owner's request, with an
  explicit takedown notice; it is not relicensed as CC0.

### Fixed

- Startup failures now show a dialog instead of silently exiting.
- Animation/sheet bounds, frame composition, CPU cache memory, Win32 handle
  lifetimes, autostart deletion errors, and several smaller robustness issues.
