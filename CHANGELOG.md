# Changelog

## [0.1.4] - 2026-12-05

### Added

- Play mode: the tray/context menu can start a 20-second session where the pet
  chases the mouse cursor and pounces on it.
- Head pats: hold the upper part of a pet for 0.7 seconds to pet it instead of
  poking; pats raise affection and spawn hearts.
- Per-pet affection with four moods (嫌弃 / 还行 / 亲昵 / 黏人). Mood changes the
  pet's speech weighting, how often it approaches the cursor, and the tray
  tooltip.
- Stats and achievements: pokes, pats, throws, best throw distance, fake
  deaths, play sessions and eight achievements; unlocked achievements
  announce themselves with a bubble.
- Many more lines for all three pets, including petting, play and achievement
  barks.
- Fullscreen app detection: the pet hides itself while a fullscreen app is in
  the foreground on its monitor, and comes back afterwards. The behaviour has a
  menu toggle and is independent of the user's own show/hide state.

### Changed

- Idle animations now schedule the next wakeup from the animation frame rate,
  instead of polling at a fixed 20 Hz.
- The log file records the version, Windows build, architecture and config
  directory at startup.
- The executable carries company, internal name and comment metadata.
- Pushing a `v*` tag now builds, tests, packages and uploads the Windows zip
  through GitHub Actions.
- The tray menu and context menu gained a 逗它玩 / 别逗了 toggle and a
  全屏时隐藏 toggle.
- The tray tooltip now shows the current mood.
- Version bumped to 0.1.4.

## [0.1.3] - 2026-12-05

### Fixed

- Audio now re-opens the default output device when Windows switches devices
  (headphones, monitors, USB audio) and retries later if no device was available at startup.
- Launching a second copy now shows an explanatory dialog when the running instance
  cannot be recalled (for example, the first copy is elevated).

### Changed

- Audio device checks are rate-limited to avoid enumerating output devices on every sound.
- The audio backend no longer writes its own drop warnings to stderr in the GUI build.
- Version bumped to 0.1.3.

## [0.1.2] - 2026-12-05

### Removed

- Optional wgpu/GPU renderer and the `gpu` Cargo feature; desk-pet is CPU-only from 0.1.2.

### Changed

- Mimic sheet is cropped to the 96x64 character viewport (decoded memory ~15.9 MiB -> ~4.6 MiB).
- Last Tick sheet keeps only the 13 used rows (decoded memory ~15.8 MiB -> ~2.8 MiB).
- Decoded sheets and bubble banks are cached per pet; switching back reuses them.
- Version bumped to 0.1.2.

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
- Windows CI for format, lint, test, and release builds.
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
