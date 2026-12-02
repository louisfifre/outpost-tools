//! The first start's Java step (boards E1 and E2) over the fake api: nothing is downloaded, nothing is started.

mod common;

use std::sync::Arc;

use common::*;
use outpost_tools::fake::{FakeApi, fixture, java_downloading, java_missing, java_present, prism_downloading, prism_missing, prism_present};
use outpost_tools::text;
use outpost_tools::pages::Page;
use mere_app::{App, Event};
use mere_math::Vec2;
use mere_ui::Theme;
use mere_win32::Renderer;
use preview::world::World;
use preview::Home;

const MB: u64 = 1024 * 1024;

/// The whole app (the top bar is the board's) with the set-up shown over Home, at `w` x `h`.
fn setup_rig(api: Arc<FakeApi>, w: u32, h: u32) -> Rig {
    let theme = Theme::dark();
    let mut home = home_over(api.clone());
    home.poll(0.0, true);
    // With no Java the app opens on the set-up by itself; a fake that says nothing of it is put there by hand.
    if home.page() != Some(&Page::Setup) {
        home.open(Page::Setup);
    }
    let mut r = Renderer::offscreen(w, h, 1.0).expect("offscreen renderer");
    let mut app = outpost_tools::app(theme, true, Vec2::new(w as f32, h as f32), None::<World>, None, home, true);
    app.start(&mut r);
    app.event(Event::Resized { width_px: w, height_px: h, scale: 1.0 });
    app.set_clock(Some(1.0));
    let mut rig = Rig { app, r, api, theme, w, h, clock: 1.0 };
    rig.frame();
    rig.wait(1.0);
    rig
}

fn api_with_java(size_mb: u64) -> Arc<FakeApi> {
    let api = Arc::new(fixture());
    java_missing(&api, size_mb * MB);
    api
}

/// E1: Java is missing: the sentence, the download with its size, where it comes from, and Later.
#[test]
fn e1_java_missing() {
    let mut rig = setup_rig(api_with_java(51), 1400, 940);
    let all: String = rig.texts().iter().map(|t| t.1.as_str()).collect();
    assert!(all.contains("1 JAVA2 PRISM3 SIGN IN"), "the three steps: {all}");
    for words in ["Outpost Tools needs Java 25 to run the game.", "Download Java 25 \u{b7} 51 MB", "from Adoptium, into Outpost Tools' folder", "Later"] {
        assert!(rig.says(words), "E1 says {words:?}: {:?}", rig.texts().iter().map(|t| t.1.as_str()).collect::<Vec<_>>());
    }
    rig.hover_at(Vec2::new(5.0, 930.0));
    rig.write("setup_e1_1400.png");
}

/// E1: the Download button asks the api to download, and the page shows the bar at once (E2).
#[test]
fn e1_download_asks_the_api() {
    let mut rig = setup_rig(api_with_java(51), 1400, 940);
    let at = rig.texts().into_iter().find(|t| t.1.starts_with("Download Java 25")).unwrap().0;
    // From the POST on, the api answers that it runs.
    java_downloading(&rig.api, 0, 51 * MB);
    rig.click_at(Vec2::new(at.x + 4.0, at.y + 4.0));
    assert_eq!(rig.api.count("POST", "/api/java/download"), 1);
    assert!(rig.says("Downloading Java 25."));
    // The bar follows the api.
    java_downloading(&rig.api, 20 * MB, 51 * MB);
    rig.wait(1.0);
    assert!(rig.says("20 of 51 MB"), "{:?}", rig.texts().iter().map(|t| t.1.as_str()).collect::<Vec<_>>());
}

/// E1: Later leaves the set-up and downloads nothing.
#[test]
fn e1_later_leaves() {
    let mut rig = setup_rig(api_with_java(51), 1400, 940);
    let at = rig.texts().into_iter().find(|t| t.1 == "Later").unwrap().0;
    rig.click_at(Vec2::new(at.x + 4.0, at.y + 4.0));
    assert_eq!(rig.home().page(), None);
    assert_eq!(rig.api.count("POST", "/api/java/download"), 0);
}

/// E2: while it downloads: the sentence, the bar with its figures, and Stop alone, which asks the api to stop.
#[test]
fn e2_java_downloading() {
    let api = api_with_java(195);
    java_downloading(&api, 82 * MB, 195 * MB);
    let mut rig = setup_rig(api, 1400, 940);
    for words in ["Downloading Java 25.", "82 of 195 MB", "Stop"] {
        assert!(rig.says(words), "E2 says {words:?}: {:?}", rig.texts().iter().map(|t| t.1.as_str()).collect::<Vec<_>>());
    }
    assert!(!rig.says("Later") && !rig.says("Nothing is kept."), "Stop is alone, its note is its tip");
    rig.hover_at(Vec2::new(5.0, 930.0));
    rig.write("setup_e2_1400.png");
    let at = rig.texts().into_iter().find(|t| t.1 == "Stop").unwrap().0;
    rig.click_at(Vec2::new(at.x + 4.0, at.y + 4.0));
    assert_eq!(rig.api.count("POST", "/api/java/stop"), 1);
}

/// A Java already on the PC moves the set-up on to its next step, and the page asks about Java no more.
#[test]
fn a_found_java_moves_the_set_up_on_to_prism() {
    let api = Arc::new(fixture());
    api.set_get("/api/java", serde_json::json!({"state": "found", "version": "25.0.5"}));
    prism_missing(&api, 50 * MB);
    let mut rig = later_step_rig(api);
    assert!(tells(&rig, text::PRISM_NEEDED) && !rig.says(text::JAVA_NEEDED));
    assert_eq!(rig.home().pages.setup.step(), 1);
    let asked = rig.api.count("GET", "/api/java");
    rig.wait(20.0);
    assert_eq!(rig.api.count("GET", "/api/java"), asked);
}

/// Adoptium out of reach: the reason is said, and the download stays on offer without a size.
#[test]
fn an_unreachable_adoptium_is_said() {
    let api = Arc::new(fixture());
    api.set_get("/api/java", serde_json::json!({"state": "missing", "error": "Adoptium could not be reached: offline"}));
    let rig = setup_rig(api, 1400, 940);
    assert!(rig.says("Adoptium could not be reached: offline") && rig.says("Download Java 25"));
}

/// The words the top bar shows.
fn bar_words(rig: &Rig) -> Vec<String> {
    rig.texts().into_iter().filter(|(at, _, _)| at.y < 40.0).map(|t| t.1).collect()
}

/// The app opens on the set-up when no Java 25 is on the PC, and on Home when there is one; the answer is asked of the
/// files alone, never the network (`/api/java/found`, not `/api/java`).
#[test]
fn the_app_opens_on_the_set_up_when_java_is_missing_and_on_home_otherwise() {
    let api = Arc::new(fixture());
    java_missing(&api, 51 * MB);
    outpost_tools::fake::with_accounts(&api);
    let rig = Rig::with_api(api, 1400, 940, true, true);
    assert_eq!(rig.home().page(), Some(&Page::Setup), "no Java 25: the set-up first");
    assert_eq!(rig.api.count("GET", "/api/java/found"), 1);
    assert!(rig.says("Outpost Tools needs Java 25 to run the game."));

    let api = Arc::new(fixture());
    java_present(&api);
    let rig = Rig::with_api(api, 1400, 940, true, true);
    assert_eq!(rig.home().page(), None, "a Java 25 is there: Home");
    assert!(rig.says("Exploration"));
}

/// An answer the app cannot read leaves Home, and the set-up opens once only: Later leaves it for good.
#[test]
fn an_unknown_answer_leaves_home_and_later_is_not_asked_again() {
    let rig = Rig::with_api(Arc::new(fixture()), 1400, 940, true, true);
    assert_eq!(rig.home().page(), None);
    let api = Arc::new(fixture());
    java_missing(&api, 51 * MB);
    let mut rig = Rig::with_api(api, 1400, 940, true, true);
    let at = rig.texts().into_iter().find(|t| t.1 == "Later").unwrap().0;
    rig.click_at(Vec2::new(at.x + 4.0, at.y + 4.0));
    assert_eq!(rig.home().page(), None);
    rig.wait(30.0);
    assert_eq!(rig.home().page(), None, "the set-up is not pushed again");
    assert_eq!(rig.api.count("GET", "/api/java/found"), 1);
}

/// E1 and E2: while the set-up shows, the bar holds the brand and the window's buttons only: no tools, no account.
#[test]
fn the_bar_has_no_tools_and_no_account_while_the_set_up_shows() {
    let api = Arc::new(fixture());
    java_missing(&api, 51 * MB);
    outpost_tools::fake::with_accounts(&api);
    let mut rig = Rig::with_api(api, 1400, 940, true, true);
    assert_eq!(rig.home().page(), Some(&Page::Setup));
    let words = bar_words(&rig);
    assert!(words.contains(&"OUTPOST TOOLS".to_string()), "the brand stays: {words:?}");
    for gone in ["Home", "Preview", "PlayerOne"] {
        assert!(!words.contains(&gone.to_string()), "{gone} is not in the bar: {words:?}");
    }
    rig.hover_at(Vec2::new(5.0, 930.0));
    rig.write("setup_e1_bare_bar_1400.png");
    // Leaving the set-up brings them back.
    let at = rig.texts().into_iter().find(|t| t.1 == "Later").unwrap().0;
    rig.click_at(Vec2::new(at.x + 4.0, at.y + 4.0));
    let words = bar_words(&rig);
    for back in ["Home", "Preview", "PlayerOne"] {
        assert!(words.contains(&back.to_string()), "{back} is back in the bar: {words:?}");
    }
}

/// Java found, as the api answers it once it is there.
fn api_with_java_found() -> Arc<FakeApi> {
    let api = Arc::new(fixture());
    api.set_get("/api/java", serde_json::json!({"state": "found", "version": "25.0.5"}));
    java_present(&api);
    api
}

/// The set-up over a Java that is there: it takes a few polls to ask Java, then Prism, so the clock is moved on.
fn later_step_rig(api: Arc<FakeApi>) -> Rig {
    let mut rig = setup_rig(api, 1400, 940);
    rig.wait(3.0);
    rig
}

/// Whether the page says a sentence, whichever way it wraps it over lines.
fn tells(rig: &Rig, sentence: &str) -> bool {
    rig.texts().iter().map(|t| t.1.as_str()).collect::<Vec<_>>().join(" ").contains(sentence)
}

/// Presses the action whose words are `words`.
fn press(rig: &mut Rig, words: &str) {
    let at = rig.texts().into_iter().find(|t| t.1 == words).unwrap_or_else(|| panic!("{words:?} is not shown")).0;
    rig.click_at(Vec2::new(at.x + 4.0, at.y + 4.0));
}

/// The Prism step: its sentence, its download with the size and where it comes from; pressing it asks the api, and the
/// bar follows the api.
#[test]
fn the_prism_step_offers_its_download_and_shows_how_far_it_is() {
    let api = api_with_java_found();
    prism_missing(&api, 50 * MB);
    let mut rig = later_step_rig(api);
    for words in [text::PRISM_NEEDED, "Download Prism (50 MB)", text::PRISM_FROM, "Later"] {
        assert!(tells(&rig, words), "the step says {words:?}: {:?}", rig.texts().iter().map(|t| t.1.as_str()).collect::<Vec<_>>());
    }
    assert!(!tells(&rig, text::SIGN_IN_NEEDED));
    prism_downloading(&rig.api, 0, 50 * MB);
    press(&mut rig, "Download Prism (50 MB)");
    assert_eq!(rig.api.count("POST", "/api/prism/download"), 1);
    assert!(rig.says(text::PRISM_DOWNLOADING));
    prism_downloading(&rig.api, 20 * MB, 50 * MB);
    rig.wait(1.0);
    assert!(rig.says("20 of 50 MB") && rig.says("Stop"), "{:?}", rig.texts().iter().map(|t| t.1.as_str()).collect::<Vec<_>>());
    press(&mut rig, "Stop");
    assert_eq!(rig.api.count("POST", "/api/prism/stop"), 1);
}

/// A Prism that cannot be sized says why and still offers its download.
#[test]
fn an_unreachable_github_is_said_and_the_prism_download_stays_on_offer() {
    let api = api_with_java_found();
    api.set_get("/api/prism", serde_json::json!({"state": "missing", "error": "GitHub could not be reached", "accounts": 0, "running": false}));
    let rig = later_step_rig(api);
    assert!(rig.says("GitHub could not be reached") && rig.says("Download Prism"));
}

/// Later on the Prism step closes the set-up, as on the Java step.
#[test]
fn later_on_the_prism_step_leaves() {
    let api = api_with_java_found();
    prism_missing(&api, 50 * MB);
    let mut rig = later_step_rig(api);
    press(&mut rig, "Later");
    assert_eq!(rig.home().page(), None);
    assert_eq!(rig.api.count("POST", "/api/prism/download"), 0);
}

/// The sign-in: its sentence and button; the button opens Prism's window and the page waits; Prism seen and then gone
/// with no account brings the sentence back; an account closes the set-up onto Home.
#[test]
fn the_sign_in_step_waits_for_prisms_window_and_ends_with_an_account() {
    let api = api_with_java_found();
    prism_present(&api, 0, false);
    let mut rig = later_step_rig(api);
    assert!(tells(&rig, text::SIGN_IN_NEEDED) && rig.says(text::SIGN_IN));
    assert_eq!(rig.home().pages.setup.step(), 2);
    assert!(!tells(&rig, text::PRISM_NEEDED));
    press(&mut rig, text::SIGN_IN);
    assert_eq!(rig.api.count("POST", "/api/prism/sign-in"), 1);
    assert!(tells(&rig, text::SIGN_IN_WAITING) && !tells(&rig, text::SIGN_IN_NEEDED) && !rig.says(text::SIGN_IN));

    // Prism is not seen yet: waiting goes on. Then it is seen, and still waited for.
    rig.wait(2.0);
    assert!(tells(&rig, text::SIGN_IN_WAITING));
    prism_present(&rig.api, 0, true);
    rig.wait(2.0);
    assert!(tells(&rig, text::SIGN_IN_WAITING));
    // Its window is closed with no account: back to the sentence and the button.
    prism_present(&rig.api, 0, false);
    rig.wait(2.0);
    assert!(tells(&rig, text::SIGN_IN_NEEDED) && rig.says(text::SIGN_IN) && !tells(&rig, text::SIGN_IN_WAITING));

    // Again, and this time the account comes.
    press(&mut rig, text::SIGN_IN);
    assert_eq!(rig.api.count("POST", "/api/prism/sign-in"), 2);
    prism_present(&rig.api, 0, true);
    rig.wait(2.0);
    let asked = rig.api.count("GET", "/api/accounts");
    prism_present(&rig.api, 1, true);
    rig.wait(2.0);
    assert_eq!(rig.home().page(), None, "the set-up closed onto Home");
    assert!(rig.api.count("GET", "/api/accounts") > asked, "the bar asks the accounts again");
}

/// Prism's window that the api could not open says so, and the button stays.
#[test]
fn a_sign_in_the_api_refused_is_said() {
    let api = api_with_java_found();
    prism_present(&api, 0, false);
    api.set_post("/api/prism/sign-in", 500, serde_json::json!({"error": "Prism is not downloaded yet."}));
    let mut rig = later_step_rig(api);
    press(&mut rig, text::SIGN_IN);
    assert!(tells(&rig, text::SIGN_IN_NEEDED) && rig.says(text::FAILED) && rig.says(text::SIGN_IN) && !tells(&rig, text::SIGN_IN_WAITING));
}

/// The app opens on the set-up when Prism is missing or has no account, and on Home when it has one; the answer is
/// asked of the files alone (`/api/prism/found`).
#[test]
fn the_app_opens_on_the_set_up_for_a_missing_prism_or_an_empty_one_and_on_home_otherwise() {
    let api = api_with_java_found();
    prism_missing(&api, 50 * MB);
    let mut rig = Rig::with_api(api, 1400, 940, true, true);
    rig.wait(3.0);
    assert_eq!(rig.home().page(), Some(&Page::Setup));
    assert_eq!(rig.api.count("GET", "/api/prism/found"), 1);
    assert!(tells(&rig, text::PRISM_NEEDED));

    let api = api_with_java_found();
    prism_present(&api, 0, false);
    let mut rig = Rig::with_api(api, 1400, 940, true, true);
    rig.wait(3.0);
    assert_eq!(rig.home().page(), Some(&Page::Setup));
    assert!(tells(&rig, text::SIGN_IN_NEEDED));

    // The fake's defaults: Java, Prism and one account.
    let api = Arc::new(fixture());
    java_present(&api);
    let rig = Rig::with_api(api, 1400, 940, true, true);
    assert_eq!(rig.home().page(), None);
    assert!(rig.says("Exploration"));
}

/// Java and Prism both missing open the set-up once, and Later leaves it for good.
#[test]
fn two_answers_that_need_the_set_up_open_it_once() {
    let api = api_with_java(51);
    prism_missing(&api, 50 * MB);
    let mut rig = Rig::with_api(api, 1400, 940, true, true);
    assert_eq!(rig.home().page(), Some(&Page::Setup));
    press(&mut rig, "Later");
    assert_eq!(rig.home().page(), None);
    rig.wait(30.0);
    assert_eq!(rig.home().page(), None);
}