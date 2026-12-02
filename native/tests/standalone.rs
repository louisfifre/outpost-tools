//! A copy with no pack repository, over the fake api: Home's Servers say they are not available and ask nothing, and a
//! program run from inside a zip says to extract it first.

mod common;

use std::sync::Arc;

use common::*;
use outpost_tools::fake::{fixture, standalone};
use outpost_tools::pages::Page;
use outpost_tools::text;

/// Whether the page says a sentence, whatever lines it wrapped to.
fn said(rig: &Rig, sentence: &str) -> bool {
    let all: Vec<String> = rig.texts().into_iter().map(|t| t.1).collect();
    all.join(" ").split_whitespace().collect::<Vec<_>>().join(" ").contains(sentence)
}

#[test]
fn without_the_pack_the_servers_say_so_and_are_never_asked() {
    let api = Arc::new(fixture());
    standalone(&api, false);
    let mut rig = Rig::with_api(api, 1400, 940, true, true);
    rig.wait(10.0);
    assert!(rig.home().standalone);
    assert!(said(&rig, text::SERVERS_NEED_PACK), "the Servers group says why it is empty");
    assert!(!rig.says(text::NEW_SERVER), "there is no New server action");
    assert!(rig.says("Exploration"), "the profiles are still there");
    let asked = rig.api.asked();
    assert!(
        !asked.iter().any(|(_, path, _)| path.starts_with("/api/server")),
        "no request about servers: {:?}",
        asked.iter().map(|a| a.1.as_str()).collect::<Vec<_>>()
    );
}

#[test]
fn beside_a_pack_the_servers_are_asked_as_before() {
    let mut rig = Rig::with_api(Arc::new(fixture()), 1400, 940, true, true);
    assert!(!rig.home().standalone);
    assert!(rig.says(text::NEW_SERVER) && !said(&rig, text::SERVERS_NEED_PACK));
    assert_eq!(rig.api.count("GET", "/api/servers"), 1);
    assert_eq!(rig.api.count("GET", "/api/place"), 1);
    rig.wait(4.0);
    assert!(rig.api.count("GET", "/api/servers") >= 2, "the servers are still followed");
}

#[test]
fn a_program_run_from_inside_a_zip_opens_the_set_up_and_says_to_extract() {
    let api = Arc::new(fixture());
    standalone(&api, true);
    let rig = Rig::with_api(api, 1400, 940, true, true);
    assert!(rig.home().from_zip);
    assert_eq!(rig.home().page(), Some(&Page::Setup));
    assert!(said(&rig, text::EXTRACT_FIRST));
    for gone in ["1 JAVA2 PRISM3 SIGN IN", text::JAVA_NEEDED] {
        assert!(!rig.says(gone), "{gone:?} is not said inside the zip");
    }
    assert_eq!(rig.api.count("GET", "/api/java"), 0, "the set-up asks nothing of Java there");
}
