use mere_math::Vec2;
use mere_layout::{Align, Dim, Style};
use mere_ui::tokens::GAP_WIDE;
use mere_ui::{ActionLook, ActionOpts, TextLook, Tone, Ui};
use serde_json::{Value, json};

use crate::bridge::{Done, Tag};
use crate::home::LauncherHome;
use crate::text;

use super::Page;

pub const WIDTH: f32 = 560.0;
const FAST: f64 = 0.5;

#[derive(Clone, Debug, PartialEq)]
pub struct Pack {
    pub path: String,
    pub name: String,
    pub version: Option<String>,
    pub game: Option<String>,
    pub loader: Option<String>,
    pub mods: Vec<String>,
}

impl Pack {
    fn parse(path: &str, body: &Value) -> Pack {
        let word = |key: &str| body[key].as_str().filter(|w| !w.is_empty()).map(str::to_string);
        let loader = word("loader").map(|l| {
            let mut letters = l.chars();
            letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or(l)
        });
        let mods = body["mods"].as_array().map(|all| all.iter().filter_map(|m| m["name"].as_str().map(str::to_string)).collect()).unwrap_or_default();
        Pack { path: path.to_string(), name: word("name").unwrap_or_default(), version: word("version"), game: word("game"), loader, mods }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Stage {
    #[default]
    Idle,
    Picking,
    Reading,
    Read(Pack),
    Unreadable,
    Installing { done: usize, total: usize, current: String },
    Failed(String),
}

#[derive(Default)]
pub struct State {
    pub stage: Stage,
    path: String,
    note: String,
    now: f64,
    next: f64,
    asked: bool,
}

fn said(d: &Done) -> String {
    d.body["error"].as_str().map(String::from).unwrap_or_else(|| text::FAILED.to_string())
}

pub fn opened(home: &mut LauncherHome) {
    home.pages.from_file = State::default();
    pick(home);
}

fn pick(home: &mut LauncherHome) {
    home.pages.from_file.stage = Stage::Picking;
    home.pages.from_file.note.clear();
    home.send(Tag::PackPick, "POST", "/api/profiles/pick", None);
}

pub(crate) fn poll(home: &mut LauncherHome, now: f64) -> bool {
    home.pages.from_file.now = now;
    let s = &home.pages.from_file;
    if due(home).is_none_or(|next| now < next) || s.asked {
        return false;
    }
    home.pages.from_file.asked = true;
    home.send(Tag::PackInstallState, "GET", "/api/profiles/install", None);
    true
}

pub(crate) fn due(home: &LauncherHome) -> Option<f64> {
    let s = &home.pages.from_file;
    (home.page() == Some(&Page::FromFile) && matches!(s.stage, Stage::Installing { .. }) && !s.asked).then_some(s.next)
}

pub(crate) fn done(home: &mut LauncherHome, d: Done) {
    let s = &mut home.pages.from_file;
    match d.tag {
        Tag::PackPick => {
            if s.stage != Stage::Picking {
                return;
            }
            match (d.status, d.body["path"].as_str()) {
                (200, Some(path)) if !path.is_empty() => {
                    let path = path.to_string();
                    s.stage = Stage::Reading;
                    s.path = path.clone();
                    home.send(Tag::PackRead, "POST", "/api/profiles/read", Some(json!({ "path": path })));
                }
                (200, _) => home.back(),
                _ => s.stage = Stage::Failed(said(&d)),
            }
        }
        Tag::PackRead => {
            if s.stage != Stage::Reading {
                return;
            }
            s.stage = match d.status {
                200 => Stage::Read(Pack::parse(&s.path, &d.body)),
                422 => Stage::Unreadable,
                _ => Stage::Failed(said(&d)),
            };
        }
        Tag::PackInstall => match d.status {
            200 => {
                s.stage = Stage::Installing { done: 0, total: 0, current: String::new() };
                s.next = s.now;
            }
            409 if d.body["error"] == json!("prism-running") => s.note = text::CLOSE_PRISM_FIRST.to_string(),
            _ => s.note = text::FAILED.to_string(),
        },
        Tag::PackInstallState => {
            s.asked = false;
            if !matches!(s.stage, Stage::Installing { .. }) {
                return;
            }
            s.next = s.now + FAST;
            if d.status != 200 {
                return;
            }
            let b = &d.body;
            match b["state"].as_str() {
                Some("installing") => {
                    s.stage = Stage::Installing {
                        done: b["done"].as_u64().unwrap_or(0) as usize,
                        total: b["total"].as_u64().unwrap_or(0) as usize,
                        current: b["current"].as_str().unwrap_or_default().to_string(),
                    };
                }
                Some("done") => {
                    if home.page() == Some(&Page::FromFile) {
                        home.back();
                    }
                }
                Some("failed") => s.stage = Stage::Failed(said(&d)),
                _ => {}
            }
        }
        _ => {}
    }
}

pub fn build(home: &mut LauncherHome, ui: &mut Ui) {
    home.page_frame(ui, WIDTH, text::FROM_FILE_TITLE, |_| {}, |home, ui| {
        let column = Style { column: true, w: Dim::Pct(100.0), gap: Vec2::new(0.0, GAP_WIDE), ..Style::default() };
        ui.node("fromFile", column, |ui| match home.pages.from_file.stage.clone() {
            Stage::Idle => {}
            Stage::Picking => ui.paragraph(text::PACK_CHOOSING, TextLook::body(Tone::Muted)),
            Stage::Reading => ui.paragraph(text::PACK_READING, TextLook::body(Tone::Muted)),
            Stage::Read(pack) => read(home, ui, &pack),
            Stage::Unreadable => {
                ui.paragraph(text::PACK_UNREADABLE, TextLook::body(Tone::Warn));
                if ui.action("another", text::CHOOSE_ANOTHER, ActionLook::Primary).clicked {
                    pick(home);
                }
            }
            Stage::Installing { done, total, current } => installing(ui, done, total, &current),
            Stage::Failed(why) => {
                ui.paragraph(&text::pack_failed(&why), TextLook::body(Tone::Warn));
                if ui.action("another", text::CHOOSE_ANOTHER, ActionLook::Primary).clicked {
                    pick(home);
                }
            }
        });
    });
}

fn read(home: &mut LauncherHome, ui: &mut Ui, pack: &Pack) {
    ui.text(&pack.name, TextLook::heading());
    ui.paragraph(&text::pack_about(pack.version.as_deref(), pack.game.as_deref(), pack.loader.as_deref()), TextLook::body(Tone::Muted));
    ui.node("mods", Style { column: true, ..Style::default() }, |ui| {
        ui.text(&text::pack_mods(pack.mods.len()), TextLook::body(Tone::Muted));
        for name in &pack.mods {
            ui.text(name, TextLook::small(Tone::Text));
        }
    });
    let note = home.pages.from_file.note.clone();
    if !note.is_empty() {
        ui.paragraph(&note, TextLook::body(Tone::Warn));
    }
    let (mut add, mut another) = (false, false);
    ui.node("buttons", Style { align_items: Align::Center, gap: Vec2::new(GAP_WIDE, 0.0), ..Style::default() }, |ui| {
        add = ui.action("add", &text::add_pack(&pack.name), ActionLook::Primary).clicked;
        another = ui.action("another", text::CHOOSE_ANOTHER, ActionLook::Plain).clicked;
    });
    if add {
        home.pages.from_file.note.clear();
        home.send(Tag::PackInstall, "POST", "/api/profiles/install", Some(json!({ "path": pack.path })));
    }
    if another {
        pick(home);
    }
}

fn installing(ui: &mut Ui, done: usize, total: usize, current: &str) {
    ui.paragraph(text::PACK_DOWNLOADING, TextLook::body(Tone::Text));
    let share = if total == 0 { 0.0 } else { (done as f32 / total as f32).clamp(0.0, 1.0) };
    ui.node("bar", Style { w: Dim::Pct(100.0), ..Style::default() }, |ui| {
        ui.action_with("progress", &text::pack_progress(done, total), ActionLook::Running { share }, ActionOpts { grow: 1.0, ..ActionOpts::default() });
    });
    if !current.is_empty() {
        ui.text(current, TextLook::small(Tone::Muted));
    }
}
