# native

The native launcher, the default form of Outpost Tools: the world preview's window (`preview/`) with the launcher's Home, calling `app`'s api in process.

## Structure

- Home (`src/home.rs`) is the floor of a stack of pages (`src/pages/`): profile, add a mod, server, set-up, and `from_file.rs` for a profile from a profile file.
- Each page has its own file with its state and its `build`. `LauncherHome::page_frame` draws them and gives them the title line and its back action.
- `Cargo.toml` takes mere-ui from GitHub by tag and `preview` by the path `../preview`. The README, under Building, says how to patch mere-ui with a local checkout.
- The program uses a data folder beside it when no pack repository is given or found above it.
- The window place is kept in its own file next to the page launcher's `window.txt`, because the two are written differently.
- `--shot` draws one frame offscreen from the fake api and the fixed clock, so a picture never asks the real api.

## Words

- The page's `text` object in `index.html` is the source of truth for every sentence. Change it there first, then in `src/text.rs`, which follows it line by line.

## Bridge to the api

- `bridge.rs` calls the api in process with the same method, path, body and origin as the page. The api's own checks (a POST only from the page's origin) pass as they do for the page.
- Each request runs on its own thread, so the window never waits on a slow answer.
- A request that panics still answers with a 500, so the pending count comes back down and Home never stays busy.
- `fake.rs` answers from a table of status and body by path and records every request. It starts no process and reads no file. Its clock is fixed, so pictures do not depend on the date. Its defaults are Java 25 present and Prism present with one account, so the set-up does not open.

## Home

- The build only records what was asked (`Want`). `act` sends it after the build, so a build never waits on the api. `poll` takes the answers.
- The two columns widen continuously up to `COLUMNS_MAX` (880 px), then stay centred. Under `STACK_BELOW` they stack.
- The servers are asked only beside a pack repository.
- The set-up opens before Home once, from the first start answer that needs it (no Java 25, no Prism, or no account). It is not forced again after the user left it or moved elsewhere.
- A field saves only when left holding another value (the page's `change` event, which fires on mousedown). A save is therefore sent before any navigation. Otherwise a press and release within one frame would let Back drop the edit.
- The launch follow starts only after the Play POST is answered. Otherwise the GET could read the previous launch.
- An answer about a server no longer selected is dropped. A stop that left the server running releases the button after a timeout.
- Runs of the preview tool execute the engine in this process (`world_preview::run`). The `world-preview` repository is found beside the pack or at `WORLD_PREVIEW_DIR`. The glue mod's jar goes on top of the pack's mods. Without the repository, or when the pack's `scripts/common.ps1` cannot be read, Generate says it failed and the reason goes to the log (`lib.rs`).

## Pages

- `pages/add_mod.rs` asks POST `/api/mods/search` `{profile, query}`, `/add`, `/update`, `/file` and `/open`. The search answer may be `{stale: true}` when a newer search overtook it on the api side. Typing asks once after a pause (`PAUSE`) following the last key. An answer to a query the field no longer holds is dropped.
- `pages/from_file.rs` asks POST `/api/profiles/pick` (`{}` when no file is chosen), `/read` (422 unreadable) and `/install` (409 `prism-running` while Prism runs). It polls GET `/api/profiles/install` for idle, installing, done or failed. Add is refused while Prism runs, because Prism would write its own instances over the new one.
- `pages/profile.rs`: the memory bar keeps each end between 1 GB and the maximum the PC leaves free. Keys and pointer move an end by half a gigabyte. Every change is saved at once (a drag, on release). The words under the bar choose the fullest reading that fits and slide so none overlaps another.
- `pages/setup.rs`: the set-up has three steps (Java, Prism, sign-in). Inside a zip nothing can work because downloads would be lost, so only the way out is shown. A Prism seen as running and then gone with no account returns to the sign-in sentence and button.

## Reading the api

- `model.rs` reads the api's JSON by hand, because serde_derive is not available offline.
- Numbers are formatted like JS `toFixed` plus unary plus: round half up on the exact value, whole numbers without ".0". Ties exist only for values a binary float holds exactly (x.25 and x.75 at one digit, x.5 at none).
- Relative dates mimic `Intl.RelativeTimeFormat('en', {numeric: 'auto'})`.
- The profile order is last played first, then by name compared without case.
- `skin_view.rs` follows Mojang's skin layout. In the 64 x 64 form: head front at (8, 8), hat (40, 8), body (20, 20), right arm (44, 20), right leg (4, 20), left arm (36, 52), left leg (20, 52), with outer layers below. The old 64 x 32 form has no left limbs and mirrors the right ones.
- The api decodes the skin PNG with a full inflate, because mere-png reads only the blocks its own encoder writes.
- `icons.rs` draws only the back arrow (Pixelarticons arrow-left). Play, stop and settings icons come from the preview bar's own icons, the same paths as the page.

## Tests

- `cargo test` uses a fake api and a fixed clock. It starts no game, server or script. Pictures go to `native/target/tmp`. Those worth keeping are copied by hand to `docs/shots`.
- The preview's pictures need a world preview out folder at `PREVIEW_DATA_DIR`. They are skipped without it.
- `tests/api_smoke.rs` is the only place the real api is built. It uses a folder under `target` as its repository, so nothing of the pack is read.
- `tests/real_mods.rs` exercises the real api with a temporary Prism folder, real jar files and canned Modrinth, Fabric and browser answers (`api::mods::canned`). Nothing is fetched or started.
- `tests/real_run.rs` is ignored by default. It starts a game server, takes minutes and writes into the launcher's preview folders. Run it with `cargo test --release --test real_run -- --ignored --nocapture` and `OUTPOST_REPO` naming the pack repository. Without that variable it is skipped.
