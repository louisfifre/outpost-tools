use mere_app::Gfx;
use mere_draw::ImageId;
use mere_math::{Color, Rect, Vec3};
use mere_mesh::{Material, MeshId, Orbit, Vertex};

use crate::colour::steep_colour;
use crate::paint::View;
use crate::world::World;

pub const LAND_MESH: MeshId = MeshId(15);
pub const WATER_MESH: MeshId = MeshId(16);
pub const WALL_MESH: MeshId = MeshId(19);
pub const WALL_IMAGE: ImageId = ImageId(20);
pub const WATER_COLOUR: Color = Color::hex(0x2f5c9e);
pub const SIDE_MESH: MeshId = MeshId(23);
pub const SIDE_IMAGE: ImageId = ImageId(24);
pub const SIDE_SHADE: [f32; 4] = [0.8, 0.6, 0.8, 0.6];
const _: () = assert!(SIDE_SHADE[0] == SIDE_SHADE[2] && SIDE_SHADE[1] == SIDE_SHADE[3]);

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum Level {
    Slopes,
    #[default]
    Blocks,
    Fine,
}

pub const COARSE_MOST: usize = 512;
pub const FINE_MOST: usize = 2048;

impl Level {
    pub const ALL: [Level; 3] = [Level::Slopes, Level::Blocks, Level::Fine];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn key(self) -> &'static str {
        ["slopes", "blocks", "fine"][self.index()]
    }

    pub fn from_key(key: &str) -> Option<Level> {
        Level::ALL.into_iter().find(|l| l.key() == key)
    }

    fn most(self) -> usize {
        if self == Level::Fine { FINE_MOST } else { COARSE_MOST }
    }

    fn blocks(self) -> bool {
        self != Level::Slopes
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum WallColour {
    Ground,
    Earth,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Edge {
    Underside,
    Wall(WallColour),
}

pub const EDGE: Edge = Edge::Underside;

pub const WALL_UV: [f32; 2] = [0.5, 0.5];

pub const UNDER_MESH: MeshId = MeshId(21);
pub const UNDER_IMAGE: ImageId = ImageId(22);
pub const UNDER_GAP: f32 = 0.5;
const UNDER_LIGHT: [f32; 3] = [-0.4, -0.8, -0.45];
const UNDER_GREYS: (f32, f32) = (100.0, 200.0);

const MARGIN: f32 = 24.0;

const DIRS: [(isize, isize); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
const OUT: [u32; 6] = [0, 1, 2, 1, 3, 2];
const IN: [u32; 6] = [0, 2, 1, 1, 2, 3];

pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl Mesh {
    fn new() -> Mesh {
        Mesh { vertices: Vec::new(), indices: Vec::new() }
    }

    fn quad(&mut self, corners: [[f32; 3]; 4], uv: [f32; 2], order: [u32; 6]) {
        let first = self.vertices.len() as u32;
        self.vertices.extend(corners.iter().map(|&pos| Vertex { pos, uv }));
        self.indices.extend(order.iter().map(|i| first + i));
    }

    // mere-ui refuses an empty buffer and would keep the mesh drawn before: one empty triangle instead.
    fn never_empty(mut self) -> Mesh {
        if self.indices.is_empty() {
            self.vertices.push(Vertex::default());
            self.indices.extend_from_slice(&[0, 0, 0]);
        }
        self
    }
}

#[derive(Copy, Clone)]
struct Grid {
    samples: usize,
    skip: usize,
    m: usize,
    cell: f32,
    half: f32,
}

fn grid(world: &World, level: Level) -> Grid {
    let n = world.samples;
    let skip = n.div_ceil(level.most());
    let m = (n - 1) / skip + 1;
    let cell = (skip as f64 * world.step) as f32;
    let cells = if level.blocks() { m } else { m - 1 };
    Grid { samples: n, skip, m, cell, half: cells as f32 * cell / 2.0 }
}

impl Grid {
    fn height(&self, world: &World, col: usize, row: usize) -> f32 {
        world.heights[row * self.skip * self.samples + col * self.skip] as f32
    }

    fn at(&self, i: usize) -> f32 {
        i as f32 * self.cell - self.half
    }

    fn drape_uv(&self, col: usize, row: usize) -> [f32; 2] {
        let n = self.samples as f32;
        [((col * self.skip) as f32 + 0.5) / n, ((row * self.skip) as f32 + 0.5) / n]
    }

    fn neighbour(&self, col: usize, row: usize, d: usize) -> Option<(usize, usize)> {
        let (dc, dr) = DIRS[d];
        let (c, r) = (col as isize + dc, row as isize + dr);
        (c >= 0 && r >= 0 && (c as usize) < self.m && (r as usize) < self.m).then_some((c as usize, r as usize))
    }

    fn footprint(&self, col: usize, row: usize) -> [f32; 4] {
        [self.at(col), self.at(row), self.at(col + 1), self.at(row + 1)]
    }

    fn square(&self, col: usize, row: usize, y: f32) -> [[f32; 3]; 4] {
        let [x0, z0, x1, z1] = self.footprint(col, row);
        [[x0, y, z0], [x1, y, z0], [x0, y, z1], [x1, y, z1]]
    }

    fn face(&self, col: usize, row: usize, d: usize, top: f32, low: f32) -> [[f32; 3]; 4] {
        let [x0, z0, x1, z1] = self.footprint(col, row);
        let (a, b) = match d {
            0 => ([x0, z0], [x1, z0]),
            1 => ([x1, z0], [x1, z1]),
            2 => ([x1, z1], [x0, z1]),
            _ => ([x0, z1], [x0, z0]),
        };
        [[a[0], top, a[1]], [b[0], top, b[1]], [a[0], low, a[1]], [b[0], low, b[1]]]
    }

    fn point(&self, world: &World, col: usize, row: usize) -> Vertex {
        Vertex { pos: [self.at(col), self.height(world, col, row), self.at(row)], uv: self.drape_uv(col, row) }
    }
}

fn sea(world: &World) -> f32 {
    world.sea_level as f32 - 0.5
}

pub fn base(world: &World) -> f32 {
    let (lowest, _) = world.height_range();
    (lowest as f32).min(sea(world)) - world.step as f32
}

pub fn land(world: &World, level: Level) -> Mesh {
    let g = grid(world, level);
    let m = g.m;
    let mut mesh = Mesh::new();
    if level.blocks() {
        mesh.vertices.reserve(4 * m * m);
        mesh.indices.reserve(6 * m * m);
        for row in 0..m {
            for col in 0..m {
                mesh.quad(g.square(col, row, g.height(world, col, row)), g.drape_uv(col, row), IN);
            }
        }
    } else {
        mesh.vertices.reserve(m * m);
        for row in 0..m {
            for col in 0..m {
                mesh.vertices.push(g.point(world, col, row));
            }
        }
        mesh.indices.reserve((m - 1) * (m - 1) * 6);
        for row in 0..m - 1 {
            for col in 0..m - 1 {
                let a = (row * m + col) as u32;
                let (b, c, d) = (a + 1, a + m as u32, a + m as u32 + 1);
                mesh.indices.extend_from_slice(&[a, c, b, b, c, d]);
            }
        }
    }
    mesh
}

fn side_uv(m: usize, col: usize, row: usize, d: usize) -> [f32; 2] {
    [(((d % 2) * m + col) as f32 + 0.5) / (2 * m) as f32, (row as f32 + 0.5) / m as f32]
}

pub fn sides(world: &World, level: Level) -> Mesh {
    let g = grid(world, level);
    let mut mesh = Mesh::new();
    if level.blocks() {
        for row in 0..g.m {
            for col in 0..g.m {
                let top = g.height(world, col, row);
                for d in 0..4 {
                    let Some((c, r)) = g.neighbour(col, row, d) else { continue };
                    let low = g.height(world, c, r);
                    if low < top {
                        mesh.quad(g.face(col, row, d, top, low), side_uv(g.m, col, row, d), OUT);
                    }
                }
            }
        }
    }
    mesh.never_empty()
}

pub fn side_image(world: &World, level: Level, drape: &[u8]) -> (u32, u32, Vec<u8>) {
    let g = grid(world, level);
    let (m, w) = (g.m, 2 * g.m);
    let mut rgba = vec![0u8; w * m * 4];
    for (half, shade) in SIDE_SHADE[..2].iter().enumerate() {
        let shaded: [u8; 256] = std::array::from_fn(|c| (c as f32 * shade).round() as u8);
        for row in 0..m {
            for col in 0..m {
                let from = (row * g.skip * g.samples + col * g.skip) * 4;
                let to = (row * w + half * m + col) * 4;
                for k in 0..3 {
                    rgba[to + k] = shaded[drape[from + k] as usize];
                }
                rgba[to + 3] = 255;
            }
        }
    }
    (w as u32, m as u32, rgba)
}

pub fn upload_sides(gfx: &mut dyn Gfx, world: &World, level: Level, drape: &[u8]) {
    if level.blocks() {
        let (w, h, rgba) = side_image(world, level, drape);
        gfx.upload_image(SIDE_IMAGE, w, h, &rgba);
    }
}

pub fn water(world: &World, level: Level) -> Mesh {
    let g = grid(world, level);
    let y = sea(world);
    let mesh = if level.blocks() { water_over_blocks(world, &g, y) } else { water_over_slopes(world, &g, y) };
    mesh.never_empty()
}

fn water_over_blocks(world: &World, g: &Grid, y: f32) -> Mesh {
    let m = g.m;
    let corners = m + 1;
    let mut vertex_of = vec![u32::MAX; corners * corners];
    let mut mesh = Mesh::new();
    for row in 0..m {
        for col in 0..m {
            if g.height(world, col, row) < y {
                let a = row * corners + col;
                let corner = [a, a + 1, a + corners, a + corners + 1].map(|i| {
                    if vertex_of[i] == u32::MAX {
                        vertex_of[i] = mesh.vertices.len() as u32;
                        mesh.vertices.push(Vertex { pos: [g.at(i % corners), y, g.at(i / corners)], uv: [0.0, 0.0] });
                    }
                    vertex_of[i]
                });
                mesh.indices.extend(IN.iter().map(|&k| corner[k as usize]));
            }
        }
    }
    mesh
}

fn water_over_slopes(world: &World, g: &Grid, y: f32) -> Mesh {
    let m = g.m;
    let ground: Vec<[f32; 3]> = (0..m * m).map(|i| g.point(world, i % m, i / m).pos).collect();
    let at = |p: [f32; 3]| Vertex { pos: [p[0], y, p[2]], uv: [0.0, 0.0] };
    let mut mesh = Mesh { vertices: ground.iter().map(|&p| at(p)).collect(), indices: Vec::new() };
    let cross = |i: usize, j: usize| {
        let (p, q) = if i < j { (ground[i], ground[j]) } else { (ground[j], ground[i]) };
        let t = (y - p[1]) / (q[1] - p[1]);
        [p[0] + (q[0] - p[0]) * t, y, p[2] + (q[2] - p[2]) * t]
    };
    for row in 0..m - 1 {
        for col in 0..m - 1 {
            let a = row * m + col;
            let (b, c, d) = (a + 1, a + m, a + m + 1);
            for tri in [[a, c, b], [b, c, d]] {
                let under = tri.map(|i| ground[i][1] < y);
                if under.iter().all(|&u| u) {
                    mesh.indices.extend(tri.map(|i| i as u32));
                } else if under.iter().any(|&u| u) {
                    let mut part = Vec::with_capacity(4);
                    for k in 0..3 {
                        let (i, j) = (tri[k], tri[(k + 1) % 3]);
                        if under[k] {
                            part.push(ground[i]);
                        }
                        if under[k] != under[(k + 1) % 3] {
                            part.push(cross(i, j));
                        }
                    }
                    let first = mesh.vertices.len() as u32;
                    mesh.vertices.extend(part.iter().map(|&p| at(p)));
                    for k in 1..part.len() as u32 - 1 {
                        mesh.indices.extend_from_slice(&[first, first + k, first + k + 1]);
                    }
                }
            }
        }
    }
    mesh
}

struct Lattice {
    k: usize,
    y: Vec<f32>,
}

fn lattice(world: &World, level: Level) -> Lattice {
    let g = grid(world, level);
    let m = g.m;
    if !level.blocks() {
        return Lattice { k: m, y: (0..m * m).map(|i| g.height(world, i % m, i / m)).collect() };
    }
    let k = m + 1;
    let mut y = vec![f32::MAX; k * k];
    for row in 0..m {
        for col in 0..m {
            let h = g.height(world, col, row);
            for i in [row * k + col, row * k + col + 1, (row + 1) * k + col, (row + 1) * k + col + 1] {
                y[i] = y[i].min(h);
            }
        }
    }
    Lattice { k, y }
}

fn border(k: usize) -> [Vec<(usize, usize)>; 4] {
    [(0..k).map(|c| (c, 0)).collect(), (0..k).map(|r| (k - 1, r)).collect(), (0..k).rev().map(|c| (c, k - 1)).collect(), (0..k).rev().map(|r| (0, r)).collect()]
}

fn border_tops(world: &World, g: &Grid, level: Level, a: (usize, usize), b: (usize, usize)) -> (f32, f32) {
    if level.blocks() {
        let top = g.height(world, a.0.min(b.0).min(g.m - 1), a.1.min(b.1).min(g.m - 1));
        (top, top)
    } else {
        (g.height(world, a.0, a.1), g.height(world, b.0, b.1))
    }
}

pub fn walls(world: &World, level: Level) -> Mesh {
    let g = grid(world, level);
    let (y, base) = (sea(world), base(world));
    let mut mesh = Mesh::new();
    let mut stretch = |a: [f32; 3], b: [f32; 3]| {
        let first = mesh.vertices.len() as u32;
        for p in [a, b] {
            mesh.vertices.push(Vertex { pos: p, uv: WALL_UV });
            mesh.vertices.push(Vertex { pos: [p[0], base, p[2]], uv: WALL_UV });
        }
        mesh.indices.extend_from_slice(&[first, first + 2, first + 1, first + 2, first + 3, first + 1]);
    };
    for edge in border(lattice_side(&g, level)) {
        for pair in edge.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (ta, tb) = border_tops(world, &g, level, a, b);
            let (pa, pb) = ([g.at(a.0), ta.max(y), g.at(a.1)], [g.at(b.0), tb.max(y), g.at(b.1)]);
            if (ta < y) != (tb < y) {
                let t = (y - ta) / (tb - ta);
                let shore = [pa[0] + (pb[0] - pa[0]) * t, y, pa[2] + (pb[2] - pa[2]) * t];
                stretch(pa, shore);
                stretch(shore, pb);
            } else {
                stretch(pa, pb);
            }
        }
    }
    mesh
}

fn lattice_side(g: &Grid, level: Level) -> usize {
    if level.blocks() { g.m + 1 } else { g.m }
}

pub fn wall_rgba(choice: WallColour, ground: Color) -> [u8; 4] {
    let byte = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
    match choice {
        WallColour::Ground => [byte(ground.r), byte(ground.g), byte(ground.b), 255],
        WallColour::Earth => {
            let [r, g, b] = steep_colour();
            [r, g, b, 255]
        }
    }
}

pub fn upload_wall(gfx: &mut dyn Gfx, ground: Color) {
    if let Edge::Wall(colour) = EDGE {
        gfx.upload_image(WALL_IMAGE, 1, 1, &wall_rgba(colour, ground));
    }
}

fn under_uv(i: usize, k: usize) -> [f32; 2] {
    [((i % k) as f32 + 0.5) / k as f32, ((i / k) as f32 + 0.5) / k as f32]
}

pub fn underside(world: &World, level: Level) -> Mesh {
    let g = grid(world, level);
    let l = lattice(world, level);
    let k = l.k;
    let at = |i: usize, y: f32| Vertex { pos: [g.at(i % k), y, g.at(i / k)], uv: under_uv(i, k) };
    let mut mesh = Mesh::new();
    mesh.vertices.reserve(k * k + 8 * (k - 1));
    mesh.vertices.extend((0..k * k).map(|i| at(i, l.y[i] - UNDER_GAP)));
    mesh.indices.reserve((k - 1) * (k - 1) * 6 + 4 * (k - 1) * 6);
    for row in 0..k - 1 {
        for col in 0..k - 1 {
            let a = (row * k + col) as u32;
            let (b, c, d) = (a + 1, a + k as u32, a + k as u32 + 1);
            mesh.indices.extend_from_slice(&[a, b, c, b, d, c]);
        }
    }
    for edge in border(k) {
        for pair in edge.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (ta, tb) = border_tops(world, &g, level, a, b);
            let (low_a, low_b) = ((a.1 * k + a.0) as u32, (b.1 * k + b.0) as u32);
            let first = mesh.vertices.len() as u32;
            mesh.vertices.push(at(low_a as usize, ta));
            mesh.vertices.push(at(low_b as usize, tb));
            mesh.indices.extend_from_slice(&[first, first + 1, low_a, first + 1, low_b, low_a]);
        }
    }
    mesh
}

pub fn underside_image(world: &World, level: Level) -> (u32, Vec<u8>) {
    let cell = grid(world, level).cell;
    let l = lattice(world, level);
    let k = l.k;
    let h = |col: usize, row: usize| l.y[row * k + col];
    let len = |v: [f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let light = UNDER_LIGHT.map(|c| c / len(UNDER_LIGHT));
    let mut rgba = Vec::with_capacity(k * k * 4);
    for row in 0..k {
        for col in 0..k {
            let (c0, c1) = (col.saturating_sub(1), (col + 1).min(k - 1));
            let (r0, r1) = (row.saturating_sub(1), (row + 1).min(k - 1));
            let dx = (h(c1, row) - h(c0, row)) / ((c1 - c0) as f32 * cell);
            let dz = (h(col, r1) - h(col, r0)) / ((r1 - r0) as f32 * cell);
            let down = [dx, -1.0, dz];
            let lit = ((down[0] * light[0] + down[1] * light[1] + down[2] * light[2]) / len(down)).max(0.0);
            let grey = (UNDER_GREYS.0 + (UNDER_GREYS.1 - UNDER_GREYS.0) * lit).round() as u8;
            rgba.extend_from_slice(&[grey, grey, grey, 255]);
        }
    }
    (k as u32, rgba)
}

pub fn ground_at(world: &World, level: Level, x: f32, z: f32) -> Option<f32> {
    let g = grid(world, level);
    if !(-g.half..=g.half).contains(&x) || !(-g.half..=g.half).contains(&z) {
        return None;
    }
    let (c, r) = ((x + g.half) / g.cell, (z + g.half) / g.cell);
    if level.blocks() {
        return Some(g.height(world, (c as usize).min(g.m - 1), (r as usize).min(g.m - 1)));
    }
    let last = g.m.saturating_sub(2);
    let (c0, r0) = ((c as usize).min(last), (r as usize).min(last));
    let (c1, r1) = ((c0 + 1).min(g.m - 1), (r0 + 1).min(g.m - 1));
    let (fc, fr) = (c - c0 as f32, r - r0 as f32);
    let h = |col: usize, row: usize| g.height(world, col, row);
    let north = h(c0, r0) + (h(c1, r0) - h(c0, r0)) * fc;
    let south = h(c0, r1) + (h(c1, r1) - h(c0, r1)) * fc;
    Some(north + (south - north) * fr)
}

pub fn orbit(world: &World, camera: Option<Vec3>) -> Orbit {
    let w = world.span() as f32;
    let default = Vec3::new(0.0, 1.1 * w, w);
    let mut orbit = Orbit::new(Vec3::default(), camera.map(|c| c * w).unwrap_or(default));
    orbit.max_distance = 2.0 * default.length();
    orbit.min_distance = world.step as f32 * 40.0;
    orbit
}

pub fn settle(orbit: &mut Orbit, world: &World, level: Level, seconds: f32) -> bool {
    let moving = orbit.step(seconds);
    orbit.keep_above(&|x, z| ground_at(world, level, x, z).map_or(f32::NEG_INFINITY, |g| g + MARGIN));
    moving
}

pub fn upload(gfx: &mut dyn Gfx, world: &World, level: Level) {
    let send = |gfx: &mut dyn Gfx, id: MeshId, mesh: Mesh| gfx.upload_mesh(id, &mesh.vertices, &mesh.indices);
    send(gfx, LAND_MESH, land(world, level));
    send(gfx, SIDE_MESH, sides(world, level));
    send(gfx, WATER_MESH, water(world, level));
    match EDGE {
        Edge::Underside => {
            send(gfx, UNDER_MESH, underside(world, level));
            let (k, rgba) = underside_image(world, level);
            gfx.upload_image(UNDER_IMAGE, k, k, &rgba);
        }
        Edge::Wall(_) => send(gfx, WALL_MESH, walls(world, level)),
    }
}

pub fn water_alpha(view: View) -> f32 {
    if view == View::Height { 0.25 } else { 0.6 }
}

pub fn draw(gfx: &mut dyn Gfx, viewport: Rect, orbit: &Orbit, level: Level, image: ImageId, water_alpha: f32) {
    if viewport.w <= 0.0 || viewport.h <= 0.0 {
        return;
    }
    let view_proj = orbit.view_proj(viewport.w / viewport.h);
    gfx.draw_mesh(viewport, LAND_MESH, &view_proj, Material::Image { image, nearest: true });
    if level.blocks() {
        gfx.draw_mesh(viewport, SIDE_MESH, &view_proj, Material::Image { image: SIDE_IMAGE, nearest: true });
    }
    match EDGE {
        Edge::Underside => gfx.draw_mesh(viewport, UNDER_MESH, &view_proj, Material::Image { image: UNDER_IMAGE, nearest: false }),
        Edge::Wall(_) => gfx.draw_mesh(viewport, WALL_MESH, &view_proj, Material::Image { image: WALL_IMAGE, nearest: true }),
    }
    gfx.draw_mesh(viewport, WATER_MESH, &view_proj, Material::Flat { color: WATER_COLOUR.with_alpha(water_alpha) });
}

#[cfg(test)]
mod tests {
    use super::*;
    use Level::{Blocks, Fine, Slopes};

    fn world(samples: usize) -> World {
        World {
            seed: String::new(),
            samples,
            step: 16.0,
            origin_x: 0.0,
            origin_z: 0.0,
            sea_level: 63.0,
            heights: (0..samples * samples).map(|i| (i % 100) as i16).collect(),
            biome_at: vec![0; samples * samples],
            biomes: Vec::new(),
            colours: Vec::new(),
            flat_at: vec![0; samples * samples],
            structures: None,
            section: None,
            biome_total: None,
            absent: Vec::new(),
            measured: Default::default(),
            made: None,
        }
    }

    fn shore() -> World {
        let mut w = world(16);
        w.heights = (0..16 * 16).map(|i| if i % 16 < 5 { 70 } else { 40 }).collect();
        w
    }

    fn normal(mesh: &Mesh, t: usize) -> [f32; 3] {
        let p = |k: usize| mesh.vertices[mesh.indices[3 * t + k] as usize].pos;
        let (a, b, c) = (p(0), p(1), p(2));
        let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
        [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
    }

    fn facing(mesh: &Mesh, t: usize) -> [i32; 3] {
        let n = normal(mesh, t);
        let axes = n.iter().filter(|c| **c != 0.0).count();
        assert_eq!(axes, 1, "triangle {t} is sloped: {n:?}");
        n.map(|c| c.signum() as i32 * (c != 0.0) as i32)
    }

    fn triangles(mesh: &Mesh) -> std::ops::Range<usize> {
        0..mesh.indices.len() / 3
    }

    fn dir(d: usize) -> [i32; 3] {
        [DIRS[d].0 as i32, 0, DIRS[d].1 as i32]
    }

    fn faces_out(mesh: &Mesh, t: usize) -> bool {
        let n = normal(mesh, t);
        let at = |k: usize| mesh.vertices[mesh.indices[3 * t + k] as usize].pos;
        let middle = [(at(0)[0] + at(1)[0] + at(2)[0]) / 3.0, (at(0)[2] + at(1)[2] + at(2)[2]) / 3.0];
        n[1] == 0.0 && n[0] * middle[0] + n[2] * middle[1] > 0.0
    }

    fn twice_area_up(mesh: &Mesh) -> f32 {
        triangles(mesh).map(|t| normal(mesh, t)[1]).sum()
    }

    fn span_x(mesh: &Mesh) -> (f32, f32) {
        let x = || mesh.vertices.iter().map(|v| v.pos[0]);
        (x().fold(f32::MAX, f32::min), x().fold(f32::MIN, f32::max))
    }

    #[test]
    fn the_levels_have_their_keys_and_the_middle_one_is_where_a_window_starts() {
        for level in Level::ALL {
            assert_eq!(Level::from_key(level.key()), Some(level));
            assert_eq!(Level::ALL[level.index()], level);
        }
        assert_eq!(Level::from_key("smooth"), None);
        assert_eq!(Level::default(), Blocks);
    }

    #[test]
    fn each_column_has_a_flat_top_at_its_height_in_its_colour() {
        let w = world(16);
        for level in [Blocks, Fine] {
            let land = land(&w, level);
            assert_eq!((land.vertices.len(), land.indices.len()), (16 * 16 * 4, 16 * 16 * 6));
            assert!(land.indices.iter().all(|&i| (i as usize) < land.vertices.len()));
            assert!(triangles(&land).all(|t| facing(&land, t) == [0, 1, 0]), "every top faces up");
            for (k, top) in land.vertices.chunks(4).enumerate() {
                let (col, row) = (k % 16, k / 16);
                assert!(top.iter().all(|v| v.pos[1] == w.heights[row * 16 + col] as f32), "column {k} is flat at its height");
                assert!(top.iter().all(|v| v.uv == [(col as f32 + 0.5) / 16.0, (row as f32 + 0.5) / 16.0]));
                let xs: Vec<f32> = top.iter().map(|v| v.pos[0]).collect();
                assert_eq!(xs.iter().cloned().fold(f32::MIN, f32::max) - xs.iter().cloned().fold(f32::MAX, f32::min), 16.0);
            }
            assert_eq!(span_x(&land), (-128.0, 128.0));
        }
    }

    #[test]
    fn the_slopes_have_a_vertex_per_sample_and_two_triangles_per_cell() {
        let w = world(256);
        let m = land(&w, Slopes);
        assert_eq!(m.vertices.len(), 256 * 256);
        assert_eq!(m.indices.len(), 255 * 255 * 6);
        assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
        assert_eq!(span_x(&m), (-255.0 * 16.0 / 2.0, 255.0 * 16.0 / 2.0));
        assert_eq!((m.vertices[1].pos[1], m.vertices[1].uv), (1.0, [1.5 / 256.0, 0.5 / 256.0]));
        assert!(triangles(&m).all(|t| normal(&m, t)[1] > 0.0));
        assert_eq!(sides(&w, Slopes).indices, vec![0, 0, 0]);
    }

    #[test]
    fn sides_stand_upright_only_where_a_neighbour_is_lower() {
        let mut flat = world(16);
        flat.heights = vec![70; 16 * 16];
        assert_eq!(sides(&flat, Blocks).indices, vec![0, 0, 0]);
        let w = shore();
        let s = sides(&w, Blocks);
        assert_eq!(s.indices.len(), 16 * 6);
        assert!(triangles(&s).all(|t| facing(&s, t) == dir(1)));
        assert!(s.vertices.iter().all(|v| v.pos[0] == -48.0 && (v.pos[1] == 70.0 || v.pos[1] == 40.0)));
        assert!(s.vertices.chunks(4).enumerate().all(|(row, v)| v.iter().all(|v| v.uv == side_uv(16, 4, row, 1))));
        let w = world(16);
        let s = sides(&w, Blocks);
        let h = |c: usize, r: usize| w.heights[r * 16 + c];
        let pairs = (0..16).flat_map(|r| (0..15).map(move |c| (c, r))).filter(|&(c, r)| h(c, r) != h(c + 1, r)).count()
            + (0..15).flat_map(|r| (0..16).map(move |c| (c, r))).filter(|&(c, r)| h(c, r) != h(c, r + 1)).count();
        assert_eq!(s.indices.len(), pairs * 6);
        assert!(s.indices.iter().all(|&i| (i as usize) < s.vertices.len()));
        assert!(triangles(&s).all(|t| facing(&s, t)[1] == 0), "every side is upright");
    }

    #[test]
    fn the_side_picture_is_each_columns_colour_shaded_by_direction() {
        let w = world(16);
        let drape: Vec<u8> = (0..16 * 16).flat_map(|i| [(i % 16) as u8 * 10, (i / 16) as u8 * 10, 200, 255]).collect();
        let (width, height, rgba) = side_image(&w, Blocks, &drape);
        assert_eq!((width, height, rgba.len()), (32, 16, 32 * 16 * 4));
        for d in 0..4 {
            let [u, v] = side_uv(16, 3, 7, d);
            let at = (((v * 16.0) as usize) * 32 + (u * 32.0) as usize) * 4;
            let shade = |c: f32| (c * SIDE_SHADE[d]).round() as u8;
            assert_eq!(&rgba[at..at + 4], &[shade(30.0), shade(70.0), shade(200.0), 255], "direction {d}");
        }
    }

    #[test]
    fn the_cameras_ground_is_the_surface_drawn_at_every_level() {
        let w = world(16);
        for level in [Blocks, Fine] {
            let g = grid(&w, level);
            for row in 0..16 {
                for col in 0..16 {
                    let [x0, z0, x1, z1] = g.footprint(col, row);
                    let want = Some(w.heights[row * 16 + col] as f32);
                    for (x, z) in [((x0 + x1) / 2.0, (z0 + z1) / 2.0), (x0 + 0.01, z0 + 0.01), (x1 - 0.01, z1 - 0.01)] {
                        assert_eq!(ground_at(&w, level, x, z), want, "column ({col}, {row})");
                    }
                }
            }
            assert_eq!(ground_at(&w, level, 128.0, 128.0), Some(w.heights[16 * 16 - 1] as f32));
            assert_eq!(ground_at(&w, level, 128.5, 0.0), None);
            assert_eq!(ground_at(&w, level, 0.0, -128.5), None);
        }
        let land = land(&w, Slopes);
        for v in &land.vertices {
            assert_eq!(ground_at(&w, Slopes, v.pos[0], v.pos[2]), Some(v.pos[1]));
        }
        let (a, b) = (land.vertices[16 + 3].pos, land.vertices[16 + 4].pos);
        assert_eq!(ground_at(&w, Slopes, (a[0] + b[0]) / 2.0, a[2]), Some((a[1] + b[1]) / 2.0));
        assert_eq!(ground_at(&w, Slopes, 120.5, 0.0), None);
        assert_eq!(ground_at(&w, Slopes, 0.0, -120.5), None);
        assert_ne!(ground_at(&w, Slopes, 4.0, 0.0), ground_at(&w, Blocks, 4.0, 0.0));
    }

    #[test]
    fn a_wide_map_is_thinned_under_slopes_and_blocks_and_whole_under_fine_blocks() {
        let w = world(2048);
        let span = w.span() as f32;
        let tops = land(&w, Blocks);
        assert_eq!(tops.vertices.len(), 512 * 512 * 4);
        assert_eq!(span_x(&tops), (-span / 2.0, span / 2.0));
        let [x0, z0, ..] = grid(&w, Blocks).footprint(3, 5);
        assert_eq!(ground_at(&w, Blocks, x0 + 1.0, z0 + 1.0), Some(w.heights[20 * 2048 + 12] as f32));
        assert_eq!(tops.vertices[(5 * 512 + 3) * 4].pos[1], w.heights[20 * 2048 + 12] as f32);
        let slopes = land(&w, Slopes);
        assert_eq!(slopes.vertices.len(), 512 * 512);
        assert_eq!(span_x(&slopes), (-511.0 * 64.0 / 2.0, 511.0 * 64.0 / 2.0));
        assert_eq!(slopes.vertices[5 * 512 + 3].pos[1], w.heights[20 * 2048 + 12] as f32);
        let w = world(1024);
        let (coarse, fine) = (grid(&w, Blocks), grid(&w, Fine));
        assert_eq!((coarse.m, coarse.cell, fine.m, fine.cell), (512, 32.0, 1024, 16.0));
        let tops = land(&w, Fine);
        assert_eq!(tops.vertices.len(), 1024 * 1024 * 4);
        assert_eq!(span_x(&tops), (-8192.0, 8192.0));
        assert_eq!(tops.vertices[(5 * 1024 + 3) * 4].pos[1], w.heights[5 * 1024 + 3] as f32);
        assert_eq!(ground_at(&w, Fine, fine.at(3) + 1.0, fine.at(5) + 1.0), Some(w.heights[5 * 1024 + 3] as f32));
        assert_eq!(side_image(&w, Fine, &vec![0; 1024 * 1024 * 4]).0, 2048);
    }

    #[test]
    fn fine_blocks_stop_at_their_most_columns_a_side() {
        assert_eq!(grid(&world(FINE_MOST), Fine).m, FINE_MOST);
        let mut w = world(16);
        w.samples = 2 * FINE_MOST;
        assert_eq!((grid(&w, Fine).skip, grid(&w, Fine).m), (2, FINE_MOST));
    }

    #[test]
    fn water_is_flat_over_the_columns_under_the_sea_only() {
        let mut w = world(16);
        w.heights = vec![40; 16 * 16];
        let all = water(&w, Blocks);
        assert_eq!(all.indices.len(), 16 * 16 * 6);
        assert_eq!(all.vertices.len(), 17 * 17);
        assert!(all.vertices.iter().all(|v| v.pos[1] == 62.5));
        w.heights = vec![70; 16 * 16];
        assert_eq!(water(&w, Blocks).indices, vec![0, 0, 0]);
        let s = water(&shore(), Blocks);
        assert_eq!((s.indices.len(), s.vertices.len()), (11 * 16 * 6, 12 * 17));
        assert!(s.indices.iter().all(|&i| (i as usize) < s.vertices.len()));
        assert!(s.vertices.iter().all(|v| (-48.0..=128.0).contains(&v.pos[0]) && (-128.0..=128.0).contains(&v.pos[2])));
        assert!(triangles(&s).all(|t| facing(&s, t) == [0, 1, 0]));
    }

    #[test]
    fn water_over_slopes_is_cut_where_the_ground_meets_the_sea() {
        let mut w = world(16);
        let cell = 16.0f32;
        w.heights = vec![40; 16 * 16];
        let under = water(&w, Slopes);
        assert_eq!(under.indices.len(), 15 * 15 * 6);
        assert!(under.vertices.iter().all(|v| v.pos[1] == 62.5));
        assert!((twice_area_up(&under) - 2.0 * (15.0 * cell).powi(2)).abs() < 1.0);
        w.heights = vec![70; 16 * 16];
        assert_eq!(twice_area_up(&water(&w, Slopes)), 0.0);
        let shore = water(&shore(), Slopes);
        assert!(shore.indices.iter().all(|&i| (i as usize) < shore.vertices.len()));
        let used: Vec<[f32; 3]> = shore.indices.iter().map(|&i| shore.vertices[i as usize].pos).collect();
        assert!(used.iter().all(|p| p[1] == 62.5 && p[0] >= -52.0 - 1e-3), "no water over the land");
        assert!((twice_area_up(&shore) - 2.0 * 172.0 * 240.0).abs() < 1.0, "{}", twice_area_up(&shore));
        assert!(triangles(&shore).all(|t| normal(&shore, t)[1] > 0.0));
    }

    #[test]
    fn the_underside_hangs_under_every_top_and_side_with_a_rim_round_the_border() {
        for w in [shore(), world(16)] {
            let under = underside(&w, Blocks);
            let k = 17;
            assert_eq!(under.vertices.len(), k * k + 4 * 16 * 2);
            assert_eq!(under.indices.len(), (16 * 16 + 4 * 16) * 6);
            assert!(under.indices.iter().all(|&i| (i as usize) < under.vertices.len()));
            for (i, v) in under.vertices[..k * k].iter().enumerate() {
                let (c, r) = (i % k, i / k);
                let lowest = [(c.saturating_sub(1), r.saturating_sub(1)), (c.min(15), r.saturating_sub(1)), (c.saturating_sub(1), r.min(15)), (c.min(15), r.min(15))]
                    .iter()
                    .map(|&(col, row)| w.heights[row * 16 + col] as f32)
                    .fold(f32::MAX, f32::min);
                assert_eq!((v.pos, v.uv), ([c as f32 * 16.0 - 128.0, lowest - UNDER_GAP, r as f32 * 16.0 - 128.0], under_uv(i, k)));
            }
            let surface = 16 * 16 * 2;
            assert!((0..surface).all(|t| normal(&under, t)[1] < 0.0));
            for t in surface..under.indices.len() / 3 {
                let f = facing(&under, t);
                let p = under.vertices[under.indices[3 * t] as usize].pos;
                assert!(f[1] == 0 && (p[0] * f[0] as f32 == 128.0 || p[2] * f[2] as f32 == 128.0), "rim triangle {t} faces out");
            }
            for pair in under.vertices[k * k..].chunks(2) {
                let x = ((pair[0].pos[0] + pair[1].pos[0]) / 2.0).clamp(-127.0, 127.0);
                let z = ((pair[0].pos[2] + pair[1].pos[2]) / 2.0).clamp(-127.0, 127.0);
                let top = ground_at(&w, Blocks, x, z).unwrap();
                assert_eq!((pair[0].pos[1], pair[1].pos[1]), (top, top));
            }
        }
        assert_eq!(ground_at(&shore(), Blocks, -100.0, 0.0), Some(70.0));
    }

    #[test]
    fn the_slopes_underside_is_the_land_turned_over_just_under_it_with_a_closed_rim() {
        let w = world(16);
        let m = 16;
        let (land, under) = (land(&w, Slopes), underside(&w, Slopes));
        assert_eq!(under.vertices.len(), m * m + 4 * (m - 1) * 2);
        assert_eq!(under.indices.len(), (m - 1) * (m - 1) * 6 + 4 * (m - 1) * 6);
        assert!(under.indices.iter().all(|&i| (i as usize) < under.vertices.len()));
        for (i, (top, low)) in land.vertices.iter().zip(&under.vertices[..m * m]).enumerate() {
            assert_eq!(low.pos, [top.pos[0], top.pos[1] - UNDER_GAP, top.pos[2]]);
            assert_eq!(low.uv, under_uv(i, m));
        }
        let surface = (m - 1) * (m - 1) * 2;
        assert!((0..surface).all(|t| normal(&under, t)[1] < 0.0));
        assert!((surface..under.indices.len() / 3).all(|t| faces_out(&under, t)));
        for v in &under.vertices[m * m..] {
            assert!(v.pos[0].abs() == 120.0 || v.pos[2].abs() == 120.0);
            assert!(land.vertices.iter().any(|l| l.pos == v.pos), "a rim's top is a vertex of the land's border");
        }
    }

    #[test]
    fn the_underside_is_grey_and_lit_from_below() {
        for (level, k) in [(Blocks, 17), (Slopes, 16)] {
            let mut w = world(16);
            w.heights = vec![70; 16 * 16];
            let (side, flat) = underside_image(&w, level);
            assert_eq!((side as usize, flat.len()), (k, k * k * 4));
            assert!(flat.chunks(4).all(|p| p[0] == p[1] && p[1] == p[2] && p[3] == 255 && p[0] == flat[0]));
            w.heights = (0..16 * 16).map(|i| (i % 16) as i16 * 8).collect();
            let rising = underside_image(&w, level).1;
            w.heights = (0..16 * 16).map(|i| (15 - i % 16) as i16 * 8).collect();
            let falling = underside_image(&w, level).1;
            let middle = (8 * k + 8) * 4;
            assert!(falling[middle] > flat[middle] && flat[middle] > rising[middle], "{} {} {}", falling[middle], flat[middle], rising[middle]);
            assert!(rising.iter().chain(&falling).all(|&g| g >= UNDER_GREYS.0 as u8), "never darker than the darkest grey");
        }
    }

    fn check_walls(w: &World, level: Level) -> Mesh {
        let walls = walls(w, level);
        let half = grid(w, level).half;
        let (y, b) = (sea(w), base(w));
        assert!(b < w.height_range().0 as f32 && b < y, "base {b}");
        assert!(walls.indices.iter().all(|&i| (i as usize) < walls.vertices.len()));
        assert!(walls.vertices.iter().all(|v| v.uv == WALL_UV), "every wall vertex has the plain colour's uv");
        for stretch in walls.vertices.chunks(4) {
            for end in stretch.chunks(2) {
                let (top, foot) = (end[0].pos, end[1].pos);
                assert!(top[0].abs() == half || top[2].abs() == half, "{top:?} is on the border");
                assert_eq!(foot, [top[0], b, top[2]]);
            }
            let inside = |k: usize| ((stretch[0].pos[k] + stretch[2].pos[k]) / 2.0).clamp(-half + 0.01, half - 0.01);
            let ground = ground_at(w, level, inside(0), inside(2)).expect("the stretch is over the land");
            let top = (stretch[0].pos[1] + stretch[2].pos[1]) / 2.0;
            assert!((top - ground.max(y)).abs() < 0.5, "top {top} over ground {ground}");
        }
        assert!(triangles(&walls).all(|t| faces_out(&walls, t)));
        walls
    }

    #[test]
    fn the_walls_close_each_border_column_down_to_the_base() {
        for w in [shore(), world(16)] {
            let walls = check_walls(&w, Blocks);
            assert_eq!(walls.indices.len(), 4 * 16 * 6);
            assert!(walls.vertices.chunks(4).all(|s| s[0].pos[1] == s[2].pos[1]));
        }
    }

    #[test]
    fn the_slopes_walls_follow_the_ground_and_meet_the_water_at_the_shore() {
        check_walls(&world(16), Slopes);
        let mut high = world(16);
        high.heights = vec![70; 16 * 16];
        assert_eq!(check_walls(&high, Slopes).indices.len(), 4 * 15 * 6);
        high.heights = vec![40; 16 * 16];
        assert!(check_walls(&high, Slopes).vertices.chunks(2).all(|p| p[0].pos[1] == 62.5));
        let walls = check_walls(&shore(), Slopes);
        for z in [-120.0, 120.0] {
            assert!(walls.vertices.iter().any(|v| v.pos == [-52.0, 62.5, z]), "the shore's point at z {z}");
        }
        assert_eq!(walls.indices.len(), (4 * 15 + 2) * 6);
    }

    #[test]
    fn the_wall_colour_is_the_stage_ground_or_the_steep_earth() {
        assert_eq!(wall_rgba(WallColour::Ground, Color::hex(0x000000)), [0, 0, 0, 255]);
        assert_eq!(wall_rgba(WallColour::Ground, Color::hex(0xfafaf8)), [0xfa, 0xfa, 0xf8, 255]);
        let [r, g, b] = steep_colour();
        assert_eq!(wall_rgba(WallColour::Earth, Color::hex(0x000000)), [r, g, b, 255]);
        assert_eq!(wall_rgba(WallColour::Earth, Color::hex(0xfafaf8)), [r, g, b, 255]);
    }

    #[test]
    fn a_custom_start_keeps_the_zoom_range_of_the_default_one() {
        let w = world(256);
        let a = orbit(&w, None);
        let b = orbit(&w, Some(Vec3::new(0.3, 0.25, 0.6)));
        assert_eq!((a.max_distance, a.min_distance), (b.max_distance, b.min_distance));
        assert!(a != b);
    }
}
