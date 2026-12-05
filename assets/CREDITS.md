# Asset credits

## Last tick — 64x64 FREE Pixel Cats animated NPC (current)

- Author: **Last tick** — https://last-tick.itch.io/animated-pixel-cats-64x64
- Price: free / name your own price
- License terms: commercial and personal projects allowed; editing/recoloring allowed;
  credit optional. Do not redistribute the assets as files, resell them, or use them for AI training.
- The sheet is embedded in the executable as part of the software product; the raw PNG is not
  redistributed as a standalone asset pack.
- The raw PNGs are not committed to this public source repository. Download them from the
  author's itch.io page and place them in `assets/pets/lasttick64/` before building.

### Sheet layout (black variant, `assets/pets/lasttick64/black.png`)

14 columns x 72 rows, 64x64 cells. Only rows 0–65 are used; rows 66–71 are empty.

Core rows used by the desk pet:

| Row | Animation | Frames |
|---|---|---|
| 0 | Idle / sit variants (back, side, front) | 4 |
| 1 | Stand / look around | 4 |
| 2 | Walk down | 6 |
| 3 | Walk up | 6 |
| 4 | Walk right (art faces left) | 6 |
| 5 | Walk left (art faces right) | 6 |

Note: rows 4/5 are mirrored in the art. The app deliberately keeps the mirrored mapping,
so the cat moonwalks; swap the rows in `src/anim.rs` to make it walk normally.
| 8 | Run down | 4 |
| 9 | Run up | 4 |
| 10 | Run right | 5 |
| 11 | Run left | 5 |
| 14 | Meow, sit front | 3 |
| 17 | Scratch, sit left | 8 |
| 18 | Scratch, sit right | 8 |
| 19 | Tail wag, sit front | 5 |
| 43 | Yawn, sit front | 7 |
| 44 | Sleep 1, left front | 2 |
| 45 | Sleep 1, right front | 2 |
| 56 | Eat food, stand front | 10 |
| 60 | Hiss front left | 3 |
| 62 | Jump back | 3 |
| 63 | Jump left | 5 |
| 64 | Jump right | 5 |
| 65 | On hind legs | 4 |

## Fonts

- **Smiley Sans / 得意黑 Oblique** by atelierAnchor, SIL Open Font License 1.1.
- Source: https://github.com/atelier-anchor/smiley-sans
- License text: `assets/fonts/OFL-SmileySans.txt`
- Used for all speech bubbles; the font file is embedded in the executable.

## Pumpkin (previous candidate, unused)

- Sprites: Orange Fat Cat by shuaa (megupets.com), CC0-1.0
- Source: https://opengameart.org/node/28130
- Files remain under `assets/pets/pumpkin/` for reference.
