# Working on Outpost Tools

What is not built yet, how the program works, how to build it, and what is where.

## Not built yet

What stands between today and the goal (download one file, double-click, play):

- **Updates.** Outpost Tools does not update itself, and adds no Start menu shortcut. Prism stays at the version Outpost Tools was checked with; a newer one comes with a new release.
- **Signing.** The program is not signed, so Windows warns once, and Smart App Control blocks it.
- **New profile** and **New server** do nothing yet.
- **The test server and the world preview** need a pack repository beside the program (see Building); without one they say they are not available.

On Home and a profile's page:

- **Update counts.** "N updates" on Home appears once a profile's page was opened in this run. It is not kept between runs, and nothing checks Modrinth in the background.
- **Order.** Home lists the last played first, so a profile never played comes last.
- **Modrinth.** Answers are kept five minutes, with no Refresh, so a new version can show late. A mod whose newest version is for another game or loader shows no number on its Add line. Not yet tried against the live site.
- **Memory bar.** One focus stop serves both ends (Up and Down switch the end). Screen readers are not supported.

On servers:

- **Never run for real.** Start and Stop are tested with a fake runner only.
- **A server started elsewhere** shows as running but cannot be stopped from the window. Closing Outpost Tools leaves such a server running.
- **Failed starts.** Only refusals before the process starts are said (EULA, Java missing, port taken). A server that stops after starting goes back to stopped, with no sentence and no log link.
- **Java missing** is said, but does not lead to the set-up yet.
- **Settings.** After Accept, the server's page is still a placeholder form. Memory is 6 GB unless the profile says otherwise.

Also: the bar's cube is a placeholder icon, and the taskbar may group the window under `outpost-tools` until the program carries a version resource.

## How it works

- It is native Rust, drawn with [mere-ui](https://github.com/louisfifre/mere-ui), a small interface toolkit (Direct2D, no web view). The world preview's maps come from the [world-preview](https://github.com/louisfifre/world-preview) engine, called as a Rust library in its own process.
- The game starts through [Prism Launcher](https://prismlauncher.org/), which keeps the Microsoft sign-in. Outpost Tools only gives Prism commands; you never open Prism to play. The account in the bar is read from Prism.
- Outpost Tools drives its own portable Prism, in `data\prism`, with its data in `data\prism-data`. Prism's own updater is off, and Prism is pinned to the version Outpost Tools was checked with. Prism's first-start wizard is preset so that it shows only the sign-in. The game runs on the Java that Prism downloads for each game version; Java 25 from the set-up serves the world preview and the servers.
- Each profile is a Prism instance. A profile from a file is written as a Prism instance by Outpost Tools itself, the mods downloaded from the addresses the file gives, with their hashes checked. A profile's settings (memory, Java arguments, what it opens on) are written straight into Prism's own files, so the two never disagree.
- A server runs as a Java process that Outpost Tools starts and stops. `eula.txt` is written only when you press Accept on the server's page.
- An older form of the launcher, a web page in a window of its own (`app/` and `index.html`), still exists. Both forms share one api (`app/src/api/`) and never run together.

## Building

The app builds from a clone of this repository alone, on Windows with PowerShell 7 and Rust (`rustup`, stable): cargo fetches mere-ui and the world-preview engine from GitHub, each pinned by a tag in the `Cargo.toml` files.

```powershell
cd native; cargo build --release     # the app: native\target\release\outpost-tools.exe
cd native; cargo test                # its tests; their pictures land in native\target\tmp
cd app; cargo build --release        # the page launcher: app\target\release\launcher.exe
pwsh -NoProfile -File release.ps1    # the release zip: dist\outpost-tools-<version>-windows-x64.zip
```

`release.ps1` builds `native` with the C runtime linked statically, in its own target folder, and zips the program with a README and the licence. It publishes nothing.

`cargo test --test readme_shots` in `native` draws the README's pictures of the screens into `native\target\tmp`, as `readme-<screen>-<theme>.png`; they are copied to `docs/shots/` without the `readme-` prefix. `outpost-tools --shot out.png --tool home|preview --theme dark|light` draws one frame offscreen from sample data, with no window. The world preview's pictures, and the tests that draw them, read a world from a preview's out folder named by `--data` or `PREVIEW_DATA_DIR`; without one they are skipped. `shots.ps1` takes pictures of the page launcher in a headless browser.

`preview/` (the world preview's window) and `relief/` (its relief in 3D) build and test the same way, each in its own folder.

The test server and the world preview drive a **pack repository**, given by `--repo <folder>` or found in a folder above the program that holds `scripts\common.ps1`. It provides `scripts/common.ps1` (the server and preview folders), `scripts/dev-server.ps1` and `scripts/rcon.ps1` (the test server), and `pack/` (the modpack the world preview reads). The world preview also needs a checkout of the `world-preview` repository beside the pack repository or at `WORLD_PREVIEW_DIR`, from which it builds its mod at run time.

### Working on mere-ui at the same time

To try a change of mere-ui before it is tagged, point cargo at a local checkout in a `.cargo/config.toml` at the root of this repository, which git ignores:

```toml
[patch."https://github.com/louisfifre/mere-ui"]
mere-app = { path = "../mere-ui/crates/mere-app" }
mere-draw = { path = "../mere-ui/crates/mere-draw" }
mere-log = { path = "../mere-ui/crates/mere-log" }
mere-math = { path = "../mere-ui/crates/mere-math" }
mere-mesh = { path = "../mere-ui/crates/mere-mesh" }
mere-layout = { path = "../mere-ui/crates/mere-layout" }
mere-ui = { path = "../mere-ui/crates/mere-ui" }
mere-win32 = { path = "../mere-ui/crates/mere-win32" }
mere-png = { path = "../mere-ui/crates/mere-png" }
```

The paths are relative to this repository's root, or absolute. While the patch is there, cargo rewrites the `Cargo.lock` of each crate you build to the local copy: **do not commit a `Cargo.lock` changed by the patch**. Remove the file, then `git checkout -- <crate>/Cargo.lock`, before committing.

## What is where

| Path | What it holds |
| --- | --- |
| `native/` | `outpost-tools.exe`, the default form: the world preview's window with Home and its pages, calling `app`'s api as a library. `src/fake.rs` is the sample data its tests and pictures use. |
| `native/src/pages/` | The pages over Home: a profile, add a mod, a server, the set-up, a profile from a file. |
| `preview/` | The world preview's window, over the world-preview engine; also a program of its own. |
| `relief/` | The world preview's relief in 3D, in a window or as a PNG. |
| `app/` | The api both forms share (`src/api/`), and the page launcher's program. |
| `index.html` | The page launcher's page. |
| `shots.ps1` | Pictures of the page launcher without a window. |
| `release.ps1`, `docs/release/` | The release zip and the README inside it. |
| `docs/shots/` | The pictures of the README. |
| `docs/outside-the-kit.md` | The interface pieces still made by hand outside mere-ui. |
| `THIRD-PARTY.md` | Third-party work this repository carries (the icons). |
