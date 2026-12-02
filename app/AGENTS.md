# app

The shared api (Prism instances, mods, servers, Java, skins) with the Windows reads, plus the page launcher: a frameless window that shows `index.html`.

## Layout

- `src/api.rs` routes each request to one file in `src/api/`.
- `profiles.rs` holds Prism instances. `mods.rs` holds a profile's mods, over `instance.rs` and `modrinth.rs`. `dev_server.rs` is the test server. `preview.rs` is the world preview. `key_value.rs` reads and writes the settings files.
- `screens.rs` answers what the native screens ask: the servers folder, a server's EULA, links, Prism's accounts and skins. `server_run.rs` starts and stops those servers, behind a runner the tests replace. `servers.rs` is a server on disk.
- `prism_setup.rs` holds the set-up routes of Prism and sign-in, over `prism_portable.rs`. `pack_file.rs` makes a profile from a profile file, over `mrpack.rs`.
- `src/system.rs` holds what is read from Windows.
- The library holds the api. The `app` binary (feature `window`) puts a tao/wry window in front of it. `native` puts its own window in front of the same answers. `icon.rs` lives in the library so both windows show the same taskbar pixels.

## Pack repository and standalone

- The program can drive one pack repository. `--repo <dir>` names it. Without `--repo`, it is the first folder above the program that holds `scripts\common.ps1`. That is how a prod copy, built inside the pack's snapshot, finds it.
- With a pack repository, the program reads:
  - `scripts/common.ps1`: `$DevServerDir`, `$PreviewDir`, `$PreviewExports`, `Find-Prism`, `Build-GlueMod`;
  - `scripts/dev-server.ps1` and `scripts/rcon.ps1`, for the test server;
  - `pack/`, for the world preview;
  - `run/`, for the log `run\launcher.log` and the window's data in `run\app`.
- Without a pack repository, the program runs standalone. Everything is written under `data\` beside the program: `launcher.log`, the window's files, `java\`, `prism\`, `prism-data\`. A folder handed to someone holds it all. The test server and the preview say they are not available.
- The folders and Prism's program are asked once of `scripts/common.ps1`. Only a success is cached, so a pack fixed while the launcher runs is seen without a restart. Without a pack, PowerShell never starts.
- The world preview's repository is looked for beside the pack repository, or at `WORLD_PREVIEW_DIR`. It is the engine only. It stays a repository of its own so others can use it alone to generate worlds. Every interface of the preview lives here.
- Cutting the remaining ties to the pack is the work listed in the README under "Not built yet".

## Window and page launcher

- `src/main.rs`, no argument: opens the window. `--serve <port>` runs without a window on `http://localhost:<port>` for `shots.ps1`, and stops 90 s after the last request (the page pings every 10 s). `--devtools` opens the browser tools on F12.
- The page reaches the api through the window's protocol `http://launcher.localhost/`. No port is open, so nothing else on the machine can call the api.
- The window has no frame. The page draws its own bar and sends `minimize`, `maximize`, `close`, `drag` or `resize:<edge>` as one word through `window.ipc.postMessage`. It hears the window state through `window.shell`. The window buttons and resize edges are drawn only when `window.ipc` exists (not in a plain browser or a capture).
- A close asked of the page (Alt+F4, taskbar Close) waits for the page's answer, because a map may be computing. A second close within a few seconds closes anyway. Closing the window quits the whole launcher, preview included.
- The window position and size are saved as one line of numbers. The size kept is the one before maximising. A saved place is used only when it is still on a screen.
- `system.rs`: processes are listed with their command lines in one look per question. "Shows a window" means .NET's main window (a visible window that belongs to no other); the game has one once loaded. A second launcher brings the first's window forward and exits, through the named lock `Local\outpost-tools` shared by both forms.
- `index.html` is found by going up from the program to the first folder that holds it, and is read at each load, so a page change needs no build.
- `index.html` carries IBM Plex Mono (SIL OFL 1.1; Latin1 cut in two weights plus the Pi cut for arrows) as base64, and icons drawn after Pixelarticons (MIT). Licences are in `THIRD-PARTY.md`.
- The look is the world preview's: two grounds (black or almost white), one grey hairline, square corners, no shadow, current item in reverse. The close button turns red under the pointer, as on Windows. Rows hover with a faint light that does not mean clickable, so only buttons take the hand.
- The title bar is the page's own. A double click on it maximises. A mousedown elsewhere on it starts the native drag, so Windows snaps the window to screen edges. The bar is three columns with equal side widths (the wider of brand or window buttons sets both).
- The views condense to icons when the bar lacks room. The test uses the names' own width whether the tool is open or not, so switching tools never changes the bar.
- The page is a window, not a document. Ctrl+wheel, pinch and Ctrl +/- zoom are blocked. Ctrl+0 is left alone to undo a zoom the browser kept. The browser context menu is suppressed except in fields.
- Two tools share the window: the launcher and the world preview in a frame from its own server. The preview is offered only when its repository is there. It starts the first time it is chosen: the launcher's server starts it and the page polls `/api/ping` until it answers, then sets the frame source. The preview's views and shape arrive from the preview page. A click is sent back as a click on its own tab.
- The page pings `/api/ping` every 10 s. It refreshes on window focus, because a game may have changed what runs and what was played.
- The server only knows Prism was started. The page asks every second for the launch state (pack sync, game loading, window, or the reason there is none). There is one launch at a time. Settings are locked while Prism runs.
- Settings save on field blur or slider release. A server open-target without an address is not saved until the address is typed. Typed numbers are clamped by a capture-phase `change` listener that runs before the fields' own. An empty field takes its minimum. The memory default leaves a quarter of the machine's memory to the system.
- The dev server row starts it in a console window of its own. Its settings are refilled only when the server's state changes, so values typed into a stopped server are not overwritten. The row is refreshed every few seconds because the server window can stop it too.
- `shots.ps1` starts the launcher without a window (`launcher --serve`) on its own port. It drives a headless Chromium browser (Brave first, then Edge) over the DevTools protocol, with a profile folder of its own, so the user's own browser, tabs and sign-ins are never touched.
- A page tells `shots.ps1` it is drawn by setting `data-ready="1"` on its root element once everything it fetched is drawn. A capture on load is not enough, because the data arrives after.
- A shot is a hashtable: `Name`, `Path` (default `/`), `Size` (default `'1100,760'`), `Scheme` (dark or light), `Eval` (JavaScript run once ready), `Wait` (ms), `Stay` (reuse the previous page), `Until` (JavaScript condition), `Scale` (pixel density), `Clip` (CSS selector, with `Pad` pixels), `Url` (any address, local files included).
- Without `-Shots` a usual set is taken. `-Repo` is passed as `--repo`. Without it the page draws with the errors of a launcher without a pack. Pictures land in `run\shots`, not versioned. The script builds `app` first when cargo finds it out of date.

## Api core

- `api.rs` `route` is the one entry for every request (window protocol or local server for captures). `api/screens.rs` answers first and returns `Ok(None)` for what is not its own.
- POST needs the page's own origin. GET answers any origin.
- A request that panicked leaves the lock poisoned, and the next requests carry on.
- Failures are logged to `run\launcher.log`, the only trace once the window is gone. The log time is seconds since 1970 in UTC.
- The count of mods with a newer version per profile comes from the last Modrinth look (`api/mods.rs`). Home reads it with the profiles and never asks the network. A profile not yet looked at has no entry.
- `memory.rs`: the memory figure is physical RAM only. Swap is not memory a game can count on.

## Test server and servers

- `api/dev_server.rs`: the dev server is `scripts/dev-server.ps1` in a console of its own. Its state is read from the processes and `logs/latest.log`. It is stopped with "stop" over RCON.
- A console open with no server child is either before the server (download, mod sync) or a finished script waiting to be read. Only a long quiet means it ended.
- Its settings live in `launch.json` (how Java starts) and `server.properties` (written by the script on its first run, with the RCON password). Properties are validated and written only once that file exists. Settings change only while the server is stopped.
- The program never accepts the EULA for the dev server. The page only says where.
- `servers.rs`: a server is a folder of the servers folder with an `outpost-server.json` file. A folder without it is not a server. A broken one is reported in `errors`.
- A server is built in a staging folder and renamed at the end, so a crash leaves no half server. The listing ignores the staging folder.
- The Fabric launcher jar is saved under a name that does not start with `fabric-server-`. `dev_server.rs` recognises the test server's Java process by `<folder>\fabric-server-` in its command line. Other servers are recognised by the jar's whole path, since several servers run the same jar name.
- Only the user's press of Accept writes `eula=true`. Making a server and starting one never do. Starting refuses until it is accepted.
- The player list comes from this run's `latest.log` ("joined the game" / "left the game"). The log is rewritten at each start, so an older write time is the last run's.
- A mod goes to a server by Modrinth's `client_side`/`server_side`: copied when the server side is not unsupported, left out when unsupported, kept without proof when nothing says which side. A mod unknown to Modrinth is kept.
- `server_run.rs`: a started server is held with its console input. A stop writes "stop", waits for the save, and kills only after the timeout. The process sits behind its own lock, so a waiting stop does not block requests that only read state. A server that ended on its own is dropped from the held list.
- `screens.rs`: a request with no `id`, or id "dev", is the dev server. Other servers are named by their folder name, never by a path.
- Changing the servers folder is refused while a server of the present folder runs, because it would vanish from Home while its process goes on.
- Accounts are read from Prism's `accounts.json` for names and the active flag only. Tokens are never read into an answer or written. The account Outpost Tools uses is kept in `run/app/account.txt` and given to Prism with `--profile`. Adding an account and signing out wait for the Microsoft sign-in, which is not built.

## Mods and Modrinth

- `mods.rs`: a mod on the profile page is named by its file (`id`), the only thing known of a jar Modrinth does not know. The add-a-mod page names a Modrinth project. `update` takes either.
- The jar removed last is kept aside for `restore` until the next change of the mods. The undo record is kept in the instance's folder, not the game's, because a link in the game folder can lead to a folder the pack shares.
- Everything outside the process sits behind `Outside`, so tests answer from a table.
- Failures answer 409 when Minecraft runs (files are held; looking is allowed, changing is not), 503 when the network cannot be reached, 422 when the request cannot be done (no fitting version, file already there), 404 when nothing is there.
- Adding fetches and checks everything before writing, so a mod and what it needs arrive together or not at all. A jar is written beside its place and moved in one step.
- Changing the game version is not offered. The page shows the one it has.
- `mods/search.rs`: the search is asked at each pause in typing. It costs one search call plus one call for the versions the rows need. Answers are cached a few minutes by (query, game version, loader). The profile's jar lookup is cached once per set of files. A search overtaken by a newer one stops before its second call and answers `stale`.
- `modrinth.rs`: the client sits behind `Http`. Tests use fixtures of real answers in `tests/fixtures/modrinth`. The live call is `#[ignore]`.
- Resolution takes the newest release for the game with Fabric, else beta, else alpha. Required dependencies are followed recursively, once each. Optional and embedded ones are left out. A declared incompatibility fails the add. Only the new mods' declarations are known, so an installed mod that declares itself incompatible with a new one is not found.
- For updates, a mod installed as a release moves only to a release. A beta or alpha is offered only to a mod already on one. A file Modrinth does not know gets no updates.
- The "Add a mod" list uses Modrinth's relevance order.

## Profiles and instances

- A profile is a Prism instance. `profiles.rs` reads and writes its settings in `instance.cfg`, so the page and Prism agree. They are locked while Prism runs.
- A launch is followed through Prism's processes. The game is Java started by Prism with the instance's folder in its command line. Prism alone with nothing under it is showing a window of its own, which after the step before the game is that step's error. Once the game was seen, its end is a stop.
- The least memory is optional, at least 1 GB and never above the most. A missing key stays missing, because Prism has its own default. A copy with no Prism or no profile yet simply has none.
- `instance.rs` writes the instance folder directly: `instance.cfg`, `mmc-pack.json`, an empty game folder, and `mods` for Fabric. It uses Mojang's version list and Fabric's loader list. Nothing starts Prism or Java. The game downloads at the first Play.
- Prism must not run while it writes, because Prism keeps its instances in memory and would not see the new one.
- The folder is the name's slug, with `-2`, `-3` when taken. It is claimed with a plain create, so an existing folder is never touched.
- `mmc-pack.json` is written in Prism's own layout (4 spaces, sorted keys, final newline), so Prism rewrites nothing at its next start. Prism adds LWJGL and Minecraft's requirement when it first resolves the game. A loader change keeps what Prism added.
- `instance.cfg` is written by the same `Cfg` that edits it later, so quoting is one.
- A new profile starts with a 2 GB maximum for the plain game, 3 GB with the performance mods (Sodium, Lithium), and a 1 GB minimum for both. The 3 GB and 1 GB are not validated.
- Modrinth projects are named by id, because the slug can change.

## Profile files (`.mrpack`)

- Prism's own import always shows its window, so `mrpack.rs` installs by writing the instance directly. Dependencies give the game and loader. `files` are downloaded with hashes checked (https and the format's host list only). Overrides are copied. Progress is reported per mod. Overrides are capped in total size against zip bombs.
- What the pack owns is recorded in `outpost-pack.json` in the instance folder (not the game folder), with the sha1 of each file as written.
- An update replaces or removes a file only while it still matches what the pack wrote. Changed files, added mods and worlds stay. Worlds are written only where nothing exists and never removed. A file the user removed is not brought back unless the pack changed it. The instance's name and memory are untouched.
- An update stages every download and override before touching the game folder, then renames and removes. A failure while staging leaves the instance as it was. A failure while replacing rewrites the record to the pack's files as they are on disk, under the old version number, so running the update again finishes the work.
- `pack_file.rs`: one installation at a time for the whole program (409 `busy`). It is refused while Prism runs (409 `prism-running`), because Prism would write its own instances over ours. `done` and `failed` stay until the next installation starts. Alone, Prism's `instances` folder is created when missing.
- The ignored test `real_pack` installs a real file from the network: `OUTPOST_TRY_MRPACK=<file> OUTPOST_TRY_DATA=<scratch folder> cargo test --lib real_pack -- --ignored --nocapture`.

## Java and Prism

- `java.rs`: the game, the preview and servers need Java 25 or newer (Minecraft 26.x).
- Detection reads each Java home's `release` file and never runs `java.exe`. Places are tried in this order: `JAVA_HOME`, `PATH`, then the scanned folders (official launcher runtime, Prism's java folders, the root's `java/`).
- Downloads are Temurin from Adoptium, checked against the vendor's SHA-256 and size. They are extracted in `<root>/java/.partial` and swapped in, with the old Java renamed aside and restored on failure. A zip with no `release` file never replaces a working Java.
- The JRE is preferred over the JDK because it is about a third of the size. Only "no such package" falls back to the JDK. A network error is reported.
- `java_setup.rs`: `GET /api/java/found` reads files only. The app asks it at start to open the set-up before Home. `GET /api/java` may ask Adoptium for the size (metadata only). There is one download for the whole program. A stop unwinds the download loop, and the thread removes what it had.
- `prism_portable.rs`: Outpost Tools' own Prism is the portable Windows build from GitHub's releases. The program is in `<root>/prism/`. The data (accounts, instances, settings) is apart in `<root>/prism-data/`, given by `--dir`. Replacing the program never touches the data.
- The pinned Prism version is the one checked with. Prism moves to a newer one only when the constant is raised.
- Prism's own updater is switched off by file absence and by `auto_check=false`. Prism settings are preset only where a key is absent, so a choice already made stays.
- A pack's copy still finds Scoop's Prism through its scripts.
- `prism_setup.rs`: `GET /api/prism/found` reads files only. The download exists only standalone (a pack has its own Prism). Sign-in opens Prism's window on its data. It relies on the first-start wizard showing only the sign-in, which holds even if the data folder was removed after the download.

## World preview

- `api/preview.rs`: the preview's server is the sibling repository's (`..\world-preview`, or `WORLD_PREVIEW_DIR`), started on the pack without a window. It watches this process and stops with it.
- The glue mod jar is built by the preview's own `Build-GlueMod` and put on top of the pack's mods, so the section shows the pack's own ores.
- In a prod copy (`prod\current`, staged by `deploy-prod.ps1`), Apply writes the pack of the checkout it was staged from, because each deploy replaces the snapshot.

## Skins

- `skin.rs` reads the skin from Mojang without sign-in: name to UUID to profile to `textures` to PNG. It caches under `<root>/cache/skins`. The PNG and its metadata are written under temporary names and renamed. The metadata holds the PNG's checksum, so a crash between the renames is noticed. Any unreachable answer falls back to the kept copy.
- Pixels are decoded here with `miniz_oxide`, because the PNG reader of `native` handles only stored and fixed-Huffman blocks, while Mojang's PNGs use dynamic ones.
- `skin/mesh.rs` is pure geometry: 12 boxes (6 inner, 6 slightly larger outer) with UVs on the 64x64 image. Units are skin pixels (1 = 1/16 block). Feet are at y = 0, the front faces +z, the character's right is at -x, and v counts from the image top.
- `app` cannot depend on `mere_mesh`. The caller maps these boxes to `Vertex` and draws `inner` then `outer` with a nearest-filtered image material, since the outer layer is mostly transparent.
