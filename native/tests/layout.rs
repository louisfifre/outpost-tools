mod common;

use std::sync::Arc;

use common::*;
use outpost_tools::fake::fixture;
use mere_app::App;
use mere_math::{Rect, Vec2};
use mere_ui::Theme;
use preview::{BAR_H, Mode, PreviewState, picture_with_home};

fn home_at(w: f32, h: f32) -> (mere_ui::Ui, outpost_tools::HomeIds, mere_draw::DrawList) {
    let mut home = loaded_home(Arc::new(fixture()));
    let state = PreviewState { mode: Mode::Home, reduce_motion: true, ..PreviewState::default() };
    let (list, ui, _) = picture_with_home(Theme::dark(), Vec2::new(w, h), None, state, &mut home);
    (ui, home.ids().clone(), list)
}

#[test]
fn l1_side_by_side_up_to_the_cap() {
    for w in 860..=2560 {
        let (ui, ids, _) = home_at(w as f32, 940.0);
        let inner = w as f32 - 56.0;
        let used = inner.min(outpost_tools::home::COLUMNS_MAX);
        let left = 28.0 + (inner - used) / 2.0;
        let half = (used - outpost_tools::home::COLUMNS_GAP) / 2.0;
        let (a, b) = (ui.rect(ids.profiles).unwrap(), ui.rect(ids.server).unwrap());
        assert!((a.x - left).abs() < 0.01 && (a.y - 50.0).abs() < 0.01 && (a.w - half).abs() < 0.01, "profiles at {w}: {a:?}");
        assert!((b.x - (left + half + outpost_tools::home::COLUMNS_GAP)).abs() < 0.01 && (b.w - half).abs() < 0.01, "server at {w}: {b:?}");
    }
}

#[test]
fn l1b_stacked_in_a_narrow_window() {
    use mere_ui::tokens::GAP_WIDE;
    for w in 620..860 {
        let (ui, ids, _) = home_at(w as f32, 940.0);
        let (a, b) = (ui.rect(ids.profiles).unwrap(), ui.rect(ids.server).unwrap());
        assert!((a.x - 28.0).abs() < 0.01 && (a.w - (w as f32 - 56.0)).abs() < 0.01 && (b.x - a.x).abs() < 0.01 && (b.w - a.w).abs() < 0.01, "at {w}: {a:?} {b:?}");
        assert!((b.y - (a.y + a.h + GAP_WIDE)).abs() < 0.01, "the servers are under the profiles at {w}: {a:?} {b:?}");
    }
}

#[test]
fn l4_the_numbers_at_1400() {
    use outpost_tools::home::COLUMNS_GAP;
    use mere_ui::tokens::{FRAME, GAP, ICON_SQUARE, INSET, INSET_HAIR};
    let (ui, ids, _) = home_at(1400.0, 940.0);
    let (left, part, top) = (260.0, (880.0 - COLUMNS_GAP) / 2.0, 50.0);
    let r = |id| ui.rect(id).unwrap();
    let section = r(ids.profiles_header);
    assert!((section.x - left).abs() < 0.01 && (section.y - top).abs() < 0.01 && (section.w - part).abs() < 0.01, "profiles section: {section:?}");
    let head = 2.0 * GAP + mere_ui::BODY_LINE + 2.0 * INSET_HAIR;
    let below = top + FRAME + head + INSET_HAIR;
    let (new_profile, from_file, new_server) = (r(ids.new_profile), r(ids.from_file), r(ids.new_server));
    assert!((from_file.x + from_file.w - (left + part)).abs() < 0.01, "{from_file:?}");
    assert!(new_profile.x + new_profile.w <= from_file.x && (new_profile.y - from_file.y).abs() < 0.01, "{new_profile:?} {from_file:?}");
    assert!((new_server.x + new_server.w - (left + 2.0 * part + COLUMNS_GAP)).abs() < 0.01, "{new_server:?}");
    assert!(new_profile.y > top && new_profile.y + new_profile.h < below, "{new_profile:?}");
    let first = &ids.rows[0];
    assert_eq!(first.profile, "exploration", "the profile played last comes first");
    let row_h = 2.0 * INSET + 19.5 + 16.5;
    let square_y = below + (row_h - ICON_SQUARE) / 2.0;
    let row_x = left - INSET;
    rect_is(r(first.row), row_x, below, part + 2.0 * INSET, row_h, "first row");
    rect_is(r(first.play), left + part - ICON_SQUARE, square_y, ICON_SQUARE, ICON_SQUARE, "play");
    let row_x = left + part + COLUMNS_GAP - INSET;
    rect_is(r(ids.server_row), row_x, below, part + 2.0 * INSET, row_h, "server row");
    rect_is(r(ids.server_play), left + 2.0 * part + COLUMNS_GAP - ICON_SQUARE, square_y, ICON_SQUARE, ICON_SQUARE, "start");
}

fn texts(list: &mere_draw::DrawList) -> Vec<(Vec2, String)> {
    list.cmds.iter().filter_map(|c| if let mere_draw::Cmd::Text { at, text, .. } = c { Some((*at, text.clone())) } else { None }).collect()
}

#[test]
fn l4_the_name_starts_at_the_column() {
    let (_, _, list) = home_at(1400.0, 940.0);
    let name = texts(&list).into_iter().find(|(_, t)| t == "Exploration").expect("the name is drawn whole");
    assert!((name.0.x - 260.0).abs() < 0.01, "{:?}", name.0);
}

#[test]
fn l5_nothing_is_clipped_or_overlapped() {
    for (w, h) in [(1000.0, 940.0), (1200.0, 940.0), (1400.0, 940.0), (1920.0, 940.0), (1400.0, 600.0)] {
        let (ui, ids, list) = home_at(w, h);
        let (a, b) = (ui.rect(ids.profiles).unwrap(), ui.rect(ids.server).unwrap());
        assert!(a.intersect(&b).w <= 0.0 || a.intersect(&b).h <= 0.0, "{w}x{h}: the parts overlap: {a:?} {b:?}");
        let mut rects: Vec<Rect> = ids.rows.iter().flat_map(|r| [r.row, r.play]).map(|i| ui.rect(i).unwrap()).collect();
        rects.extend([ui.rect(ids.server_row).unwrap(), ui.rect(ids.server_play).unwrap(), ui.rect(ids.new_profile).unwrap(), ui.rect(ids.from_file).unwrap(), ui.rect(ids.new_server).unwrap()]);
        for r in rects {
            assert!(r.x >= 20.0 - 0.01 && r.x + r.w <= w - 20.0 + 0.01, "{w}x{h}: {r:?} leaves the page's margins");
        }
        let said = texts(&list);
        let all: String = said.iter().map(|(_, t)| t.as_str()).collect();
        for name in ["Exploration", "Atelier", "Dev server", "PROFILES", "SERVERS", "New profile", "New server"] {
            assert!(all.contains(name), "{w}x{h}: {name} is cut or missing");
        }
    }
}

#[test]
fn l6_a_short_window_scrolls_to_its_end() {
    let mut rig = Rig::new(1400, 600, true);
    let why = "The Minecraft EULA is not accepted: read it, then set eula=true in the server's folder, and start the server again. ".repeat(3);
    rig.api.set_post("/api/server/start", 412, serde_json::json!({ "error": why }));
    let start = rig.home().ids().server_play;
    rig.click(start);
    open_server(&mut rig);
    let thumb = rig.app.list().cmds.iter().any(|c| matches!(c, mere_draw::Cmd::Fill { rect, color } if *color == rig.theme.line && rect.w < 8.0 && rect.h > 10.0));
    assert!(thumb, "the scrollbar's thumb is drawn");
    for _ in 0..20 {
        rig.app.event(mere_app::Event::Wheel { pos: Vec2::new(700.0, 400.0), delta: -3.0 });
        rig.frame();
    }
    let open = rig.rect(rig.home().ids().s_open_folder);
    assert!(open.y >= BAR_H && open.y + open.h <= rig.h as f32, "{open:?} is not inside the pane");
    rig.write("home_1400x600_scrolled.png");
}

#[test]
fn l7_the_account_before_the_window_buttons() {
    use mere_ui::tokens::GAP;
    for w in [1000, 1200, 1400, 1920] {
        let rig = Rig::new(w, 940, true);
        let at = rig.texts().into_iter().find(|(_, t, _)| t == "PlayerOne").unwrap_or_else(|| panic!("no account at {w}"));
        let (button, ends, strip) = (rig.rect(rig.app.ids().account), rig.rect(rig.app.ids().ends[0]), rig.rect(rig.app.ids().strip));
        assert!((button.x + button.w + GAP - ends.x).abs() < 0.5, "{w}: the button {button:?} and the window's buttons at {}", ends.x);
        assert!(button.x >= strip.x + strip.w, "{w}: after the tools");
        assert!((at.0.x - (button.x + 32.0)).abs() < 0.5, "{w}: {} for {}", at.0.x, button.x + 32.0);
        assert_eq!(rig.colour_of("PlayerOne"), Some(rig.theme.muted));
        let brand = rig.rect(rig.app.ids().brand);
        assert!(brand.x + brand.w <= strip.x, "{w}: the brand holds the cube and the name only");
    }
    for (w, shown) in [(1000, false), (1920, true)] {
        let mut rig = Rig::new(w, 940, true);
        rig.app.state_mut().mode = Mode::Preview;
        rig.frame();
        assert_eq!(rig.texts().into_iter().any(|(_, t, _)| t.starts_with("Player")), shown, "the account in the preview tool at {w}");
    }
}

#[test]
fn l9_a_small_window_is_raised_to_the_least() {
    let least = (preview::MIN_SIZE.0.ceil() as u32, preview::MIN_SIZE.1.ceil() as u32);
    let rig = Rig::new(400, 400, true);
    assert_eq!((rig.w, rig.h), least);
    let ids = rig.app.ids();
    assert_eq!(rig.rect(ids.bar).w, least.0 as f32);
}

#[test]
fn l8_the_preview_tool_keeps_its_panels() {
    let dir = std::path::PathBuf::from(std::env::var_os("PREVIEW_DATA_DIR").unwrap_or_default());
    let dir = dir.as_path();
    if !dir.join("preview.json").exists() {
        println!("skipped: PREVIEW_DATA_DIR names no world preview out folder");
        return;
    }
    let world = preview::world::World::load(dir).expect("the data loads");
    for w in [1000u32, 1200, 1400, 1920] {
        let theme = Theme::dark();
        let h = 940u32;
        let mut r = mere_win32::Renderer::offscreen(w, h, 1.0).unwrap();
        let mut app = outpost_tools::app(theme, true, Vec2::new(w as f32, h as f32), Some(world.clone()), None, home_over(Arc::new(fixture())), true);
        app.start(&mut r);
        app.set_clock(Some(1.0));
        app.state_mut().mode = Mode::Preview;
        app.frame(&mut r, 0.0);
        app.frame(&mut r, 0.0);
        let ids = app.ids().clone();
        let (l, rt) = (app.ui().rect(ids.left).unwrap(), app.ui().rect(ids.right).unwrap());
        let plan = preview::panels::plan(w as f32, [true, true], [None, None]);
        let gap = preview::panels::GAP;
        rect_is(l, gap, 50.0, plan.widths[0], h as f32 - 72.0, &format!("left at {w}"));
        rect_is(rt, w as f32 - gap - plan.widths[1], 50.0, plan.widths[1], h as f32 - 72.0, &format!("right at {w}"));
        let stage = app.ui().rect(ids.frame).unwrap();
        let middle = w as f32 - preview::panels::gaps(2) as f32 * gap - plan.widths[0] - plan.widths[1];
        let side = middle.min(h as f32 - 136.0);
        assert!((stage.w - side).abs() < 0.01 || (stage.h - side).abs() < 0.01, "the map's square at {w}: {stage:?} against {side}");
    }
}
