# preview

The world preview's window: a library for `native/` and a program of its own, over the `world-preview` engine taken from GitHub by tag.

## Shell and layout

- The shell (`shell.rs`) only records presses (`Press`). The application acts on them after the build, because a frame may build up to three times and recording is idempotent.
- The state shares `history`, `before` and the pace with the application by reference-counted copies, because the application compares the state to a copy at each build pass.
- The state, run and timers continue while Home is shown. The launcher only hides the preview frame.
- Tool-option slide state is kept in step with `mode` and repaired when the bar is built.
- The window's minimum size is one rule, `MIN_SIZE`, derived from the narrow bar and the two stacked panels with `panels::MIN_WIDTH`. The window, the command line and the application all use it. A `--size` below it is raised with a warning.
- Side panels are fluid (`panels.rs`). Each is as wide as its content wants and the middle column gets what is left. The map is a square of side min(middle width, column height - under strip). When both panels plus the map's minimum do not fit, the panels stack under the stage and each becomes one whole scroll area.
- The map's side is computed from the window size before layout, because the square needs the column's height. The section view's box and the cut look are also computed before layout, since the look is settled against the box before anything reads it.
- Panel widths set by hand live for the session only. A panel grip drag is read until the press is over, not only while held, so the last movement before release is not lost. A double click restores the natural width.
- `panels.rs`: only a few widths are set by hand. The stacking width, the minimum window size and the bar threshold derive from them and from `overflow.rs`. The settings field column derives from the widest number text. Rows are built with the same constants as the shell, so natural widths follow them. Panel widths never depend on run data. After panel widths are rounded down, leftover pixels go back one at a time to the panel that lost most, so the stage stays at its minimum.
- The settings list keeps a gutter for its scrollbar, and the filter row uses the same gap. The gutter appears one frame late, hence the repeated builds. Stacked, the column's scroll serves filter and list, with no scroll area nested in another.
- A setting's help is a panel opened by "?" over its row. It stays open until closed. Escape closes it after an open menu and a focused field have had theirs.
- Generate's split action width is whole pixels, because a fractional width smears the 1 px line of the split. Both choice lists take the whole row width as the last frame laid it out.
- The 3D strip puts levels and Export on one line only from a measured width (levels and Export take 283 px, leaving the text about 140). Narrower, the text takes the first line and the levels go below it. Below a second width the levels use short words.
- The 3D view is a canvas that only takes the orbit's drag and wheel. The scene is a mesh the app draws into its rect before the interface list. A drag that leaves the square keeps turning. A full circle is one square's side of drag.
- While a run is under way, the map, 3D view and cut are dimmed to 0.3 opacity (the ground at 0.7 over them). The run's first sketch lifts it. The note is drawn after the veil, so the veil does not dim it.
- A map stopped at a coarser detail cannot give the views that need full detail. The shell falls back to the biomes view. The 16-block detail is out of reach past 32,768 blocks of area.
- In the section view the figures are not built, because they would describe the map. The right list holds the cut's ores. Stacked, the right column is one scroll and its list block takes no free height.
- List filtering also matches ids, so a mod's name finds its biomes. Absent biomes are listed by name only and are not selectable. Structures come in two parts (surface, underground), each with a line selecting the whole part. The pick line keeps two lines, so the first choice does not move the rows under the pointer.
- `view_filter.rs`: the "This view only" relation maps each view to groups of `text::GROUPS` in one table indexed by `PreviewState::view`. The section's ores group is not built, so the section lists caves and relief. Group 4 relates to no view and is always hidden when the filter is on. Changing the filter resets the panel scroll, because the old offset points into a list that no longer exists.
- `home.rs`: Home is a trait the launcher host fills. The standalone preview shows a placeholder. The first-start set-up hides tools and account from the bar.

## Bar

- `bar.rs`: the title bar mirrors the launcher page's `#titlebar`. Icon paths come from the launcher page and Pixelarticons (MIT, see `THIRD-PARTY.md`).
- The native bar drops the page's 1 px bottom border on purpose (floating header). It keeps the 1 px bottom padding, so parts stay where the page puts them.
- The views' arrangement follows the preview tool whatever tool is shown, so views do not shuffle during the slide. The brand's parts follow the tool on show.
- `overflow.rs`: the bar gives up in this order when narrow. In the preview tool: the account name (an ellipsis stub, then gone); the greyed views into "More"; the other views from the strip's end into "More" (the pressed one stays); the tools sit left after the settings button; 2D/3D go into "More". In Home the brand word stays, and only the account goes.
- A form is taken only once it fits. Thresholds are computed from real widths (monospaced font, width = cells times a constant), never typed. Const arithmetic duplicates the runtime widths for the minimum window size, and a test holds them equal. The brand word never buys room.
- `tests/bar_overflow.rs`: the const arithmetic of the narrowest bar equals the width where the last form stops fitting. The test world is stopped at a coarse detail, so Steepness, Structures and Section are greyed in it. `None` stands for every view on. An ignored test prints the widths where the form changes (`cargo test -- --ignored --nocapture`).
- `tests/bar.rs`: tab sizes are constant, but the bar may hold fewer tabs at a narrow width. The rest are in "More". Crisp icons and the tabs' frames are whole device pixels at scales 1, 1.5 and 2. The bar floats with no line under it. The tests switch tools without the slide animation, which has its own tests (ease at 110 ms, reduced motion, closing).

## Words and numbers

- `text.rs`: every user-facing word of the preview comes from this file and follows the original page's wording. Entries not from the page are native additions: filter help, panel tooltips, account menu, apply messages, the folder-refused sentence, hover texts for greyed views.
- Numbers are formatted as JavaScript's `toLocaleString('en-US')` does: groups of three, halves away from zero, computed on the double as it is. A Node test compares strings against real data.
- Setting hints say what the setting shapes, then what lower does, then what higher does. They were checked against the pack's `tectonic.json` comments. A switch says what on (or off) does in one sentence.
- The application's name is Outpost Tools, shown in capitals in the bar and in the window title. The game's name appears only in sentences about the game (no Mojang trademark in the name).
- Tool and tab words in the bar have a short form for narrow views, because long words would push Export to its own line. The full `MODES` words stay as tooltips.

## Application and runs

- `app.rs` builds the shell each frame. It repaints the map picture only when its key (view, theme, choice) changes. It draws the 3D scene into the stage's square under the interface list (the viewport clips the interface to the square).
- A build pass is repeated (up to three extra times) until the scrollbar gutter and click-driven state changes settle, so a picture shows the settled page. The last frame's list lends its buffer to avoid allocation, since mere-ui only lends the list from `end_frame`.
- The engine runs on its own thread and sends lines to the app. Its progress file is read once a second (the first read one second after start). The app removes the engine's files before a run, so what is found is this run's. The end is looked for four times a second.
- `look` shows, in order of preference: the final map once past it; else the last sketch when finer than the one under; else the map's partial points over the sketch (this needs a sketch under it). A partial map is not redrawn if the file has not moved.
- Run end handling needs no device and also runs while the window is hidden. A hidden window is not drawn but its run goes on. The end is told at once, title included. Only the 3D meshes wait until the 3D view next shows.
- The camera restarts only when the area's width changed. The map being replaced becomes the "run before". A stopped or failed run leaves the map it found.
- A run requested while another is under way starts when it has stopped. A setting moved during a run starts the new run in its place.
- Values and places are persisted as soon as they change (`draft.json`, `places.json`, history), so a window closed without a run keeps them. Without runs nothing is kept. History has no quota natively, so nothing is evicted.
- `draft.rs`: the form's typed values live in `<runs>/draft.json`, so a value typed and not yet generated survives a restart. A key missing from the file takes the fallback's value.
- Export writes the 2D pictures only, synchronously, with settings and figures last, so the pictures are kept if that fails. The cut sheet last uploaded is what an export keeps as `section.png`.
- `export_data.rs` writes `export.json` by hand in the page's key order, as `JSON.stringify(.., null, 2)` lays it out, because the crate has a JSON reader and no writer. Sorts rely on stability like `Array.prototype.sort`.
- A rebuilt device has lost all images and meshes, so pictures, cut pictures, walls, sides and meshes are marked stale and rebuilt. Meshes are built only when the 3D view shows, so a window in 2D builds none.
- Dropping the app stops the run and waits for its end, which kills the game server. The engine's job object would end it with the process anyway, but a host that keeps running (a test) must not leave one behind.
- `run.rs`: a run's pure logic is kept apart from the window, so tests need no game. `progress.json` is absent until the game starts and is replaced atomically by the mod, so unreadable means none.
- Seeds are limited to ASCII `[\w -]{1,64}`, stricter than `serve.ps1`'s .NET `\w`. A drawn seed is `a * 2^20 + b % 2^20`, below 2^52, so exact as a double.
- The export folder stamp is UTC (std has no time zone), while the page's is local time.
- Pace model: the work grows with the square of the area, and the game's start and stop time does not. A run with no timing, or claiming more work than its whole, teaches nothing.
- `main.rs`: `--runs` must lie inside the crate's `target\tmp` until a real run is exercised. The check is by name first, so nothing is created outside, then again after creation in case a link leads elsewhere. A shot draws dark and with the minimum window size, and does not look for games on the machine, so pictures do not depend on the machine.
- `json.rs` is a hand-written minimal JSON reader, because no third-party parser is allowed. It handles surrogate pairs and only the shapes the scripts write.

## Apply

- `apply.rs` edits config files as text. It replaces only values that differ and swaps the file in by rename, because a pack source file carries hand-written comments that must survive.
- A place whose file is missing is refused, never created. Each place has its own outcome.
- Replacements on one line go from the right, so an edit does not shift the next one. A number is written in the file's own style (an integer stays whole, `0.0` keeps its point) with float noise cleaned.
- The `Host` trait fakes the machine in tests. The real host reads Java command lines through PowerShell, because std cannot read them. The PowerShell script uses single quotes only and a tab separator, so no command-line quoting rule interferes.
- `apply_ui.rs`: the shell only records the press (`Want::Apply`), and `apply.rs` writes. Apply is a split action whose chevron opens the places list. Its ids are `Id::ROOT` until built, so a frame that does not open the choices leaves them so.
- Apply runs on its own thread, because looking at the machine takes a moment. It writes each ticked place in list order and keeps the values. They become the pack's values when its source is written. The pack's values follow its file on load. A form still on the old copy follows.
- `places.rs`: places are Prism instances, official-launcher installations (from `launcher_profiles.json`; two profiles on one folder are one place), chosen folders, and the pack repository's test server and pack source. Ticked places persist in `places.json` beside `draft.json`. A single game found with nothing kept is ticked by default.
- A prod copy has two packs: the source pack (the checkout's, which survives a deploy once committed) and the snapshot. Apply writes both. From a checkout it writes the one file and says nothing about a deploy.
- When the source holds the values but the snapshot is behind, Apply is lit and repairs the snapshot.
- Float noise below a millionth (the precision the file holds) is no change. Two setting values are equal when they round to one millionth (`settings.rs`), which matches what Apply writes.
- A game that holds its file without sharing refuses the write. Apply stays lit and a second try saves.
- `tests/apply.rs` uses a fake machine under `target\tmp` (games, launcher profiles, a pack) and a launcher stub whose folder dialog answers with the folders given, then cancels.

## Settings and the engine's files

- `settings.rs`: the 43 settings follow the page's `known` order. The pack values are copied from the "tectonic" run (cap-1) of the out folder's `run.json`, and are what a window with no pack shows. With a pack, values come from its `config/tectonic.json`.
- `world.rs` reads a run's out folder the way the page does. A partial map (`partial.json`) lays over a sketch (`coarse.json`). The sketch must cover the same square with a whole number of map points per sketch point. Biomes are renumbered into the map's list, and `0xFFFF` marks a point not sampled yet.
- A sketch is only drawn: no cuts, structures, run record or figures.
- Level land tolerates 2 blocks of difference to neighbours. Flat land needs 5 level points of the 9 around.
- `history.rs` keeps history in the page's own JSON shape (its localStorage `preview.history`). An entry is a map identified by seed, span, step and values. A map is kept once. Lines are computed as numbers and path text, so tests can compare them to the page's.

## Parity with the original page

The preview ports the page's code. Where the page computes, the port repeats its expressions in f64 and in its order. A test runs the page's code in Node and compares.

- `colour.rs`: `paint` gives the page's bytes. `Math.round` is `(x + 0.5).floor()`. FNV-1a runs over UTF-16 units. `Math.imul` is a wrapping u32 product. Name patterns are a tiny matcher (word, two words in order, word-end), because the page's regexes only take those shapes. Every occurrence of a part is tried, like a regex would.
- `cut.rs`: the cut view mirrors the page. The page's canvases show in the padding box, one pixel shorter than the border box, so pictures are squeezed by (box_h - 1) / box_h in height. Images are made at DIP resolution (device pixel ratio 1).
- `figures.rs` follows the page's `measure`, with f64 accumulated in the page's order, so every shown digit matches. `tests/page_figures.rs` compares bit for bit.
- Zone sizes come from a flood fill. The size does not depend on scan order, but float sums do. `toFixed(1)` differs from round-to-nearest only on exact ties (multiples of a quarter), where the larger tenth wins.
- A river joins the zones on its two banks. Points meeting at a corner do not touch. A width read on a 16-block grid is rounded to 50, and one step of it is not a change. The biome count is compared against all biomes that exist.
- `ground.rs`: Steepness and Vegetation read the map's own 16-block grid, so neither is offered on a coarser map. A neighbour under water does not count for steepness, because a river bed would make every bank a slope. Water biomes are tested first, so a river biome is never read as swamp. Vegetation classes are read from biome names, so modded biomes count without a table.
- `section.rs`: the ore play is a port of the page (each `draw()` included), verified by running the page's code in Node. Figures and layer are byte-for-byte equal. Integers appear only for indexing. The ores settings group and the `veinOf`/`everywhere` rows are not built.
- Draws use a mulberry32 stream seeded from the rule's name, so the same rule gives the same veins every play. A vein in the open discards blocks by looking at six neighbours (the cut has four). A vein reaches 12 blocks at most from its try.
- `paint.rs`: marks keep about their screen size at any zoom (radius 3.5 * k^0.2, derived from the page's 2048 px canvas scaling). Painting is split in bands of whole rows and gives the same bytes on any thread count. Pixel arithmetic clamps then rounds half to even, as `Uint8ClampedArray` does.
- `map.rs`: zoom steps are 1.25 and 0.8 per notch. A fraction of a notch is one step. The map corner stays within `[1 - k, 0]`.
- `tests/page_figures.rs`, `page_paint.rs` and `page_section.rs` run `tools/page_*.mjs` with Node. The scripts cut the page's functions out of `preview.html` in the world-preview repository (beside this one, or at `WORLD_PREVIEW_DIR` or `WORLD_PREVIEW_HTML`) and run them on the out folder. Our numbers must match bit for bit and our words letter for letter. The tests skip with a printed reason when Node, the page or the data is missing.
- The page still draws Flat and Cliffs, which the preview no longer has, so those cases are left out of the paint comparison.

## 3D scene

- `scene.rs`: the 3D land has three levels (slopes, blocks, fine blocks). Every level shares the water (only where ground is under the sea), the underside, the walls and `ground_at`. `ground_at` returns the height of the surface actually drawn, and keeps the camera above ground.
- Samples kept per side are capped (`COARSE_MOST`, `FINE_MOST`). The fine cap is the widest map the preview makes (32,768 blocks at one sample per 16). Measured on that map with a Radeon RX 7900 XT at 120 fps: 50 million vertices, 1.4 GB of meshes, 1.2 s to build and send, 4 to 5 ms of GPU per frame. A wider map would be thinned too.
- The slopes' square ends on the last sample kept. The blocks' square is one cell wider, so a column stands on each sample. The origin is the square's middle, so the camera turns round it.
- Side shades are north/east/south/west as in the game. Opposite sides share a shade, so `SIDE_IMAGE` holds two shades (2m wide, m high). The shades depend on the heights only, not on the theme.
- The underside hangs `UNDER_GAP` (at least half a block) below the lowest land top at each point, so it is under the land everywhere. The depth buffer is 32-bit float and reversed, so half a block holds at any camera distance. Blocks are not drawn from below, because that doubled the triangles for a part rarely seen. The underside's light comes from below, north-west, and its darkest grey stays off black.
- Water is a mesh cut where ground meets the sheet. The sheet sits half a block under sea level, so ground at sea level is land. Shared edge points are computed from the lower index first, so neighbouring triangles get the identical point and leave no crack. A full-square sheet shows as a flat slab past the edge at low angles. Water is thinner over the height view, whose colours are the ground's own.
- Walls end one step below both the lowest ground and the water, so every wall reaches under ground and sea. The walls are one plain colour (every vertex on `WALL_UV`) drawn with an image, so they write depth as the land does (the water's Flat material only tests it).
- A mesh with nothing to draw gets one empty triangle, because mere-ui refuses an empty buffer. Sending it also makes the device let go of the previous level's meshes. Each mesh is dropped once sent, so fine blocks never hold two copies.
- The camera starts at (0, 1.1w, w) in area widths unless `?camera=` gives it. The wheel's range is computed from the default start, so a custom start does not change it. The target sits at height 0, and closer than a minimum distance the camera would look at one huge block. The camera keeps a clearance above the drawn ground (the near plane is ten blocks).
- Vertex uvs are texel middles, so the shades blend across triangles.
- `tests/relief3d.rs`: the 3D scene is a mesh drawn with a D3D viewport set to the stage's square. The proof is that nothing outside the square differs from the interface list drawn alone.
- `tests/interact.rs`: fine blocks of a wide map are too heavy for tests. The scene's own tests cover them. A counting device checks that a change of level keeps the camera and the meshes.

## Tests

- Every test writes under the crate's `target\tmp`. Tests of different binaries share that folder, so running two `cargo test` of the same work tree at once makes tests that rebuild their folders fail at random.
- Tests never run the real engine. Those that draw a world need an out folder at `PREVIEW_DATA_DIR` and print "skipped" when it is missing. Those that compare with the engine's page also need the `world-preview` checkout beside this repository (or `WORLD_PREVIEW_DIR`, or `WORLD_PREVIEW_HTML`) and Node. One reads the pack repository named by `OUTPOST_REPO`. Each is skipped without what it needs.
- `tests/common/mod.rs` holds a stub engine that follows the real engine's file protocol: `progress.json` written by rename, `timing.json`, `run.json`, an error on failure, the server ending on the stop flag. It downloads nothing and refuses any out or work folder outside `target\tmp`.
- `MERE_STUB` selects its mode:
  - "finish" (default) copies the folder `MERE_STUB_FROM` names;
  - "hold" stays in the map pass, with a child process standing for the game server, until stopped;
  - "fail" fails after its first progress;
  - "stages" lands the files stage by stage, each held until the test writes a gate file (`go-map`, `go-full` or `go-end`).
- The partial map mirrors the engine's `writePartial` in `Progress.java`: the north half of the rows sampled, the rest biome `0xFFFF` and height 0, two files written beside their place and moved, the description last. The loader accepts any biome list, so the partial uses the map's own.
- `tests/run.rs`: run timing expectations come from a measure on one machine: about 10 s besides the work, and 40 s of work for 256 points at 16 blocks, 50 s in all. The progress is read once a second. The map is veiled until the run's map pass lands. Test r10 makes its own small out folder (16 x 16 points every 16 blocks, all desert at 100; sketch 8 x 8 every 32, all plains at 70), so it needs no `PREVIEW_DATA_DIR`.
- `tests/polish.rs`: a hidden window gets no frame, so `tick` alone must end a run and tell it. Otherwise a minimised window reports running for good. The first frame can ask for a second (the scrollbar gutter comes a frame late), so pictures are drawn after two frames. Crisp icon edges of equal grid size must come out as equal device pixel counts wherever the icon sits.
- `tests/bottom_row.rs`: a field of the settings list scrolled out of sight under the bottom row takes a press that lands on it, because the kit's field judges the press by its unclipped rect. The helper presses the widget's left part to cover this.
- `tests/panels.rs`: natural widths come from the widest label ("Lanterns over underground rivers", 32 cells of 7.2 px, two gaps of 8, the field, the scrollbar gutter 12), giving 319/321 px. The map's column shrinks first. The panels shrink only once the map is at its minimum, in proportion to the slack above each minimum. A dragged width is a wish clamped to what the window leaves. The grip hit zone is 8 px wide in the middle of the gap. Stacked, each panel is one scroll area and nothing scrolls inside it.
- `tests/responsive.rs`: the stage square is min(middle column - gaps, window height - 40 - 10 - 22 - 64). From the stacking width to 1920, one pixel of window moves the square by at most one pixel, and it never shrinks as the window grows. A window narrower than the minimum is raised to it, in the app and in the command line.
- `tests/shell.rs`: the column positions are the page's wide layout at every width (the panels do not change below a breakpoint). Row heights: field 18 + 2x3 padding + 2x1 border; group title 16.5 + 4 + 1 px separator; "?" is 16 px with 4 after the label. The relief list has one 24 px row per band, at most 8 rows before the fade padding of 28.
- `tests/setting_field.rs`: the field column is as wide as the widest value any setting can show ("Noodle caves size" shows -0.075, six cells of 7.2 px), plus 1 px border and 8 px padding on each side. A column of 8 ch (57.6 px) cut it.
- `tests/setting_help.rs`: the help panel is painted on whole pixels, so it may sit half a pixel off a row that the scroll left on a half. It opens over its row. It stays open when the pointer leaves or another place is clicked. It closes with its cross, or with Escape once no field holds the keys (a focused field takes Escape first). When a row is near the window's edge, the panel's top sits on the row's top, or its bottom on the window's bottom. Every hint is short sentences: what it shapes, then for a number what lower does and what higher does.
- `tests/section.rs`: the cut view reads each pixel as the texel under it or one of its 3 x 3 neighbours. The sky is the page's ground. The grip is half the frame, so the frame's middle follows the pointer. The 2D map's ticks follow the cut (z -192 over 4096 from -2048). At 1000 px the middle column is 248 wide, so the note wraps on three lines and the cut starts 36 px lower. The test data needs a world with a section: `--data <out folder with a section> --view section` makes it.
- `tests/picture.rs`: pictures are written to `target\tmp` and copied to `docs/shots` by hand. The select arrow is centred at `floor(pad + (content - 5) / 2)`. The settings thumb is 3 px wide in the middle of the scroll box's gutter, which is 10 px wider than the column (a negative right margin, like the page).
- `tests/map.rs`: the two pixels nearest a boundary between two texels show those texels with no blend. The grid's first vertical line is at 1/8 of the square.
- `tests/export.rs`: `export.json` holds what the page's holds: the settings of the try, the pack, the figures, a list per exported view with the page's rows, the biomes the pack could place and did not, and no ores outside a cut.
- `tests/figures.rs`: history tests use a fixture of three runs of the real seed. A second app on the same folder finds the real map last and adds nothing. A fixed theme ignores the system's.

## relief

`relief/` is the preview's relief in 3D, in a window or as a PNG, built on `preview/`.

- `relief <data-dir> [--shot out.png --size WxH --scale S]` opens a window. With `--shot` it draws one frame offscreen, writes the PNG and exits. It is the same frame the window would show.
- `view.rs`: camera drag directions follow three.js. Dragging right lowers the camera's angle round the vertical, so the camera goes to -x and the scene seems to turn right. Dragging down lifts the camera. Dragging up lowers it, down to a limit. The colours are the page's dark theme (`--ground`, hairline, text, muted).
- `text.rs`: every sentence the demo shows lives in this one file. Numbers are written as the page writes them (thousands separated by commas, minus sign in front).
- Its test needs an out folder at `PREVIEW_DATA_DIR` and is skipped without it.
