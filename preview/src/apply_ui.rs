use mere_math::Rect;
use mere_layout::{Margin, Side, Style};
use mere_ui::tokens::GAP;
use mere_ui::{ActionLook, ActionOpts, SelectionRow, Selector, SplitOpts, TextLook, Tone, Ui, choice_style};

use crate::apply::{Notice, Refusal, Report, Running, Snapshot};
use crate::places::{self, Kind, Place};
use crate::settings::{original_values, same_values};
use crate::shell::{ShellIds, Want};
use crate::text;

fn why(r: Refusal) -> &'static str {
    match r {
        Refusal::Missing => text::REFUSED_MISSING,
        Refusal::InUse => text::REFUSED_IN_USE,
        Refusal::Read => text::REFUSED_READ,
        Refusal::Write => text::REFUSED_WRITE,
        Refusal::Key => text::REFUSED_KEY,
    }
}

pub fn report_words(r: &Report) -> (String, Vec<String>) {
    let saved: Vec<_> = r.saved().collect();
    let mut quiet: Vec<&str> = Vec::new();
    let names: Vec<&str> = saved.iter().map(|w| w.short.as_str()).collect();
    let saved_for = text::saved_for(&text::and_list(&names));
    if !saved.is_empty() {
        quiet.push(&saved_for);
    }
    let game = saved.iter().any(|w| w.kind == Kind::Game);
    if game {
        quiet.push(text::APPLY_RESTART);
    }
    if saved.iter().any(|w| w.kind != Kind::Game) {
        let server = r.running.iter().any(|x| matches!(x, Running::Server(_)));
        let client = r.running.contains(&Running::Game) && !game;
        match (client, server) {
            (true, true) => quiet.push(text::APPLY_BOTH),
            (true, false) => quiet.push(text::APPLY_GAME),
            (false, true) => quiet.push(text::APPLY_SERVER),
            (false, false) => {}
        }
    }
    if saved.iter().any(|w| w.snapshot == Snapshot::Written) {
        quiet.push(text::APPLY_PROD_LIMIT);
    }
    if !saved.is_empty() {
        quiet.push(text::APPLY_LAND);
    }
    let mut warn: Vec<String> = r.places.iter().filter_map(|w| w.result.err().map(|e| text::not_saved(&w.short, why(e)))).collect();
    if saved.iter().any(|w| w.snapshot == Snapshot::Failed) {
        warn.push(text::APPLY_FAIL_SNAPSHOT.to_string());
    }
    (quiet.join(" "), warn)
}

pub fn forget(ids: &mut ShellIds) {
    ids.apply_note = mere_ui::Id::ROOT;
    ids.apply_text.clear();
    ids.place_line = mere_ui::Id::ROOT;
    ids.place_list = mere_ui::Id::ROOT;
    ids.place_rows.clear();
    ids.place_action = mere_ui::Id::ROOT;
    ids.place_note = "";
    ids.place_text.clear();
    ids.details = mere_ui::Id::ROOT;
}

pub fn back_line(ui: &mut Ui, values: &mut [f64; 43], baseline: &[f64; 43], ids: &mut ShellIds) {
    ids.profiles = ui.node("profiles", Style::default(), |ui| {
        ui.text(text::BACK_TO, TextLook::body(Tone::Muted));
        let choices = Style { margin: Margin { left: Side::Auto, ..Margin::default() }, gap: mere_math::Vec2::new(mere_ui::tokens::GAP_WIDE, 0.0), ..choice_style() };
        ui.node("backChoices", choices, |ui| {
            let original = original_values();
            for (key, name, hint, to) in [("pack", text::PACK, text::PROFILE_PACK_HINT, *baseline), ("original", text::ORIGINAL, text::ORIGINAL_HINT, original)] {
                let r = ui.action_with(key, name, ActionLook::Underlined, ActionOpts { disabled: same_values(values, &to), ..ActionOpts::default() });
                ui.title(r.id, hint);
                if r.clicked {
                    *values = to;
                }
                if key == "original" {
                    ids.original = r.id;
                } else {
                    ids.back_pack = r.id;
                }
            }
        });
    });
}

pub struct Facts {
    pub working: bool,
    pub none_ticked: bool,
    pub stale: bool,
    pub behind: bool,
    pub enabled: bool,
}

pub fn facts(places: &[Place], values: &[f64; 43], notice: &Notice) -> Facts {
    let working = *notice == Notice::Working;
    let ticked: Vec<&Place> = places.iter().filter(|p| p.ticked).collect();
    let stale = ticked.iter().any(|p| !p.holds(values));
    let behind = ticked.iter().any(|p| p.kind == Kind::Source && p.held.len() > 1 && p.held[0].is_some_and(|h| same_values(&h, values)) && !p.holds(values));
    Facts { working, none_ticked: ticked.is_empty(), stale, behind, enabled: stale && !working }
}

fn said_words(notice: &Notice, values: &[f64; 43]) -> (String, Vec<String>) {
    match notice {
        Notice::Working => (text::APPLY_WORKING.to_string(), Vec::new()),
        Notice::Done(report) if same_values(&report.values, values) => report_words(report),
        _ => (String::new(), Vec::new()),
    }
}

pub fn notice_block(ui: &mut Ui, notice: &Notice, values: &[f64; 43], ids: &mut ShellIds) -> bool {
    let (quiet, warn) = said_words(notice, values);
    let said = !quiet.is_empty() || !warn.is_empty();
    if said {
        let all: Vec<&str> = std::iter::once(quiet.as_str()).filter(|q| !q.is_empty()).chain(warn.iter().map(String::as_str)).collect();
        ids.apply_text = all.join("
");
        ids.apply_note = ui.node("applyNote", Style { column: true, gap: mere_math::Vec2::new(0.0, GAP), ..Style::default() }, |ui| {
            if !quiet.is_empty() {
                ui.paragraph(&quiet, TextLook::small(Tone::Muted));
            }
            for w in &warn {
                ui.paragraph(w, TextLook::small(Tone::Warn));
            }
        });
    }
    said
}

pub struct Apply<'a> {
    pub values: &'a [f64; 43],
    pub places: &'a mut Vec<Place>,
    pub open: &'a mut bool,
    pub notice: &'a Notice,
    pub want: &'a mut Option<Want>,
    pub row: Option<Rect>,
}

pub fn apply_split(ui: &mut Ui, s: Apply, ids: &mut ShellIds) {
    let Facts { enabled, behind, none_ticked, stale, .. } = facts(s.places, s.values, s.notice);
    ids.place_text = places::line(s.places);
    let mut rows = Vec::new();
    let (mut action, mut choose) = (mere_ui::Id::ROOT, false);
    let places = &mut *s.places;
    let opts = SplitOpts { word_disabled: !enabled, chevron_disabled: false, up: true, list_over: s.row };
    let r = ui.split_action("apply", text::APPLY, ActionLook::Primary, s.open, opts, |ui| {
        let (games, others): (Vec<_>, Vec<_>) = places.iter_mut().enumerate().partition(|(_, p)| p.kind == Kind::Game);
        for (key, group) in [("games", games), ("repository", others)] {
            if group.is_empty() {
                continue;
            }
            ui.group(key, |ui| {
                for (i, p) in group {
                    let row = SelectionRow { label: &p.name, detail: &p.how, detail_tail: &p.path, selector: Selector::Multiple, selected: p.ticked, disabled: false };
                    let o = ui.selection_row(&format!("p{i}"), row);
                    if o.clicked {
                        p.ticked = !p.ticked;
                    }
                    rows.push(o.id);
                }
            });
        }
        ui.group("choose", |ui| {
            let a = ui.action_row("choose", text::CHOOSE_FOLDER);
            (action, choose) = (a.id, a.clicked);
        });
    });
    let word = r.word.expect("a split has its word");
    ids.apply = word.id;
    ids.place_line = r.line.id;
    ids.place_list = r.list.unwrap_or(mere_ui::Id::ROOT);
    ids.place_rows = rows;
    ids.place_action = action;
    let hint = if none_ticked { text::APPLY_NO_PLACE } else if behind { text::APPLY_BEHIND_HINT } else if !stale { text::APPLY_SAME } else { text::APPLY_HINT };
    ui.title(word.id, hint);
    if choose {
        *s.open = false;
        *s.want = Some(Want::ChooseFolder);
    }
    if (word.clicked || r.enter) && enabled {
        *s.open = false;
        *s.want = Some(Want::Apply);
    }
}

pub fn apply_words(ui: &mut Ui, places: &[Place], values: &[f64; 43], notice: &Notice, refused: bool, ids: &mut ShellIds) {
    let Facts { working, behind, .. } = facts(places, values, notice);
    notice_block(ui, notice, values, ids);
    if behind && !working {
        ui.paragraph(text::APPLY_BEHIND, TextLook::small(Tone::Muted));
    }
    if refused {
        ui.paragraph(text::NOT_A_GAME, TextLook::small(Tone::Warn));
        ids.place_note = text::NOT_A_GAME;
    } else if !places.iter().any(|p| p.kind == Kind::Game) {
        ui.paragraph(text::NO_GAME_FOUND, TextLook::small(Tone::Muted));
        ids.place_note = text::NO_GAME_FOUND;
    }
}

pub fn has_words(places: &[Place], values: &[f64; 43], notice: &Notice, refused: bool) -> bool {
    let Facts { working, behind, .. } = facts(places, values, notice);
    let (quiet, warn) = said_words(notice, values);
    !quiet.is_empty() || !warn.is_empty() || (behind && !working) || refused || !places.iter().any(|p| p.kind == Kind::Game)
}
