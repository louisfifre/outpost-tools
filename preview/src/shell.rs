use std::collections::BTreeSet;
use std::sync::Arc;

use mere_app::Cursor;
use mere_draw::{Cmd, DrawList, Weight};
use mere_math::{Color, Rect, Vec2};
use mere_mesh::Orbit;
use mere_layout::{Align, Dim, Display, Edges, Insets, Justify, Margin, Position, Side, Style, Track, Tracks};
use mere_ui::{
    ActionLook, FieldLook, FieldOpts, Id, ImmediateRow, ListRow, PartOpts, RowOpts, ScrollOpts, SelectOpts, Slide, SplitOpts, TabLook, TabOpts, TextLook, Theme, Tone, Ui,
    choice_style, scroll_style, wrap_lines, GripResp, HelpText, Icon, Part, Rule, StagePlan, ValueRow,
};

use crate::home::Home;
use crate::cut::{self, CUT_IMAGE, CutLook, NAV_H, NAV_IMAGE};
use crate::colour::biome_colour;
use crate::figures::{self, CellKind, Figures, List, blocks, figure_cells, js_round, percent};
use crate::history::{Entry, PLOT_H, here, trend};
use crate::map::{Carry, Look, frame_cmds, point_under, structure_near, tick_at};
use crate::paint::{View, row_at};
use crate::panels::{self, Plan};
use crate::run::{self, Ask, DETAIL_BLOCKS, Drawn, Follow, Pace, Steps, duration};
use crate::scene::{self, Level};
use crate::section::{ORE_COLOURS, ORE_KINDS, Shown};
use crate::world::World;
use crate::settings::{Kind, SETTINGS, pack_values, same_value};
use crate::text;
use crate::view_filter;

pub const BAR_H: f32 = 40.0;
pub const CONTENT_TOP: f32 = 10.0;
pub const AREA_POINTS: [u32; 16] = {
    let mut a = [0; 16];
    let mut i = 0;
    while i < 16 {
        a[i] = 256 * (i as u32 + 1);
        i += 1;
    }
    a
};
pub const AREA_FINE_MAX: u32 = 2048;
const UNDER: f32 = 64.0;
pub const MIN_SIZE: (f32, f32) = (panels::MIN_WIDTH, panels::MIN_HEIGHT);

pub fn min_size_px(size: (u32, u32)) -> (u32, u32) {
    let r = raise_to_min(Vec2::new(size.0 as f32, size.1 as f32));
    (r.x as u32, r.y as u32)
}

pub fn raise_to_min(size: Vec2) -> Vec2 {
    let raised = Vec2::new(size.x.max(MIN_SIZE.0), size.y.max(MIN_SIZE.1));
    if raised != size {
        mere_log::observe!(Warn, "a window of {}x{} is smaller than the least the layout holds: using {}x{}", size.x, size.y, raised.x, raised.y);
    }
    raised
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Columns {
    pub pad: Edges,
    pub fig_gap: f32,
    pub goal: f32,
}

pub const PAGE: Columns = Columns { pad: Edges::new(CONTENT_TOP, panels::GAP, 22.0, panels::GAP), fig_gap: panels::FIG_GAP, goal: 14.0 };
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Want {
    Generate,
    Stop,
    Export,
    OpenFolder,
    Apply,
    ChooseFolder,
    Minimize,
    Maximize,
    Close,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Home,
    Preview,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RunEnd {
    Idle,
    Ready,
    Failed,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Grip {
    pub side: usize,
    pub from: f32,
    pub start: f32,
    pub other: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreviewState {
    pub panel_open: [bool; 2],
    pub panel_w: [Option<f32>; 2],
    pub grip: Option<Grip>,
    pub panel_y: [f32; 2],
    pub view: usize,
    pub in3d: bool,
    pub level: Level,
    pub seed: String,
    pub world_open: bool,
    pub settings_open: bool,
    pub figures_open: bool,
    pub history_open: bool,
    pub values: [f64; 43],
    pub baseline: [f64; 43],
    pub places: Vec<crate::places::Place>,
    pub places_open: bool,
    pub folder_refused: bool,
    pub apply: crate::apply::Notice,
    pub detail: usize,
    pub details_open: bool,
    pub settings_y: f32,
    pub view_only: bool,
    pub settings_list: Option<usize>,
    pub list_y: f32,
    pub look: Look,
    pub carry: Option<Carry>,
    pub chosen: [BTreeSet<String>; crate::paint::MAP_VIEWS],
    pub orbit: Option<Orbit>,
    pub turn_from: Option<Vec2>,
    pub cut_at: usize,
    pub cut_look: CutLook,
    pub cut_carry: Option<(Vec2, CutLook)>,
    pub nav_carry: Option<f64>,
    pub chosen_ores: BTreeSet<String>,
    pub samples: u32,
    pub made: Option<Ask>,
    pub follow: Option<Follow>,
    pub trouble: String,
    pub said: String,
    pub steps: Steps,
    pub want: Option<Want>,
    pub pace: Arc<Pace>,
    pub history: Arc<Vec<Entry>>,
    pub before: Option<Arc<Figures>>,
    pub filter: String,
    pub mode: Mode,
    pub maximized: bool,
    pub preview_seen: bool,
    pub ended: RunEnd,
    pub account: Option<String>,
    pub account_menu: Arc<crate::home::AccountMenu>,
    pub account_open: bool,
    pub account_ask: Option<crate::home::AccountAsk>,
    pub bare: bool,
    pub options: Slide,
    pub options_w: f32,
    pub reduce_motion: bool,
    pub help: Option<usize>,
    pub settings_bar: bool,
}

impl PreviewState {
    pub fn for_world(world: Option<&World>) -> PreviewState {
        let mut s = PreviewState::default();
        if let Some(ask) = world.and_then(run::ask_of) {
            run::adopt(&mut s, &ask);
            s.made = Some(ask);
        }
        s
    }
}

impl Default for PreviewState {
    fn default() -> PreviewState {
        PreviewState {
            panel_open: [true, true],
            panel_w: [None, None],
            grip: None,
            panel_y: [0.0, 0.0],
            view: View::Height.index(),
            in3d: false,
            level: Level::default(),
            seed: "94427382".to_string(),
            world_open: true,
            settings_open: true,
            figures_open: true,
            history_open: false,
            values: pack_values(),
            baseline: pack_values(),
            places: Vec::new(),
            places_open: false,
            folder_refused: false,
            apply: Default::default(),
            detail: 2,
            details_open: false,
            settings_y: 0.0,
            view_only: false,
            settings_list: None,
            list_y: 0.0,
            look: Look::REST,
            carry: None,
            chosen: Default::default(),
            orbit: None,
            turn_from: None,
            cut_at: 0,
            cut_look: CutLook::FRESH,
            cut_carry: None,
            nav_carry: None,
            chosen_ores: BTreeSet::new(),
            samples: 256,
            made: None,
            follow: None,
            trouble: String::new(),
            said: String::new(),
            steps: Steps::Empty,
            want: None,
            pace: Arc::default(),
            history: Arc::default(),
            before: None,
            filter: String::new(),
            mode: Mode::Preview,
            maximized: false,
            preview_seen: true,
            ended: RunEnd::Idle,
            account: None,
            account_menu: Arc::default(),
            account_open: false,
            account_ask: None,
            bare: false,
            options: Slide::settled(true),
            options_w: 0.0,
            reduce_motion: false,
            help: None,
            settings_bar: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ShellIds {
    pub page: Id,
    pub left: Id,
    pub middle: Id,
    pub right: Id,
    pub bar: Id,
    pub brand: Id,
    pub account: Id,
    pub account_list: Id,
    pub toggles: [Id; 2],
    pub grips: [Id; 2],
    pub plan: Plan,
    pub panel_scrolls: [Id; 2],
    pub scroll_areas: Vec<Id>,
    pub tools: [Id; 2],
    pub ends: [Id; 3],
    pub bar_buttons: Vec<Id>,
    pub home_pane: Id,
    pub home_body: Id,
    pub strip: Id,
    pub options: Id,
    pub tabs: Vec<Id>,
    pub more: Id,
    pub form: crate::overflow::Form,
    pub world_head: Id,
    pub settings_head: Id,
    pub figures_head: Id,
    pub history_head: Id,
    pub seed: Id,
    pub select: Id,
    pub area_hint: Id,
    pub profiles: Id,
    pub back_pack: Id,
    pub original: Id,
    pub group_resets: [Id; 5],
    pub pack_marks: Vec<Id>,
    pub settings_scroll: Id,
    pub group_heads: Vec<Id>,
    pub rows: Vec<Id>,
    pub help_marks: Vec<Id>,
    pub help: Id,
    pub help_title: Id,
    pub help_text: Id,
    pub help_close: Id,
    pub help_facts: Id,
    pub view_only: Id,
    pub filter_label: Id,
    pub filter_count: Id,
    pub filter_mark: Id,
    pub reset: Id,
    pub place_line: Id,
    pub place_list: Id,
    pub place_rows: Vec<Id>,
    pub place_action: Id,
    pub place_note: &'static str,
    pub place_text: String,
    pub apply: Id,
    pub generate_more: Id,
    pub apply_note: Id,
    pub apply_text: String,
    pub run: Id,
    pub status: Id,
    pub details: Id,
    pub generate: Id,
    pub stage: Id,
    pub frame: Id,
    pub map: Id,
    pub relief: Id,
    pub levels: [Id; 3],
    pub under: Id,
    pub probe: Id,
    pub probe_text: String,
    pub note_text: String,
    pub export: Id,
    pub figures_grid: Id,
    pub figures_text: Vec<String>,
    pub goal_values: Vec<Id>,
    pub history_body: Id,
    pub trends: Vec<Id>,
    pub history_probe: String,
    pub list_block: Id,
    pub list_title: String,
    pub pick: Id,
    pub pick_text: String,
    pub pick_names: Vec<Id>,
    pub pick_none: Id,
    pub filter: Id,
    pub list_scroll: Id,
    pub list_rows: Vec<Id>,
    pub list_keys: Vec<String>,
    pub list_parts: Vec<Id>,
    pub list_part_words: Vec<(String, String)>,
    pub absent_rows: Vec<Id>,
    pub cut: Id,
    pub nav: Id,
    pub nav_note: Id,
    pub cut_view: Id,
    pub cut_box: (f64, f64),
    pub next_cut: Id,
    pub ores: Vec<Id>,
    pub stop: Id,
    pub steps: Id,
    pub steps_bar: Id,
    pub saved: Id,
    pub open_folder: Id,
    pub close_notice: Id,
    pub status_text: String,
    pub generate_text: String,
    pub steps_items: Vec<String>,
}

impl ShellIds {
    fn left_right(&mut self, side: usize, id: Option<Id>) {
        let id = id.unwrap_or(Id::ROOT);
        if side == 0 {
            self.left = id;
        } else {
            self.right = id;
        }
    }
}

impl Default for ShellIds {
    fn default() -> ShellIds {
        let o = Id::ROOT;
        ShellIds {
            page: o,
            left: o,
            middle: o,
            right: o,
            bar: o,
            brand: o,
            account: o,
            account_list: o,
            toggles: [o; 2],
            grips: [o; 2],
            plan: Plan { stacked: false, widths: [0.0; 2] },
            panel_scrolls: [o; 2],
            scroll_areas: Vec::new(),
            tools: [o; 2],
            ends: [o; 3],
            bar_buttons: Vec::new(),
            home_pane: o,
            home_body: o,
            strip: o,
            options: o,
            tabs: Vec::new(),
            more: o,
            form: crate::overflow::Form::default(),
            world_head: o,
            settings_head: o,
            figures_head: o,
            history_head: o,
            seed: o,
            select: o,
            area_hint: o,
            profiles: o,
            back_pack: o,
            original: o,
            group_resets: [o; 5],
            pack_marks: vec![o; SETTINGS.len()],
            settings_scroll: o,
            group_heads: Vec::new(),
            rows: vec![o; SETTINGS.len()],
            help_marks: vec![o; SETTINGS.len()],
            help: o,
            help_title: o,
            help_text: o,
            help_close: o,
            help_facts: o,
            view_only: o,
            filter_label: o,
            filter_count: o,
            filter_mark: o,
            reset: o,
            apply: o,
            generate_more: o,
            apply_note: o,
            apply_text: String::new(),
            place_line: o,
            place_list: o,
            place_rows: Vec::new(),
            place_action: o,
            place_note: "",
            place_text: String::new(),
            run: o,
            status: o,
            details: o,
            generate: o,
            stage: o,
            frame: o,
            map: o,
            relief: o,
            levels: [o; 3],
            under: o,
            probe: o,
            probe_text: String::new(),
            note_text: String::new(),
            export: o,
            figures_grid: o,
            figures_text: Vec::new(),
            goal_values: Vec::new(),
            history_body: o,
            trends: Vec::new(),
            history_probe: String::new(),
            list_block: o,
            list_title: String::new(),
            pick: o,
            pick_text: String::new(),
            pick_names: Vec::new(),
            pick_none: o,
            filter: o,
            list_scroll: o,
            list_rows: Vec::new(),
            list_keys: Vec::new(),
            list_parts: Vec::new(),
            list_part_words: Vec::new(),
            absent_rows: Vec::new(),
            cut: o,
            nav: o,
            nav_note: o,
            cut_view: o,
            cut_box: (0.0, 0.0),
            next_cut: o,
            ores: Vec::new(),
            stop: o,
            steps: o,
            steps_bar: o,
            saved: o,
            open_folder: o,
            close_notice: o,
            status_text: String::new(),
            generate_text: String::new(),
            steps_items: Vec::new(),
        }
    }
}

fn column() -> Style {
    Style { column: true, min_h: Dim::Px(0.0), ..Style::default() }
}

fn fills() -> Style {
    Style { grow: 1.0, shrink: 1.0, basis: Dim::Px(0.0), min_h: Dim::Px(0.0), ..Style::default() }
}

fn world_row() -> Style {
    Style {
        display: Display::Grid,
        cols: Tracks::new(&[Track::Px(108.0), Track::MinMaxFr0(1.0)]),
        gap: Vec2::new(10.0, 0.0),
        align_items: Align::Center,
        ..Style::default()
    }
}

fn rgb(c: [u8; 3]) -> Color {
    Color::hex(((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32)
}

pub fn build(ui: &mut Ui, s: &mut PreviewState, size: Vec2, world: Option<&World>, shown: Option<&Shown>, home: Option<&mut dyn Home>) -> ShellIds {
    build_run(ui, s, size, world, world, shown, home)
}

pub fn build_run(ui: &mut Ui, s: &mut PreviewState, size: Vec2, world: Option<&World>, stage: Option<&World>, shown: Option<&Shown>, home: Option<&mut dyn Home>) -> ShellIds {
    let t = *ui.theme();
    let cols = PAGE;
    let mut ids = ShellIds::default();
    if world.is_some_and(World::coarse) && crate::paint::needs_full(s.view) {
        s.view = View::Biomes.index();
    }

    let open = s.panel_open;
    let plan = panels::plan(size.x, open, s.panel_w);
    if plan.stacked || s.mode != Mode::Preview {
        s.grip = None;
    }
    drag_panel(ui, s, size.x);
    let plan = panels::plan(size.x, open, s.panel_w);
    ids.plan = plan;
    let stacked = plan.stacked;
    let (middle_w, column_h) = if stacked {
        let gap = panels::GAP_STACKED;
        (size.x - 2.0 * gap, ((size.y - BAR_H) / 2.0).floor() - cols.pad.top)
    } else {
        let beside = open.iter().filter(|o| **o).count();
        (size.x - panels::gaps(beside) as f32 * panels::GAP - plan.widths[0] - plan.widths[1], size.y - BAR_H - cols.pad.top - cols.pad.bottom)
    };
    let side = middle_w.min(column_h - UNDER).max(0.0);
    let frame_size = if s.view == crate::paint::SECTION { (middle_w.max(0.0), (column_h - UNDER).max(0.0)) } else { (side, side) };

    ui.node("body", Style { column: true, ..fills() }, |ui| {
        crate::bar::build(ui, s, &mut ids, world, size.x);
        if s.mode == Mode::Home {
            if let Some(home) = home {
                ids.home_pane = ui.node("home", fills(), |ui| home.build(ui, Vec2::new(size.x, size.y - BAR_H)));
                return;
            }
            let pane = Style { pad: cols.pad, ..fills() };
            let body = Style { align_items: Align::Center, justify: Justify::Center, ..fills() };
            let mut home_body = ids.home_body;
            ids.home_pane = ui.node("home", pane, |ui| {
                home_body = ui.node("homeBody", body, |ui| ui.text(text::HOME_LATER, TextLook::body(Tone::Muted)));
            });
            ids.home_body = home_body;
            return;
        }
        let widths = [open[0].then_some(plan.widths[0]), open[1].then_some(plan.widths[1])];
        let layout = if stacked {
            let gap = panels::GAP_STACKED;
            StagePlan { widths, stacked: true, stage_h: column_h, gap, pad: Edges::new(cols.pad.top, gap, cols.pad.bottom, gap) }
        } else {
            StagePlan { widths, stacked: false, stage_h: 0.0, gap: panels::GAP, pad: cols.pad }
        };
        let mut y = s.panel_y;
        let r = ui.stage_template("page", layout, &mut y, |ui, part| match part {
            Part::Side(0) => left_column(ui, s, &mut ids, stacked),
            Part::Side(_) => right_column(ui, s, &mut ids, &t, &cols, world, shown, stacked),
            Part::Stage => middle_column(ui, s, &mut ids, &t, frame_size, middle_w.max(0.0), stage, shown),
        });
        s.panel_y = y;
        ids.page = r.page;
        ids.middle = r.stage;
        for side in 0..2 {
            ids.left_right(side, r.sides[side]);
            if let Some(id) = r.scrolls[side] {
                ids.panel_scrolls[side] = id;
                ids.scroll_areas.push(id);
            }
            if let Some(g) = r.grips[side] {
                grip(ui, s, &mut ids, side, g);
            }
        }
    });
    ids
}

fn drag_panel(ui: &Ui, s: &mut PreviewState, width: f32) {
    let (Some(g), Some(p)) = (s.grip, ui.pointer()) else { return };
    if p.x == g.from {
        return;
    }
    let travel = if g.side == 0 { p.x - g.from } else { g.from - p.x };
    s.panel_w[g.side] = Some(panels::clamp_drag(width, s.panel_open, g.other, g.start + travel));
}

fn grip(ui: &mut Ui, s: &mut PreviewState, ids: &mut ShellIds, side: usize, g: GripResp) {
    let plan = ids.plan;
    ui.title(g.resp.id, text::RESIZE_PANEL);
    ids.grips[side] = g.resp.id;
    if g.resp.pressed {
        if g.reset {
            s.panel_w[side] = None;
            s.grip = None;
        } else if let Some(p) = ui.pointer() {
            s.grip = Some(Grip { side, from: p.x, start: plan.widths[side], other: plan.widths[1 - side] });
        }
    }
    if !g.resp.held && s.grip.is_some_and(|g| g.side == side) {
        s.grip = None;
    }
}

fn left_column(ui: &mut Ui, s: &mut PreviewState, ids: &mut ShellIds, stacked: bool) {
    let muted = TextLook::body(Tone::Muted);

    let r = ui.fold_with("world", text::WORLD, &mut s.world_open, mere_ui::FoldOpts { bare: stacked, ..Default::default() }, |ui| {
        ui.node("seedRow", world_row(), |ui| {
            ui.text(text::SEED, muted);
            let opts = FieldOpts { look: FieldLook::Text, placeholder: text::SEED_RANDOM, max_chars: 64, width: Dim::Pct(100.0), focus: false, ..FieldOpts::default() };
            ids.seed = ui.text_field("seed", &mut s.seed, opts).resp.id;
        });
        ui.node("areaRow", world_row(), |ui| {
            ui.text(text::SPAN, muted);
            let labels: Vec<String> = AREA_POINTS.iter().map(|&p| text::span_value(p as f64 * 16.0)).collect();
            let mut at = AREA_POINTS.iter().position(|&p| p == s.samples).unwrap_or(0);
            let r = ui.select_menu("area", &labels, &mut at, SelectOpts { height: Some(mere_ui::tokens::CONTROL_COMPACT), ..SelectOpts::default() });
            ids.select = r.resp.id;
            if r.changed {
                s.samples = AREA_POINTS.get(at).copied().unwrap_or(s.samples);
                if s.samples > AREA_FINE_MAX && DETAIL_BLOCKS[s.detail] == 16 {
                    s.detail = DETAIL_BLOCKS.iter().position(|&d| d == 32).unwrap_or(s.detail);
                }
            }
        });
        if s.samples > AREA_FINE_MAX {
            ids.area_hint = ui.node("areaHint", Style::default(), |ui| ui.paragraph(text::SPAN_COARSE, TextLook::small(Tone::Muted)));
        }
    });
    ids.world_head = r.id;

    let r = ui.fold_with("settings", text::PROFILES, &mut s.settings_open, mere_ui::FoldOpts { grow: !stacked, ..Default::default() }, |ui| {
        let mut help = Help { open: &mut s.help };
        crate::apply_ui::back_line(ui, &mut s.values, &s.baseline, ids);
        let gutter = if s.settings_bar && !stacked { mere_ui::GUTTER } else { 0.0 };
        view_only_row(ui, (&mut s.view_only, s.view), gutter, &mut help, ids);
        s.settings_bar = settings_scroll(ui, (s.view_only, s.view), &mut s.settings_list, &mut s.settings_y, (&mut s.values, &s.baseline), &mut help, ids, stacked);
    });
    ids.settings_head = r.id;

    run_block(ui, s, ids);
}

pub const FILTER_HELP: usize = SETTINGS.len();

fn row_width(ids: &ShellIds) -> f32 {
    ids.plan.widths[0] - mere_ui::GUTTER
}

fn view_only_row(ui: &mut Ui, filter: (&mut bool, usize), gutter: f32, help: &mut Help, ids: &mut ShellIds) {
    let (only, view) = filter;
    let label = text::view_only(view);
    let count = only.then(|| {
        let shown = view_filter::visible(true, view).iter().map(Vec::len).sum();
        text::shown_of(shown, SETTINGS.len())
    });
    let open = *help.open == Some(FILTER_HELP);
    let text = HelpText { title: text::VIEW_ONLY_TITLE, hint: text::VIEW_ONLY_HINT, facts: "" };
    let row = ValueRow { label: &label, note: count.as_deref().unwrap_or(""), mark: text::HELP_MARK, width: row_width(ids) + gutter, control_w: panels::setting_field(), gutter };
    let r = ui.value_row("view_only", row, open.then_some(text), |ui| {
        ui.toggle("field", only, text::ON, text::OFF);
    });
    ids.view_only = r.row;
    ids.filter_label = r.label;
    ids.filter_mark = r.mark.id;
    ids.filter_count = r.note.unwrap_or(Id::ROOT);
    if r.mark.clicked {
        *help.open = if open { None } else { Some(FILTER_HELP) };
    }
    keep_help(ids, r.help, help.open);
}

fn value_words(kind: Kind, v: f64) -> String {
    match kind {
        Kind::Number(_) => crate::settings::shown(v),
        Kind::Switch => if v != 0.0 { text::ON } else { text::OFF }.to_string(),
    }
}

fn setting_facts(i: usize, baseline: &[f64; 43]) -> String {
    let set = &SETTINGS[i];
    let (original, pack) = (value_words(set.kind, set.original), value_words(set.kind, baseline[i]));
    match set.kind {
        Kind::Number(spec) => text::help_facts(&original, &pack, Some((&crate::settings::shown(spec.min), &crate::settings::shown(spec.max)))),
        Kind::Switch => text::help_facts(&original, &pack, None),
    }
}

#[allow(clippy::too_many_arguments)]
fn settings_scroll(ui: &mut Ui, cut: (bool, usize), list: &mut Option<usize>, y: &mut f32, held: (&mut [f64; 43], &[f64; 43]), help: &mut Help, ids: &mut ShellIds, stacked: bool) -> bool {
    let (values, baseline) = held;
    let key = view_filter::list_key(cut.0, cut.1);
    if *list != key {
        *list = key;
        *y = 0.0;
    }
    let groups = view_filter::visible(cut.0, cut.1);
    let width = row_width(ids);
    let mut rows = |ui: &mut Ui, ids: &mut ShellIds| {
        for (g, members) in groups.iter().enumerate().filter(|(_, m)| !m.is_empty()) {
            let whole: Vec<usize> = (0..SETTINGS.len()).filter(|&i| SETTINGS[i].group == g).collect();
            let moved = whole.iter().any(|&i| !same_value(values[i], baseline[i]));
            let mut arrow = None;
            let reset = |ui: &mut Ui| {
                if moved {
                    let r = ui.small_icon("reset", back_icon(), TextLook::label().line, Margin::default());
                    ui.title(r.id, text::GROUP_RESET_HINT);
                    arrow = Some(r);
                }
            };
            let mut built = Vec::new();
            let r = ui.titled_group(&format!("g{g}"), text::GROUPS[g], reset, |ui| {
                for &i in members {
                    let set = &SETTINGS[i];
                    let pack = (!same_value(values[i], baseline[i])).then(|| value_words(set.kind, baseline[i]));
                    let open = *help.open == Some(i);
                    let facts = open.then(|| setting_facts(i, baseline));
                    let about = facts.as_deref().map(|facts| HelpText { title: set.label, hint: text::setting_hint(set.key), facts });
                    let row = ValueRow { label: set.label, note: pack.as_deref().unwrap_or(""), mark: text::HELP_MARK, width, control_w: panels::setting_field(), gutter: 0.0 };
                    let v = &mut values[i];
                    let r = ui.value_row(set.key, row, about, |ui| match set.kind {
                        Kind::Number(spec) => {
                            ui.number("field", v, spec);
                        }
                        Kind::Switch => {
                            let mut on = *v != 0.0;
                            if ui.toggle("field", &mut on, text::ON, text::OFF).clicked {
                                *v = if on { 1.0 } else { 0.0 };
                            }
                        }
                    });
                    if let Some(note) = r.note {
                        ui.title(note, text::PACK_VALUE_HINT);
                    }
                    if r.mark.clicked {
                        *help.open = if open { None } else { Some(i) };
                    }
                    built.push((i, r));
                }
            });
            ids.group_resets[g] = arrow.map_or(Id::ROOT, |r| r.id);
            if arrow.is_some_and(|r| r.clicked) {
                for &i in &whole {
                    values[i] = baseline[i];
                }
            }
            for (i, r) in built {
                ids.rows[i] = r.row;
                ids.help_marks[i] = r.mark.id;
                ids.pack_marks[i] = r.note.unwrap_or(Id::ROOT);
                keep_help(ids, r.help, help.open);
            }
            ids.group_heads.push(r.head);
        }
        ids.reset = ui.node("reset", Style { column: true, shrink: 0.0, pad: Edges::new(mere_ui::tokens::GAP_WIDE, 0.0, 0.0, 0.0), ..Style::default() }, |ui| {
            ui.paragraph(text::PACK_NOTE, TextLook::small(Tone::Muted));
        });
    };
    if stacked {
        ids.settings_scroll = ui.node("settings", Style { column: true, shrink: 0.0, ..Style::default() }, |ui| rows(ui, ids));
        false
    } else {
        let r = ui.scroll("settings", y, scroll_style(), ScrollOpts::LIST, |ui| rows(ui, ids));
        ids.settings_scroll = r.id;
        ids.scroll_areas.push(r.id);
        r.overflow
    }
}

struct Help<'a> {
    open: &'a mut Option<usize>,
}

const BACK: &str = "M4 2h1v1h-1zM3 3h1v1h-1zM2 4h7v1h-7zM3 5h1v1h-1zM4 6h1v1h-1zM9 5h1v3h-1zM4 8h5v1h-5z";

fn back_icon() -> &'static Icon {
    static ICON: std::sync::OnceLock<Icon> = std::sync::OnceLock::new();
    ICON.get_or_init(|| {
        Icon::parse(BACK, mere_ui::SMALL_ICON).unwrap_or_else(|e| {
            mere_log::observe!(Error, "the group's arrow: {e}");
            Icon { grid: mere_ui::SMALL_ICON, figures: Vec::new() }
        })
    })
}

fn keep_help(ids: &mut ShellIds, help: Option<mere_ui::HelpResp>, open: &mut Option<usize>) {
    let Some(r) = help else { return };
    ids.help = r.panel;
    ids.help_title = r.title;
    ids.help_close = r.close;
    ids.help_text = r.hint;
    ids.help_facts = r.facts.unwrap_or(Id::ROOT);
    if r.closed {
        *open = None;
    }
}

pub fn help_escape(s: &mut PreviewState, ui: &Ui, e: &mere_app::Event) -> bool {
    let escape = matches!(e, mere_app::Event::Key { key: mere_app::Key::Escape, .. });
    if escape && !ui.menu_open() && ui.focused().is_none() && s.help.is_some() {
        s.help = None;
        return true;
    }
    false
}

fn status_words(s: &PreviewState) -> String {
    if let Some(f) = &s.follow {
        let elapsed = duration(f.seconds);
        let clock = match f.expected {
            Some(e) => text::running(&elapsed, &duration(e)),
            None => text::measuring(&elapsed),
        };
        return if matches!(f.drawn, Drawn::Sketch(_) | Drawn::Partial(_)) { format!("{clock} {}", text::SKETCH_READABLE) } else { clock };
    }
    if !s.trouble.is_empty() {
        return s.trouble.clone();
    }
    if !s.said.is_empty() {
        return s.said.clone();
    }
    String::new()
}

fn made_shows_form(s: &PreviewState) -> bool {
    s.made.as_ref().is_some_and(|m| m.same_as(&s.seed, s.samples, DETAIL_BLOCKS[s.detail], &s.values))
}

const GENERATE_PART_W: f32 = 178.0;
const RUNNING_PART_W: f32 = 142.0;

fn run_block(ui: &mut Ui, s: &mut PreviewState, ids: &mut ShellIds) {
    crate::apply_ui::forget(ids);
    let style = Style { column: true, margin: Margin { top: Side::Auto, ..Margin::default() }, shrink: 0.0, ..Style::default() };
    ids.run = ui.node("run", style, |ui| {
        ids.status_text = status_words(s);
        if !ids.status_text.is_empty() || crate::apply_ui::has_words(&s.places, &s.values, &s.apply, s.folder_refused) {
            ui.rule(Rule::Section, Edges::default());
        }
        let inner = Style { column: true, pad: Edges::new(mere_ui::tokens::GAP_WIDE, 0.0, 0.0, 0.0), gap: Vec2::new(0.0, mere_ui::tokens::GAP), ..Style::default() };
        ui.node("runBody", inner, |ui| {
            if !ids.status_text.is_empty() {
                let tone = if s.follow.is_none() && !s.trouble.is_empty() { Tone::Warn } else { Tone::Muted };
                let words = ids.status_text.clone();
                ids.status = ui.node("status", Style::default(), |ui| ui.paragraph(&words, TextLook::status(tone)));
            }
            let same = made_shows_form(s);
            let busy = s.follow.as_ref().map(|f| (f.ask.same_as(&s.seed, s.samples, DETAIL_BLOCKS[s.detail], &s.values), f.share(), f.stopping));
            crate::apply_ui::apply_words(ui, &s.places, &s.values, &s.apply, s.folder_refused, ids);
            let row = ui.rect(ui.peek_key("go"));
            let generate_part = Style { basis: Dim::Px(if busy.is_some_and(|b| b.0) { RUNNING_PART_W } else { GENERATE_PART_W }), grow: 0.0, min_w: Dim::Px(0.0), ..Style::default() };
            let apply_part = Style { grow: 1.0, basis: Dim::Px(0.0), min_w: Dim::Px(0.0), ..Style::default() };
            ui.node("go", Style { gap: Vec2::new(6.0, 0.0), ..Style::default() }, |ui| {
                ui.node("generateHalf", generate_part, |ui| generate_split(ui, s, ids, same, busy, row));
                if let Some((_, _, stopping)) = busy {
                    let r = ui.stop_action("stopRun", stopping);
                    ids.stop = r.id;
                    ui.title(r.id, text::STOP);
                    if r.clicked {
                        s.want = Some(Want::Stop);
                    }
                }
                ui.node("applyHalf", apply_part, |ui| {
                    let a = crate::apply_ui::Apply { values: &s.values, places: &mut s.places, open: &mut s.places_open, notice: &s.apply, want: &mut s.want, row };
                    crate::apply_ui::apply_split(ui, a, ids);
                });
            });
        });
    });
}

fn generate_split(ui: &mut Ui, s: &mut PreviewState, ids: &mut ShellIds, same: bool, busy: Option<(bool, f32, bool)>, row: Option<mere_math::Rect>) {
    let (word, look, stopping) = match busy {
        Some((true, share, stopping)) => (text::GENERATING, ActionLook::Running { share }, stopping),
        Some((false, _, stopping)) => (text::GENERATE, ActionLook::Primary, stopping),
        None => (text::GENERATE, ActionLook::Primary, false),
    };
    let word_disabled = busy.map_or(same, |(this, _, stopping)| this || stopping);
    ids.generate_text = word.to_string();
    let opts = SplitOpts { word_disabled, chevron_disabled: stopping, up: true, list_over: row };
    let mut open = s.details_open;
    let mut picked = None;
    let r = ui.split_action("generate", word, look, &mut open, opts, |ui| {
        ui.group("details", |ui| {
            for (i, name) in text::DETAILS.iter().enumerate() {
                let wait = s.pace.about(s.samples, DETAIL_BLOCKS[i]).map(duration).unwrap_or_default();
                let disabled = DETAIL_BLOCKS[i] == 16 && s.samples > AREA_FINE_MAX;
                let row = ImmediateRow { label: name, detail: &wait, detail_tail: "", selected: i == s.detail, disabled };
                let o = ui.immediate_row(&format!("d{i}"), row);
                ui.title(o.id, if disabled { text::SPAN_COARSE } else { text::DETAIL_HINT });
                if o.clicked {
                    picked = Some(i);
                }
            }
        });
    });
    if let Some(i) = picked {
        s.detail = i;
        open = false;
    }
    s.details_open = open;
    let w = r.word.expect("a split has its word");
    ids.generate = w.id;
    ids.generate_more = r.line.id;
    ids.details = r.list.unwrap_or(Id::ROOT);
    if w.clicked && !word_disabled {
        s.want = Some(Want::Generate);
    }
}

fn middle_column(ui: &mut Ui, s: &mut PreviewState, ids: &mut ShellIds, t: &Theme, frame_size: (f32, f32), column_w: f32, world: Option<&World>, shown: Option<&Shown>) {
    let (side, frame_h) = frame_size;
    let stage = Style { align_items: Align::Center, ..Style { column: true, ..fills() } };
    ids.stage = ui.node("stage", stage, |ui| {
        let frame = Style { position: Position::Relative, w: Dim::Px(side), h: Dim::Px(frame_h), shrink: 0.0, ..Style::default() };
        ids.frame = ui.node("frame", frame, |ui| {
            let view = View::from_index(s.view);
            let mut words = None;
            let drawn = s.follow.as_ref().map_or(Drawn::Nothing, |f| f.drawn);
            match (world, view) {
                (None, _) => words = Some(text::NO_PREVIEW),
                (Some(w), None) if drawn != Drawn::Nothing && w.section.is_none() => words = Some(text::SECTION_PENDING),
                (Some(w), Some(View::Structures)) if drawn != Drawn::Nothing && w.structures.is_none() => words = Some(text::STRUCTURES_PENDING),
                (Some(w), None) if w.section.is_none() => words = Some(text::NO_SECTION),
                (Some(w), None) => {
                    if let Some(shown) = shown {
                        cut_frame(ui, s, ids, t, w, shown, (side, frame_h));
                    }
                }
                (Some(w), Some(View::Structures)) if w.structures.is_none() => words = Some(text::NO_STRUCTURES),
                (Some(w), Some(_)) if s.in3d => ids.relief = relief_canvas(ui, s, side, w),
                (Some(w), Some(view)) => ids.map = map_canvas(ui, s, t, side, w, view),
            }
            if s.follow.is_some() && drawn == Drawn::Nothing {
                let inset = Insets { left: Dim::Px(0.0), right: Dim::Px(0.0), top: Dim::Px(0.0), bottom: Dim::Px(0.0) };
                ui.fill(Style { position: Position::Absolute, inset, ..Style::default() }, t.ground.with_alpha(0.7));
            }
            if let Some(words) = words {
                note(ui, words);
                ids.note_text = words.to_string();
            }
            let under_w = if ids.plan.stacked { column_w.max(side) } else { side };
            let out = Dim::Px((side - under_w) / 2.0);
            let under = Style {
                position: Position::Absolute,
                inset: Insets { left: out, right: out, top: Dim::Px(frame_h + 10.0), ..Insets::default() },
                column: true,
                gap: Vec2::new(0.0, 6.0),
                ..Style::default()
            };
            let probe_text = if view.is_none() { cut_probe_text(ui, s, ids, world, shown) } else { probe_text(ui, s, ids, side, world) };
            ids.probe_text = probe_text.clone();
            let cuts = if view.is_none() { world.and_then(|w| w.section.as_ref()).map_or(0, |sec| sec.cuts.len()) } else { 0 };
            ids.under = ui.node("under", under, |ui| {
                let levels = ids.relief != Id::ROOT;
                let split = levels && under_w < LEVELS_BESIDE_FROM;
                let row = Style { wrap: split, gap: Vec2::new(18.0, 6.0), align_items: Align::Baseline, ..Style::default() };
                ui.node("probeRow", row, |ui| {
                    let basis = if split { Dim::Pct(100.0) } else { Dim::Px(0.0) };
                    let probe = Style { grow: 1.0, basis, min_w: Dim::Px(0.0), ..Style::default() };
                    ids.probe = ui.node("probe", probe, |ui| ui.ellipsis(&probe_text, TextLook::body(Tone::Muted)));
                    if cuts > 0 {
                        let r = ui.action("nextCut", text::NEXT_CUT, ActionLook::Link);
                        ids.next_cut = r.id;
                        ui.title(r.id, text::NEXT_CUT_HINT);
                        if r.clicked {
                            s.cut_at = (s.cut_at + 1) % cuts;
                        }
                    }
                    if levels {

                        let style = Style { grow: if split { 1.0 } else { 0.0 }, ..choice_style() };
                        ui.node("levels", style, |ui| {
                            for level in Level::ALL {
                                let i = level.index();
                                let words = if under_w < LEVELS_LONG_FROM { text::LEVELS_SHORT } else { text::LEVELS };
                                let r = ui.tab(&format!("level{i}"), words[i], TabLook::Choice, TabOpts { pressed: s.level == level, disabled: false });
                                ids.levels[i] = r.id;
                                ui.title(r.id, text::LEVEL_HINTS[i]);
                                if r.clicked {
                                    s.level = level;
                                }
                            }
                        });
                    }
                    let r = ui.action("export", text::EXPORT, ActionLook::Link);
                    ids.export = r.id;
                    ui.title(r.id, text::EXPORT_HINT);
                    if r.clicked {
                        s.want = Some(Want::Export);
                    }
                });
                steps_block(ui, s, ids, t, under_w);
            });
        });
    });
}

const LEVELS_BESIDE_FROM: f32 = 440.0;
const LEVELS_LONG_FROM: f32 = 300.0;

fn steps_block(ui: &mut Ui, s: &mut PreviewState, ids: &mut ShellIds, t: &Theme, width: f32) {
    let shown = match &s.follow {
        Some(f) => Steps::Run { done: f.done.clone(), now: f.current(), share: f.share() },
        None => s.steps.clone(),
    };
    let muted = TextLook::body(Tone::Muted);
    let now_look = TextLook::body(Tone::Text);
    let column = Style { column: true, gap: Vec2::new(0.0, mere_ui::tokens::GAP_TIGHT), ..Style::default() };
    ids.steps = ui.node("steps", column, |ui| match &shown {
        Steps::Empty => {}
        Steps::Run { done, now, share } => {
            let (line, text_colour, share) = (t.line, t.text, *share);
            ids.steps_bar = ui
                .canvas("bar", Style { h: Dim::Px(1.0), shrink: 0.0, ..Style::default() }, |_, _| {
                    vec![
                        Cmd::Fill { rect: Rect::new(0.0, 0.0, width, 1.0), color: line },
                        Cmd::Fill { rect: Rect::new(0.0, 0.0, share.clamp(0.0, 1.0) * width, 1.0), color: text_colour },
                    ]
                })
                .id;
            let row = Style { gap: Vec2::new(14.0, 0.0), min_w: Dim::Px(0.0), overflow: mere_layout::Overflow::Hidden, ..Style::default() };
            ui.node("line", row, |ui| {
                for (i, (label, seconds)) in done.iter().enumerate() {
                    let took = duration(*seconds);
                    ids.steps_items.push(format!("{} {label} {took}", text::DONE_MARK));
                    let step = Style { gap: Vec2::new(6.0, 0.0), min_w: Dim::Px(0.0), ..Style::default() };
                    ui.node(&format!("step{i}"), step, |ui| {
                        ui.text(text::DONE_MARK, muted);
                        ui.ellipsis(label, muted);
                        ui.text(&took, muted);
                    });
                }
                if !now.is_empty() {
                    ids.steps_items.push(format!("{} {now}", text::NOW_MARK));
                    ui.node("now", Style { gap: Vec2::new(6.0, 0.0), shrink: 0.0, ..Style::default() }, |ui| {
                        ui.text(text::NOW_MARK, now_look);
                        ui.text(now, now_look);
                    });
                }
            });
        }
        Steps::Saved { folder } => {
            let notice = Style { wrap: true, align_items: Align::Baseline, gap: Vec2::new(16.0, 2.0), ..Style::default() };
            ids.saved = ui.node("saved", notice, |ui| {
                let path = Style { basis: Dim::Pct(100.0), column: true, min_w: Dim::Px(0.0), ..Style::default() };
                ui.node("path", path, |ui| ui.flow(text::EXPORTED_TO, Tone::Muted, 6.0, folder, now_look));
                let r = ui.action("openFolder", text::OPEN_FOLDER, ActionLook::Link);
                ids.open_folder = r.id;
                if r.clicked {
                    s.want = Some(Want::OpenFolder);
                }
                let r = ui.action("closeNotice", text::CLOSE_NOTICE, ActionLook::Link);
                ids.close_notice = r.id;
                if r.clicked {
                    s.steps = Steps::Empty;
                }
            });
        }
    });
}

fn cut_frame(ui: &mut Ui, s: &mut PreviewState, ids: &mut ShellIds, t: &Theme, world: &World, shown: &Shown, size: (f32, f32)) {
    let section = world.section.as_ref().expect("a cut is shown only for a world with a section");
    let (w, h) = size;
    let length = section.length;
    let ground = &shown.ground;
    let range = cut::nav_range(section, ground);
    let note_text = text::nav_note(&text::times(cut::nav_times(length, w as f64, range)));
    let muted = TextLook::body(Tone::Muted);
    let lines = wrap_lines(&note_text, muted, w).len() as f32;
    let box_h = (h - NAV_H - 8.0 - 18.0 * lines - 8.0 - 8.0).max(0.0);
    let (bw, bh) = (w as f64, box_h as f64);
    s.cut_look = cut::settled(s.cut_look, bw, bh, ground, length);
    ids.cut_box = (bw, bh);
    let (line, text_colour) = (t.line, t.text);

    let column = Style {
        position: Position::Absolute,
        inset: Insets { left: Dim::Px(0.0), right: Dim::Px(0.0), top: Dim::Px(0.0), bottom: Dim::Px(0.0) },
        column: true,
        gap: Vec2::new(0.0, 8.0),
        ..Style::default()
    };
    ids.cut = ui.node("cut", column, |ui| {
        let nav_style = Style { h: Dim::Px(NAV_H), shrink: 0.0, ..Style::default() };
        ids.nav = ui
            .canvas("nav", nav_style, |ui, resp| {
                if let Some(rect) = resp.rect {
                    let pointer = ui.pointer();
                    if let (true, Some(p)) = (resp.pressed, pointer) {
                        let x = (p.x - rect.x) as f64;
                        let frame = cut::nav_frame(s.cut_look, bw, bh, length, ground, section, range, bw).rect();
                        let (left, right) = (frame.x as f64, (frame.x + frame.w) as f64);
                        let inside = x >= left - 3.0 && x <= right + 3.0;
                        s.nav_carry = Some(if inside { x - left } else { frame.w as f64 / 2.0 });
                    }
                    if let (Some(grip), Some(p)) = (s.nav_carry, pointer) {
                        let go = cut::nav_go(s.cut_look, grip, (p.x - rect.x) as f64, bw, length);
                        s.cut_look = cut::settled(go, bw, bh, ground, length);
                    }
                    if !resp.held {
                        s.nav_carry = None;
                    }
                }
                let frame = cut::nav_frame(s.cut_look, bw, bh, length, ground, section, range, bw).rect();
                if resp.hovered || resp.held {
                    let on_frame = resp.rect.zip(ui.pointer()).is_some_and(|(r, p)| frame.contains(Vec2::new(p.x - r.x, p.y - r.y)));
                    ui.want_cursor(if s.nav_carry.is_some() || on_frame { Cursor::Grab } else { Cursor::Hand });
                }
                vec![
                    Cmd::Image { image: NAV_IMAGE, rect: Rect::new(0.0, 0.0, w, NAV_H - 1.0) },
                    Cmd::Frame { rect: frame, width_px: 1.0, color: text_colour },
                    Cmd::Fill { rect: Rect::new(0.0, NAV_H - 1.0, w, 1.0), color: line },
                ]
            })
            .id;
        let note_style = Style { shrink: 0.0, margin: Margin { bottom: Side::Px(8.0), ..Margin::default() }, ..Style::default() };
        ids.nav_note = ui.node("navNote", note_style, |ui| ui.paragraph(&note_text, muted));
        let view_style = Style { grow: 1.0, basis: Dim::Px(0.0), min_h: Dim::Px(0.0), ..Style::default() };
        ids.cut_view = ui
            .canvas("cutView", view_style, |ui, resp| {
                if let Some(rect) = resp.rect {
                    if let Some((notches, p)) = ui.take_wheel(resp.id) {
                        let at = ((p.x - rect.x) as f64, (p.y - rect.y) as f64);
                        s.cut_look = cut::wheel(s.cut_look, at, notches, bw, bh, ground, length);
                    }
                    let pointer = ui.pointer();
                    if let (true, Some(p)) = (resp.pressed, pointer) {
                        s.cut_carry = Some((p, s.cut_look));
                    }
                    if let (Some((from, start)), Some(p)) = (s.cut_carry, pointer) {
                        s.cut_look = cut::dragged(start, (p.x - from.x) as f64, (p.y - from.y) as f64, bw, bh, ground, length);
                    }
                    if !resp.held {
                        s.cut_carry = None;
                    }
                }
                if resp.hovered || resp.held {
                    ui.want_cursor(Cursor::Crosshair);
                }
                let mut cmds = vec![Cmd::PushClip { rect: Rect::new(0.0, 0.0, w, box_h - 1.0) }];
                if let Some(sight) = cut::sight(s.cut_look, bw, bh, length, ground.rows) {
                    cmds.push(Cmd::Image { image: CUT_IMAGE, rect: cut::sheet_rect(s.cut_look, sight, bh) });
                }
                cmds.push(Cmd::PopClip);
                cmds.push(Cmd::Fill { rect: Rect::new(0.0, box_h - 1.0, w, 1.0), color: line });
                cmds
            })
            .id;
    });
}

fn cut_probe_text(ui: &Ui, s: &PreviewState, ids: &ShellIds, world: Option<&World>, shown: Option<&Shown>) -> String {
    let (Some(w), Some(shown)) = (world, shown) else { return String::new() };
    let Some(section) = w.section.as_ref() else { return String::new() };
    let cut = &section.cuts[shown.at];
    let rest = || text::cut_rest(shown.at + 1, section.cuts.len(), &text::num(cut.z), &text::num(cut.x), &text::num(cut.x + section.length as f64));
    let (Some(p), Some(rect)) = (ui.pointer(), ui.rect(ids.cut_view)) else { return rest() };
    if !rect.contains(p) {
        return rest();
    }
    cut::probe(w, shown, s.cut_look, ((p.x - rect.x) as f64, (p.y - rect.y) as f64)).unwrap_or_else(rest)
}

fn note(ui: &mut Ui, words: &str) {
    let style = Style {
        position: Position::Absolute,
        inset: Insets { left: Dim::Px(0.0), right: Dim::Px(0.0), top: Dim::Px(0.0), bottom: Dim::Px(0.0) },
        pad: Edges::all(40.0),
        align_items: Align::Center,
        justify: Justify::Center,
        ..Style::default()
    };
    ui.node("note", style, |ui| ui.paragraph(words, TextLook::body(Tone::Muted)));
}

fn probe_text(ui: &Ui, s: &PreviewState, ids: &ShellIds, side: f32, world: Option<&World>) -> String {
    let Some(w) = world else { return String::new() };
    let map_shown = ids.map != Id::ROOT;
    let rest = || text::area_probe(&text::num(w.span()), &text::num(w.span() / 8.0), map_shown && tick_at(w, s.look, s.cut_at).is_some());
    let (Some(p), Some(rect), Some(view)) = (ui.pointer(), ui.rect(ids.map), View::from_index(s.view)) else { return rest() };
    if !map_shown || !rect.contains(p) {
        return rest();
    }
    let local = Vec2::new(p.x - rect.x, p.y - rect.y);
    if view == View::Structures {
        if let Some((kind, x, z)) = structure_near(w, &s.chosen[View::Structures.index()], s.look, side, local) {
            let name = text::pretty(&w.structures.as_ref().expect("a near structure needs structures").ids[kind]);
            return text::structure_probe(&text::num(x), &text::num(z), &name);
        }
    }
    let (col, row, i) = point_under(w, s.look, side, local);
    text::probe(
        &text::num(w.origin_x + col as f64 * w.step),
        &text::num(w.origin_z + row as f64 * w.step),
        &text::num(w.heights[i] as f64),
        &text::pretty(&w.biomes[w.biome_at[i] as usize].id),
    )
}

fn map_canvas(ui: &mut Ui, s: &mut PreviewState, t: &Theme, side: f32, world: &World, view: View) -> Id {
    let style = Style { w: Dim::Px(side), h: Dim::Px(side), shrink: 0.0, ..Style::default() };
    let (grid, muted) = (t.grid, t.muted);
    let resp = ui.canvas("map", style, |ui, resp| {
        if let Some(rect) = resp.rect {
            if let Some((notches, p)) = ui.take_wheel(resp.id) {
                s.look = s.look.wheel(Vec2::new((p.x - rect.x) / rect.w, (p.y - rect.y) / rect.h), notches);
            }
            let pointer = ui.pointer();
            if resp.pressed {
                if let Some(from) = pointer {
                    s.carry = Some(Carry { from, look: s.look, carried: false });
                }
            }
            if let (Some(c), Some(p)) = (s.carry.as_mut(), pointer) {
                let d = Vec2::new(p.x - c.from.x, p.y - c.from.y);
                if !c.carried && d.x.hypot(d.y) >= 4.0 {
                    c.carried = true;
                }
                if c.carried {
                    s.look = Look::dragged(c.look, d, side);
                }
            }
            if resp.clicked && view != View::Structures && s.carry.is_some_and(|c| !c.carried) {
                let under = pointer.map(|p| point_under(world, s.look, side, Vec2::new(p.x - rect.x, p.y - rect.y)).2);
                if let Some((at, ids)) = under.and_then(|i| row_at(world, view, i)) {
                    let id = ids[at as usize].clone();
                    let set = &mut s.chosen[view.index()];
                    if !set.remove(&id) {
                        set.insert(id);
                    }
                }
            }
            if resp.hovered || resp.held {
                let carried = s.carry.is_some_and(|c| c.carried) && resp.held;
                ui.want_cursor(if carried { Cursor::Grab } else { Cursor::Crosshair });
            }
            if !resp.held {
                s.carry = None;
            }
        }
        frame_cmds(world, view, &s.chosen[view.index()], s.look, side, grid, muted, s.cut_at)
    });
    resp.id
}
fn relief_canvas(ui: &mut Ui, s: &mut PreviewState, side: f32, world: &World) -> Id {
    let style = Style { w: Dim::Px(side), h: Dim::Px(side), shrink: 0.0, ..Style::default() };
    let resp = ui.canvas("relief", style, |ui, resp| {
        let orbit = s.orbit.get_or_insert_with(|| scene::orbit(world, None));
        if let Some(rect) = resp.rect {
            if let Some((notches, _)) = ui.take_wheel(resp.id) {
                orbit.zoom(notches);
            }
            let pointer = ui.pointer();
            if resp.pressed {
                s.turn_from = pointer;
            }
            if let (Some(from), Some(p)) = (s.turn_from, pointer) {
                orbit.drag(p.x - from.x, p.y - from.y, rect.h);
                s.turn_from = Some(p);
            }
            if !resp.held {
                s.turn_from = None;
            }
        }
        Vec::new()
    });
    resp.id
}

enum Pick {
    Toggle(String),
    Part(Vec<String>),
    Clear,
}

fn right_column(ui: &mut Ui, s: &mut PreviewState, ids: &mut ShellIds, t: &Theme, cols: &Columns, world: Option<&World>, shown: Option<&Shown>, stacked: bool) {
    let cut = s.view == crate::paint::SECTION;
    let plot_w = ids.plan.widths[1] - if stacked { mere_ui::GUTTER } else { 0.0 };
    if !cut {
        figures_block(ui, s, ids, t, cols, world, plot_w, stacked);
    }

    let block = if stacked { Style { column: true, shrink: 0.0, ..Style::default() } } else { Style { column: true, ..fills() } };
    ids.list_block = ui.node("listBlock", block, |ui| {
        if !cut {
            ui.rule(Rule::Section, Edges::default());
        }
        let pad = Edges::new(if cut { 0.0 } else { 9.0 }, 0.0, 0.0, 0.0);
        let inner = if stacked { Style { column: true, pad, gap: Vec2::new(0.0, 6.0), shrink: 0.0, ..Style::default() } } else { Style { column: true, pad, gap: Vec2::new(0.0, 6.0), ..fills() } };
        ui.node("listBody", inner, |ui| {
            if cut {
                ore_list(ui, s, ids, world, shown, stacked);
            } else {
                view_list(ui, s, ids, world, stacked);
            }
        });
    });
}

fn list_area(ui: &mut Ui, stacked: bool, y: &mut f32, body: impl FnOnce(&mut Ui)) -> (Id, bool) {
    if stacked {
        (ui.node("list", Style { column: true, shrink: 0.0, ..Style::default() }, body), false)
    } else {
        (ui.scroll("list", y, scroll_style(), ScrollOpts::LIST, body).id, true)
    }
}

fn ore_list(ui: &mut Ui, s: &mut PreviewState, ids: &mut ShellIds, world: Option<&World>, shown: Option<&Shown>, stacked: bool) {
    let title = text::ORE_LIST[0].to_uppercase();
    let section = world.and_then(|w| w.section.as_ref());
    let figures: Vec<(usize, String, String, String)> = match shown {
        Some(shown) => (0..ORE_KINDS.len())
            .filter_map(|k| {
                let f = shown.play.per_chunk[k].as_ref()?;
                let figure = |v: Option<f64>| v.map_or("\u{2013}".to_string(), |v| text::num_digits(v, 1));
                Some((k, figure(f.low), figure(f.high), f.from.join(", ")))
            })
            .collect(),
        None => Vec::new(),
    };
    ui.node("listHead", column(), |ui| {
        ui.node("title", Style { pad: Edges::new(0.0, 0.0, 2.0, 0.0), ..Style::default() }, |ui| {
            ui.text(&title, TextLook::heading());
        });
        let pick = Style { h: Dim::Px(34.0), overflow: mere_layout::Overflow::Hidden, ..Style::default() };
        let words = match (shown, section) {
            (Some(_), Some(sec)) if sec.unplayed() > 0 => text::ore_unplayed(sec.unplayed()),
            (Some(_), _) => text::ORE_PICK_HINT.to_string(),
            (None, _) => String::new(),
        };
        ids.pick = ui.node("pick", pick, |ui| ui.paragraph(&words, TextLook::small(Tone::Muted)));
    });
    ids.list_title = title;
    if shown.is_some() {
        let head = ui.list_head("legend", text::ORE_LIST[1], text::ORE_COLUMNS[0], text::ORE_COLUMNS[1]);
        let hint = text::ore_columns_hint(&text::num(shown.map_or(0, |s| s.play.counted) as f64));
        ui.title(head[0], &hint);
        ui.title(head[1], &hint);
    }
    let (list, scrolls) = list_area(ui, stacked, &mut s.list_y, |ui| {
        for (k, low, high, from) in &figures {
            let name = ORE_KINDS[*k];
            let row = ListRow { swatch: rgb(ORE_COLOURS[*k]), name: text::ORES[*k], width: low, share: high };
            let opts = RowOpts { pressed: s.chosen_ores.contains(name), choosing: !s.chosen_ores.is_empty(), ..RowOpts::default() };
            let r = ui.list_row(&format!("ore{k}"), &row, opts);
            ui.title(r.id, &text::ore_from(from));
            ids.ores.push(r.id);
            if r.clicked && !s.chosen_ores.remove(name) {
                s.chosen_ores.insert(name.to_string());
            }
        }
    });
    ids.list_scroll = list;
    if scrolls {
        ids.scroll_areas.push(list);
    }
}

fn view_list(ui: &mut Ui, s: &mut PreviewState, ids: &mut ShellIds, world: Option<&World>, stacked: bool) {
    let view = View::from_index(s.view).expect("the map views are 0 to 5");
    let counted = view == View::Structures;
    let list: Option<&List> = world.and_then(|w| w.measured.lists[view.index()].as_ref());
    let fresh = world.is_none();
    let title = if fresh { String::new() } else { text::LISTS[view.index()][0].to_uppercase() };
    let column_word = if fresh { "" } else { text::LISTS[view.index()][1] };
    let filter_shown = fresh || (list.is_some() && (view == View::Biomes || counted));
    let legend_shown = fresh || list.is_some();
    let asked = if filter_shown { s.filter.trim().to_lowercase() } else { String::new() };
    let chosen: BTreeSet<String> = s.chosen[view.index()].clone();
    let small = TextLook::small(Tone::Muted);

    let mut order: Vec<usize> = list.map_or(Vec::new(), |l| (0..l.ids.len()).filter(|&i| l.cells[i] != 0.0 && !l.cells[i].is_nan()).collect());
    if let (Some(l), true) = (list, view == View::Biomes || counted) {
        order.sort_by(|&a, &b| l.cells[b].partial_cmp(&l.cells[a]).unwrap_or(std::cmp::Ordering::Equal));
    }
    let lit: Vec<usize> = list.map_or(Vec::new(), |l| (0..l.ids.len()).filter(|&i| chosen.contains(&l.ids[i]) && l.cells[i] != 0.0 && !l.cells[i].is_nan()).collect());
    let mut presses: Vec<Pick> = Vec::new();

    ids.list_title = title.clone();
    ui.node("listHead", column(), |ui| {
        ui.node("title", Style { pad: Edges::new(0.0, 0.0, 2.0, 0.0), ..Style::default() }, |ui| {
            ui.text(&title, TextLook::heading());
        });
        if filter_shown {
            ui.node("filterBox", Style { column: true, pad: Edges::new(4.0, 0.0, 6.0, 0.0), ..Style::default() }, |ui| {
                let opts = FieldOpts { look: FieldLook::Text, placeholder: text::FILTER, max_chars: 200, width: Dim::Pct(100.0), focus: false, ..FieldOpts::default() };
                ids.filter = ui.text_field("filter", &mut s.filter, opts).resp.id;
            });
        }
        let line = Style { h: Dim::Px(34.0), overflow: mere_layout::Overflow::Hidden, ..Style::default() };
        let Some(l) = list else {
            ids.pick = ui.node("pick", line, |_| {});
            return;
        };
        if lit.is_empty() {
            let hint = if counted { text::PICK_HINT_MARKS } else { text::PICK_HINT };
            ids.pick_text = hint.to_string();
            ids.pick = ui.node("pick", line, |ui| ui.paragraph(hint, small));
            return;
        }
        let row = Style { wrap: true, align_items: Align::Baseline, ..line };
        let cells: f64 = lit.iter().map(|&i| l.cells[i]).sum();
        ids.pick = ui.node("pick", row, |ui| {
            let mut said = String::new();
            if lit.len() > 3 {
                let many = text::picked_many(lit.len());
                ui.text(&many, small);
                said.push_str(&many);
            } else {
                for (at, &i) in lit.iter().enumerate() {
                    if at > 0 {
                        ui.text(", ", small);
                        said.push_str(", ");
                    }
                    let r = ui.action(&format!("pick{i}"), &l.names[i], ActionLook::Pick);
                    ui.title(r.id, &text::pick_remove(&l.names[i]));
                    ids.pick_names.push(r.id);
                    said.push_str(&l.names[i]);
                    if r.clicked {
                        presses.push(Pick::Toggle(l.ids[i].clone()));
                    }
                }
            }
            let tail = match world {
                Some(w) if !l.counted => text::picked_share(&percent(100.0 * cells / (w.samples * w.samples) as f64)),
                _ => text::picked_count(&text::num(cells), &text::num(l.total)),
            };
            ui.text(&tail, small);
            said.push_str(&tail);
            ui.node("gap", Style { w: Dim::Px(mere_ui::tokens::GAP), shrink: 0.0, ..Style::default() }, |_| {});
            let none = if counted { text::PICK_NONE_MARKS } else { text::PICK_NONE };
            let r = ui.action("none", none, ActionLook::PickNone);
            ids.pick_none = r.id;
            said.push_str(none);
            if r.clicked {
                presses.push(Pick::Clear);
            }
            ids.pick_text = said;
        });
    });

    if legend_shown {
        let (width, share) = if counted { (text::COL_SPACING, text::COL_COUNT) } else { (text::COL_WIDTH, text::COL_SHARE) };
        let head = ui.list_head("legend", column_word, width, share);
        if counted {
            ui.title(head[0], text::COL_SPACING_HINT);
        }
    }

    let visible = |id: &str| chosen.contains(id) || asked.is_empty() || id.replace('_', " ").contains(&asked);
    let (list_box, scrolls) = list_area(ui, stacked, &mut s.list_y, |ui| {
        let Some(l) = list else { return };
        let total = world.map_or(1.0, |w| (w.samples * w.samples) as f64);
        let choosing = !lit.is_empty();
        let row = |ui: &mut Ui, i: usize, ids: &mut ShellIds, presses: &mut Vec<Pick>| {
            let share = if counted { text::num(l.cells[i]) } else { percent(100.0 * l.cells[i] / total) };
            let width = blocks(l.widths[i]);
            let item = ListRow { swatch: rgb(l.colours[i]), name: &l.names[i], width: &width, share: &share };
            let opts = RowOpts { pressed: chosen.contains(&l.ids[i]), choosing, mark: counted, ..RowOpts::default() };
            let r = ui.list_row(&format!("row{i}"), &item, opts);
            if view == View::Biomes || counted {
                ui.title(r.id, &l.ids[i]);
            }
            ids.list_rows.push(r.id);
            ids.list_keys.push(l.ids[i].clone());
            if r.clicked {
                presses.push(Pick::Toggle(l.ids[i].clone()));
            }
        };
        if !counted {
            for &i in order.iter().filter(|&&i| visible(&l.ids[i])) {
                row(ui, i, ids, &mut presses);
            }
            let absent: Vec<&String> = world.filter(|_| view == View::Biomes).map_or(Vec::new(), |w| w.absent.iter().filter(|id| visible(id)).collect());
            if !absent.is_empty() {
                let count = text::num(world.map_or(0, |w| w.absent.len()) as f64);
                let opts = PartOpts { pressed: false, first: order.is_empty(), action: false };
                let r = ui.list_part("absentHead", text::ABSENT, &count, opts);
                ui.title(r.id, text::ABSENT_HINT);
                ids.list_parts.push(r.id);
                ids.list_part_words.push((text::ABSENT.to_string(), count));
                for (k, id) in absent.iter().enumerate() {
                    let name = text::pretty(id);
                    let item = ListRow { swatch: rgb(biome_colour(id)), name: &name, width: "", share: "" };
                    let r = ui.list_row(&format!("absent{k}"), &item, RowOpts { absent: true, ..RowOpts::default() });
                    ui.title(r.id, id);
                    ids.absent_rows.push(r.id);
                }
            }
            return;
        }
        let under = world.and_then(|w| w.structures.as_ref()).map(|st| st.under.clone()).unwrap_or_default();
        let mut parts_made = 0;
        for part in [false, true] {
            let members: Vec<usize> = order.iter().copied().filter(|&i| under.get(i) == Some(&part)).collect();
            if members.is_empty() {
                continue;
            }
            let first = parts_made == 0;
            parts_made += 1;
            let part_ids: Vec<String> = members.iter().map(|&i| l.ids[i].clone()).collect();
            if !members.iter().any(|&i| visible(&l.ids[i])) {
                continue;
            }
            let sum: f64 = members.iter().map(|&i| l.cells[i]).sum();
            let (name, count) = (text::PARTS[part as usize], text::num(sum));
            let pressed = chosen.len() == part_ids.len() && part_ids.iter().all(|id| chosen.contains(id));
            let r = ui.list_part(&format!("part{}", part as u8), name, &count, PartOpts { pressed, first, action: true });
            ui.title(r.id, text::PART_HINT);
            ids.list_parts.push(r.id);
            ids.list_part_words.push((name.to_string(), count));
            if r.clicked {
                presses.push(Pick::Part(part_ids));
            }
            for &i in members.iter().filter(|&&i| visible(&l.ids[i])) {
                row(ui, i, ids, &mut presses);
            }
        }
    });
    ids.list_scroll = list_box;
    if scrolls {
        ids.scroll_areas.push(list_box);
    }

    let picked = &mut s.chosen[view.index()];
    for press in presses {
        match press {
            Pick::Toggle(id) => {
                if !picked.remove(&id) {
                    picked.insert(id);
                }
            }
            Pick::Part(part) => {
                let alone = picked.len() == part.len() && part.iter().all(|id| picked.contains(id));
                picked.clear();
                if !alone {
                    picked.extend(part);
                }
            }
            Pick::Clear => picked.clear(),
        }
    }
}

fn figures_block(ui: &mut Ui, s: &mut PreviewState, ids: &mut ShellIds, t: &Theme, cols: &Columns, world: Option<&World>, plot_w: f32, stacked: bool) {
    let body = TextLook::body(Tone::Text);
    let muted = TextLook::body(Tone::Muted);
    ui.node("figuresBlock", Style { shrink: 0.0, ..column() }, |ui| {
        let r = ui.fold_with("figures", text::FIGURES, &mut s.figures_open, mere_ui::FoldOpts { bare: stacked, ..Default::default() }, |ui| {
            let grid = Style {
                display: Display::Grid,
                cols: Tracks::new(&[Track::MinMaxFr0(1.0), Track::Auto, Track::Auto]),
                gap: Vec2::new(cols.fig_gap, 4.0),
                align_items: Align::Baseline,
                ..Style::default()
            };
            let cells = world.map_or(Vec::new(), |w| figure_cells(&w.measured.figures, s.before.as_deref()));
            ids.figures_text = cells.iter().map(|c| c.text.clone()).collect();
            let (mut at, mut name_id) = (usize::MAX, Id::ROOT);
            ids.figures_grid = ui.node("grid", grid, |ui| {
                for (n, cell) in cells.iter().enumerate() {
                    let key = format!("cell{n}");
                    match cell.kind {
                        CellKind::Blank => {
                            ui.text("", muted);
                        }
                        CellKind::Head => {
                            ui.node(&key, Style { justify: Justify::End, ..Style::default() }, |ui| ui.text(&cell.text, TextLook::small(Tone::Muted)));
                        }
                        CellKind::Rule => {
                            let span = Style { col_span_all: true, column: true, pad: Edges::vh(mere_ui::tokens::GAP_TIGHT, 0.0), ..Style::default() };
                            ui.node(&key, span, |ui| ui.rule(Rule::Separator, Edges::default()));
                        }
                        CellKind::Name => {
                            name_id = ui.node(&key, Style { min_w: Dim::Px(0.0), ..Style::default() }, |ui| ui.paragraph(&cell.text, body));
                            at = at.wrapping_add(1);
                            ui.title(name_id, text::FIGURE_DEFS[at]);
                        }
                        CellKind::Value { goal, muted: grey } => {
                            let tone = if grey { Tone::Muted } else { Tone::Text };
                            let look = if goal { TextLook { size: cols.goal, line: cols.goal * 1.5, weight: Weight::SemiBold, tone, ..body } } else { TextLook { tone, ..body } };
                            let v = ui.node(&key, Style { min_w: Dim::Px(panels::FIG_VALUE), justify: Justify::End, ..Style::default() }, |ui| ui.text(&cell.text, look));
                            if goal {
                                ids.goal_values.push(v);
                            }
                            if grey {
                                ui.title(name_id, text::NEEDS_FULL);
                                ui.title(v, text::NEEDS_FULL);
                            }
                        }
                        CellKind::Before { goal } => {
                            let look = TextLook { tone: if goal { Tone::Text } else { Tone::Muted }, ..body };
                            let v = ui.node(&key, Style { min_w: Dim::Px(panels::FIG_CHANGE), justify: Justify::End, ..Style::default() }, |ui| ui.text(&cell.text, look));
                            if let (false, Some(b)) = (cell.text.is_empty(), s.before.as_deref()) {
                                let k = figures::KEYS[at];
                                let was = if k == "count" { format!("{}", b.count) } else { b.get(k).map_or(String::new(), |v| figures::format_value(b, k, v)) };
                                ui.title(v, &text::was(&was));
                            }
                        }
                    }
                }
            });
        });
        ids.figures_head = r.id;
        let r = ui.fold("history", text::HISTORY, &mut s.history_open, |ui| history_body(ui, s.history.as_slice(), ids, t, plot_w, world, s.made.as_ref()));
        ids.history_head = r.id;
    });
}

fn history_body(ui: &mut Ui, history: &[Entry], ids: &mut ShellIds, t: &Theme, plot_w: f32, world: Option<&World>, made: Option<&Ask>) {
    let (Some(world), Some(made)) = (world, made) else { return };
    let f = &world.measured.figures;
    let runs = here(history, &made.seed, f.span, f.step);
    let len = runs.len();
    ids.history_body = ui.hover_area("history", Style { column: true, gap: Vec2::new(0.0, mere_ui::tokens::GAP), ..Style::default() }, |ui, at| {
        if at.is_some() {
            ui.want_cursor(Cursor::Crosshair);
        }
        let pointed = at.filter(|_| len >= 2).map(|a| (js_round(a as f64 * (len - 1) as f64).max(0.0) as usize).min(len - 1));
        let trend = trend(&runs, pointed, plot_w as f64);
        for (n, row) in trend.rows.iter().enumerate() {
            let p = |x: f64, y: f64| Vec2::new(x as f32, y as f32);
            let mut plot = vec![Cmd::Polyline { points: vec![p(row.now_x, 0.0), p(row.now_x, PLOT_H)], width: 1.0, color: t.muted }];
            for line in &row.lines {
                plot.push(Cmd::Polyline { points: line.iter().map(|&(x, y)| p(x, y)).collect(), width: 1.5, color: t.text });
            }
            if let Some((x, y)) = row.dot {
                plot.push(Cmd::Disc { center: p(x, y), radius: 3.5, color: t.text });
                plot.push(Cmd::Ring { center: p(x, y), radius: 3.5, width: 2.0, color: t.ground });
            }
            ids.trends.push(ui.trend_row(&format!("trend{n}"), row.name, &row.value, plot));
        }
        ui.node("probe", Style { min_h: Dim::Px(32.0), ..Style::default() }, |ui| ui.paragraph(&trend.probe, TextLook::small(Tone::Muted)));
        ids.history_probe = trend.probe;
    });
}

pub fn picture(theme: Theme, size: Vec2) -> (DrawList, Ui, ShellIds) {
    picture_with(theme, size, None, PreviewState::default())
}

pub fn picture_with_home(theme: Theme, size: Vec2, world: Option<&World>, state: PreviewState, home: &mut dyn Home) -> (DrawList, Ui, ShellIds) {
    let mut ui = Ui::new(theme);
    let mut s = state;
    let mut last = None;
    for _ in 0..4 {
        ui.begin_frame(size);
        let ids = build(&mut ui, &mut s, size, world, None, Some(&mut *home));
        let list = ui.end_frame().clone();
        let again = ui.want_redraw() || home.act();
        last = Some((list, ids));
        if !again {
            break;
        }
    }
    let (list, ids) = last.expect("the loop runs at least once");
    (list, ui, ids)
}

pub fn picture_with(theme: Theme, size: Vec2, world: Option<&World>, state: PreviewState) -> (DrawList, Ui, ShellIds) {
    let mut ui = Ui::new(theme);
    let mut s = state;
    let mut last = None;
    for _ in 0..3 {
        ui.begin_frame(size);
        let ids = build(&mut ui, &mut s, size, world, None, None);
        let list = ui.end_frame().clone();
        last = Some((list, ids));
        if !ui.want_redraw() {
            break;
        }
    }
    let (list, ids) = last.expect("the loop runs at least once");
    (list, ui, ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_of_the_state_shares_what_only_the_application_changes() {
        let s = PreviewState { before: Some(Arc::new(Figures::default())), ..PreviewState::default() };
        let copy = s.clone();
        assert!(Arc::ptr_eq(&s.history, &copy.history));
        assert!(Arc::ptr_eq(&s.pace, &copy.pace));
        assert!(Arc::ptr_eq(s.before.as_ref().unwrap(), copy.before.as_ref().unwrap()));
        assert_eq!(s, copy);
    }
}
