# ADD Effect app icon

The ADD brand mark for ADD Effect, made by ADD Individual Solutions Ltd: the letters "ADD" in white
over a gold bar, on a rounded navy tile, in the ADD brand colours (navy `#0504AA`, gold `#E8A731`
fading to `#C48A18`), with the app's own label, **EFFECT**, in gold capitals under the bar so the
ADD apps can be told apart in ADD Launcher. Every ADD app uses the same mark with its own label. It
replaces EffectCraft's unicorn icon, which is not part of this fork.

The letters ("ADD" and the label) are outlines of glyphs from **Fraunces** ExtraBold (800),
converted to paths so no font is embedded or needed at runtime. Fraunces is Copyright 2020 The
Fraunces Project Authors (github.com/undercasetype/Fraunces) and licensed under the SIL Open Font
License 1.1, which allows its glyphs to be used in artwork such as logos and icons. The icon itself
is covered by the repository's MIT OR Apache-2.0 license; the ADD name and mark are ADD Individual
Solutions Ltd's.

## Label

The label is drawn from Fraunces ExtraBold outlines (overlaps removed with fontTools), cap height
46 units, letter spacing 0.14 em, baseline at y = 374, fill `#E8A731`, centred on the glyphs'
advance widths. A label whose advance width is over 300 units is scaled down to 300; EFFECT is
(scale 0.952). The mark ("ADD" and the bar) is moved up 44 units so the whole group stays centred
on the tile. At 16–24 px a label is unreadable, so those sizes use the plain mark. The 128 px render
is pixel-identical to ADD Launcher's copy (`crates/core/assets/app-icons/add-effect.png` in
DanielPierre2023/craft-launcher).

## Files

- `add-effect.svg`: the master SVG with the EFFECT label (512 grid, corner radius 110), also the
  hicolor scalable icon.
- `add-effect-small.svg`: the plain ADD mark without a label, rendered for the 16–24 px sizes.
- `add-effect-mark-256.png`: the plain mark at 256 px, drawn at the left of the app's header bar.
- `add-effect-1024.png`, `add-effect.ico` (16–256 px), `add-effect.icns`: renders for the
  platforms; the `.ico` is embedded in `add-effect.exe` by `apps/add-effect/build.rs`.
- `add-effect-macos-512.png`: the runtime macOS Dock icon, on Apple's icon grid (tile body 824 of
  1024 px).
- `hicolor/<size>/apps/com.addindividualsolutions.add-effect.png`: Linux theme icons, 16–512 px;
  the 256 px one is also the runtime window icon on Windows and Linux, the 128 px one the update
  prompt's icon.
- `add-effect-nightly.png` (256 px), `add-effect-nightly-1024.png`,
  `add-effect-nightly-macos-512.png`, `add-effect-nightly.ico`, `add-effect-nightly.icns`: the
  Nightly channel's variant, the same mark on a darker navy tile (`#02015C`).

The web app's favicon, `apps/add-effect-web/web/favicon.svg`, is a copy of `add-effect-small.svg`.

App ID: `com.addindividualsolutions.add-effect` (Wayland app ID,
`packaging/linux/com.addindividualsolutions.add-effect.desktop`).

## Regenerate

All renders come from the two SVGs: run `packaging/icons.sh` (librsvg's `rsvg-convert` and python3;
on macOS `iconutil` writes the `.icns`, elsewhere python3 does).
