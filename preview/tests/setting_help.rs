
use mere_app::{Button, Cursor, Event, Gfx, Key, Mods};
use mere_draw::{Cmd, DrawList};
use mere_math::{Color, Rect, Vec2};
use mere_ui::{Id, Theme, Ui};
use mere_win32::Renderer;
use preview::settings::{Kind, SETTINGS};
use preview::shell::help_escape;
use preview::text::{HELP_MARK, SETTING_HINTS, setting_hint};
use preview::{PreviewState, ShellIds, build};

const SIZE: Vec2 = Vec2::new(1400.0, 940.0);

fn index(key: &str) -> usize {
    SETTINGS.iter().position(|s| s.key == key).expect("a setting of that key")
}

struct Rig {
    ui: Ui,
    s: PreviewState,
    ids: ShellIds,
    list: DrawList,
    size: Vec2,
}

impl Rig {
    fn new(theme: Theme, size: Vec2, s: PreviewState) -> Rig {
        let mut r = Rig { ui: Ui::new(theme), s, ids: ShellIds::default(), list: DrawList::default(), size };
        r.frame();
        r.frame();
        r
    }

    fn frame(&mut self) {
        for _ in 0..4 {
            let before = self.s.clone();
            self.ui.begin_frame(self.size);
            self.ids = build(&mut self.ui, &mut self.s, self.size, None, None, None);
            self.list = self.ui.end_frame().clone();
            if !self.ui.want_redraw() && self.s == before {
                break;
            }
        }
    }

    fn rect(&self, id: Id) -> Rect {
        assert_ne!(id, Id::ROOT, "the part is not built");
        self.ui.rect(id).expect("the part was laid out")
    }

    fn centre(&self, id: Id) -> Vec2 {
        let r = self.rect(id);
        Vec2::new(r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    fn moved(&mut self, pos: Vec2) {
        self.ui.event(&Event::PointerMoved { pos });
    }

    fn click(&mut self, pos: Vec2) {
        self.moved(pos);
        self.frame();
        self.ui.event(&Event::PointerDown { pos, button: Button::Left, clicks: 1 });
        self.frame();
        self.ui.event(&Event::PointerUp { pos, button: Button::Left });
        self.frame();
    }

    fn click_mark(&mut self, key: &str) {
        let at = self.centre(self.ids.help_marks[index(key)]);
        self.click(at);
    }

    fn marks(&self) -> Vec<Color> {
        self.list.cmds.iter().filter_map(|c| match c {
            Cmd::Text { text, color, .. } if text == HELP_MARK => Some(*color),
            _ => None,
        }).collect()
    }
}

fn snapped(a: f32, b: f32, what: &str) {
    assert!((a - b).abs() <= 0.5, "{what}: {a} != {b}");
}

fn near(a: f32, b: f32, what: &str) {
    assert!((a - b).abs() < 0.01, "{what}: {a} != {b}");
}

#[test]
fn h1_every_setting_has_a_short_hint_of_its_own() {
    assert_eq!(SETTING_HINTS.len(), SETTINGS.len());
    for s in &SETTINGS {
        let hint = setting_hint(s.key);
        assert!(!hint.is_empty(), "{} has no hint", s.key);
        assert!(hint.ends_with('.'), "{}: {hint}", s.key);
        let sentences = hint.matches(". ").count() + 1;
        assert!(sentences <= 3 && hint.len() <= 170, "{} is too long: {hint}", s.key);
        if matches!(s.kind, Kind::Number(_)) {
            let (lower, higher) = (hint.find("Lower: "), hint.find("Higher: "));
            assert!(matches!((lower, higher), (Some(l), Some(h)) if l < h), "{} says lower then higher: {hint}", s.key);
        }
    }
    for (i, (k, _)) in SETTING_HINTS.iter().enumerate() {
        assert!(SETTING_HINTS[..i].iter().all(|(o, _)| o != k), "{k} twice");
    }
    assert_eq!(setting_hint("no_such_setting"), "");
}

#[test]
fn h2_the_mark_opens_the_help_over_its_row_moves_nothing_and_it_stays() {
    let mut r = Rig::new(Theme::dark(), SIZE, PreviewState::default());
    assert_eq!(r.ids.help, Id::ROOT, "no help at first");
    let i = index("vegetation_scale");
    let before: Vec<Rect> = (0..SETTINGS.len()).map(|k| r.rect(r.ids.rows[k])).collect();
    r.click_mark("vegetation_scale");
    assert_eq!(r.s.help, Some(i));
    let (row, panel) = (r.rect(r.ids.rows[i]), r.rect(r.ids.help));
    near(panel.x, row.x, "panel x");
    near(panel.w, row.w, "panel w");
    snapped(panel.y, row.y, "the panel starts at its row's top");
    assert!(panel.h > row.h, "and covers more than its row");
    for (k, was) in before.iter().enumerate() {
        assert_eq!(r.rect(r.ids.rows[k]), *was, "{} did not move", SETTINGS[k].key);
    }
    r.moved(Vec2::new(700.0, 500.0));
    r.frame();
    r.frame();
    assert_eq!(r.s.help, Some(i), "it stays open until closed");
    r.click(Vec2::new(700.0, 500.0));
    assert_eq!(r.s.help, Some(i));
}

#[test]
fn h3_another_mark_switches_and_what_the_panel_covers_takes_no_click() {
    let mut r = Rig::new(Theme::dark(), SIZE, PreviewState::default());
    r.click_mark("temperature_scale");
    assert_eq!(r.s.help, Some(index("temperature_scale")));
    r.click_mark("vertical_scale");
    let v = index("vertical_scale");
    assert_eq!(r.s.help, Some(v));
    let row = r.rect(r.ids.rows[v]);
    let panel = r.rect(r.ids.help);
    assert!(panel.contains(Vec2::new(row.x + row.w / 2.0, row.y + row.h / 2.0)), "the panel moved over its new row");
    let under = (0..SETTINGS.len()).find(|&k| k != v && r.ids.help_marks[k] != Id::ROOT && panel.contains(r.centre(r.ids.help_marks[k]))).expect("the panel covers another row's mark");
    let at = r.centre(r.ids.help_marks[under]);
    r.click(at);
    assert_eq!(r.s.help, Some(v), "a click through the panel reaches nothing");
    assert_eq!(r.marks().len(), 1, "only the open help's own mark is drawn, under the panel");
    let at = r.centre(r.ids.help_close);
    r.click(at);
    assert_eq!(r.s.help, None);
    assert_eq!(r.ids.help, Id::ROOT, "no panel is built once closed");
}

#[test]
fn h4_the_cross_closes_it() {
    let mut r = Rig::new(Theme::light(), SIZE, PreviewState::default());
    r.click_mark("temperature_offset");
    assert!(r.s.help.is_some());
    let at = r.centre(r.ids.help_close);
    r.click(at);
    assert_eq!(r.s.help, None);
    assert_eq!(r.ids.help, Id::ROOT);
}

#[test]
fn h5_escape_closes_it_after_a_field_has_had_it() {
    let mut r = Rig::new(Theme::dark(), SIZE, PreviewState::default());
    let escape = Event::Key { key: Key::Escape, mods: Mods::default() };
    assert!(!help_escape(&mut r.s, &r.ui, &escape), "nothing open, nothing taken");
    r.click_mark("ridge_scale");
    assert!(r.s.help.is_some());
    assert!(!help_escape(&mut r.s, &r.ui, &Event::Key { key: Key::Enter, mods: Mods::default() }));
    let seed = r.centre(r.ids.seed);
    r.click(seed);
    assert!(r.ui.focused().is_some(), "the seed field has the keyboard");
    assert!(!help_escape(&mut r.s, &r.ui, &escape));
    assert!(r.s.help.is_some());
    r.click(Vec2::new(700.0, 500.0));
    assert!(r.ui.focused().is_none());
    assert!(help_escape(&mut r.s, &r.ui, &escape));
    assert_eq!(r.s.help, None);
}

#[test]
fn h6_the_mark_lights_under_the_pointer_and_while_open() {
    let t = Theme::dark();
    let mut r = Rig::new(t, SIZE, PreviewState::default());
    let i = index("temperature_multiplier");
    assert!(r.marks().is_empty(), "hidden at rest");
    let row = r.centre(r.ids.rows[i]);
    r.moved(row);
    r.frame();
    assert_eq!(r.marks(), vec![t.muted], "the row's mark shows, muted");
    let at = r.centre(r.ids.help_marks[i]);
    r.moved(at);
    r.frame();
    assert_eq!(r.ui.cursor(), Cursor::Hand, "the hand of what can be clicked");
    assert_eq!(r.marks().iter().filter(|&&c| c == t.text).count(), 1, "the one under the pointer lights");
    r.click(at);
    r.moved(Vec2::new(700.0, 500.0));
    r.frame();
    assert_eq!(r.ui.cursor(), Cursor::Arrow);
    assert_eq!(r.marks().iter().filter(|&&c| c == t.text).count(), 1, "the open one is lit");
    let cross = r.centre(r.ids.help_close);
    r.moved(cross);
    r.frame();
    assert_eq!(r.ui.cursor(), Cursor::Hand);
}

fn check_panel(r: &Rig, what: &str) {
    let (panel, title, cross, hint) = (r.rect(r.ids.help), r.rect(r.ids.help_title), r.rect(r.ids.help_close), r.rect(r.ids.help_text));
    let pad = 9.0;
    near(cross.y, panel.y + pad, &format!("{what}: the cross on the panel's top margin"));
    near(title.y, cross.y, &format!("{what}: the cross on the title's first line"));
    near(cross.x + cross.w, panel.x + panel.w - pad, &format!("{what}: the cross at the right"));
    near(title.x, panel.x + pad, &format!("{what}: the title at the left"));
    assert!(title.x + title.w <= cross.x, "{what}: the title never runs under the cross");
    assert!(hint.y >= title.y + title.h, "{what}: the hint is under the title");
    assert!(hint.x >= panel.x + pad && hint.x + hint.w <= panel.x + panel.w - pad + 0.01, "{what}: the hint stays inside");
    assert!(panel.y + panel.h >= hint.y + hint.h + pad - 0.01, "{what}: the panel holds the hint");
    if r.ids.help_facts != Id::ROOT {
        let facts = r.rect(r.ids.help_facts);
        assert!(facts.y >= hint.y + hint.h, "{what}: the facts are under the hint");
        near(panel.y + panel.h, facts.y + facts.h + pad, &format!("{what}: the panel ends under the facts"));
    }
}

#[test]
fn h7_a_long_hint_wraps_and_the_cross_keeps_its_line() {
    let wide = PreviewState { help: Some(index("ultrasmooth")), settings_y: 150.0, ..PreviewState::default() };
    let r = Rig::new(Theme::dark(), SIZE, wide);
    check_panel(&r, "wide");
    assert!(r.rect(r.ids.help_text).h >= 3.0 * 18.0, "the long hint wraps onto several lines");

    let narrow = PreviewState { help: Some(index("river_lanterns")), panel_y: [10_000.0, 0.0], ..PreviewState::default() };
    let mut r = Rig::new(Theme::dark(), Vec2::new(preview::MIN_SIZE.0, 800.0), narrow);
    let (y, top) = (r.rect(r.ids.rows[index("river_lanterns")]).y, r.rect(r.ids.left).y);
    if y < top {
        r.s.panel_y[0] += y - top - 10.0;
        r.frame();
        r.frame();
    }
    check_panel(&r, "narrow");
    assert!(r.rect(r.ids.help_title).h >= 2.0 * 18.0, "the long title wraps beside the cross");
}

#[test]
fn h8_the_help_starts_at_its_row_s_top_and_is_raised_only_to_stay_in_the_window() {
    let mut r = Rig::new(Theme::dark(), SIZE, PreviewState { settings_y: 10_000.0, ..PreviewState::default() });
    let i = index("remove_frozen_ocean_ice");
    let y = r.s.settings_y;
    assert!(r.rect(r.ids.rows[i]).y > SIZE.y / 2.0, "the last row is in the lower half");
    r.click_mark("remove_frozen_ocean_ice");
    assert_eq!(r.s.help, Some(i));
    assert_eq!(r.s.settings_y, y, "the list did not scroll");
    let (row, panel, cross) = (r.rect(r.ids.rows[i]), r.rect(r.ids.help), r.rect(r.ids.help_close));
    snapped(panel.y, row.y, "the panel starts at its row's top");
    assert!(cross.y >= row.y && cross.y + cross.h <= row.y + row.h, "the cross is on the row's line");

    let mut raised = 0;
    for size in [SIZE, Vec2::new(preview::MIN_SIZE.0, 800.0)] {
        for at in [0.0, 150.0, 420.0, 10_000.0] {
            for i in 0..SETTINGS.len() {
                let s = PreviewState { help: Some(i), settings_y: at, panel_y: [at, 0.0], ..PreviewState::default() };
                let r = Rig::new(Theme::dark(), size, s);
                let (Some(row), Some(panel)) = (r.ui.rect(r.ids.rows[i]), r.ui.rect(r.ids.help)) else { continue };
                if panel.h <= 0.0 || row.y < 0.0 || row.y >= size.y {
                    continue;
                }
                let what = format!("{} at {at} in {size:?}", SETTINGS[i].key);
                if row.y + panel.h <= size.y {
                    snapped(panel.y, row.y, &format!("{what}: the panel starts at its row's top"));
                } else {
                    raised += 1;
                    assert!(panel.y + panel.h <= size.y + 0.5 && panel.y + panel.h > size.y - 1.5, "{what}: the panel ends at the window's bottom, {panel:?}");
                }
            }
        }
    }
    assert!(raised > 0, "some row was low enough to raise its help");
}
#[test]
fn h10_the_help_says_tectonic_s_value_the_pack_s_and_the_range() {
    let i = index("temperature_scale");
    let Kind::Number(spec) = SETTINGS[i].kind else { panic!("a number") };
    let s = PreviewState { help: Some(i), ..PreviewState::default() };
    let pack = s.baseline[i];
    let r = Rig::new(Theme::dark(), SIZE, s);
    let want = preview::text::help_facts(&SETTINGS[i].original.to_string(), &pack.to_string(), Some((&spec.min.to_string(), &spec.max.to_string())));
    let said: String = r.list.cmds.iter().filter_map(|c| match c {
        Cmd::Text { text, .. } => Some(text.as_str()),
        _ => None,
    }).collect::<Vec<_>>().join(" ");
    let mut from = 0;
    for word in want.split_whitespace() {
        let at = said[from..].find(word).unwrap_or_else(|| panic!("'{word}' of '{want}' is not drawn"));
        from += at + word.len();
    }
    let r = Rig::new(Theme::dark(), SIZE, PreviewState { help: Some(index("rolling_hills")), ..PreviewState::default() });
    assert_ne!(r.ids.help_facts, Id::ROOT);
    assert!(!preview::text::help_facts("on", "on", None).contains("from"));
}

fn picture(theme: Theme, size: Vec2, key: &str, name: &str) -> (Vec<u8>, Rig) {
    let s = PreviewState { help: Some(index(key)), ..PreviewState::default() };
    let r = Rig::new(theme, size, s);
    let (w, h) = (size.x as u32, size.y as u32);
    let mut out = Renderer::offscreen(w, h, 1.0).expect("offscreen renderer");
    out.begin(theme.ground);
    out.draw_list(&r.list);
    out.end();
    let rgba = out.read_rgba().unwrap();
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, mere_png::encode(w, h, &rgba)).unwrap();
    println!("wrote {}", path.display());
    (rgba, r)
}

fn px(rgba: &[u8], w: f32, x: f32, y: f32) -> [u8; 3] {
    let i = (y as usize * w as usize + x as usize) * 4;
    [rgba[i], rgba[i + 1], rgba[i + 2]]
}

fn same(got: [u8; 3], want: Color, what: &str) {
    let w = [want.r, want.g, want.b].map(|v| (v * 255.0).round() as i32);
    assert!(got.iter().zip(w).all(|(a, b)| (*a as i32 - b).abs() <= 1), "{what}: got {got:?}, want {w:?}");
}

#[test]
fn h9_pictures_in_both_themes() {
    for (theme, tag) in [(Theme::dark(), "dark"), (Theme::light(), "light")] {
        for (size, key, at) in [(SIZE, "temperature_multiplier", "wide"), (Vec2::new(preview::MIN_SIZE.0, 800.0), "temperature_multiplier", "narrow")] {
            let (rgba, r) = picture(theme, size, key, &format!("setting_help_{at}_{tag}.png"));
            let panel = r.rect(r.ids.help);
            same(px(&rgba, size.x, panel.x + panel.w / 2.0, panel.y), theme.edge, "top hairline");
            same(px(&rgba, size.x, panel.x, panel.y + panel.h / 2.0), theme.edge, "left hairline");
            same(px(&rgba, size.x, panel.x + 3.0, panel.y + 3.0), theme.ground, "inside");
            let c = r.rect(r.ids.help_close);
            same(px(&rgba, size.x, c.x + c.w / 2.0 - 1.0, c.y + c.h / 2.0 - 1.0), theme.muted, "the cross");
        }
    }
}
