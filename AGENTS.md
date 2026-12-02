# outpost-tools

Outpost Tools: one Windows application that holds Minecraft Java Edition tools in one window (a launcher, the world preview, a test server), shipped without any modpack. The product's intention, journeys and limits are written in the private pack repository's `specs/launcher.md`; this repository is the code. It is public on the maintainer's GitHub (github.com/louisfifre/outpost-tools) under GPL-3.

## Rules that hold everywhere

- No pack of ours in here: no profile, no server address, no path of the maintainer's machine in code that ships. Test fixtures (`native/src/fake.rs`) are examples and may name sample profiles.
- Its name is Outpost Tools in the window title, the bar and the shortcuts. The game's name appears only in sentences about the game, and no Mojang trademark is used in the name or the icon.
- Interface sentences are English, kept in one catalog per form: the page's `text` object in `index.html`, and `native/src/text.rs`, which follows it line by line.
- Repository content is English. Conversations with the maintainer are French.
- Nothing is pushed or published without the maintainer's decision.

## Where things live

- `app/`: the shared api and the page launcher. `src/api.rs` routes each request to one file per part in `src/api/` (`profiles.rs`: Prism instances; `mods.rs`: a profile's game version, Fabric and mods, over `instance.rs` and `modrinth.rs`; `dev_server.rs`: the test server; `preview.rs`: the world preview; `key_value.rs`: the settings files; `screens.rs`: the servers of the servers folder beside the dev server, the choice of that folder, a server's EULA, links, Prism's accounts and the skins the native screens ask; `server_run.rs`: the start and stop of those servers as Java processes, behind a runner the tests replace; `servers.rs`: a server on disk, its launch command and its stop; `prism_setup.rs`: the set-up's Prism and sign-in routes, over `prism_portable.rs`; `pack_file.rs`: a profile from a profile file, over `mrpack.rs`). `src/system.rs` holds what is read from Windows (processes, the single-instance lock `Local\outpost-tools`, shared by both forms so they never run together). The binary (feature `window`) is a frameless tao window with a wry page, answering the page through its own protocol with no port; `--serve <port>` serves the page on localhost with no window, for `shots.ps1`.
- `index.html`: the page launcher's page, found by going up from the program to the first folder that holds it, and read at each load.
- `native/`: the native launcher, the default one. It is the world preview's window (`preview/`) with the launcher's Home, calling `app`'s api in process. Home is the floor of a stack of pages (`native/src/pages/`: profile, add a mod, server, set-up, and `from_file.rs` for a profile from a profile file, each in its own file with its state and its `build`, drawn inside `LauncherHome::page_frame`, which gives them the title line and its back action). Its `Cargo.toml` takes mere-ui from GitHub by tag and `preview` by the path `../preview`; the README, under Building, says how to patch mere-ui with a local checkout. Its tests (`cargo test`) use a fake api and a fixed date. They start no game, server or script, and write their pictures to `native/target/tmp`. The preview's pictures need a world preview out folder at `PREVIEW_DATA_DIR`, and are skipped without it.
- `preview/`: the world preview's window, a library for `native/` and a program of its own, over the `world-preview` engine taken from GitHub by tag. Its tests never run the real engine; those that draw a world need an out folder at `PREVIEW_DATA_DIR`, those that compare with the engine's page also need the `world-preview` checkout beside this repository (or `WORLD_PREVIEW_DIR`, or `WORLD_PREVIEW_HTML`) and Node, and one reads the pack repository named by `OUTPOST_REPO`. Each is skipped without what it needs.
- `relief/`: the preview's relief in 3D, in a window or as a PNG, built on `preview/`. Its test needs an out folder at `PREVIEW_DATA_DIR`, and is skipped without it.
- `release.ps1`: builds the release zip a friend downloads (`dist/outpost-tools-<version>-windows-x64.zip`, C runtime linked statically, with `docs/release/README.txt`); it publishes nothing.
- `docs/shots/`: the README's pictures: the screens are made by `native/tests/readme_shots.rs` (`readme-<screen>-<theme>.png` in `native/target/tmp`), then copied here without the `readme-` prefix.

## The pack repository

Until profiles are data of Outpost Tools' own, the program drives one pack repository, given by `--repo <folder>`. Without `--repo`, it uses the first folder above the program that holds `scripts\common.ps1`, which is how a prod copy with Outpost Tools built inside the pack's snapshot finds it. Without `--repo` and without a pack repository above the program, Outpost Tools runs **standalone**: its data in `data\` beside the program (the log `data\launcher.log`, the window's files, `java\`, `prism\`, `prism-data\`), Prism portable given `--dir data\prism-data`, and the test server and the preview say they are not available. With a pack repository, it reads from that folder:

- `scripts/common.ps1`: `$DevServerDir`, `$PreviewDir`, `$PreviewExports`, `Find-Prism`, `Build-GlueMod`;
- `scripts/dev-server.ps1` and `scripts/rcon.ps1`, for the test server;
- `pack/`, for the world preview;
- `run/`, for the log (`run\launcher.log`) and the window's data (`run\app`).

The world preview's own repository is looked for beside the pack repository, or at `WORLD_PREVIEW_DIR`. It is the engine only, the generator that makes a world's maps, and stays a repository of its own so others can use it alone to generate worlds; every interface of the preview lives here (decided with the maintainer, 2026-11-15). Cutting these ties is the work listed in the README under "Not built yet".
