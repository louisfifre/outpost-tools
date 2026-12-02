use std::borrow::Cow;
use std::collections::BTreeSet;

use mere_draw::Cmd;
use mere_math::{Color, Vec2};

use crate::bands::{HEIGHT_STEPS, SEA_DEPTHS};
use crate::ground;
use crate::colour::{SEA_VEIL, climate, height_colour, temperature_colour};
use crate::map::Look;
use crate::world::World;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum View {
    Height,
    Slope,
    Biomes,
    Vegetation,
    Temperature,
    Structures,
}

pub const MAP_VIEWS: usize = 6;
pub const SECTION: usize = MAP_VIEWS;

impl View {
    pub const ALL: [View; MAP_VIEWS] =
        [View::Height, View::Slope, View::Biomes, View::Vegetation, View::Temperature, View::Structures];

    pub fn from_index(i: usize) -> Option<View> {
        View::ALL.get(i).copied()
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn key(self) -> &'static str {
        ["height", "slope", "biomes", "vegetation", "temperature", "structures"][self as usize]
    }

    pub fn from_key(key: &str) -> Option<View> {
        View::ALL.into_iter().find(|v| v.key() == key)
    }

    pub fn needs_full(self) -> bool {
        self == View::Slope
    }
}

pub fn needs_full(i: usize) -> bool {
    i == SECTION || View::from_index(i).is_some_and(|v| v.needs_full() || v == View::Structures)
}

pub fn comes_at_the_end(i: usize) -> bool {
    i == SECTION || i == View::Structures.index()
}

fn clamp(v: f64, low: f64, high: f64) -> f64 {
    low.max(high.min(v))
}

pub fn rows(world: &World, view: View) -> Option<(Vec<u16>, Vec<String>)> {
    let ids = row_ids(world, view)?;
    let at = match view {
        View::Biomes => world.biome_at.clone(),
        View::Height => world.heights.iter().map(|&y| height_row(y, world.sea_level)).collect(),
        View::Temperature => {
            let band: Vec<u16> = world.biomes.iter().map(temperature_row).collect();
            world.biome_at.iter().map(|&b| band[b as usize]).collect()
        }
        View::Slope | View::Vegetation => ground::rows(world, view)?,
        View::Structures => return None,
    };
    Some((at, ids))
}

pub fn row_at(world: &World, view: View, i: usize) -> Option<(u16, Vec<String>)> {
    let ids = row_ids(world, view)?;
    let at = match view {
        View::Biomes => world.biome_at[i],
        View::Height => height_row(world.heights[i], world.sea_level),
        View::Temperature => temperature_row(&world.biomes[world.biome_at[i] as usize]),
        View::Slope | View::Vegetation => ground::row_at(world, view, i)?,
        View::Structures => return None,
    };
    Some((at, ids))
}

fn row_ids(world: &World, view: View) -> Option<Vec<String>> {
    Some(match view {
        View::Biomes => world.biomes.iter().map(|b| b.id.clone()).collect(),
        View::Height => ids(SEA_DEPTHS.len() + 1 + HEIGHT_STEPS.len() + 1),
        View::Temperature => ids(5),
        View::Slope | View::Vegetation => ids(ground::colours(view).len()),
        View::Structures => return None,
    })
}

fn height_row(y: i16, sea: f64) -> u16 {
    let y = y as f64;
    let mut band = 0;
    if y >= sea {
        while band < HEIGHT_STEPS.len() && y >= HEIGHT_STEPS[band] {
            band += 1;
        }
        (SEA_DEPTHS.len() + 1 + band) as u16
    } else {
        while band < SEA_DEPTHS.len() && sea - y > SEA_DEPTHS[band] {
            band += 1;
        }
        (SEA_DEPTHS.len() - band) as u16
    }
}

fn temperature_row(b: &crate::world::Biome) -> u16 {
    (clamp((climate(b) + 0.7) / 2.7, 0.0, 1.0) * 4.0 + 0.5).floor() as u16
}

fn ids(n: usize) -> Vec<String> {
    (0..n).map(|i| i.to_string()).collect()
}

pub fn paint(world: &World, view: View, dark: bool, chosen: &BTreeSet<String>) -> Vec<u8> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
    paint_in(world, view, dark, chosen, threads)
}

fn paint_in(world: &World, view: View, dark: bool, chosen: &BTreeSet<String>, threads: usize) -> Vec<u8> {
    let n = world.samples;
    let total = n * n;
    let marks = view == View::Structures;
    let list: Option<(Cow<[u16]>, Vec<String>)> = match view {
        View::Structures => None,
        View::Biomes => row_ids(world, view).map(|ids| (Cow::Borrowed(world.biome_at.as_slice()), ids)),
        _ => rows(world, view).map(|(at, ids)| (Cow::Owned(at), ids)),
    };
    let lit: Vec<bool> = list.as_ref().map_or(Vec::new(), |(_, ids)| ids.iter().map(|id| chosen.contains(id)).collect());
    let row_at = list.as_ref().map(|(at, _)| at.as_ref());
    let ground_colours = ground::colours(view);
    let point = Point { world, view, dark, marks, choosing: lit.contains(&true), lit: &lit, row_at, ground_colours: &ground_colours };

    let mut px = vec![0u8; total * 4];
    if n == 0 {
        return px;
    }
    let band_rows = n.div_ceil(threads.max(1));
    std::thread::scope(|scope| {
        for (b, band) in px.chunks_mut(band_rows * n * 4).enumerate() {
            let point = &point;
            scope.spawn(move || {
                let first = b * band_rows * n;
                for (k, out) in band.chunks_exact_mut(4).enumerate() {
                    out.copy_from_slice(&point.paint(first + k));
                }
            });
        }
    });
    px
}

struct Point<'a> {
    world: &'a World,
    view: View,
    dark: bool,
    marks: bool,
    choosing: bool,
    lit: &'a [bool],
    row_at: Option<&'a [u16]>,
    ground_colours: &'a [[u8; 3]],
}

impl Point<'_> {
    fn paint(&self, i: usize) -> [u8; 4] {
        let Point { world, view, dark, marks, choosing, lit, row_at, ground_colours } = *self;
        let n = world.samples;
        let total = n * n;
        let h = &world.heights;
        let sea = world.sea_level;
        let at = &world.biome_at;
        let step_back: [f64; 2] = if dark { [16.0, 40.0] } else { [200.0, 226.0] };
        let faded_line = if dark { 1.3 } else { 0.92 };
        let biome = at[i] as usize;
        let y = h[i] as f64;
        let x = i % n;
        let water = y < sea;
        let mut slope = 0.0;
        if !water || view == View::Height {
            let west = if x > 0 { h[i - 1] as f64 } else { y };
            let east = if x < n - 1 { h[i + 1] as f64 } else { y };
            let north = if i >= n { h[i - n] as f64 } else { y };
            let south = if i < total - n { h[i + n] as f64 } else { y };
            slope = (east - west) + (south - north);
        }
        let right = if x < n - 1 { i + 1 } else { i };
        let below = if i < total - n { i + n } else { i };
        let border = (at[right] != at[i] && !(water && (h[right] as f64) < sea)) || (at[below] != at[i] && !(water && (h[below] as f64) < sea));
        let mut shade = 1.0;
        let c: [f64; 3];
        if choosing && !lit[row_at.expect("a view with rows")[i] as usize] {
            let g = step_back[if water { 0 } else { 1 }];
            c = [g, g, g];
            shade = clamp(1.0 + slope * 0.004, 0.9, 1.1);
            if border && view == View::Biomes {
                shade *= faded_line;
            }
        } else if marks {
            let g = step_back[if water { 0 } else { 1 }];
            c = [g, g, g];
            shade = if water { 1.0 } else { clamp(1.0 + slope * 0.008, 0.82, 1.18) };
        } else if view == View::Height {
            c = as_f64(height_colour(y, sea));
            shade = clamp(1.0 + slope * 0.012, 0.75, 1.25);
        } else if view == View::Temperature {
            let t = as_f64(temperature_colour(climate(&world.biomes[biome])));
            c = if water { [0, 1, 2].map(|k| (t[k] + SEA_VEIL[k] as f64) / 2.0) } else { t };
            shade = clamp(1.0 + slope * 0.006, 0.85, 1.15);
        } else if matches!(view, View::Slope | View::Vegetation) {
            c = as_f64(ground_colours[row_at.expect("a view with rows")[i] as usize]);
            if view == View::Vegetation && !water {
                shade = clamp(1.0 + slope * 0.006, 0.85, 1.15);
            }
        } else {
            c = as_f64(world.colours[biome]);
            shade = clamp(1.0 + slope * 0.006, 0.85, 1.15);
            if border {
                shade *= if c[0] + c[1] + c[2] > 420.0 { 0.75 } else { 0.5 };
            }
        }
        let byte = |k: usize| (c[k] * shade).round_ties_even().clamp(0.0, 255.0) as u8;
        [byte(0), byte(1), byte(2), 255]
    }
}

fn as_f64(c: [u8; 3]) -> [f64; 3] {
    c.map(|v| v as f64)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::world::Biome;

    pub(crate) fn world(n: usize) -> World {
        let ids = ["minecraft:ocean", "minecraft:plains", "minecraft:desert", "minecraft:jungle", "minecraft:birch_forest", "minecraft:river", "minecraft:snowy_peaks"];
        let temperatures = [0.5, 0.8, 2.0, 0.95, 0.6, 0.5, -0.7];
        let total = n * n;
        let noise = |i: usize| ((i as u64).wrapping_mul(2654435761) >> 7) % 97;
        let heights: Vec<i16> = (0..total)
            .map(|i| {
                let (x, z) = ((i % n) as i64, (i / n) as i64);
                (x * 5 + z * 3 + noise(i) as i64 / 8 - 40 + if (x / 4) % 3 == 0 { 60 } else { 0 }) as i16
            })
            .collect();
        World {
            seed: String::new(),
            samples: n,
            step: 16.0,
            origin_x: 0.0,
            origin_z: 0.0,
            sea_level: 63.0,
            biome_at: (0..total).map(|i| (noise(i * 3 + 1) % ids.len() as u64) as u16).collect(),
            flat_at: (0..total).map(|i| (noise(i + 5) % 2) as u8).collect(),
            heights,
            biomes: ids.iter().zip(temperatures).map(|(id, t)| Biome { id: id.to_string(), temperature: t }).collect(),
            colours: (0..ids.len()).map(|k| [(30 * k) as u8, (200 - 20 * k) as u8, (90 + 15 * k) as u8]).collect(),
            structures: None,
            section: None,
            biome_total: None,
            absent: Vec::new(),
            measured: Default::default(),
            made: None,
        }
    }

    #[test]
    fn the_picture_is_the_same_bytes_on_any_number_of_threads() {
        let w = world(37);
        let none = BTreeSet::new();
        for view in View::ALL {
            let some: BTreeSet<String> = rows(&w, view).map_or(BTreeSet::new(), |(at, ids)| [ids[at[0] as usize].clone()].into());
            for dark in [false, true] {
                for chosen in [&none, &some] {
                    let one = paint_in(&w, view, dark, chosen, 1);
                    assert_eq!(one.len(), 37 * 37 * 4);
                    for threads in [2, 3, 4, 8, 64] {
                        assert!(paint_in(&w, view, dark, chosen, threads) == one, "{view:?} dark {dark} chosen {chosen:?} on {threads} threads");
                    }
                }
            }
        }
    }

    #[test]
    fn row_at_gives_what_rows_gives_at_every_point_of_every_view() {
        let w = world(24);
        for view in View::ALL {
            let Some((at, ids)) = rows(&w, view) else {
                assert_eq!(view, View::Structures);
                assert!(row_at(&w, view, 0).is_none());
                continue;
            };
            let met: BTreeSet<u16> = at.iter().copied().collect();
            assert!(met.len() > 1, "{view:?}: the world meets one row only, the test would prove little");
            for i in 0..at.len() {
                assert_eq!(row_at(&w, view, i), Some((at[i], ids.clone())), "{view:?} at point {i}");
            }
        }
    }
}

pub fn marks(world: &World, chosen: &BTreeSet<String>, look: Look, side: f32) -> Vec<Cmd> {
    let Some(s) = &world.structures else { return Vec::new() };
    let k = look.k as f64;
    let radius = (3.5 * k.powf(0.2)) as f32;
    let width = k.powf(0.2) as f32;
    let span = world.span();
    let mut out = Vec::new();
    for &kind in &s.order {
        if !chosen.contains(&s.ids[kind]) {
            continue;
        }
        let [r, g, b] = s.colours[kind];
        let fill = Color::rgb8(r, g, b);
        let centre = |&(x, z): &(f64, f64)| {
            Vec2::new(
                (look.x as f64 * side as f64 + (x - world.origin_x) / span * side as f64 * k) as f32,
                (look.y as f64 * side as f64 + (z - world.origin_z) / span * side as f64 * k) as f32,
            )
        };
        for p in &s.by_kind[kind] {
            out.push(Cmd::Disc { center: centre(p), radius, color: fill });
        }
        for p in &s.by_kind[kind] {
            out.push(Cmd::Ring { center: centre(p), radius, width, color: Color::hex(0).with_alpha(0.7) });
        }
    }
    out
}
