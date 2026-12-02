# outpost-tools

Outpost Tools: one Windows application that holds Minecraft Java Edition tools in one window (a launcher, the world preview, a test server), shipped without any modpack. This repository is the code, public on GitHub under GPL-3.0; the product's specs are kept outside it, with the packs'.

## Rules that hold everywhere

- No pack of ours in here: no profile, no server address, no path of a real machine. Test fixtures (`native/src/fake.rs`) are examples and may name sample profiles. An example path is written under `C:\Code\`, a user's folder as `C:\Users\someone\`.
- Its name is Outpost Tools in the window title, the bar and the shortcuts. The game's name appears only in sentences about the game, and no Mojang trademark is used in the name or the icon.
- Interface sentences are English, each under a key in its form's catalog: `native/src/text.rs`, `preview/src/text.rs`, `relief/src/text.rs`, and the page's `text` object in `index.html`. A sentence both launchers show reads the same in both catalogs.
- The code carries no comment unless one is obligatory: the `SAFETY` of an `unsafe` block, a constraint from outside the code (Windows, Prism, Minecraft, Modrinth, a format, a crate) that a reader would break without knowing, or the address of a format the code implements. What else a module's code cannot show lives in its `AGENTS.md`.
- Every piece of the interface is a component of mere-ui. A piece still made by hand is listed in `docs/outside-the-kit.md`, with what the kit lacks for it.
- Repository content is English.
- Publishing a release or changing the repository's visibility is the owner's decision.

## Where things live

- `app/`: the api both launchers share, the Windows reads, and the page launcher's program. Its doctrine: `app/AGENTS.md`.
- `native/`: the native launcher, the default one: the world preview's window with Home and its pages. Its doctrine: `native/AGENTS.md`.
- `preview/`: the world preview's window, a library for `native/` and a program of its own; `relief/`, its relief in 3D, built on it. Their doctrine: `preview/AGENTS.md`.
- `index.html` and `shots.ps1`: the page launcher's page and its pictures (`app/AGENTS.md`).
- `release.ps1`: builds the release zip from `native` with the C runtime linked statically, in its own target folder, with `docs/release/README.txt` and the licence, in one folder `outpost-tools` inside the zip. The version is `native`'s. It publishes nothing.
- `docs/shots/`: the README's pictures. `native/tests/readme_shots.rs` draws the screens as `readme-<screen>-<theme>.png` in `native/target/tmp`; they are copied here without the `readme-` prefix.
- `docs/outside-the-kit.md`: the interface pieces made by hand outside mere-ui.
- `README.md`: the install for a user, then how it works and how to build it.
