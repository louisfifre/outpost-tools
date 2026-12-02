# Pieces outside the kit

Every piece of Outpost Tools' interface is meant to be a component of [mere-ui](https://github.com/louisfifre/mere-ui). The pieces below are still made by hand in this repository, each with what the kit lacks for it. A piece that composes kit components without drawing anything itself is in the kit and is not listed. When a piece moves into the kit, its line leaves this list; when a new piece is made by hand, it is added here.

The first group could use a component the kit already has. The second waits for the kit.

## The kit has it already

| Piece | Where | What is missing |
| --- | --- | --- |
| Window and panel buttons (minimise, maximise or restore, close, the two panel toggles), with their own copies of the icon paths | `preview/src/bar.rs`: the `ends` node, `panel_toggle`, the `MINIMIZE` to `PANEL_RIGHT_SHOWN` paths | Nothing: `Ui::window_buttons` and `chrome_icons` do it; only `chrome_hit` is used today. |
| Label in a fixed column, then its value | `native/src/pages/profile.rs`: `row`; `native/src/pages/server.rs`: `fact`; `native/src/home.rs`: the `toggle` node | Nothing: `Ui::value_row`. |
| Profile and server lines: name, status line, play or stop icon, lit on hover | `native/src/home.rs`: `row_style`, `who`, `profiles_part`, `server_part` | Nothing clear: `Ui::list_line` has the name, the detail and the icon action slot. |
| Account button and its menu: face, name, chevron; rows with a face, a check, an add row, the player's figure, sign out | `preview/src/bar.rs`: `account_button`, `account_closes` | A menu trigger of its own (the kit's triggers are a line, a tab and a split) and rows that hold a picture. `Ui::menu`, `Ui::overlay` and `immediate_row` do the rest. |
| A glyph in a box that is not square (the 8 by 5 chevron) | `preview/src/bar.rs`: `glyph` | `Ui::icon` takes a square size only. |
| The relief window's plate: a frame and seven lines of text at fixed places, in its own dark colours, with the system's frame | `relief/src/view.rs`: `overlay`; `relief/src/main.rs`: `run` | Nothing: `Ui::overlay`, `label`, `paragraph`, `Theme` and `run_with` with the kit's own frame, as the preview's 3D view already does. |

## The kit lacks it

| Piece | Where | What the kit lacks |
| --- | --- | --- |
| Windows' open-file dialog (Add a mod, Add a profile from a file) | `app/src/system.rs`: `open_file_dialog` | A file picker in `mere-app`'s `Launcher` and in `mere-win32`; the kit has the folder picker only. |
| Memory bar: two ends on one track, the part the PC uses hatched, the numbers under it, keys and drag | `native/src/pages/profile.rs`: `memory_bar`, `memory_words` | A slider with two ends, a marked zone and its values under it; `slider` holds one value. |
| Map: a picture panned by drag and zoomed by the wheel, its grid, the cross at 0,0, ticks outside the frame, click to choose | `preview/src/shell.rs`: `map_canvas`; `preview/src/map.rs`: `frame_cmds`; `preview/src/paint.rs`: `marks`, `paint` | A pan and zoom picture view with the lines and marks laid over it; only the bare `Ui::canvas` exists. |
| Relief in 3D inside the page: orbit by drag and wheel | `preview/src/shell.rs`: `relief_canvas`; `preview/src/scene.rs`: `draw` | An orbit view that turns `mere-mesh`'s `Orbit` from the pointer and gives its rect to the 3D draw. |
| Section cut: a strip of the whole cut with a frame to drag, and the cut at true scale, panned and zoomed | `preview/src/shell.rs`: `cut_frame`; `preview/src/cut.rs` | A small overview with a frame to drag, and the pan and zoom view above. |
| Run progress: a 1 px line filled from the left, over the steps done and the step under way | `preview/src/shell.rs`: `steps_block` | A thin progress line, and a line of steps that shortens names first. |
| History plots: lines, the pointed run's mark | `preview/src/shell.rs`: `history_body`; `preview/src/history.rs` | A small plot: scaled lines and a mark. `trend_row` frames the row only. |
| Figures table: name, value, change, a rule across the row, larger goal values | `preview/src/shell.rs`: `figures_block` | A table of figures: cells aligned at their end, a rule across, a tone per cell. |
| Pixel picture: a skin's face and whole player, one fill per run of a colour | `preview/src/bar.rs`: `pixel_cmds`, `picture`; `native/src/skin_view.rs`: `view` | A picture from RGBA pixels at a whole-number scale; `mere-draw` has `Cmd::Image`, no widget. |
| The cube of the bar, one colour per face | `preview/src/bar.rs`: the `pack` canvas, `PACK` | An icon of several colours; an `Icon` has one. |
| The taskbar and window icon: the cube turned into pixels by hand | `app/src/icon.rs`: `cube_rgba`, `inside` | A way from an `Icon` or shapes to an RGBA square for `Frame.icon`. |
| The bar: brand, tools in the middle, account, the tool strip that opens, the order in which parts give way when narrow | `preview/src/bar.rs`: `build`; `preview/src/overflow.rs` | A title bar template: left, middle and right cells with an order of giving way. |
| One icon set, parsed again in four places (play, stop, home, preview, the views, chevron, check, plus, back, trash, external link) | `preview/src/bar.rs`: `icons`; `native/src/icons.rs`; `native/src/pages/add_mod.rs`; `native/src/pages/profile.rs` | A shared icon set with one parse; the kit holds the window and panel icons only. |
| Label above its field | `native/src/home.rs`: `label`, `field`; `preview/src/shell.rs`: `world_row` | An option of `value_row` that puts the label over the control. |
| Page frame: a column centred at a maximum width, two columns that stack when narrow | `native/src/home.rs`: `page_frame`, `home_page`, `half`; `native/src/pages/profile.rs`; `native/src/pages/setup.rs`: `build` | A page template; `stage_template` is for a stage and its panels. |
| The set-up's steps: 1 Java, 2 Prism, 3 Sign in, the current one marked | `native/src/pages/setup.rs`: `steps` | A stepper. |
| A plain action pulled left so its word lines up with the text above | `native/src/pages/setup.rs`: `flush` | A flush option on the plain action. |
| A sentence with a link inside, that wraps | `native/src/pages/server.rs`: `eula_line` | A paragraph with a link inside it. |
| A folder's path with Open at its end, in three places | `native/src/pages/profile.rs`: `java_and_folder`; `native/src/pages/server.rs`: `made_from`; `native/src/home.rs`: `folder_row` | A path-with-action control for `value_row`. |

The page launcher (`index.html`, shown in a web view) is not built on the kit and is not listed piece by piece.
