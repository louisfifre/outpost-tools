pub fn sea_deeper_than(deepest: f64) -> String {
    format!("Sea, deeper than {deepest}")
}
pub fn sea_between(from: f64, deep: f64) -> String {
    format!("Sea, {from} to {deep} deep")
}
pub fn above(top: f64) -> String {
    format!("Above {top}")
}

pub const WINDOW_TITLE: &str = "World preview";
pub const WORLD: &str = "World";
pub const SEED: &str = "Seed";
pub const SEED_RANDOM: &str = "random";
pub const SPAN: &str = "Scanned area";
pub fn span_value(blocks: f64) -> String {
    format!("{} blocks", num(blocks))
}
pub const PROFILES: &str = "Settings";
pub const PACK: &str = "Pack";
pub fn view_only(view: usize) -> String {
    match VIEWS.get(view) {
        Some(name) => format!("Only for the {name} map"),
        None => "Only for the section".to_string(),
    }
}
pub const VIEW_ONLY_TITLE: &str = "Only the settings for this map";
pub const VIEW_ONLY_HINT: &str = "Lists only the settings that change what the pressed map draws. The others are hidden, not reset: they keep their values.";
pub fn shown_of(shown: usize, all: usize) -> String {
    format!("{shown} of {all}")
}
pub const DETAILS: [&str; 3] = ["64 blocks", "32 blocks", "16 blocks"];
pub const GENERATE: &str = "Generate preview";
pub const EXPORT: &str = "Export";
pub const FIGURES: &str = "In figures";
pub const HISTORY: &str = "History";
pub const VIEWS: [&str; 6] = ["Relief", "Steepness", "Biomes", "Vegetation", "Temperature", "Structures"];
pub const SECTION: &str = "Section";
pub const SHAPES: [&str; 2] = ["2D", "3D"];
pub const LEVELS: [&str; 3] = ["Slopes", "Blocks", "Fine blocks"];
pub const LEVELS_SHORT: [&str; 3] = ["Slopes", "Blocks", "Fine"];
pub const LEVEL_HINTS: [&str; 3] = [
    "A sloped surface: the lightest, for any machine.",
    "One block per point of the land, 512 a side at most.",
    "One block per square of the 2D map: the finest and the heaviest.",
];
pub const LIST_HEIGHT: [&str; 2] = ["Heights", "height"];
pub const COL_WIDTH: &str = "typical width";
pub const COL_SHARE: &str = "share";
pub const PICK_HINT: &str = "Click rows, here or on the map.";
pub const PACK_NOTE: &str = "A grey value beside a field is the pack\u{2019}s: the field differs from it.";
pub const PACK_VALUE_HINT: &str = "The pack\u{2019}s value";
pub const GROUP_RESET_HINT: &str = "Put this group back to the pack\u{2019}s values";
pub const ORIGINAL: &str = "Original";
pub const ORIGINAL_HINT: &str = "Put everything back to Tectonic\u{2019}s own values";
pub const BACK_TO: &str = "Back to";
pub fn help_facts(original: &str, pack: &str, range: Option<(&str, &str)>) -> String {
    match range {
        Some((min, max)) => format!("Original {original} \u{b7} Pack {pack} \u{b7} from {min} to {max}"),
        None => format!("Original {original} \u{b7} Pack {pack}"),
    }
}
pub const ON: &str = "on";
pub const OFF: &str = "off";
pub const GROUPS: [&str; 5] = ["Biome size and climate", "Relief", "Continents, oceans and islands", "Caves", "Not drawn here"];
pub const FIGURE_NAMES: [&str; 7] = ["Flat land", "Typical flat zone", "Typical biome", "Sea", "High land", "Highest peak", "Biomes present"];

pub const GENERATING: &str = "Generating\u{2026}";
pub const STOP: &str = "Stop the run";
pub fn running(elapsed: &str, about: &str) -> String {
    format!("{elapsed} of about {about}.")
}
pub fn measuring(elapsed: &str) -> String {
    format!("{elapsed}. A first run at this detail: its time is kept for the next ones.")
}
pub const STEP_START: &str = "Starting the game";
pub fn step_sketch(step: u32) -> String {
    format!("Sketch, every {step} blocks")
}
pub fn step_last(step: u32) -> String {
    format!("Map, every {step} blocks")
}
pub const STEP_EXTRAS: &str = "Cuts, ores and structures";
pub const SKETCH_READABLE: &str = "The sketch on the map can be read already.";
pub const STRUCTURES_PENDING: &str = "The structures come at the end of the run.";
pub const SECTION_PENDING: &str = "The cuts come at the end of the run.";
pub const COMES_AT_THE_END: &str = "Comes at the end of the run.";
pub const STOPPED: &str = "Stopped. The map is the one from before.";
pub const EXPORTING: &str = "Exporting\u{2026}";
pub fn export_step(view: &str) -> String {
    format!("Pictures: {view}")
}
pub const EXPORTED: &str = "Exported.";
pub const EXPORTED_TO: &str = "Exported to";
pub const OPEN_FOLDER: &str = "Open the folder";
pub const CLOSE_NOTICE: &str = "Close";
pub const OPEN_FAILED: &str = "The folder could not be opened: it may have been moved or deleted.";
pub const EXPORT_FAILED: &str = "The export failed.";
pub fn done(wait: &str) -> String {
    format!("Preview ready in {wait}.")
}
pub const FAILED: &str = "The run failed. Try again, then see last-run.log in the preview folder.";
pub const REFUSED: &str = "Seed refused: it takes letters, digits, spaces and hyphens.";
pub const DONE_MARK: &str = "\u{2713}";
pub const NOW_MARK: &str = "\u{203a}";

pub fn duration(s: u64) -> String {
    if s < 60 {
        format!("{s} s")
    } else if s % 60 == 0 {
        format!("{} min", s / 60)
    } else {
        format!("{} min {} s", s / 60, s % 60)
    }
}

pub const UNREADABLE: &str = "The preview could not be read. Generate it again.";
pub const NO_PREVIEW: &str = "No preview yet. Choose a seed and generate one.";
pub const NO_STRUCTURES: &str = "No structures for this preview. Generate it again.";

pub fn area_probe(blocks: &str, square: &str, cut: bool) -> String {
    format!("{blocks} \u{d7} {blocks} blocks, north up. One square: {square} blocks. Cross: 0,0.{}", if cut { " Ticks: the cut." } else { "" })
}

pub fn probe(x: &str, z: &str, y: &str, biome: &str) -> String {
    format!("x {x}   z {z}   height {y}   {biome}")
}

pub fn structure_probe(x: &str, z: &str, name: &str) -> String {
    format!("x {x}   z {z}   {name}")
}

pub fn num(v: f64) -> String {
    let r = (v.abs() + 0.5).floor() as u64;
    let digits = r.to_string();
    let mut grouped = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    if v < 0.0 && r != 0 { format!("-{grouped}") } else { grouped }
}

pub fn pretty(id: &str) -> String {
    let name = id.rsplit(':').next().unwrap_or("");
    let mut words = String::new();
    let mut gap = false;
    for c in name.chars() {
        if c == '_' || c == '/' {
            gap = true;
        } else {
            if gap {
                words.push(' ');
                gap = false;
            }
            words.push(c);
        }
    }
    if gap {
        words.push(' ');
    }
    let mut chars = words.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

pub const LISTS: [[&str; 2]; 6] = [
    ["Heights", "height"],
    ["Steepness", "ground"],
    ["Biomes", "biome"],
    ["Vegetation", "cover"],
    ["Temperatures", "climate"],
    ["Structures", "structure"],
];
pub const COL_SPACING: &str = "one every";
pub const COL_COUNT: &str = "count";
pub const PICK_HINT_MARKS: &str = "Click the rows to draw on the map. None is drawn until then.";
pub const PICK_NONE: &str = "Show all";
pub const PICK_NONE_MARKS: &str = "Draw none";
pub fn picked_many(count: usize) -> String {
    format!("{count} chosen")
}
pub fn picked_share(share: &str) -> String {
    format!(" \u{b7} {share} of the area")
}
pub fn picked_count(count: &str, of: &str) -> String {
    format!(" \u{b7} {count} of {of}")
}
pub const FILTER: &str = "Filter by name\u{2026}";
pub const ABSENT: &str = "Not in this area";
pub const PARTS: [&str; 2] = ["On the surface", "Under the ground"];
pub const LEGEND_TEMPERATURE: [&str; 5] = ["Frozen", "Cold", "Temperate", "Warm", "Scorching"];
pub fn legend(view: usize) -> &'static [&'static str] {
    match view {
        1 => &["Level", "Gentle", "Sloping", "Steep", "Wall", "Water"],
        3 => &["Bare", "Open", "Forest", "Dense", "Water"],
        _ => &[],
    }
}
pub const VIEW_HINTS: [&str; 6] = [
    "",
    "How steep the ground is: the biggest height gap to a neighbour point 16 blocks away. Green is level, red is nearly a wall.",
    "",
    "How green the land is, read from the biome\u{2019}s name: bare rock, sand or snow; open grass; forest; dense jungle, dark forest or swamp. A modded biome with an unusual name counts as open.",
    "",
    "",
];
pub const CHANGE: &str = "change";
pub const SAME: &str = "=";
pub const CLOSE: &str = "\u{2248}";
pub const POINTS: &str = " pt";
pub fn count_of(count: usize, total: usize) -> String {
    format!("{count} of {total}")
}
pub fn altitude(v: f64) -> String {
    format!("height {v}")
}
pub const HISTORY_FEW: &str = "Generate again with this seed, over this area, at this detail, and each figure gets a line from run to run.";
pub fn history_hint(n: usize) -> String {
    format!("The {n} runs of this seed over this area, at this detail, oldest left. Point at one to see what it changed.")
}
pub fn history_run(at: usize, of: usize, what: &str) -> String {
    format!("Run {at} of {of}: {what}.")
}
pub const HISTORY_FIRST: &str = "the first one kept";
pub const HISTORY_SAME: &str = "same settings";
pub fn history_moved(name: &str, from: f64, to: f64) -> String {
    format!("{name} {from} \u{2192} {to}")
}
pub fn history_many(count: usize) -> String {
    format!("{count} settings changed")
}

pub const NO_SECTION: &str = "No section for this preview. Generate it again.";
pub const NEXT_CUT: &str = "Another cut";

pub fn cut_rest(at: usize, of: usize, z: &str, from: &str, to: &str) -> String {
    format!("Cut {at} of {of}, west to east at z {z}, x {from} to {to}. True scale. Wheel: closer.")
}

pub fn nav_note(times: &str) -> String {
    format!("The whole cut, heights \u{d7} {times}. Click or drag the frame to look along it.")
}

pub fn cut_probe(x: &str, y: f64, depth: &str, what: &str, biome: &str) -> String {
    format!("x {x}   height {y}   {depth}   {what}   {biome}")
}

pub fn cut_depth(depth: f64) -> String {
    if depth > 0.0 { format!("{depth} under the ground") } else { "above the ground".to_string() }
}

pub const CUT_CELLS: [&str; 4] = ["Air", "Rock", "Water", "Lava"];
pub const CUT_EARTH: &str = "Top layers";
pub const ORES: [&str; 8] = ["Coal", "Copper", "Iron", "Gold", "Lapis", "Redstone", "Diamond", "Emerald"];
pub const ORE_LIST: [&str; 2] = ["Ores", "ore"];
pub const ORE_COLUMNS: [&str; 2] = ["low ground", "high ground"];
pub const ORE_PICK_HINT: &str = "Click an ore to see it alone.";

pub fn ore_unplayed(count: usize) -> String {
    format!("{count} ore rules use a placement step this page cannot play: they are left out.")
}

pub fn num_digits(v: f64, digits: usize) -> String {
    let scale = 10f64.powi(digits as i32);
    let r = (v.abs() * scale + 0.5).floor() as u64;
    let unit = scale as u64;
    let whole = (r / unit).to_string();
    let mut out = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if digits > 0 {
        out.push_str(&format!(".{:0width$}", r % unit, width = digits));
    }
    if v < 0.0 && r != 0 { format!("-{out}") } else { out }
}

pub fn times(v: f64) -> String {
    if v < 1.95 { num_digits(v, 1) } else { num((v + 0.5).floor()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_are_written_as_the_page_writes_them() {
        assert_eq!(num_digits(1234.56, 1), "1,234.6");
        assert_eq!(num_digits(0.04, 1), "0.0");
        assert_eq!(num_digits(-0.04, 1), "0.0", "no minus sign on a zero");
        assert_eq!(num_digits(-1500.25, 1), "-1,500.3");
        assert_eq!(num_digits(7.0, 0), "7");
        assert_eq!(times(1.3), "1.3");
        assert_eq!(times(1.94), "1.9");
        assert_eq!(times(12.4), "12");
        assert_eq!(times(1.95), "2");
        assert_eq!(nav_note("12"), "The whole cut, heights \u{d7} 12. Click or drag the frame to look along it.");
    }

    #[test]
    fn the_runs_speak_as_the_page_does() {
        assert_eq!(GENERATING, "Generating…");
        assert_eq!(running("20 s", "50 s"), "20 s of about 50 s.");
        assert_eq!(measuring("5 s"), "5 s. A first run at this detail: its time is kept for the next ones.");
        assert_eq!((step_sketch(64).as_str(), step_last(16).as_str()), ("Sketch, every 64 blocks", "Map, every 16 blocks"));
        assert_eq!(STOPPED, "Stopped. The map is the one from before.");
        assert_eq!(done("1 min 5 s"), "Preview ready in 1 min 5 s.");
        assert_eq!(export_step("Biomes"), "Pictures: Biomes");
        assert_eq!((EXPORTED, EXPORTED_TO, OPEN_FOLDER, CLOSE_NOTICE), ("Exported.", "Exported to", "Open the folder", "Close"));
        assert_eq!(REFUSED, "Seed refused: it takes letters, digits, spaces and hyphens.");
        assert_eq!((DONE_MARK, NOW_MARK), ("✓", "›"));
    }

    #[test]
    fn the_cut_speaks_as_the_page_does() {
        assert_eq!(cut_rest(1, 4, "-1,504", "-2,048", "2,048"), "Cut 1 of 4, west to east at z -1,504, x -2,048 to 2,048. True scale. Wheel: closer.");
        assert_eq!(cut_probe("-100", 12.0, &cut_depth(5.0), "Rock", "Plains"), "x -100   height 12   5 under the ground   Rock   Plains");
        assert_eq!(cut_depth(0.0), "above the ground");
        assert_eq!(cut_depth(-3.0), "above the ground");
    }
}

pub const HELP_MARK: &str = "?";

pub const SETTING_HINTS: [(&str, &str); 43] = [
    ("temperature_scale", "How wide the warm and cold zones are. Lower: wider zones, larger biomes. Higher: narrower zones, smaller biomes."),
    ("vegetation_scale", "How wide the dry and wet zones are. Lower: wider zones, larger biomes. Higher: narrower zones, smaller biomes."),
    ("temperature_multiplier", "How far the climate swings between hot and cold. Lower: fewer deserts and frozen lands. Higher: more of both."),
    ("vegetation_multiplier", "How far the land swings between dry and wet. Lower: fewer very dry and very wet biomes. Higher: more of both."),
    ("temperature_offset", "Shifts the whole world's climate. Lower: a colder world, more snowy biomes. Higher: a warmer world, more hot biomes."),
    ("vegetation_offset", "Shifts the whole world's humidity. Lower: a drier world. Higher: a wetter world, with more forests and jungles."),
    ("vertical_scale", "Stretches the land above sea level. Lower: flatter relief. Higher: taller relief; doubling it doubles every height above the sea."),
    ("elevation_boost", "Adds to the vertical scale on mountains and plateaus only. Lower: they rise like the lowlands. Higher: they rise faster than the lowlands."),
    ("flat_terrain_skew", "Where plateaus give way to flat ground. Lower: more plateaus. Higher: more flat land."),
    ("erosion_scale", "How wide the mountain ranges are. Lower: thicker ranges, wider land between them. Higher: thinner ranges, closer together."),
    ("ridge_scale", "How wide rivers and the ground along them are. Lower: wider rivers, broader valleys. Higher: narrower rivers, closer together."),
    ("rolling_hills", "On: some plains get very smooth, rolling hills."),
    ("jungle_pillars", "On: some jungles get huge pillars, up to a hundred blocks tall."),
    ("ultrasmooth", "On: much smoother ground with no staircase steps, but deep oceans and windswept biomes come out broken."),
    ("alternate_erosion_scaling", "Experimental: another way for Tectonic to apply the erosion scale, which shapes mountain ranges."),
    ("min_y", "The lowest height of the world, in steps of 16 blocks. Lower: a deeper world, more room under the ground. Higher: a shallower one."),
    ("max_y", "The highest height of the world, in steps of 16 blocks. Lower: less room for mountains. Higher: room for taller mountains."),
    ("continents_scale", "How large continents are. Lower: larger continents, larger oceans between them. Higher: smaller ones, closer together."),
    ("ocean_offset", "Lower: more ocean. Higher: more land. Above \u{2212}0.45 there is no deep ocean, so no islands."),
    ("alternate_continents_scaling", "Experimental: another way for Tectonic to apply the continent scale."),
    ("ocean_depth", "The height of the ocean floor; 0 is sea level, \u{2212}0.5 is 64 blocks under it. Lower: deeper oceans. Higher: shallower ones."),
    ("deep_ocean_depth", "The height of the deep ocean floor; 0 is sea level, \u{2212}0.5 is 64 blocks under it. Lower: deeper deep oceans. Higher: shallower ones."),
    ("enabled", "On: Tectonic raises islands out of the deep ocean, and nowhere else."),
    ("noise_scale", "How large islands are. Lower: larger islands, further apart. Higher: smaller islands, closer together."),
    ("noise_multiplier", "How strongly the island land swings up and down. Lower: fewer, lower islands. Higher: more of the deep ocean rises into islands."),
    ("noise_offset", "Raises the island land everywhere in the deep ocean. Lower: fewer islands. Higher: more islands."),
    ("cheese_enabled", "On: the large, open caves, with wide halls and pillars of stone."),
    ("cheese_additive", "How much rock fills the cheese caves. Lower: bigger cheese caves. Higher: smaller ones."),
    ("spaghetti_enabled", "On: the long, winding tunnels of middle width."),
    ("noodle_enabled", "On: the narrow, cramped tunnels."),
    ("noodle_additive", "How much rock fills the noodle caves. Lower: bigger noodle caves. Higher: smaller ones."),
    ("depth_cutoff_start", "How far under the ground caves stop; 0.1 is about 12 blocks, 0.5 about 64. Lower: caves nearer the surface. Higher: a thicker roof."),
    ("depth_cutoff_size", "Over how many blocks caves fade out under that roof; 0.1 is about 12 blocks. Lower: a sharper cut. Higher: a slower close."),
    ("lava_tunnels", "On: rare, deep tunnels of lava near the bottom of the world."),
    ("underground_rivers", "On: rivers that reach a mountain range go on under it, so a boat can follow them."),
    ("carvers_enabled", "On: the old caves and ravines, carved once the ground is made. The section does not show them."),
    ("ore_fix", "On: ores are placed at better heights when the bottom of the world is lowered."),
    ("mod_enabled", "Off: the world is made without Tectonic, to compare against."),
    ("snow_start_offset", "Moves the height where snow starts in cold biomes such as taigas. Lower: snow starts lower down. Higher: snow starts higher up."),
    ("monument_offset", "Moves ocean monuments down to sit on deeper ocean floors. Lower: deeper monuments. Higher: monuments nearer the surface."),
    ("river_ice", "On: underground rivers under snowy biomes are covered with ice."),
    ("river_lanterns", "On: lanterns hang, rarely, over underground rivers."),
    ("remove_frozen_ocean_ice", "On: frozen oceans lose their ice, so they are as easy to sail as deep frozen oceans."),
];

pub fn setting_hint(key: &str) -> &'static str {
    SETTING_HINTS.iter().find(|(k, _)| *k == key).map_or("", |(_, h)| *h)
}

pub const BAR_TITLE: &str = "Outpost Tools";
pub const MODES: [&str; 2] = ["Home", "World preview"];
pub const TOOL_NAMES: [&str; 2] = ["Home", "Preview"];
pub const MORE: &str = "More";
pub const MORE_TITLE: &str = "More views";
pub const SETTINGS_PANEL: &str = "Settings panel";
pub const ACCOUNT_MENU: &str = "Accounts";
pub const ADD_ACCOUNT: &str = "Add an account";
pub const IN_USE: &str = "in use";
pub fn sign_out(name: &str) -> String {
    format!("Sign out of {name}")
}
pub const FIGURES_PANEL: &str = "Figures panel";
pub const RESIZE_PANEL: &str = "Drag to resize, double-click to reset";
pub const PREVIEW_STATE: [&str; 3] = ["computing", "ready", "failed"];
pub fn mode_with(name: &str, marker: &str) -> String {
    format!("{name} \u{b7} {marker}")
}
pub fn title_with(marker: &str) -> String {
    format!("{BAR_TITLE} \u{b7} preview {marker}")
}
pub const MINIMIZE: &str = "Minimise";
pub const MAXIMIZE: &str = "Maximise";
pub const RESTORE: &str = "Restore";
pub const CLOSE_WINDOW: &str = "Close";
pub const NEEDS_FULL: &str = "Needs the 16-block detail: generate the map again at 16 blocks.";
pub const HOME_LATER: &str = "Home belongs to the launcher, not to this window.";

pub const SPAN_COARSE: &str = "Past 32,768 blocks, a point every 32 blocks at the finest.";
pub const DETAIL_HINT: &str = "Blocks between two points of the map. A coarser map comes sooner, without the flat land, the structures and the section.";
pub const EXPORT_HINT: &str = "Keeps the settings, the figures, and a picture of each view, flat and in 3D as it is looked at now, in a folder.";
pub const EXPORT_DATA: &str = "Settings and figures";
pub fn was(v: &str) -> String {
    format!("before: {v}")
}
pub fn pick_remove(name: &str) -> String {
    format!("Remove {name}")
}
pub const COL_SPACING_HINT: &str = "About how far apart two of them are: the side of the square each has to itself on this area.";
pub const PROFILE_PACK_HINT: &str = "Put everything back to the pack\u{2019}s values";
pub const PART_HINT: &str = "Click to draw this whole part; again to draw none.";
pub const ABSENT_HINT: &str = "Biomes the generator can place at the surface, that this area does not hold.";
pub const NEXT_CUT_HINT: &str = "The cuts are the lines of this map that cross the most different ground: a height, some sea, some level land.";
pub fn ore_columns_hint(plays: &str) -> String {
    format!("Blocks of ore per chunk within 64 blocks under the ground: where the ground is under height 80, and from 80 up. Counted over {plays} chunks played along this cut.")
}
pub fn ore_from(rules: &str) -> String {
    format!("From: {rules}")
}
pub const FIGURE_DEFS: [&str; 7] = [
    "Share of the land. Flat: the ground moves by 2 blocks at most to the neighbour points, 16 blocks away. A lone flat point does not count.",
    "Width of the flat zone a flat point taken at random falls in. A river does not cut a zone.",
    "Width of the biome zone a point taken at random on land falls in.",
    "Share of the whole area below sea level, rivers and lakes included.",
    "Share of the land higher than 150.",
    "",
    "Surface biomes met in this area, of all those the generator can place. The others are named at the end of the list of biomes.",
];
pub const APPLY: &str = "Apply";
pub const APPLY_HINT: &str = "Write these values into the Tectonic config of each place ticked above";
pub const APPLY_NO_PLACE: &str = "Tick a place above first";
pub const APPLY_SAME: &str = "Every place ticked already holds these values";
pub const APPLY_BEHIND: &str = "The launcher\u{2019}s copy of the pack is behind the pack: Apply brings it up to date.";
pub const APPLY_BEHIND_HINT: &str = "Write these values into the launcher\u{2019}s copy of the pack, which is behind the pack";
pub const APPLY_WORKING: &str = "Applying\u{2026}";
pub fn saved_for(places: &str) -> String {
    format!("Saved for {places}.")
}
pub const APPLY_RESTART: &str = "Restart the game to use it.";
pub const APPLY_LAND: &str = "Only land nobody has visited yet will change.";
pub const APPLY_GAME: &str = "The game is running: it takes them at its next start.";
pub const APPLY_SERVER: &str = "The dev server is running: it takes them at its next start.";
pub const APPLY_BOTH: &str = "The game and the dev server are running: they take them at their next start.";
pub const APPLY_PROD_LIMIT: &str = "They hold in the game until the next deploy, unless they are committed to the pack repository.";
pub const APPLY_FAIL_SNAPSHOT: &str = "Written to the pack, but not to the launcher\u{2019}s copy of it: the game keeps the old values.";
pub fn not_saved(place: &str, why: &str) -> String {
    format!("Not saved for {place}: {why}")
}
pub const REFUSED_IN_USE: &str = "the game is using the file. Close the game, then apply again.";
pub const REFUSED_MISSING: &str = "it has no Tectonic config, and Apply does not create one.";
pub const REFUSED_KEY: &str = "its Tectonic config does not look as expected. Nothing was written there.";
pub const REFUSED_READ: &str = "its Tectonic config could not be read.";
pub const REFUSED_WRITE: &str = "its Tectonic config could not be written.";
pub fn and_list(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}
pub const NO_GAME_FOUND: &str = "No installed game was found. Choose the folder of your game, the one that holds the mods folder.";
pub const NOT_A_GAME: &str = "That folder has no mods folder, so it is not a game. Choose the folder that holds the mods folder.";
pub const CHOOSE_FOLDER: &str = "Choose a folder\u{2026}";
pub const CHOOSE_FOLDER_TITLE: &str = "Choose the folder of your game";
pub fn place_to(what: &str) -> String {
    format!("To: {what}")
}
pub fn places_count(n: usize) -> String {
    format!("{n} places")
}
pub const PLACE_CHOOSE_GAME: &str = "To: choose a game";
pub const PLACE_CHOOSE: &str = "To: choose a place";
pub const PLACE_CHOOSE_FOLDER: &str = "To: choose a folder";
pub fn your_game(name: &str) -> String {
    format!("{name}, your game")
}
pub const PRISM: &str = "Prism Launcher";
pub const OFFICIAL_LAUNCHER: &str = "Minecraft Launcher";
pub const CHOSEN_HOW: &str = "Chosen folder";
pub const SERVER_PLACE: &str = "Test server, shared with everyone who joins";
pub const SERVER_SHORT: &str = "Test server";
pub const SERVER_HOW: &str = "Dedicated server";
pub const SOURCE_PLACE: &str = "Pack source folder, for its next version";
pub const SOURCE_SHORT: &str = "Pack source folder";
pub const SOURCE_HOW: &str = "Repository";
