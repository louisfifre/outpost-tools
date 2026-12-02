pub const NO_ACCOUNT: &str = "No account: sign in once in Prism";
pub const PROFILES_GROUP: &str = "Profiles";
pub const NEW_PROFILE: &str = "New profile";
pub const NEW_SERVER: &str = "New server";
pub fn add_mod_title(profile: &str) -> String {
    format!("Add a mod to {profile}")
}
pub const SEARCH_MODRINTH: &str = "Search Modrinth";
pub const ADD_A_FILE: &str = "Add a file";
pub const ADD: &str = "Add";
pub const ADDING: &str = "Adding\u{2026}";
pub const UPDATE: &str = "Update";
pub const UPDATING: &str = "Updating\u{2026}";
pub const ADDED: &str = "Added";
pub const OPEN_ON_MODRINTH: &str = "Open on Modrinth";
pub const NO_MODS: &str = "No mod matches.";
pub fn new_version(version: &str) -> String {
    format!("\u{2192} {version}")
}
pub fn came_with(dependency: &str, by: &str) -> String {
    format!("{dependency} came with it: {by} needs it.")
}
pub const PLAY: &str = "Play";
pub fn play(name: &str) -> String {
    format!("Play {name}")
}
pub fn settings(name: &str) -> String {
    format!("Settings of {name}")
}
pub const BACK: &str = "Back";
pub const OPEN_ON: &str = "Opens on";
pub const ON_MENU: &str = "the game menu";
pub fn on_world(name: &str) -> String {
    format!("world: {name}")
}
pub const ON_SERVER: &str = "a server";
pub const SERVER_ADDRESS: &str = "address, for example localhost";
pub const MEMORY: &str = "Memory";
pub const GIGABYTES: &str = "GB";
pub const JAVA_ARGS: &str = "Java arguments";
pub const FOLDER: &str = "Game folder";
pub const SERVER_FOLDER: &str = "Server folder";
pub const OPEN: &str = "Open";
pub const SAVED: &str = "Saved.";
pub const REFUSED: &str = "Setting refused, nothing changed.";
pub const LOCKED: &str = "Minecraft is running: settings can change once it is closed.";
pub const FAILED: &str = "The request failed.";
pub fn launch(state: &str, seconds: i64) -> Option<String> {
    Some(match state {
        "starting" => "Starting\u{2026}".into(),
        "preparing" => "Syncing the pack\u{2026}".into(),
        "loading" => format!("Loading the game\u{2026} {seconds} s"),
        "running" => "Running".into(),
        "waiting" => "Prism is waiting for you: look at its window.".into(),
        "prepareFailed" => "The pack sync failed. Prism\u{2019}s window says why.".into(),
        "stopped" => "The game stopped before its window opened. Prism shows its log.".into(),
        "failed" => "Prism closed without starting the game.".into(),
        _ => return None,
    })
}
pub const TODAY: &str = "today";
pub const YESTERDAY: &str = "yesterday";
pub const TOMORROW: &str = "tomorrow";
pub fn in_days(days: i64) -> String {
    format!("in {days} days")
}
pub fn days_ago(days: i64) -> String {
    format!("{days} days ago")
}
pub fn units_ago(n: i64, unit: &str) -> String {
    if n == 1 { format!("last {unit}") } else { format!("{n} {unit}s ago") }
}
pub const NEVER_PLAYED: &str = "not played yet";
pub fn played_hours(hours: &str) -> String {
    format!("{hours} h played")
}
pub fn played_minutes(minutes: i64) -> String {
    format!("{minutes} min played")
}
pub const LINE_JOIN: &str = " \u{b7} ";
pub const NO_MODS_HELD: &str = "no mods";
pub fn updates_held(n: usize) -> String {
    format!("{n} {}", if n == 1 { "update" } else { "updates" })
}
pub fn mods_held(n: usize) -> String {
    format!("{n} {}", if n == 1 { "mod" } else { "mods" })
}
pub const SERVER_GROUP: &str = "Servers";
pub const SERVER_NAME: &str = "Dev server";
pub const START_SERVER: &str = "Start the server";
pub const STOP_SERVER: &str = "Stop the server";
pub fn server(state: &str, port: i64) -> Option<String> {
    Some(match state {
        "stopped" => format!("stopped \u{b7} joins at localhost:{port}"),
        "preparing" => "Syncing the mods\u{2026} its window shows each step".into(),
        "starting" => "Starting the world\u{2026}".into(),
        "running" => format!("running \u{b7} localhost:{port}"),
        "failed" => "The start failed. Its window says why.".into(),
        "stopping" => "Saving and stopping\u{2026}".into(),
        _ => return None,
    })
}
pub fn players(n: i64) -> String {
    if n == 1 { "1 player".into() } else { format!("{n} players") }
}
pub fn server_line(state: &str, port: i64, players_now: Option<i64>, made_from: Option<&str>) -> Option<String> {
    match (state, players_now, made_from) {
        ("running", Some(n), _) => Some(format!("running \u{b7} {} \u{b7} localhost:{port}", players(n))),
        ("stopped", _, Some(profile)) => Some(format!("stopped \u{b7} made from {profile}")),
        _ => server(state, port),
    }
}
pub const NO_EULA: &str = "EULA not accepted yet";
pub const START: &str = "Start";
pub const EULA_BEFORE: &str = "To start this server, accept the ";
pub const EULA_LINK: &str = "Minecraft EULA";
pub const EULA_URL: &str = "https://aka.ms/MinecraftEULA";
pub const EULA_AFTER: &str = ". ";
pub const EULA_WRITES: &str = "It writes eula=true in its eula.txt.";
pub const ACCEPT: &str = "Accept";
pub const MADE_FROM: &str = "Made from";
pub const MADE_PROFILE: &str = "Profile";
pub const MADE_WORLD: &str = "World";
pub const MADE_FOLDER: &str = "Folder";
pub const NO_WORLD: &str = "No world project";
pub fn left_out(n: i64) -> Option<String> {
    match n {
        n if n <= 0 => None,
        1 => Some("1 mod not needed on a server".into()),
        n => Some(format!("{n} mods not needed on a server")),
    }
}
pub fn world_seed(world: &str, seed: i64) -> String {
    format!("{world} \u{b7} seed {seed}")
}
pub const VIEW_DISTANCE: &str = "View distance (chunks)";
pub const SIMULATION_DISTANCE: &str = "Simulation distance";
pub const MAX_PLAYERS: &str = "Players at most";
pub const PORT: &str = "Port";
pub const MOTD: &str = "Line in the server list";
pub const WHITELIST: &str = "Only players on the whitelist";
pub const ON: &str = "on";
pub const OFF: &str = "off";
pub const FIRST_START: &str = "Distances, players, port and line appear after the first start.";
pub const SERVER_LOCKED: &str = "The server is running: settings can change once it is stopped.";
pub const SERVER_SETTINGS: &str = "Settings of the server";
pub const GAME_SECTION: &str = "Game";
pub fn mods_section(count: usize) -> String {
    format!("Mods \u{b7} {count}")
}
pub const GAME_VERSION: &str = "Game version";
pub const FABRIC: &str = "Fabric";
pub const NOT_INSTALLED: &str = "not installed";
pub const INSTALL: &str = "Install";
pub fn update_all(count: usize) -> String {
    format!("Update all ({count})")
}
pub const ADD_A_MOD: &str = "Add a mod";
pub const UNDO: &str = "Undo";
pub fn removed(name: &str) -> String {
    format!("{name} removed.")
}
pub fn remove_mod(name: &str) -> String {
    format!("Remove {name}")
}
pub fn open_on_modrinth(name: &str) -> String {
    format!("Open {name} on Modrinth")
}
pub fn newer(version: &str) -> String {
    format!("\u{2192} {version}")
}
pub fn gb(mb: i64) -> String {
    let tenths = (mb as f64 / 1024.0 * 10.0).round() as i64;
    if tenths % 10 == 0 { format!("{}", tenths / 10) } else { format!("{}.{}", tenths / 10, tenths % 10) }
}
pub fn memory_min(mb: i64, unit: bool, words: bool) -> String {
    match (words, unit) {
        (false, _) => gb(mb),
        (true, true) => format!("min {} GB", gb(mb)),
        (true, false) => format!("min {}", gb(mb)),
    }
}
pub fn memory_max(mb: i64, words: bool) -> String {
    if words { format!("max {} GB", gb(mb)) } else { gb(mb) }
}
pub const USED_BY_PC: &str = "used by the PC";
pub fn memory_total(gb: i64) -> String {
    format!("{gb} GB")
}
pub const USED_TIP: &str = "Used now by Windows and the open programs";
pub const PREVIEW_NEEDS_PACK: &str = "The world preview needs the pack repository: it is not available in this copy.";
pub const SERVERS_NEED_PACK: &str = "Servers need the pack repository: they are not available in this copy.";
pub const EXTRACT_FIRST: &str = "Outpost Tools is running from inside the zip. Extract the zip into a folder of its own, then start outpost-tools.exe from there.";
pub const SETUP_STEPS: [&str; 3] = ["Java", "Prism", "Sign in"];
pub const JAVA_NEEDED: &str = "Outpost Tools needs Java 25 to run the game.";
pub fn java_download(mb: Option<u64>) -> String {
    match mb {
        Some(mb) => format!("Download Java 25 \u{b7} {mb} MB"),
        None => "Download Java 25".into(),
    }
}
pub const JAVA_FROM: &str = "from Adoptium, into Outpost Tools' folder";
pub const JAVA_LATER: &str = "Later";
pub const JAVA_DOWNLOADING: &str = "Downloading Java 25.";
pub fn java_progress(done_mb: u64, size_mb: u64) -> String {
    format!("{done_mb} of {size_mb} MB")
}
pub const JAVA_CHECKING: &str = "Checking the download";
pub const JAVA_UNPACKING: &str = "Unpacking Java 25";
pub const JAVA_STOP: &str = "Stop";
pub const PRISM_CHECKING: &str = "Checking Prism Launcher\u{2026}";
pub const PRISM_UNPACKING: &str = "Unpacking Prism Launcher\u{2026}";
pub const JAVA_NOTHING_KEPT: &str = "Nothing is kept.";
pub fn java_ready(version: &str) -> String {
    format!("Java {version} is ready.")
}
pub const PRISM_NEEDED: &str = "Prism Launcher signs you in with your Microsoft account and downloads the game. Outpost Tools keeps its own copy in its folder; nothing is installed in Windows.";
pub fn prism_download(mb: Option<u64>) -> String {
    match mb {
        Some(mb) => format!("Download Prism ({mb} MB)"),
        None => "Download Prism".into(),
    }
}
pub const PRISM_FROM: &str = "from GitHub";
pub const PRISM_DOWNLOADING: &str = "Downloading Prism Launcher\u{2026}";
pub const SIGN_IN_NEEDED: &str = "Prism\u{2019}s window opens next. Sign in with the Microsoft account that owns Minecraft, in the browser or with the code it shows, then come back here.";
pub const SIGN_IN: &str = "Sign in";
pub const SIGN_IN_WAITING: &str = "Prism\u{2019}s window is waiting for you to sign in.";

pub const FROM_A_FILE: &str = "From a file";
pub const FROM_FILE_TITLE: &str = "Add a profile from a file";
pub const PACK_CHOOSING: &str = "Choose a profile file (.mrpack) in the window that opened.";
pub const PACK_READING: &str = "Reading the file\u{2026}";
pub fn pack_about(version: Option<&str>, game: Option<&str>, loader: Option<&str>) -> String {
    let parts: Vec<String> = [version.map(|v| format!("Version {v}")), game.map(|g| format!("Minecraft {g}")), loader.map(str::to_string)].into_iter().flatten().collect();
    parts.join(" \u{00b7} ")
}
pub fn pack_mods(count: usize) -> String {
    if count == 1 { "1 mod".to_string() } else { format!("{count} mods") }
}
pub fn add_pack(name: &str) -> String {
    format!("Add {name}")
}
pub const CHOOSE_ANOTHER: &str = "Choose another file";
pub const PACK_UNREADABLE: &str = "This file cannot be read as a profile file (.mrpack).";
pub const CLOSE_PRISM_FIRST: &str = "Prism is open: close it, then add the profile.";
pub const PACK_DOWNLOADING: &str = "Downloading the profile\u{2019}s mods\u{2026}";
pub fn pack_progress(done: usize, total: usize) -> String {
    format!("{done} of {total} files")
}
pub fn pack_failed(why: &str) -> String {
    format!("The profile could not be added: {why}")
}
