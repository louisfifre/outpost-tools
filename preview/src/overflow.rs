use mere_ui::tokens::{GAP, GAP_TIGHT, ICON, ICON_SQUARE};
use mere_ui::{ADVANCE_EM, TOOL_GAP, TOOL_PAD_L, TOOL_PAD_R, TextLook, Tone, tool_action_width};

use crate::text;

pub const EDGE: f32 = 12.0 - (ICON_SQUARE - ICON) / 2.0;
pub const ENDS_W: f32 = 3.0 * ICON_SQUARE + EDGE;
pub const TOGGLE_W: f32 = ICON_SQUARE;
pub const TOGGLE_EDGE: f32 = EDGE;
pub const TOGGLE_GAP: f32 = GAP;
pub const TOOL_VIEWS_GAP: f32 = GAP_TIGHT;
pub const LEFT_NEED: f32 = TOGGLE_EDGE + TOGGLE_W;
pub const RIGHT_NEED: f32 = TOGGLE_W + TOGGLE_GAP + ENDS_W + TOOLS_GAP;
pub const TOOLS_GAP: f32 = 12.0;
const BRAND_PAD: f32 = 12.0;
const CUBE: f32 = 16.0;
const BRAND_GAP: f32 = 10.0;
const TAB_PAD: f32 = 13.0;
const SEP: f32 = 12.0;
const CHEVRON: f32 = 8.0;
const CHEVRON_GAP: f32 = GAP;
pub const ACCOUNT_MARK: f32 = 16.0 + GAP + GAP + CHEVRON;
pub const ACCOUNT_STUB: usize = 3;

const BODY_CELL: f32 = ADVANCE_EM * 12.0;
const fn body_w(s: &str) -> f32 {
    s.len() as f32 * BODY_CELL
}
const fn tool_w(label: &str) -> f32 {
    TOOL_PAD_L + 16.0 + TOOL_GAP + body_w(label) + TOOL_PAD_R
}
const fn tab_w(word: &str) -> f32 {
    2.0 * TAB_PAD + body_w(word) - 1.0
}
const MORE_W: f32 = 2.0 * TAB_PAD + body_w(text::MORE) + CHEVRON_GAP + CHEVRON - 1.0;
const fn widest_view_tab() -> f32 {
    let mut widest = tab_w(text::SECTION);
    let mut i = 0;
    while i < text::VIEWS.len() {
        let w = tab_w(text::VIEWS[i]);
        if w > widest {
            widest = w;
        }
        i += 1;
    }
    widest
}
pub const NARROW_STRIP: f32 = 1.0 + (tool_w(text::TOOL_NAMES[0]) - 1.0) + SEP + (tool_w(text::TOOL_NAMES[1]) - 1.0) + 1.0 + TOOL_VIEWS_GAP + widest_view_tab() + MORE_W;
pub const NARROW_BAR: f32 = LEFT_NEED + TOOLS_GAP + NARROW_STRIP + RIGHT_NEED;

#[derive(Clone, Debug, PartialEq)]
pub struct Form {
    pub account: bool,
    pub word: bool,
    pub more: Vec<usize>,
    pub centred: bool,
    pub shapes_in_more: bool,
}

impl Default for Form {
    fn default() -> Form {
        Form { account: true, word: true, more: Vec::new(), centred: true, shapes_in_more: false }
    }
}

impl Form {
    pub fn has_more(&self) -> bool {
        !self.more.is_empty() || self.shapes_in_more
    }
}

#[derive(Clone, Debug)]
pub struct Inputs<'a> {
    pub width: f32,
    pub account: Option<&'a str>,
    pub account_mark: f32,
    pub preview_open: bool,
    pub pressed: usize,
    pub disabled: [bool; VIEW_COUNT],
}

pub const VIEW_COUNT: usize = crate::paint::MAP_VIEWS + 1;

pub const END_GROUP: usize = crate::paint::View::Structures as usize;

pub fn gap_before(form: &Form, v: usize) -> bool {
    let shown = |k: usize| !form.more.contains(&k);
    v >= END_GROUP && shown(v) && (END_GROUP..v).all(|k| !shown(k)) && (0..END_GROUP).any(shown)
}

pub fn view_word(i: usize) -> &'static str {
    if i < text::VIEWS.len() { text::VIEWS[i] } else { text::SECTION }
}

fn body() -> TextLook {
    TextLook::body(Tone::Text)
}

pub fn tab_step(word: &str) -> f32 {
    2.0 * TAB_PAD + body().width(word) - 1.0
}

pub fn more_step() -> f32 {
    2.0 * TAB_PAD + body().width(text::MORE) + CHEVRON_GAP + CHEVRON - 1.0
}

pub fn strip_width(i: &Inputs, form: &Form) -> f32 {
    let mut w = 1.0 + (tool_action_width(text::TOOL_NAMES[0]) - 1.0) + SEP + (tool_action_width(text::TOOL_NAMES[1]) - 1.0);
    if i.preview_open {
        w += 1.0 + TOOL_VIEWS_GAP;
        w += (0..VIEW_COUNT).filter(|v| !form.more.contains(v)).map(|v| tab_step(view_word(v)) + if gap_before(form, v) { SEP } else { 0.0 }).sum::<f32>();
        if form.has_more() {
            w += more_step();
        }
        if !form.shapes_in_more {
            w += SEP + text::SHAPES.iter().map(|s| tab_step(s)).sum::<f32>();
        }
    }
    w
}

pub fn brand_look() -> TextLook {
    TextLook { tracking: 0.0, ..TextLook::heading() }
}

pub fn account_stub_width(account: &str) -> f32 {
    let look = TextLook::body(Tone::Muted);
    look.width(account).min((ACCOUNT_STUB + 1) as f32 * look.width("m"))
}

pub fn brand_need(form: &Form) -> f32 {
    let mut w = BRAND_PAD + CUBE;
    if form.word {
        w += BRAND_GAP + brand_look().width(&text::BAR_TITLE.to_uppercase());
    }
    w
}

pub fn account_need(i: &Inputs, form: &Form) -> f32 {
    match (form.account, i.account) {
        (true, Some(a)) => TOGGLE_GAP + account_stub_width(a) + i.account_mark,
        _ => 0.0,
    }
}

pub fn sides(i: &Inputs, form: &Form) -> (f32, f32) {
    let account = account_need(i, form);
    if i.preview_open { (LEFT_NEED, RIGHT_NEED + account) } else { (brand_need(form), ENDS_W + account) }
}

pub fn fits(i: &Inputs, form: &Form) -> bool {
    let strip = strip_width(i, form);
    let (left, right) = sides(i, form);
    if form.centred {
        (i.width - strip) / 2.0 + 0.01 >= left.max(right)
    } else {
        i.width + 0.01 >= left + TOOLS_GAP + strip + right
    }
}

pub fn plan(i: &Inputs) -> Form {
    let mut steps: Vec<Form> = Vec::new();
    if !i.preview_open {
        steps.push(Form::default());
        if i.account.is_some() {
            steps.push(Form { account: false, ..Form::default() });
        }
        steps.push(Form { account: false, word: false, ..Form::default() });
    } else {
        let greyed: Vec<usize> = (0..VIEW_COUNT).filter(|&v| i.disabled[v] && v != i.pressed).collect();
        let from_end: Vec<usize> = (0..VIEW_COUNT).rev().filter(|&v| !i.disabled[v] && v != i.pressed).collect();
        let held = |k: usize| -> Vec<usize> {
            let mut m = greyed.clone();
            m.extend(from_end.iter().take(k));
            m.sort_unstable();
            m
        };
        let base = Form { account: false, word: false, ..Form::default() };
        if i.account.is_some() {
            steps.push(Form { account: true, ..base.clone() });
        }
        steps.push(Form { more: Vec::new(), ..base.clone() });
        if !greyed.is_empty() {
            steps.push(Form { more: held(0), ..base.clone() });
        }
        for k in 1..=from_end.len() {
            steps.push(Form { more: held(k), ..base.clone() });
        }
        let all = held(from_end.len());
        steps.push(Form { more: all.clone(), centred: false, ..base.clone() });
        steps.push(Form { more: all, centred: false, shapes_in_more: true, ..base });
    }
    let last = steps.len() - 1;
    let mut chosen = steps.into_iter().enumerate().find(|(n, f)| *n == last || fits(i, f)).map(|(_, f)| f).unwrap_or_default();
    if !i.preview_open && !chosen.word && fits(i, &Form { word: true, ..chosen.clone() }) {
        chosen.word = true;
    }
    chosen
}
