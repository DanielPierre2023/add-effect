# Upstream sync

`UPSTREAM_COMMIT` is the commit of storytold/effectcraft that ADD Effect was last taken from
(EffectCraft 0.25.1). The weekly sync reads it, renames the newer upstream changes the same way and
merges them, then moves it forward.

## Renames

| Upstream | ADD Effect |
|---|---|
| EffectCraft (display name) | ADD Effect |
| `effectcraft` (binaries, packages, folders, kebab ids, MCP server and tool names) | `add-effect` |
| `effectcraft_` / `_effectcraft` (Rust crate names, snake ids) | `add_effect_` / `_add_effect` |
| `EffectCraft<Name>`, `Effectcraft<Name>`, `…::EffectCraft` (identifiers, WiX ids) | `AddEffect<Name>`, `…::AddEffect` |
| `effectcraft<Name>` (camelCase) | `addEffect<Name>` |
| `EFFECTCRAFT_` (environment variables) | `ADD_EFFECT_` |
| `EFFECTCRAFT` (the name in capitals, e.g. the demo project's title layer) | `ADD EFFECT` |
| log targets `effectcraft=info`, `starts_with("effectcraft")` | `add_effect=info`, `starts_with("add_effect")` (module paths are snake case) |
| `_effectcraft-cli` (completion files) | `_add-effect-cli` |
| `ai.storyteller.effectcraft` (bundle, app and desktop id) | `com.addindividualsolutions.add-effect` |
| storytold/effectcraft (any case), getartcraft.com/apps/effectcraft | DanielPierre2023/add-effect |
| storytold/effectcraft-plugins (the plug-in Library's catalog) | DanielPierre2023/add-effect-plugins |
| storytold/craft-libs (Cargo.toml, Cargo.lock, `xtask/src/pdf_deps.rs`) | DanielPierre2023/craft-libs, same revisions, plus a `[patch."https://github.com/storytold/craft-libs"]` for the craft-libs crates storytold/filmcraft names |
| `CARGO_BIN_EXE_effectcraft…` | `CARGO_BIN_EXE_add-effect…` (Cargo keeps the dash) |
| `Programs\ArtCraft\EffectCraft`, MSI suite folder `ArtCraft` | `Programs\ADD\ADD Effect`, `ADD` |
| "ArtCraft Launcher" | "ADD Launcher" |
| Manufacturer / vendor / developer Learning Machines LLC | ADD Individual Solutions Ltd |

"a ADD" in English text becomes "an ADD". The new name has a hyphen, so code that splits on `-`
must not cut it: scripting's BridgeTalk treats `add-effect` and `add-effect-<version>` as this app
(`crates/script/src/prelude.js`). The WiX UpgradeCode and the `AddEffectApp` component GUID
are ADD Effect's own and must never take upstream's values. The display name has a space: quote it
in shell scripts.

## Kept as upstream wrote them

Projects, user files, plug-ins, scripts and the shared craft-libs crates depend on these:

- the project formats (`.ecproj` and its XML copy `.ecprojx`, whose root element is
  `EffectCraftProject`; `craft-ecproj-format`) and their MIME type `application/x-effectcraft`;
- the user file formats: templates (`effectcraft-template`), keyboard shortcut sets
  (`effectcraft-shortcuts`), animation presets (`effectcraftAnimationPreset`) and exported guides
  (`effectcraftGuides`), so files made with either app open in the other;
- the web build's JavaScript API `window.effectcraft` / `self.effectcraft`, so scripts written for
  it keep working;
- plug-in ids `org.effectcraft.*` (the example plug-in, the catalog example); the plug-in ABI's
  `ec_*` exports never named the app;
- craft-libs identifiers: `craft_update::suite::EFFECTCRAFT`, `craft_doc::Kind::EffectCraft`;
- other storytold repositories: storytold/filmcraft (a git dependency), storytold/egui and
  storytold/winit (`[patch.crates-io]`), craft-fonts, the photocraft corpus, the After Effects
  test corpus `storytold/effectcraft-corpus` (`crates/aep/tests/fixtures/corpus.lock`),
  craft-contrib, and links to numbered upstream issues;
- data files, byte for byte: test fixtures (`crates/*/tests/fixtures/`,
  `crates/engine/src/tests/fixtures/`), the bundled presets in `crates/engine/presets/`, the
  plug-in catalog example `examples/plugin-catalog/example-entry.json`, and the test font names in
  `crates/text/src/fonts/tests.rs`. A rename script must skip them;
- authorship: `*.attribution` sidecars, `contributors/`, "EffectCraft contributors" in
  ATTRIBUTION.md and the licences; upstream's screenshots in `docs/images/` (names and links); test
  fixture paths of upstream's nightly launcher layout (`ArtCraftLauncher/nightly/profiles`) and the
  Flatpak launcher path `xdg-data/ArtCraft/versions`.

## Not taken from upstream

- The ArtCraft brand: `docs/brand/`, the header's ArtCraft logo and Discord button, the Help menu's
  Discord, ArtCraft website and home-page items (`help.discord`, `help.website`, `help.appPage`,
  `help.sibling`), the About window's and Home page's community and sibling-app links, and the
  Discord, getartcraft.com, SonarCloud and "Crafting Apps" parts of the README and docs.
- The engraved-unicorn app icon: `assets/app-icon/` is the ADD mark, rendered by
  `packaging/icons.sh` (rsvg-convert); `nightly-provenance.json` belonged to the unicorn and is
  gone. The macOS DMG background is recoloured in the ADD colours and its Finder layout
  regenerated; the web favicon is the plain ADD mark.
- Upstream's workflows (`.github/workflows/*`), `.github/dependabot.yml`, the nightly-signing policy
  and Linux public key, their contract test (`packaging/nightly-release-tests.py`, and its line in
  `packaging/nightly-tests.py`), `docs/nightly-release-preparation.md` and
  `sonar-project.properties`. CI is `.github/workflows/build.yml`.
- LICENSE-MIT, NOTICE, README.md, AGENTS.md's "This repository" section, ATTRIBUTION.md and
  `docs/releasing.md`'s first section carry ADD's own text: merge upstream changes into them by
  hand.

## ADD's own additions

- `crates/engine/src/home/links.rs`: only this repository and its issue tracker. The header's
  Feedback button (Help › Provide Feedback…) and GitHub button, the About window's credit line
  ("Made by ADD Individual Solutions Ltd, based on EffectCraft.") with "Report a problem" and
  "Source code on GitHub", and the Home page's "Help and feedback" card.
- Self-update from this repository's releases, with the ADD icon, navy accent and developer
  (`UPDATE_APP` in `crates/ui-egui/src/lib.rs`); the Windows version resource's CompanyName and
  LegalCopyright (`apps/add-effect/build.rs`).
- Romanian (`ro`, "Română"): the menu, panel and effect-name catalogs in `crates/ui-egui/src/i18n.rs`
  and `crates/ui-egui/src/i18n/`. New upstream strings need Romanian rows there; the
  `missing_translations_report` test lists what is missing per language.
