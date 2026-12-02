//! Home > Profiles > From a file over the fake api: the file window is never opened, nothing is read or installed.

mod common;

use std::sync::Arc;

use common::*;
use outpost_tools::fake::{FakeApi, fixture, pack_installed, pack_prism_running, pack_sample, pack_unreadable};
use outpost_tools::pages::Page;
use outpost_tools::text;
use mere_math::Vec2;

fn rig_with(api: Arc<FakeApi>) -> Rig {
    Rig::with_api(api, 1400, 940, true, true)
}

fn sample_rig() -> Rig {
    let api = Arc::new(fixture());
    pack_sample(&api);
    rig_with(api)
}

/// Presses From a file on Home and lets the answers come back.
fn press_from_a_file(rig: &mut Rig) {
    let id = rig.home().ids().from_file;
    rig.click(id);
    rig.wait(1.0);
}

fn press(rig: &mut Rig, words: &str) {
    let at = rig.texts().into_iter().find(|t| t.1 == words).unwrap_or_else(|| panic!("{words:?} is not on screen")).0;
    rig.click_at(Vec2::new(at.x + 4.0, at.y + 4.0));
}

fn on_screen(rig: &Rig) -> Vec<String> {
    rig.texts().into_iter().map(|t| t.1).collect()
}

/// Everything said, as one run of letters: the title line and headings are drawn one letter at a time.
fn all(rig: &Rig) -> String {
    rig.texts().iter().map(|t| t.1.as_str()).collect()
}

#[test]
fn from_a_file_opens_the_page_and_asks_for_the_file() {
    let mut rig = sample_rig();
    assert!(rig.says(text::FROM_A_FILE), "Home offers it after New profile");
    press_from_a_file(&mut rig);
    assert_eq!(rig.home().page(), Some(&Page::FromFile));
    assert!(all(&rig).contains(text::FROM_FILE_TITLE), "the title line");
    assert_eq!(rig.api.count("POST", "/api/profiles/pick"), 1);
    // The file chosen is the one that is read.
    assert_eq!(rig.api.last_body("POST", "/api/profiles/read").unwrap()["path"], "C:\\Code\\sample-pack.mrpack");
}

#[test]
fn no_file_chosen_closes_the_page() {
    let mut rig = rig_with(Arc::new(fixture()));
    press_from_a_file(&mut rig);
    assert_eq!(rig.api.count("POST", "/api/profiles/pick"), 1);
    assert_eq!(rig.home().page(), None);
    assert_eq!(rig.api.count("POST", "/api/profiles/read"), 0);
}

#[test]
fn the_read_pack_shows_its_name_what_it_says_and_its_mods() {
    let mut rig = sample_rig();
    press_from_a_file(&mut rig);
    let shown = on_screen(&rig);
    for words in ["Version 1.0.0 \u{b7} Minecraft 1.21.10 \u{b7} Fabric", "3 mods", "sodium", "lithium", "iris", "Add Sample Pack", text::CHOOSE_ANOTHER] {
        assert!(rig.says(words), "the page says {words:?}: {shown:?}");
    }
    // The title line and the heading are drawn letter by letter.
    assert!(all(&rig).contains("Sample Pack"), "the pack's name: {shown:?}");
    // Choose another file asks for the window again.
    press(&mut rig, text::CHOOSE_ANOTHER);
    assert_eq!(rig.api.count("POST", "/api/profiles/pick"), 2);
    rig.write("from_file_read.png");
}

#[test]
fn add_shows_the_progress_then_closes_on_home_which_asks_the_profiles_again() {
    let mut rig = sample_rig();
    press_from_a_file(&mut rig);
    let before = rig.api.count("GET", "/api/profiles");
    press(&mut rig, "Add Sample Pack");
    assert_eq!(rig.api.last_body("POST", "/api/profiles/install").unwrap()["path"], "C:\\Code\\sample-pack.mrpack");
    rig.wait(1.0);
    let shown = on_screen(&rig);
    for words in [text::PACK_DOWNLOADING, "1 of 3 files", "lithium-0.16.2.jar"] {
        assert!(rig.says(words), "the page says {words:?}: {shown:?}");
    }
    assert_eq!(rig.home().page(), Some(&Page::FromFile));
    rig.write("from_file_installing.png");

    pack_installed(&rig.api);
    rig.wait(2.0);
    assert_eq!(rig.home().page(), None, "the page closed");
    assert!(rig.api.count("GET", "/api/profiles") > before, "Home asked the profiles again");
}

#[test]
fn a_failed_installation_says_why_and_offers_another_file() {
    let mut rig = sample_rig();
    press_from_a_file(&mut rig);
    press(&mut rig, "Add Sample Pack");
    rig.api.set_get("/api/profiles/install", serde_json::json!({"state": "failed", "error": "sodium.jar could not be downloaded: offline"}));
    rig.wait(2.0);
    assert!(rig.says(&text::pack_failed("sodium.jar could not be downloaded: offline")));
    assert!(rig.says(text::CHOOSE_ANOTHER));
    assert_eq!(rig.home().page(), Some(&Page::FromFile));
}

#[test]
fn a_file_that_cannot_be_read_says_so() {
    let api = Arc::new(fixture());
    pack_sample(&api);
    pack_unreadable(&api);
    let mut rig = rig_with(api);
    press_from_a_file(&mut rig);
    let shown = on_screen(&rig);
    assert!(rig.says(text::PACK_UNREADABLE), "{shown:?}");
    assert!(rig.says(text::CHOOSE_ANOTHER));
    assert!(!rig.texts().iter().any(|t| t.1.starts_with("Add ")), "nothing can be added");
}

#[test]
fn a_prism_that_runs_asks_to_be_closed_first_and_add_stays() {
    let api = Arc::new(fixture());
    pack_sample(&api);
    pack_prism_running(&api);
    let mut rig = rig_with(api);
    press_from_a_file(&mut rig);
    press(&mut rig, "Add Sample Pack");
    rig.wait(1.0);
    assert!(rig.says(text::CLOSE_PRISM_FIRST));
    assert!(rig.says("Add Sample Pack"), "Add stays");
    assert_eq!(rig.home().page(), Some(&Page::FromFile));
}

#[test]
fn the_sentences_read_as_the_directions_say() {
    assert_eq!(text::pack_about(Some("0.45.4"), Some("1.21.10"), Some("Fabric")), "Version 0.45.4 \u{b7} Minecraft 1.21.10 \u{b7} Fabric");
    assert_eq!(text::pack_about(None, Some("1.21.10"), None), "Minecraft 1.21.10");
    assert_eq!((text::pack_mods(1).as_str(), text::pack_mods(0).as_str(), text::pack_mods(12).as_str()), ("1 mod", "0 mods", "12 mods"));
}
