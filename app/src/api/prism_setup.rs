// The routes the first start's Prism and Sign in steps call: whether Prism is there and has an account, what its
// download would weigh, the download itself and its stop, and Prism's window opened for the sign-in. The work is
// prism_portable.rs's and java.rs's; this only keeps one download at a time and says how far it is, as java_setup.rs
// does for Java. Nothing here runs unless a POST from the page's own origin asks for it.
//
//   GET  /api/prism/found     -> {found, accounts}   files only, never the network: what the app reads at its start
//   GET  /api/prism           -> {state: found | missing | downloading | failed, ..., accounts, running}
//                                may ask GitHub for the size (a few kilobytes, never the zip)
//   POST /api/prism/download  -> starts the download of the portable Prism (standalone only)
//   POST /api/prism/stop      -> stops it
//   POST /api/prism/sign-in   -> opens Prism's window: with no account its first-start wizard shows the sign-in

use std::{
    fs,
    panic::{self, AssertUnwindSafe},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
};

use serde_json::{Value, json};

use super::java::{self, Progress, Stage};
use super::prism_portable::{self, Arch, Http, Layout, PINNED_VERSION, PrismRelease};
use super::{Api, Failure, Reply, append_log, profiles, system};

// Where the zip waits while it downloads, below the data folder: removed whatever happened.
const ARCHIVE_DIR: &str = "prism.download";

enum Job {
    Idle,
    Running { stage: Stage, done: u64, total: u64, stop: Arc<AtomicBool> },
    // Why the last download failed, said once.
    Failed(String),
}

// One download for the whole program: the page asks it again by its state, so nothing else must know of it.
static JOB: Mutex<Job> = Mutex::new(Job::Idle);
// What GitHub offered, kept once it answered so the size is asked once.
static PLAN: Mutex<Option<PrismRelease>> = Mutex::new(None);

fn lock<T>(m: &'static Mutex<T>) -> MutexGuard<'static, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

// What a stop unwinds with, so that java.rs's download loop ends without a way to be told to.
struct Stopped;

fn stage_name(stage: Stage) -> &'static str {
    match stage {
        Stage::Downloading => "downloading",
        Stage::Verifying => "verifying",
        Stage::Extracting => "extracting",
    }
}

impl Api {
    // Whether Prism is there, from the files alone: the portable copy's own file alone, the pack's Prism found by its
    // scripts beside a pack.
    fn prism_found(&self) -> bool {
        if self.is_standalone() {
            return prism_portable::installed_version(self.data()).is_some();
        }
        self.prism_paths().is_ok()
    }

    // What every answer carries: how many accounts Prism holds, and whether a Prism process runs.
    fn prism_answer(&self, mut body: Value) -> Reply {
        let running = profiles::prism_running(&mut self.live());
        body["accounts"] = json!(self.prism_accounts().len());
        body["running"] = json!(running);
        Reply::json(200, body)
    }

    pub(super) fn prism_found_state(&self) -> Reply {
        Reply::json(200, json!({ "found": self.prism_found(), "accounts": self.prism_accounts().len() }))
    }

    pub(super) fn prism_state(&self) -> Reply {
        match &*lock(&JOB) {
            Job::Running { stage, done, total, .. } => {
                return self.prism_answer(json!({ "state": "downloading", "stage": stage_name(*stage), "done": done, "total": total }));
            }
            Job::Failed(why) => return self.prism_answer(json!({ "state": "failed", "error": why })),
            Job::Idle => {}
        }
        if !self.is_standalone() {
            return self.prism_answer(match self.prism_paths() {
                Ok(_) => json!({ "state": "found", "version": null }),
                Err(failure) => json!({ "state": "missing", "error": failure.why() }),
            });
        }
        if let Some(version) = prism_portable::installed_version(self.data()) {
            return self.prism_answer(json!({ "state": "found", "version": version }));
        }
        self.prism_answer(match self.prism_plan() {
            Ok(release) => json!({ "state": "missing", "size": release.size }),
            Err(why) => json!({ "state": "missing", "error": why }),
        })
    }

    fn prism_plan(&self) -> Result<PrismRelease, String> {
        if let Some(release) = lock(&PLAN).clone() {
            return Ok(release);
        }
        let release = prism_portable::pinned(&Http, PINNED_VERSION, Arch::current())?;
        *lock(&PLAN) = Some(release.clone());
        Ok(release)
    }

    pub(super) fn prism_download(&self) -> Reply {
        // The pack has its own Prism: nothing of this program's is downloaded beside it.
        if !self.is_standalone() {
            return Reply::empty(409);
        }
        let release = match self.prism_plan() {
            Ok(release) => release,
            Err(why) => {
                self.write_log(&format!("Prism's release could not be read: {why}"));
                return Reply::error(502, why);
            }
        };
        let stop = Arc::new(AtomicBool::new(false));
        {
            let mut job = lock(&JOB);
            if matches!(*job, Job::Running { .. }) {
                return Reply::empty(409);
            }
            *job = Job::Running { stage: Stage::Downloading, done: 0, total: release.size, stop: stop.clone() };
        }
        let (root, log) = (self.data.clone(), self.log.clone());
        std::thread::spawn(move || {
            let result = panic::catch_unwind(AssertUnwindSafe(|| fetch_and_install(&root, &release, &stop)));
            let _ = fs::remove_dir_all(root.join(ARCHIVE_DIR));
            *lock(&JOB) = match result {
                Ok(Ok(())) => Job::Idle,
                Ok(Err(why)) => {
                    append_log(&log, &format!("Prism's download failed: {why}"));
                    Job::Failed(why)
                }
                Err(payload) if payload.is::<Stopped>() => Job::Idle,
                Err(_) => {
                    append_log(&log, "Prism's download stopped unexpectedly.");
                    Job::Failed("The download stopped unexpectedly.".to_string())
                }
            };
        });
        Reply::empty(200)
    }

    // Stops the download: whatever it had is removed by the thread as it ends, nothing is kept.
    pub(super) fn prism_stop(&self) -> Reply {
        if let Job::Running { stop, .. } = &*lock(&JOB) {
            stop.store(true, Ordering::Relaxed);
        }
        Reply::empty(200)
    }

    // Opens Prism's window on its data. Prism has no command that opens its sign-in: its first-start wizard shows it
    // when no account is valid.
    pub(super) fn prism_sign_in(&self) -> Result<Reply, Failure> {
        let paths = self.prism_paths()?;
        if self.is_standalone() {
            // The data folder may have been removed since the download: the wizard must still show only the sign-in.
            prism_portable::preset_settings(&Layout::new(self.data()).data_dir)?;
        }
        let args: Vec<&str> = paths.args.iter().map(String::as_str).collect();
        system::start(&paths.program, &args).map_err(|e| format!("Prism could not be started: {e}"))?;
        Ok(Reply::empty(200))
    }
}

fn fetch_and_install(root: &Path, release: &PrismRelease, stop: &AtomicBool) -> Result<(), String> {
    let archive: PathBuf = root.join(ARCHIVE_DIR).join(&release.asset);
    let mut on = |p: Progress| {
        if stop.load(Ordering::Relaxed) {
            panic::resume_unwind(Box::new(Stopped));
        }
        if let Job::Running { stage, done, total, .. } = &mut *lock(&JOB) {
            (*stage, *done, *total) = (p.stage, p.done, p.total);
        }
    };
    java::download_url(&release.url, release.size, &archive, &mut on)?;
    prism_portable::install_from_file(root, release, &archive, &mut on)
}

#[cfg(test)]
mod tests {
    use super::*;

    // A single account, in the shape of Prism's accounts.json, with tokens that are made up.
    const ACCOUNT: &str = r#"{"accounts":[{"active":true,"profile":{"id":"a1","name":"PlayerOne"},"type":"MSA","ygg":{"token":"FAKE-TOKEN"}}],"formatVersion":3}"#;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("outpost-prism-setup-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn json_of(reply: &Reply) -> Value {
        serde_json::from_slice(&reply.body).unwrap()
    }

    fn installed(data: &Path) {
        fs::create_dir_all(data.join("prism")).unwrap();
        fs::write(data.join("prism").join("prismlauncher.exe"), b"").unwrap();
        fs::write(data.join("prism").join("outpost-prism-version.txt"), "11.1.1").unwrap();
    }

    #[test]
    fn a_standalone_prism_is_found_by_its_files_and_its_accounts_are_counted() {
        let dir = temp("found");
        let data = dir.join("data");
        let api = Api::standalone(data.clone(), "native://test".into());
        let empty = api.handle("GET", "/api/prism/found", None, b"");
        assert_eq!(empty.status, 200);
        assert_eq!(json_of(&empty), json!({"found": false, "accounts": 0}));

        installed(&data);
        assert_eq!(json_of(&api.handle("GET", "/api/prism/found", None, b"")), json!({"found": true, "accounts": 0}));

        fs::create_dir_all(data.join("prism-data")).unwrap();
        fs::write(data.join("prism-data").join("accounts.json"), ACCOUNT).unwrap();
        assert_eq!(json_of(&api.handle("GET", "/api/prism/found", None, b"")), json!({"found": true, "accounts": 1}));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_state_of_a_found_prism_carries_its_version_its_accounts_and_whether_it_runs() {
        let dir = temp("state");
        let data = dir.join("data");
        installed(&data);
        let api = Api::standalone(data, "native://test".into());
        let state = json_of(&api.handle("GET", "/api/prism", None, b""));
        assert_eq!((state["state"].as_str(), state["version"].as_str(), state["accounts"].as_u64()), (Some("found"), Some("11.1.1"), Some(0)));
        assert!(state["running"].is_boolean());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_pack_copy_downloads_no_prism() {
        let api = Api::new(PathBuf::from(r"C:\Code\no-such-pack"), "native://test".into());
        assert_eq!(api.handle("POST", "/api/prism/download", Some("native://test"), b"").status, 409);
    }

    #[test]
    fn a_post_from_another_origin_is_refused() {
        let api = Api::standalone(temp("origin").join("data"), "native://test".into());
        assert_eq!(api.handle("POST", "/api/prism/sign-in", Some("http://elsewhere"), b"").status, 403);
        assert_eq!(api.handle("POST", "/api/prism/download", None, b"").status, 403);
    }

    #[test]
    fn signing_in_with_no_prism_downloaded_says_so_and_starts_nothing() {
        let dir = temp("sign-in");
        let api = Api::standalone(dir.join("data"), "native://test".into());
        let reply = api.handle("POST", "/api/prism/sign-in", Some("native://test"), b"");
        assert_eq!(reply.status, 500);
        assert_eq!(json_of(&reply)["error"], "Prism is not downloaded yet.");
        let _ = fs::remove_dir_all(&dir);
    }

    // Reads GitHub and downloads Prism's zip into the folder `OUTPOST_TRY_DATA` names, through the functions the
    // route's thread uses. It starts nothing. Run on purpose: `cargo test --lib real_prism -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn real_prism_downloads_into_a_scratch_folder() {
        let data = PathBuf::from(std::env::var("OUTPOST_TRY_DATA").expect("OUTPOST_TRY_DATA names a scratch data folder"));
        let release = prism_portable::pinned(&Http, PINNED_VERSION, Arch::current()).unwrap();
        fetch_and_install(&data, &release, &AtomicBool::new(false)).unwrap();
        let _ = fs::remove_dir_all(data.join(ARCHIVE_DIR));
        let layout = Layout::new(&data);
        println!("version: {:?}", prism_portable::installed_version(&data));
        println!("zip size: {} MB", release.size / (1024 * 1024));
        println!("prismlauncher.exe exists: {}", layout.program().is_file());
        println!("prismlauncher_updater.exe remains: {}", layout.program_dir.join("prismlauncher_updater.exe").exists());
        println!("prismlauncher.cfg:\n{}", fs::read_to_string(layout.data_dir.join("prismlauncher.cfg")).unwrap_or_default());
    }
}
