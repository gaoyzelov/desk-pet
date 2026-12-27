# Third-party notices / 第三方声明

## Project code

desk-pet is Copyright (c) 2026 gaozelov and is licensed under the Apache License 2.0.
See `LICENSE` for the full text.

The Apache-2.0 license applies **only to source code authored in this repository**.
It does not relicense bundled third-party artwork or fonts.

## Bundled assets

| Asset | Author | License | Runtime use / notes |
|---|---|---|---|
| 栗宝 (red panda) | AI-generated project artwork | See `assets/CREDITS.md` | Embedded atlas and application icon |
| Smiley Sans / 得意黑 | atelierAnchor | SIL OFL 1.1, Reserved Font Names `<Smiley>` / `<得意黑>` | Embedded for speech bubbles; OFL text: `assets/fonts/OFL-SmileySans.txt` |
| Sound effects | Project code | Original project work | Synthesized at runtime; no external audio files |

See `assets/CREDITS.md` for the source poses and atlas layout.

## Update checks

The release checker uses reqwest with rustls and the Mozilla CA certificate
bundle distributed by [webpki-roots](https://github.com/rustls/webpki-roots)
under [CDLA-Permissive-2.0](https://cdla.dev/permissive-2-0/). SHA-256
verification uses ring. The Windows installer is distributed separately.
