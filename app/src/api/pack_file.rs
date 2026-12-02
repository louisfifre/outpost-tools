// The routes of a profile from a profile file, a `.mrpack` (native/ page "From a file"): the window that asks for the
// file, what the file says of itself, and its installation as a Prism instance. The work is mrpack.rs's; this keeps one
// installation at a time and says how far it is, as java_setup.rs does for Java. Nothing here starts Prism, Java or
// the game, and nothing runs unless a POST from the page's own origin asks for it.
//
//   POST /api/profiles/pick                -> {path} | {}   Windows' file dialog; {} when none is chosen
//   POST /api/profiles/read    {path}      -> {name, version, game, loader, loaderVersion, mods: [{name, file}]}
//                                             or 422 {error: "unreadable", why}
//   POST /api/profiles/install {path}      -> {}   409 {error: "prism-running"} while Prism runs (it would write its own
//                                             instances over ours), 409 {error: "busy"} while another installation runs
//   GET  /api/profiles/install             -> {state: idle | installing | done | failed, ...}   `done` and `failed` stay
//                                             until the next installation starts

use std::{
    panic::{self, AssertUnwindSafe},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
};

use serde_json::{Value, json};

use super::mods::{Wire, outside_of};
use super::mrpack::{self, Progress};
use super::prism_portable::Layout;
use super::{Api, Failure, Reply, append_log};

enum Job {
    Idle,
    Running { done: usize, total: usize, current: String },
    // The instance made, by its folder's name and the name the person reads.
    Done { id: String, name: String },
    // Why the installation failed, said until the next one starts.
    Failed(String),
}

// One installation for the whole program: the page asks it again by its state, so nothing else must know of it.
static JOB: Mutex<Job> = Mutex::new(Job::Idle);

fn lock() -> MutexGuard<'static, Job> {
    JOB.lock().unwrap_or_else(PoisonError::into_inner)
}

// The file the page names: a path as text, empty when it names none.
fn path_of(body: &Value) -> Option<PathBuf> {
    body["path"].as_str().filter(|p| !p.is_empty()).map(PathBuf::from)
}

impl Api {
    // Where the profiles go: Prism's `instances` folder. Alone, Prism need not be downloaded yet, so the folder is made
    // when it is missing; beside a pack, it is the pack's Prism that says where.
    fn pack_instances(&self) -> Result<PathBuf, Failure> {
        let dir = if self.is_standalone() { Layout::new(&self.data).data_dir.join("instances") } else { self.prism_paths()?.data.join("instances") };
        std::fs::create_dir_all(&dir).map_err(|e| Failure::Internal(format!("The profiles' folder could not be made: {e}")))?;
        Ok(dir)
    }

    pub(super) fn pack_pick(&self) -> Reply {
        match outside_of(&self.repo).pick_pack() {
            Some(path) => Reply::json(200, json!({ "path": path.to_string_lossy() })),
            None => Reply::empty(200),
        }
    }

    pub(super) fn pack_read(&self, body: &Value) -> Reply {
        let Some(path) = path_of(body) else { return Reply::empty(400) };
        match mrpack::read_info(&path) {
            Ok(info) => {
                let mods: Vec<Value> = info
                    .mods
                    .iter()
                    .map(|m| json!({ "name": m.file_name.strip_suffix(".jar").unwrap_or(&m.file_name), "file": m.file_name }))
                    .collect();
                Reply::json(200, json!({
                    "name": info.name,
                    "version": Some(info.version).filter(|v| !v.is_empty()),
                    "game": info.game_version,
                    "loader": info.fabric_loader.as_ref().map(|_| "fabric"),
                    "loaderVersion": info.fabric_loader,
                    "mods": mods,
                }))
            }
            Err(why) => {
                self.write_log(&format!("{} could not be read as a profile file: {why}", path.display()));
                Reply::json(422, json!({ "error": "unreadable", "why": why.to_string() }))
            }
        }
    }

    pub(super) fn pack_install(&self, body: &Value) -> Result<Reply, Failure> {
        let Some(path) = path_of(body) else { return Ok(Reply::empty(400)) };
        let outside = outside_of(&self.repo);
        if self.mods_locked(&outside) {
            return Ok(Reply::json(409, json!({ "error": "prism-running" })));
        }
        let instances = self.pack_instances()?;
        {
            let mut job = lock();
            if matches!(*job, Job::Running { .. }) {
                return Ok(Reply::json(409, json!({ "error": "busy" })));
            }
            *job = Job::Running { done: 0, total: 0, current: String::new() };
        }
        let log = self.log.clone();
        std::thread::spawn(move || {
            let result = panic::catch_unwind(AssertUnwindSafe(|| run(&instances, &path, &Wire(outside))));
            *lock() = match result {
                Ok(Ok((id, name))) => Job::Done { id, name },
                Ok(Err(why)) => {
                    append_log(&log, &format!("{} could not be installed as a profile: {why}", path.display()));
                    Job::Failed(why)
                }
                Err(_) => {
                    append_log(&log, &format!("{} could not be installed as a profile: the installation panicked", path.display()));
                    Job::Failed("The installation stopped unexpectedly.".to_string())
                }
            };
        });
        Ok(Reply::empty(200))
    }

    pub(super) fn pack_install_state(&self) -> Reply {
        Reply::json(200, match &*lock() {
            Job::Idle => json!({ "state": "idle" }),
            Job::Running { done, total, current } => json!({ "state": "installing", "done": done, "total": total, "current": current }),
            Job::Done { id, name } => json!({ "state": "done", "id": id, "name": name }),
            Job::Failed(why) => json!({ "state": "failed", "error": why }),
        })
    }
}

// The installation itself, on its own thread: the profile's id and name, or why not.
fn run(instances: &Path, path: &Path, fetch: &Wire) -> Result<(String, String), String> {
    let info = mrpack::read_info(path).map_err(|e| e.to_string())?;
    let mut on = |p: &Progress| {
        if let Job::Running { done, total, current } = &mut *lock() {
            (*done, *total, *current) = (p.done, p.total, p.file.clone());
        }
    };
    let written = mrpack::install(instances, path, fetch, &mut on).map_err(|e| e.to_string())?;
    Ok((written.id, info.name.trim().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::mods::{canned::Canned, install};
    use sha1::{Digest, Sha1};
    use sha2::Sha512;
    use std::{fs, io::Write, sync::Arc, time::Duration};

    const ORIGIN: &str = "native://test";
    const MOD: &[u8] = b"a mod's bytes";

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("outpost-pack-file-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    // A small profile file: one mod to download and one settings file in the overrides.
    fn build(dir: &Path) -> PathBuf {
        let index = json!({
            "formatVersion": 1, "game": "minecraft", "versionId": "1.2.3", "name": "Example Pack",
            "files": [{
                "path": "mods/example-mod.jar",
                "hashes": { "sha1": hex(&Sha1::digest(MOD)), "sha512": hex(&Sha512::digest(MOD)) },
                "downloads": ["https://cdn.modrinth.com/data/x/example-mod.jar"],
                "fileSize": MOD.len(),
            }],
            "dependencies": { "minecraft": "1.21.10", "fabric-loader": "0.17.2" },
        });
        let path = dir.join("example.mrpack");
        let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file("modrinth.index.json", options).unwrap();
        zip.write_all(index.to_string().as_bytes()).unwrap();
        zip.start_file("overrides/options.txt", options).unwrap();
        zip.write_all(b"fov:70\n").unwrap();
        zip.finish().unwrap();
        path
    }

    struct World {
        api: Api,
        net: Arc<Canned>,
        root: PathBuf,
    }

    impl World {
        fn new(name: &str) -> World {
            let root = temp(name);
            let api = Api::standalone(root.join("data"), ORIGIN.into());
            let net = Arc::new(Canned::default());
            install(&api.repo, net.clone());
            World { api, net, root }
        }

        fn post(&self, path: &str, body: Value) -> (u16, Value) {
            let reply = self.api.handle("POST", path, Some(ORIGIN), body.to_string().as_bytes());
            (reply.status, serde_json::from_slice(&reply.body).unwrap_or(Value::Null))
        }

        fn get(&self, path: &str) -> (u16, Value) {
            let reply = self.api.handle("GET", path, None, b"");
            (reply.status, serde_json::from_slice(&reply.body).unwrap_or(Value::Null))
        }
    }

    #[test]
    fn a_profile_file_is_read_and_a_file_that_is_none_is_said_unreadable() {
        let w = World::new("read");
        let file = build(&w.root);
        let (status, body) = w.post("/api/profiles/read", json!({ "path": file }));
        assert_eq!(status, 200);
        assert_eq!((body["name"].as_str(), body["version"].as_str(), body["game"].as_str()), (Some("Example Pack"), Some("1.2.3"), Some("1.21.10")));
        assert_eq!((body["loader"].as_str(), body["loaderVersion"].as_str()), (Some("fabric"), Some("0.17.2")));
        assert_eq!(body["mods"], json!([{ "name": "example-mod", "file": "example-mod.jar" }]));

        let noise = w.root.join("noise.mrpack");
        fs::write(&noise, (0..4000u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect::<Vec<u8>>()).unwrap();
        let (status, body) = w.post("/api/profiles/read", json!({ "path": noise }));
        assert_eq!((status, body["error"].as_str()), (422, Some("unreadable")));
        assert!(!body["why"].as_str().unwrap_or_default().is_empty());
        let log = fs::read_to_string(w.api.data().join("launcher.log")).unwrap();
        assert!(log.contains("noise.mrpack could not be read as a profile file"), "the log says why: {log}");
        let _ = fs::remove_dir_all(&w.root);
    }

    #[test]
    fn the_chosen_file_is_given_back_and_none_chosen_is_an_empty_answer() {
        let w = World::new("pick");
        assert_eq!(w.post("/api/profiles/pick", json!({})), (200, json!({})));
        *w.net.pack.lock().unwrap() = Some(PathBuf::from("chosen.mrpack"));
        assert_eq!(w.post("/api/profiles/pick", json!({})), (200, json!({ "path": "chosen.mrpack" })));
        let _ = fs::remove_dir_all(&w.root);
    }

    // The only test that installs: the installation is one for the whole program, so two would meet.
    #[test]
    fn a_profile_file_installs_under_prisms_data_and_the_profile_is_listed() {
        let w = World::new("install");
        let file = build(&w.root);
        w.net.when_get("https://cdn.modrinth.com/data/x/example-mod.jar", MOD);
        // A Prism is there (as the set-up leaves it), so the profiles are read.
        fs::create_dir_all(w.api.data().join("prism")).unwrap();
        fs::write(w.api.data().join("prism").join("prismlauncher.exe"), b"").unwrap();

        *w.net.locked.lock().unwrap() = Some(true);
        assert_eq!(w.post("/api/profiles/install", json!({ "path": file })), (409, json!({ "error": "prism-running" })));
        *w.net.locked.lock().unwrap() = Some(false);
        assert_eq!(w.post("/api/profiles/install", json!({ "path": file })).0, 200);

        let mut state = w.get("/api/profiles/install").1;
        for _ in 0..500 {
            if state["state"] != "installing" {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
            state = w.get("/api/profiles/install").1;
        }
        assert_eq!(state, json!({ "state": "done", "id": "example-pack", "name": "Example Pack" }));
        let instance = w.api.data().join("prism-data").join("instances").join("example-pack");
        assert_eq!(fs::read(instance.join("minecraft").join("mods").join("example-mod.jar")).unwrap(), MOD);
        assert_eq!(fs::read_to_string(instance.join("minecraft").join("options.txt")).unwrap(), "fov:70\n");
        let (status, profiles) = w.get("/api/profiles");
        assert_eq!(status, 200);
        assert_eq!(profiles["profiles"][0]["id"], "example-pack");
        assert_eq!(profiles["profiles"][0]["name"], "Example Pack");
        assert_eq!(profiles["profiles"][0]["mods"], 1);
        let _ = fs::remove_dir_all(&w.root);
    }

    // Reads a real profile file and installs it from the real network, into a scratch data folder:
    //   OUTPOST_TRY_MRPACK=<the file> OUTPOST_TRY_DATA=<a scratch folder> cargo test --lib real_pack -- --ignored --nocapture
    #[test]
    #[ignore = "uses the network and a profile file named by OUTPOST_TRY_MRPACK"]
    fn real_pack_installs_into_a_scratch_folder() {
        let file = std::env::var("OUTPOST_TRY_MRPACK").expect("OUTPOST_TRY_MRPACK names a .mrpack");
        let data = PathBuf::from(std::env::var("OUTPOST_TRY_DATA").expect("OUTPOST_TRY_DATA names a scratch folder"));
        let api = Api::standalone(data.clone(), ORIGIN.into());
        let post = |path: &str, body: Value| {
            let reply = api.handle("POST", path, Some(ORIGIN), body.to_string().as_bytes());
            (reply.status, serde_json::from_slice::<Value>(&reply.body).unwrap_or(Value::Null))
        };
        let (status, info) = post("/api/profiles/read", json!({ "path": file }));
        assert_eq!(status, 200, "{info}");
        let wanted = info["mods"].as_array().map(Vec::len).unwrap_or(0);
        println!("read: {} {} (Minecraft {}), {wanted} mods", info["name"], info["version"], info["game"]);
        let (status, body) = post("/api/profiles/install", json!({ "path": file }));
        assert_eq!(status, 200, "{body}");
        let started = std::time::Instant::now();
        let state = loop {
            let reply = api.handle("GET", "/api/profiles/install", None, b"");
            let state: Value = serde_json::from_slice(&reply.body).unwrap();
            if state["state"] != "installing" {
                break state;
            }
            assert!(started.elapsed() < Duration::from_secs(15 * 60), "the installation took over 15 minutes");
            std::thread::sleep(Duration::from_secs(2));
        };
        assert_eq!(state["state"], "done", "{state}");
        let id = state["id"].as_str().unwrap();
        let mods = data.join("prism-data").join("instances").join(id).join("minecraft").join("mods");
        let jars = fs::read_dir(&mods).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".jar")).count();
        println!("instance id: {id}; jars in minecraft\\mods: {jars}; the pack's mod count: {wanted}");
    }
}
