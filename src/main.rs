use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams};
use macroquad::prelude::*;

// ---- Large world config ----
const WORLD_W: i32 = 256;
const WORLD_H: i32 = 64;
const WORLD_D: i32 = 256;
const CHUNK: i32 = 16;
const CHUNKS_X: i32 = WORLD_W / CHUNK;
const CHUNKS_Y: i32 = WORLD_H / CHUNK;
const CHUNKS_Z: i32 = WORLD_D / CHUNK;
const VIEW_DIST: i32 = 6;
const RENDER_DIST: f32 = 200.0;
const DAY_LENGTH_SECONDS: f32 = 120.0;
const BASE_SPEED: f32 = 5.0;
const SPRINT_MULTIPLIER: f32 = 1.6;
const JUMP_SPEED: f32 = 8.5;
const WATER_GRAVITY: f32 = -4.0;
const SWIM_UP_SPEED: f32 = 3.0;
const WATER_TERMINAL_FALL_SPEED: f32 = -3.0;
const WATER_MOVE_FACTOR: f32 = 0.6;
const FLY_SPEED: f32 = 12.0;
const FLY_VERTICAL_SPEED: f32 = 8.0;
const WORLD_SAVE_PATH: &str = "world.save";
const WORLD_STATE_PATH: &str = "world.state";
const SNOW_LINE_Y: i32 = 32;
const SEA_LEVEL_Y: i32 = 12;
const WATER_FLOW_TICK_SECONDS: f32 = 0.25;
const WATER_FLOW_MAX_CELLS_PER_TICK: usize = 256;
const WATER_FLOW_MAX_DISTANCE: u8 = 5;
const PERF_LOG_INTERVAL_SECONDS: f32 = 5.0;
const TOAST_SECONDS: f32 = 2.5;
const DEBRIS_PER_BREAK: usize = 6;
const DEBRIS_LIFETIME: f32 = 0.6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Block { Air, Grass, Dirt, Stone, Sand, Wood, Leaves, Planks, Brick, Glass, Lava, Snow, Water, Cactus, Flower }

impl Block {
    fn color(self) -> Color {
        match self {
            Block::Air => Color::new(0.0, 0.0, 0.0, 0.0),
            Block::Grass => Color::new(0.30, 0.62, 0.25, 1.0),
            Block::Dirt => Color::new(0.55, 0.38, 0.22, 1.0),
            Block::Stone => Color::new(0.45, 0.45, 0.47, 1.0),
            Block::Sand => Color::new(0.85, 0.78, 0.55, 1.0),
            Block::Wood => Color::new(0.42, 0.28, 0.14, 1.0),
            Block::Leaves => Color::new(0.18, 0.45, 0.16, 1.0),
            Block::Planks => Color::new(0.62, 0.45, 0.25, 1.0),
            Block::Brick => Color::new(0.55, 0.22, 0.18, 1.0),
            Block::Glass => Color::new(0.75, 0.88, 0.92, 0.45),
            Block::Lava => Color::new(0.95, 0.42, 0.08, 1.0),
            Block::Snow => Color::new(0.95, 0.97, 1.0, 1.0),
            Block::Water => Color::new(0.2, 0.45, 0.9, 0.55),
            Block::Cactus => Color::new(0.24, 0.52, 0.22, 1.0),
            Block::Flower => Color::new(0.85, 0.35, 0.55, 1.0),
        }
    }
    fn solid(self) -> bool { self != Block::Air && self != Block::Water && self != Block::Flower }
    fn id(self) -> usize { self as usize }
    fn from_id(id: u8) -> Option<Block> {
        Some(match id {
            0 => Block::Air, 1 => Block::Grass, 2 => Block::Dirt, 3 => Block::Stone,
            4 => Block::Sand, 5 => Block::Wood, 6 => Block::Leaves, 7 => Block::Planks,
            8 => Block::Brick, 9 => Block::Glass, 10 => Block::Lava, 11 => Block::Snow, 12 => Block::Water, 13 => Block::Cactus, 14 => Block::Flower,
            _ => return None,
        })
    }
}


fn placement_target_is_free(current: Block) -> bool {
    matches!(current, Block::Air | Block::Water)
}

fn broken_cell_becomes(above: Block, beside_water: bool, below_sea_level: bool) -> Block {
    if above == Block::Water {
        Block::Water
    } else if beside_water && below_sea_level {
        Block::Water
    } else {
        Block::Air
    }
}


fn paused_overlay_visible(started: bool, paused: bool) -> bool {
    started && paused
}

fn fell_out_of_world(pos: Vec3) -> bool {
    pos.y < -5.0
        || pos.x < -8.0
        || pos.x > WORLD_W as f32 + 8.0
        || pos.z < -8.0
        || pos.z > WORLD_D as f32 + 8.0
}

fn underwater_tint(eye_in_water: bool) -> Option<Color> {
    if eye_in_water {
        Some(Color::new(0.05, 0.25, 0.55, 0.35))
    } else {
        None
    }
}

const MINIMAP_SIZE: usize = 128;

fn minimap_cell_color(world: &World, mx: usize, my: usize) -> Color {
    let x = (mx * (WORLD_W as usize / MINIMAP_SIZE)) as i32;
    let z = (my * (WORLD_D as usize / MINIMAP_SIZE)) as i32;
    for y in (0..WORLD_H).rev() {
        let b = world.get(x, y, z);
        if b != Block::Air { return b.color(); }
    }
    Color::new(0.06, 0.06, 0.12, 1.0)
}

fn fill_minimap_image(image: &mut Image, world: &World) {
    for my in 0..MINIMAP_SIZE {
        for mx in 0..MINIMAP_SIZE {
            image.set_pixel(mx as u32, my as u32, minimap_cell_color(world, mx, my));
        }
    }
}

fn perf_line(avg_frame_ms: f32, frames: u32, fps: f32, chunks_drawn: usize, water_tick_max_ms: f32) -> String {
    format!("perf: avg frame {:.2} ms over {} frames, fps {:.1}, chunks drawn {}, water tick max {:.2} ms",
            avg_frame_ms, frames, fps, chunks_drawn, water_tick_max_ms)
}

fn tone_wav_bytes(frequency_hz: f32, duration_seconds: f32) -> Vec<u8> {
    let sample_rate: u32 = 22050;
    let sample_count = (duration_seconds * sample_rate as f32) as u32;
    let data_len = sample_count * 2;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for i in 0..sample_count {
        let t = i as f32 / sample_rate as f32;
        let envelope = 1.0 - (i as f32 / sample_count as f32);
        let sample = ((2.0 * std::f32::consts::PI * frequency_hz * t).sin() * envelope * 0.25 * 32767.0) as i16;
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}

fn toast_remaining_after_tick(remaining: f32, dt: f32) -> f32 {
    (remaining - dt).max(0.0)
}

fn toast_layout(text_len: usize, sw: f32, sh: f32) -> (f32, f32, f32, f32) {
    let w = (text_len as f32 * 10.0 + 24.0).min(sw - 20.0);
    let h = 36.0;
    let x = sw / 2.0 - w / 2.0;
    let y = sh - 110.0;
    (x, y, w, h)
}

fn touch_toast_y(sh: f32) -> f32 {
    (sh * 0.24).max(90.0)
}

fn start_on_click(left: bool, right: bool) -> bool {
    left || right
}

#[cfg(test)]
fn water_cells(world: &World) -> Vec<(i32, i32, i32)> {
    let mut out = Vec::new();
    for y in 0..WORLD_H {
        for x in 0..WORLD_W {
            for z in 0..WORLD_D {
                if world.get(x, y, z) == Block::Water {
                    out.push((x, y, z));
                }
            }
        }
    }
    out
}

fn water_fall_moves_from(world: &World, cells: &[(i32, i32, i32)], max_moves: usize) -> Vec<(i32, i32, i32)> {
    let mut out = Vec::new();
    for &(x, y, z) in cells {
        if out.len() >= max_moves { return out; }
        if y < 1 { continue; }
        if world.get(x, y - 1, z) != Block::Air { continue; }
        out.push((x, y, z));
    }
    out
}

fn water_flow_targets_from(world: &World, cells: &[(i32, i32, i32)], max_cells: usize) -> Vec<(i32, i32, i32)> {
    let mut candidates: Vec<(i32, i32, i32)> = Vec::new();
    for &(x, y, z) in cells {
        if world.water_flow.get(&(x, y, z)).copied().unwrap_or(0) >= WATER_FLOW_MAX_DISTANCE {
            continue;
        }
        for &(dx, dz) in &[(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let nx = x + dx;
            let nz = z + dz;
            if nx < 0 || nx >= WORLD_W || nz < 0 || nz >= WORLD_D { continue; }
            if world.get(nx, y, nz) != Block::Air { continue; }
            let below = world.get(nx, y - 1, nz);
            if !(below.solid() || below == Block::Water) { continue; }
            candidates.push((nx, y, nz));
        }
    }
    candidates.sort_by_key(|&(x, y, z)| (y, x, z));
    candidates.dedup();
    candidates.truncate(max_cells);
    candidates
}

fn hash2(x: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (z as u32).wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    (h as f32) / (u32::MAX as f32)
}

fn smooth(t: f32) -> f32 { t * t * (3.0 - 2.0 * t) }

fn value_noise(x: f32, z: f32) -> f32 {
    let xi = x.floor() as i32;
    let zi = z.floor() as i32;
    let xf = x - x.floor();
    let zf = z - z.floor();
    let a = hash2(xi, zi);
    let b = hash2(xi + 1, zi);
    let c = hash2(xi, zi + 1);
    let d = hash2(xi + 1, zi + 1);
    let u = smooth(xf);
    let v = smooth(zf);
    a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
}

fn fbm(x: f32, z: f32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut freq = 1.0;
    for _ in 0..4 {
        sum += amp * value_noise(x * freq, z * freq);
        amp *= 0.5;
        freq *= 2.1;
    }
    sum
}

const DESERT_THRESHOLD: f32 = 0.6;

fn desert_field(x: i32, z: i32) -> f32 {
    // fbm max amplitude is 0.5+0.25+0.125+0.0625 = 0.9375; normalize to 0..=1
    (fbm(x as f32 / 64.0, z as f32 / 64.0) / 0.9375).clamp(0.0, 1.0)
}

fn near_spawn(x: i32, z: i32) -> bool {
    (x - WORLD_W / 2).abs() <= 6 && (z - WORLD_D / 2).abs() <= 6
}

fn cave_carved(x: i32, y: i32, z: i32, surface_height: i32) -> bool {
    if y < SEA_LEVEL_Y + 3 || y > surface_height - 5 {
        return false;
    }
    let coarse_x = x.div_euclid(2);
    let coarse_y = y.div_euclid(2);
    let coarse_z = z.div_euclid(2);
    hash2(coarse_x * 31 + coarse_y * 17 + 5, coarse_z * 13 + coarse_y * 7 + 9) > 0.84
}

fn terrain_height_for(surface_noise: f32, continent_noise: f32) -> i32 {
    let amplitude = 26.0 * (0.4 + 1.2 * continent_noise.clamp(0.0, 1.0));
    (8.0 + surface_noise * amplitude).clamp(1.0, (WORLD_H - 2) as f32) as i32
}

fn voxels_to_save_bytes(voxels: &[Block]) -> Vec<u8> {
    voxels.iter().map(|b| b.id() as u8).collect()
}

fn save_bytes_to_voxels(bytes: &[u8]) -> Option<Vec<Block>> {
    let mut out = Vec::with_capacity(bytes.len());
    for &b in bytes { out.push(Block::from_id(b)?); }
    Some(out)
}

struct World {
    blocks: Vec<Block>,
    water_cells: std::collections::HashSet<(i32, i32, i32)>,
    water_flow: std::collections::HashMap<(i32, i32, i32), u8>,
}

impl World {
    fn idx(x: i32, y: i32, z: i32) -> usize {
        ((y * WORLD_D + z) * WORLD_W + x) as usize
    }
    fn in_bounds(x: i32, y: i32, z: i32) -> bool {
        x >= 0 && x < WORLD_W && y >= 0 && y < WORLD_H && z >= 0 && z < WORLD_D
    }
    fn get(&self, x: i32, y: i32, z: i32) -> Block {
        if !Self::in_bounds(x, y, z) { return Block::Air; }
        self.blocks[Self::idx(x, y, z)]
    }
    fn set(&mut self, x: i32, y: i32, z: i32, b: Block) {
        if !Self::in_bounds(x, y, z) { return; }
        let old = self.blocks[Self::idx(x, y, z)];
        self.blocks[Self::idx(x, y, z)] = b;
        if old == Block::Water && b != Block::Water { self.water_cells.remove(&(x, y, z)); self.water_flow.remove(&(x, y, z)); }
        if old != Block::Water && b == Block::Water { self.water_cells.insert((x, y, z)); self.water_flow.entry((x, y, z)).or_insert(0); }
    }
    fn rebuild_water_index(&mut self) {
        self.water_cells.clear();
        self.water_flow.clear();
        for y in 0..WORLD_H {
            for x in 0..WORLD_W {
                for z in 0..WORLD_D {
                    if self.blocks[Self::idx(x, y, z)] == Block::Water {
                        self.water_cells.insert((x, y, z));
                        self.water_flow.insert((x, y, z), 0);
                    }
                }
            }
        }
    }
    fn flow_water_into(&mut self, x: i32, y: i32, z: i32) -> bool {
        if self.get(x, y, z) != Block::Air {
            return false;
        }
        let mut nearest = u8::MAX;
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            if let Some(&level) = self.water_flow.get(&(x + dx, y, z + dz)) {
                nearest = nearest.min(level);
            }
        }
        if nearest == u8::MAX {
            return false;
        }
        let level = nearest + 1;
        if level > WATER_FLOW_MAX_DISTANCE {
            return false;
        }
        self.set(x, y, z, Block::Water);
        self.water_flow.insert((x, y, z), level);
        true
    }
    #[cfg(test)]
    fn empty() -> Self {
        World { blocks: vec![Block::Air; (WORLD_W * WORLD_H * WORLD_D) as usize], water_cells: std::collections::HashSet::new(), water_flow: std::collections::HashMap::new() }
    }
    fn generate() -> Self {
        let mut blocks = vec![Block::Air; (WORLD_W * WORLD_H * WORLD_D) as usize];
        for x in 0..WORLD_W {
            for z in 0..WORLD_D {
                let nx = x as f32 / WORLD_W as f32 * 10.0;
                let nz = z as f32 / WORLD_D as f32 * 10.0;
                let h = fbm(nx, nz);
                let c = fbm(nx * 0.35 + 100.0, nz * 0.35 + 100.0);
                let height = terrain_height_for(h, c);
                let sand_level = 12;
                let desert = desert_field(x, z) > DESERT_THRESHOLD;
                for y in 0..height {
                    let b = if y == height - 1 {
                        if height <= sand_level + 1 { Block::Sand } else if height >= SNOW_LINE_Y { Block::Snow } else if desert { Block::Sand } else { Block::Grass }
                    } else if y >= height - 4 {
                        if height <= sand_level + 1 { Block::Sand } else { Block::Dirt }
                    } else {
                        Block::Stone
                    };
                    blocks[Self::idx(x, y, z)] = b;
                }
                for cy in (SEA_LEVEL_Y + 3)..height {
                    if cave_carved(x, cy, z, height) {
                        let filled = if cy < 20 && hash2(x * 7 + 3, z * 11 + 5) > 0.97 {
                            Block::Lava
                        } else {
                            Block::Air
                        };
                        blocks[Self::idx(x, cy, z)] = filled;
                    }
                }
                let surface = if height > 0 { blocks[Self::idx(x, height - 1, z)] } else { Block::Air };
                if !near_spawn(x, z) && surface == Block::Grass && hash2(x * 5 + 19, z * 11 + 2) > 0.975 {
                    let outcrop_h = 2 + (hash2(x * 3 + 7, z * 5 + 13) * 3.0) as i32;
                    for t in 0..outcrop_h {
                        let y = height + t;
                        if y < WORLD_H && blocks[Self::idx(x, y, z)] == Block::Air {
                            blocks[Self::idx(x, y, z)] = Block::Stone;
                        }
                    }
                }
                if !desert && surface == Block::Grass && hash2(x * 23 + 7, z * 29 + 11) > 0.97 {
                    let y = height;
                    if y < WORLD_H && blocks[Self::idx(x, y, z)] == Block::Air {
                        blocks[Self::idx(x, y, z)] = Block::Flower;
                    }
                }
                if desert && surface == Block::Sand && hash2(x * 13 + 5, z * 17 + 9) > 0.96 {
                    let h = 2 + (hash2(x * 19 + 3, z * 23 + 7) * 2.0) as i32;
                    for t in 0..h {
                        let y = height + t;
                        if y < WORLD_H && blocks[Self::idx(x, y, z)] == Block::Air {
                            blocks[Self::idx(x, y, z)] = Block::Cactus;
                        }
                    }
                }
                if !near_spawn(x, z) && !desert && height > sand_level + 2 && hash2(x * 7 + 1, z * 13 + 3) > 0.965 {
                    if hash2(x * 3 + 11, z * 5 + 7) < 0.25 {
                        // Pine: tall thin trunk of Planks with stacked cone of Leaves
                        let trunk_h = 7;
                        for t in 1..=trunk_h {
                            let y = height + t - 1;
                            if y < WORLD_H { blocks[Self::idx(x, y, z)] = Block::Planks; }
                        }
                        let top = height + trunk_h;
                        for layer in 0..3 {
                            let width = 3 + layer; // 3 wide at top, widening to 5 below
                            let lo = -(width / 2);
                            let hi = width - 1 - width / 2;
                            let ly = top - layer;
                            for dx in lo..=hi {
                                for dz in lo..=hi {
                                    let (lx, lz) = (x + dx, z + dz);
                                    if Self::in_bounds(lx, ly, lz) {
                                        let cur = blocks[Self::idx(lx, ly, lz)];
                                        if cur == Block::Air { blocks[Self::idx(lx, ly, lz)] = Block::Leaves; }
                                    }
                                }
                            }
                        }
                    } else {
                        let trunk_h = 4 + (hash2(x, z) * 3.0) as i32;
                        for t in 1..=trunk_h {
                            let y = height + t - 1;
                            if y < WORLD_H { blocks[Self::idx(x, y, z)] = Block::Wood; }
                        }
                        let top = height + trunk_h;
                        for dy in -1..=1 {
                            for dx in -2..=2 {
                                for dz in -2..=2 {
                                    let (lx, ly, lz) = (x + dx, top + dy, z + dz);
                                    if Self::in_bounds(lx, ly, lz) && ly < WORLD_H {
                                        let dist = (dx * dx + dz * dz) as f32;
                                        if dist <= 4.0 && !(dx == 0 && dz == 0 && dy == -1) {
                                            let cur = blocks[Self::idx(lx, ly, lz)];
                                            if cur == Block::Air { blocks[Self::idx(lx, ly, lz)] = Block::Leaves; }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        for x in 0..WORLD_W {
            for z in 0..WORLD_D {
                for y in 0..=SEA_LEVEL_Y {
                    if blocks[Self::idx(x, y, z)] == Block::Air {
                        blocks[Self::idx(x, y, z)] = Block::Water;
                    }
                }
            }
        }
        let mut w = World { blocks, water_cells: std::collections::HashSet::new(), water_flow: std::collections::HashMap::new() };
        w.rebuild_water_index();
        w
    }
}

// ---- Chunk meshing (greedy) ----

fn emit_quad(vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>,
             p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, color: Color) {
    let base = vertices.len() as u16;
    vertices.push(Vertex::new2(p0, vec2(0.0, 0.0), color));
    vertices.push(Vertex::new2(p1, vec2(1.0, 0.0), color));
    vertices.push(Vertex::new2(p2, vec2(1.0, 1.0), color));
    vertices.push(Vertex::new2(p3, vec2(0.0, 1.0), color));
    indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

fn shaded_face_color(base: Color, dir: usize) -> Color {
    let f = match dir {
        2 => 1.0,
        3 => 0.55,
        0 | 1 => 0.8,
        _ => 0.7,
    };
    Color::new(base.r * f, base.g * f, base.b * f, base.a)
}

fn greedy_mesh(get: &dyn Fn(i32, i32, i32) -> Block, nx: usize, ny: usize, nz: usize,
               origin: Vec3, cell: f32) -> Mesh {
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u16> = Vec::new();

    for dir in 0..6 {
        let (na, nb) = match dir {
            0 | 1 => (ny, nz),
            2 | 3 => (nx, nz),
            _ => (nx, ny),
        };
        let mut exposed = vec![vec![Block::Air; nb]; na];
        for a in 0..na {
            for b in 0..nb {
                let (i, j, k) = match dir {
                    0 | 1 => (nx as i32 - 1, a as i32, b as i32),
                    2 | 3 => (a as i32, ny as i32 - 1, b as i32),
                    _ => (a as i32, b as i32, nz as i32 - 1),
                };
                let (ni, nj, nk) = match dir {
                    0 => (i + 1, j, k),
                    1 => (i - 1, j, k),
                    2 => (i, j + 1, k),
                    3 => (i, j - 1, k),
                    4 => (i, j, k + 1),
                    _ => (i, j, k - 1),
                };
                let block = get(i, j, k);
                let neighbor = get(ni, nj, nk);
                let emit = if block == Block::Water {
                    neighbor != Block::Water && !neighbor.solid()
                } else if block == Block::Flower {
                    !neighbor.solid()
                } else {
                    block.solid() && !neighbor.solid()
                };
                if emit {
                    exposed[a][b] = block;
                }
            }
        }
        let mut used = vec![vec![false; nb]; na];
        for a in 0..na {
            for b in 0..nb {
                if exposed[a][b] == Block::Air || used[a][b] { continue; }
                let block = exposed[a][b];
                let mut w = 1usize;
                while b + w < nb && exposed[a][b + w] == block && !used[a][b + w] { w += 1; }
                let mut h = 1usize;
                'h: while a + h < na {
                    for db in 0..w {
                        if exposed[a + h][b + db] != block || used[a + h][b + db] { break 'h; }
                    }
                    h += 1;
                }
                for da in 0..h {
                    for db in 0..w { used[a + da][b + db] = true; }
                }
                let color = shaded_face_color(block.color(), dir);
                let (p0, p1, p2, p3) = match dir {
                    0 => {
                        let px = origin.x + (nx as f32) * cell;
                        let py = origin.y + a as f32 * cell;
                        let pz = origin.z + b as f32 * cell;
                        (vec3(px, py, pz), vec3(px, py, pz + w as f32 * cell),
                         vec3(px, py + h as f32 * cell, pz + w as f32 * cell), vec3(px, py + h as f32 * cell, pz))
                    }
                    1 => {
                        let px = origin.x;
                        let py = origin.y + a as f32 * cell;
                        let pz = origin.z + b as f32 * cell;
                        (vec3(px, py, pz), vec3(px, py, pz + w as f32 * cell),
                         vec3(px, py + h as f32 * cell, pz + w as f32 * cell), vec3(px, py + h as f32 * cell, pz))
                    }
                    2 => {
                        let py = origin.y + (ny as f32) * cell;
                        let px = origin.x + a as f32 * cell;
                        let pz = origin.z + b as f32 * cell;
                        (vec3(px, py, pz), vec3(px + w as f32 * cell, py, pz),
                         vec3(px + w as f32 * cell, py, pz + h as f32 * cell), vec3(px, py, pz + h as f32 * cell))
                    }
                    3 => {
                        let py = origin.y;
                        let px = origin.x + a as f32 * cell;
                        let pz = origin.z + b as f32 * cell;
                        (vec3(px, py, pz), vec3(px + w as f32 * cell, py, pz),
                         vec3(px + w as f32 * cell, py, pz + h as f32 * cell), vec3(px, py, pz + h as f32 * cell))
                    }
                    4 => {
                        let pz = origin.z + (nz as f32) * cell;
                        let px = origin.x + a as f32 * cell;
                        let py = origin.y + b as f32 * cell;
                        (vec3(px, py, pz), vec3(px + w as f32 * cell, py, pz),
                         vec3(px + w as f32 * cell, py + h as f32 * cell, pz), vec3(px, py + h as f32 * cell, pz))
                    }
                    _ => {
                        let pz = origin.z;
                        let px = origin.x + a as f32 * cell;
                        let py = origin.y + b as f32 * cell;
                        (vec3(px, py, pz), vec3(px + w as f32 * cell, py, pz),
                         vec3(px + w as f32 * cell, py + h as f32 * cell, pz), vec3(px, py + h as f32 * cell, pz))
                    }
                };
                emit_quad(&mut vertices, &mut indices, p0, p1, p2, p3, color);
            }
        }
    }

    Mesh { vertices, indices, texture: None }
}

fn build_chunk(world: &World, cx: i32, cy: i32, cz: i32) -> Mesh {
    let x0 = cx * CHUNK; let y0 = cy * CHUNK; let z0 = cz * CHUNK;
    let nx = (WORLD_W - x0).min(CHUNK) as usize;
    let ny = (WORLD_H - y0).min(CHUNK) as usize;
    let nz = (WORLD_D - z0).min(CHUNK) as usize;
    let get = |i: i32, j: i32, k: i32| world.get(x0 + i, y0 + j, z0 + k);
    greedy_mesh(&get, nx, ny, nz, vec3(x0 as f32, y0 as f32, z0 as f32), 1.0)
}

fn build_chunk_lod(world: &World, cx: i32, cy: i32, cz: i32, scale: i32) -> Mesh {
    let x0 = cx * CHUNK; let y0 = cy * CHUNK; let z0 = cz * CHUNK;
    let nx = (WORLD_W - x0).min(CHUNK) / scale;
    let ny = (WORLD_H - y0).min(CHUNK) / scale;
    let nz = (WORLD_D - z0).min(CHUNK) / scale;
    let get = |i: i32, j: i32, k: i32| -> Block {
        let mut counts = [0u32; 15];
        for dz in 0..scale {
            for dy in 0..scale {
                for dx in 0..scale {
                    let b = world.get(x0 + i * scale + dx, y0 + j * scale + dy, z0 + k * scale + dz);
                    if b.solid() || b == Block::Water { counts[b.id()] += 1; }
                }
            }
        }
        let mut best = Block::Air;
        let mut best_n = 0;
        for (id, &n) in counts.iter().enumerate() {
            if n > best_n { best_n = n; best = match id {
                1 => Block::Grass, 2 => Block::Dirt, 3 => Block::Stone, 4 => Block::Sand,
                5 => Block::Wood, 6 => Block::Leaves, 7 => Block::Planks, 8 => Block::Brick,
                9 => Block::Glass, 10 => Block::Lava, 11 => Block::Snow, 12 => Block::Water, 13 => Block::Cactus, 14 => Block::Flower, _ => Block::Air,
            }; }
        }
        best
    };
    greedy_mesh(&get, nx as usize, ny as usize, nz as usize,
                vec3(x0 as f32, y0 as f32, z0 as f32), scale as f32)
}

struct Chunks {
    meshes: Vec<[Mesh; 3]>,
}

impl Chunks {
    fn new(world: &World) -> Self {
        let mut meshes = Vec::new();
        for cy in 0..CHUNKS_Y {
            for cz in 0..CHUNKS_Z {
                for cx in 0..CHUNKS_X {
                    meshes.push([
                        build_chunk(world, cx, cy, cz),
                        build_chunk_lod(world, cx, cy, cz, 2),
                        build_chunk_lod(world, cx, cy, cz, 4),
                    ]);
                }
            }
        }
        Chunks { meshes }
    }
    fn idx(cx: i32, cy: i32, cz: i32) -> usize {
        ((cy * CHUNKS_Z + cz) * CHUNKS_X + cx) as usize
    }
    fn rebuild(&mut self, world: &World, cx: i32, cy: i32, cz: i32) {
        if cx < 0 || cx >= CHUNKS_X || cy < 0 || cy >= CHUNKS_Y || cz < 0 || cz >= CHUNKS_Z { return; }
        let i = Self::idx(cx, cy, cz);
        self.meshes[i] = [
            build_chunk(world, cx, cy, cz),
            build_chunk_lod(world, cx, cy, cz, 2),
            build_chunk_lod(world, cx, cy, cz, 4),
        ];
    }
    fn rebuild_around(&mut self, world: &World, x: i32, y: i32, z: i32) {
        let cx = x / CHUNK; let cy = y / CHUNK; let cz = z / CHUNK;
        for dy in -1..=1 {
            for dx in -1..=1 {
                for dz in -1..=1 {
                    self.rebuild(world, cx + dx, cy + dy, cz + dz);
                }
            }
        }
    }
    fn rebuild_cells(&mut self, world: &World, cells: &[(i32, i32, i32)]) {
        let mut seen = std::collections::HashSet::new();
        for &(x, y, z) in cells {
            let cx = x / CHUNK;
            let cy = y / CHUNK;
            let cz = z / CHUNK;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    for dz in -1..=1 {
                        if seen.insert((cx + dx, cy + dy, cz + dz)) {
                            self.rebuild(world, cx + dx, cy + dy, cz + dz);
                        }
                    }
                }
            }
        }
    }
}

struct Player {
    pos: Vec3,
    vel: Vec3,
    yaw: f32,
    pitch: f32,
    on_ground: bool,
}

fn column_top_y(world: &World, x: i32, z: i32) -> i32 {
    let mut y = WORLD_H - 1;
    while y > 0 && world.get(x, y, z) == Block::Air { y -= 1; }
    y
}

fn is_spawn_ground(block: Block) -> bool {
    matches!(block, Block::Grass | Block::Snow | Block::Sand)
}

fn find_spawn_column(world: &World) -> (i32, i32, i32) {
    let cx = WORLD_W / 2;
    let cz = WORLD_D / 2;
    let mut best = (cx, cz, column_top_y(world, cx, cz));
    let mut best_ok = false;
    for dz in -6..=6 {
        for dx in -6..=6 {
            let x = cx + dx;
            let z = cz + dz;
            let top = column_top_y(world, x, z);
            if !is_spawn_ground(world.get(x, top, z)) || top < SEA_LEVEL_Y + 2 {
                continue;
            }
            let mut land_ring = true;
            for oz in -2..=2 {
                for ox in -2..=2 {
                    if ox == 0 && oz == 0 {
                        continue;
                    }
                    let nx = x + ox;
                    let nz = z + oz;
                    let ntop = column_top_y(world, nx, nz);
                    let nblock = world.get(nx, ntop, nz);
                    if !nblock.solid() || nblock == Block::Water {
                        land_ring = false;
                    }
                }
            }
            if land_ring && (!best_ok || top > best.2) {
                best = (x, z, top);
                best_ok = true;
            }
        }
    }
    best
}

fn initial_spawn_yaw(world: &World, cx: i32, cz: i32) -> f32 {
    let dirs: [(i32, i32, f32); 4] = [
        (0, -1, 0.0),
        (1, 0, -std::f32::consts::FRAC_PI_2),
        (0, 1, std::f32::consts::PI),
        (-1, 0, std::f32::consts::FRAC_PI_2),
    ];
    let mut best_yaw = 0.0;
    let mut best_h = i32::MIN;
    for (dx, dz, yaw) in dirs {
        let mut h = i32::MIN;
        for d in 1..=128 {
            let x = cx + dx * d;
            let z = cz + dz * d;
            if x < 0 || z < 0 || x >= WORLD_W || z >= WORLD_D { break; }
            let top = column_top_y(world, x, z);
            if top > h { h = top; }
        }
        if h > best_h { best_h = h; best_yaw = yaw; }
    }
    best_yaw
}

impl Player {
    fn new(world: &World) -> Self {
        let (cx, cz, y) = find_spawn_column(world);
        Player {
            pos: vec3(cx as f32 + 0.5, y as f32 + 1.9, cz as f32 + 0.5),
            vel: vec3(0.0, 0.0, 0.0),
            yaw: initial_spawn_yaw(world, cx, cz),
            pitch: 0.0,
            on_ground: false,
        }
    }
    fn collides(world: &World, x: f32, y: f32, z: f32) -> bool {
        let min_x = x - 0.3; let max_x = x + 0.3;
        let min_y = y - 0.9; let max_y = y + 0.9;
        let min_z = z - 0.3; let max_z = z + 0.3;
        let x0 = min_x.floor() as i32; let x1 = max_x.floor() as i32;
        let y0 = min_y.floor() as i32; let y1 = max_y.floor() as i32;
        let z0 = min_z.floor() as i32; let z1 = max_z.floor() as i32;
        for bx in x0..=x1 {
            for by in y0..=y1 {
                for bz in z0..=z1 {
                    if world.get(bx, by, bz).solid() { return true; }
                }
            }
        }
        false
    }
    fn player_overlaps(player: &Player, bx: i32, by: i32, bz: i32) -> bool {
        let min_x = player.pos.x - 0.3; let max_x = player.pos.x + 0.3;
        let min_y = player.pos.y - 0.9; let max_y = player.pos.y + 0.9;
        let min_z = player.pos.z - 0.3; let max_z = player.pos.z + 0.3;
        (bx as f32 + 1.0 > min_x && (bx as f32) < max_x)
            && (by as f32 + 1.0 > min_y && (by as f32) < max_y)
            && (bz as f32 + 1.0 > min_z && (bz as f32) < max_z)
    }
}

fn raycast_hits(block: Block) -> bool { block != Block::Air }

fn raycast(world: &World, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<(i32, i32, i32, Vec3)> {
    let mut x = origin.x.floor() as i32;
    let mut y = origin.y.floor() as i32;
    let mut z = origin.z.floor() as i32;
    let step_x = if dir.x > 0.0 { 1 } else { -1 };
    let step_y = if dir.y > 0.0 { 1 } else { -1 };
    let step_z = if dir.z > 0.0 { 1 } else { -1 };
    let t_delta_x = if dir.x != 0.0 { (1.0 / dir.x).abs() } else { f32::INFINITY };
    let t_delta_y = if dir.y != 0.0 { (1.0 / dir.y).abs() } else { f32::INFINITY };
    let t_delta_z = if dir.z != 0.0 { (1.0 / dir.z).abs() } else { f32::INFINITY };
    let mut t_max_x = if dir.x > 0.0 { (x as f32 + 1.0 - origin.x) / dir.x } else if dir.x < 0.0 { (origin.x - x as f32) / -dir.x } else { f32::INFINITY };
    let mut t_max_y = if dir.y > 0.0 { (y as f32 + 1.0 - origin.y) / dir.y } else if dir.y < 0.0 { (origin.y - y as f32) / -dir.y } else { f32::INFINITY };
    let mut t_max_z = if dir.z > 0.0 { (z as f32 + 1.0 - origin.z) / dir.z } else if dir.z < 0.0 { (origin.z - z as f32) / -dir.z } else { f32::INFINITY };
    let mut face;
    let mut t = 0.0;
    loop {
        if t > max_dist { return None; }
        if t_max_x < t_max_y && t_max_x < t_max_z {
            x += step_x; t = t_max_x; t_max_x += t_delta_x; face = vec3(-step_x as f32, 0.0, 0.0);
        } else if t_max_y < t_max_z {
            y += step_y; t = t_max_y; t_max_y += t_delta_y; face = vec3(0.0, -step_y as f32, 0.0);
        } else {
            z += step_z; t = t_max_z; t_max_z += t_delta_z; face = vec3(0.0, 0.0, -step_z as f32);
        }
        if !World::in_bounds(x, y, z) { return None; }
        if raycast_hits(world.get(x, y, z)) {
            return Some((x, y, z, face));
        }
    }
}

fn chunk_passes_cull(dist: f32, to_dot_fwd: f32, chunk_radius: f32, render_dist: f32) -> bool {
    dist - chunk_radius <= render_dist && to_dot_fwd >= -chunk_radius
}

fn sky_color_at_time_of_day(time_of_day_fraction: f32) -> Color {
    let t = time_of_day_fraction.rem_euclid(1.0);
    let factor = (1.0 - (2.0 * std::f32::consts::PI * t).cos()) / 2.0;
    let night = Color::new(0.02, 0.02, 0.08, 1.0);
    let day = Color::new(0.5, 0.7, 1.0, 1.0);
    Color::new(
        night.r + (day.r - night.r) * factor,
        night.g + (day.g - night.g) * factor,
        night.b + (day.b - night.b) * factor,
        1.0,
    )
}

fn clock_label(time_of_day_fraction: f32) -> String {
    let minutes = (time_of_day_fraction.rem_euclid(1.0) * 24.0 * 60.0) as u32;
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

const CLOUD_COUNT: i32 = 24;

fn cloud_position(index: i32, drift: f32) -> Vec3 {
    let base_x = hash2(index * 31 + 5, 7) * WORLD_W as f32;
    let x = (base_x + drift).rem_euclid(WORLD_W as f32);
    let z = hash2(index * 17 + 3, 11) * WORLD_D as f32;
    let y = 48.0 + hash2(index * 13 + 9, 17) * 8.0;
    vec3(x, y, z)
}

fn sun_screen_position(time_of_day: f32, sw: f32, sh: f32) -> Option<(f32, f32)> {
    let p = (time_of_day - 0.25) / 0.5;
    if !(0.0..=1.0).contains(&p) { return None; }
    let x = sw * p;
    let y = sh * 0.85 - (p * std::f32::consts::PI).sin() * sh * 0.7;
    Some((x, y))
}

fn moon_screen_position(time_of_day: f32, sw: f32, sh: f32) -> Option<(f32, f32)> {
    let t = (time_of_day + 0.5).rem_euclid(1.0);
    let p = (t - 0.25) / 0.5;
    if !(0.0..=1.0).contains(&p) { return None; }
    let x = sw * p;
    let y = sh * 0.85 - (p * std::f32::consts::PI).sin() * sh * 0.7;
    Some((x, y))
}

fn night_factor_at_time_of_day(time_of_day: f32) -> f32 {
    let t = time_of_day.rem_euclid(1.0);
    let factor = (1.0 - (2.0 * std::f32::consts::PI * t).cos()) / 2.0;
    1.0 - factor
}

fn horizontal_speed_for(sprinting: bool) -> f32 {
    if sprinting { BASE_SPEED * SPRINT_MULTIPLIER } else { BASE_SPEED }
}

fn water_gravity_step(velocity_y: f32, dt: f32, in_water: bool, want_up: bool, on_ground: bool) -> f32 {
    if in_water {
        if want_up { return SWIM_UP_SPEED; }
        (velocity_y + WATER_GRAVITY * dt).max(WATER_TERMINAL_FALL_SPEED)
    } else {
        if want_up && on_ground { return JUMP_SPEED; }
        velocity_y - 22.0 * dt
    }
}

fn fly_vertical_velocity(want_up: bool, want_down: bool) -> f32 {
    if want_up { FLY_VERTICAL_SPEED } else if want_down { -FLY_VERTICAL_SPEED } else { 0.0 }
}

fn help_panel_layout(sw: f32, sh: f32) -> (f32, f32, f32, f32) {
    let w = 460.0f32.min(sw - 20.0);
    let h = 300.0f32.min(sh - 20.0);
    (sw / 2.0 - w / 2.0, sh / 2.0 - h / 2.0, w, h)
}

fn cycle_selection(current: usize, delta: isize, len: usize) -> usize {
    if len == 0 { return 0; }
    ((current as isize + delta) % len as isize + len as isize) as usize % len
}

const RENDER_DISTANCE_PRESETS: [f32; 3] = [100.0, 150.0, 200.0];

fn lod_level_for_distance(distance: f32, render_distance: f32) -> usize {
    let near = render_distance * 0.2;
    let mid = render_distance * 0.475;
    if distance < near { 0 } else if distance < mid { 1 } else { 2 }
}

fn next_render_distance(current: f32, presets: &[f32]) -> f32 {
    if presets.is_empty() { return current; }
    match presets.iter().position(|&d| d == current) {
        Some(i) => presets[(i + 1) % presets.len()],
        None => presets[0],
    }
}

fn palette_index_of(palette: &[(Block, &str)], block: Block) -> Option<usize> {
    palette.iter().position(|(b, _)| *b == block)
}

struct DebrisParticle {
    pos: Vec3,
    vel: Vec3,
    life: f32,
    color: Color,
}

fn spawn_debris(particles: &mut Vec<DebrisParticle>, center: Vec3, color: Color) {
    for i in 0..DEBRIS_PER_BREAK {
        let angle = i as f32 / DEBRIS_PER_BREAK as f32 * std::f32::consts::TAU;
        let speed = 2.0 + (i % 3) as f32 * 0.6;
        particles.push(DebrisParticle {
            pos: center,
            vel: vec3(angle.cos() * speed, 2.5 + (i % 2) as f32, angle.sin() * speed),
            life: DEBRIS_LIFETIME,
            color,
        });
    }
}

fn update_debris(particles: &mut Vec<DebrisParticle>, dt: f32) {
    for p in particles.iter_mut() {
        p.vel.y -= 12.0 * dt;
        p.pos += p.vel * dt;
        p.life -= dt;
    }
    particles.retain(|p| p.life > 0.0);
}

fn conf() -> Conf {
    Conf {
        window_title: "Voxel Game".to_string(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    }
}

fn player_state_text(pos: Vec3, yaw: f32, pitch: f32, time_of_day: f32) -> String {
    format!("{:.3} {:.3} {:.3} {:.4} {:.4} {:.5}", pos.x, pos.y, pos.z, yaw, pitch, time_of_day)
}

fn parse_player_state(text: &str) -> Option<(f32, f32, f32, f32, f32, f32)> {
    let mut parts = text.split_whitespace();
    let x: f32 = parts.next()?.parse().ok()?;
    let y: f32 = parts.next()?.parse().ok()?;
    let z: f32 = parts.next()?.parse().ok()?;
    let yaw: f32 = parts.next()?.parse().ok()?;
    let pitch: f32 = parts.next()?.parse().ok()?;
    let time_of_day: f32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((x, y, z, yaw, pitch, time_of_day))
}

// ---- Touch controls ----

const TOUCH_PALETTE_CELL: f32 = 26.0;
const TOUCH_PALETTE_GAP: f32 = 3.0;
const TOUCH_PALETTE_ORIGIN: Vec2 = Vec2::new(10.0, 10.0);

#[derive(Clone, Copy, Debug, PartialEq)]
struct TouchUiLayout {
    joystick_center: Vec2,
    joystick_radius: f32,
    break_center: Vec2,
    break_radius: f32,
    place_center: Vec2,
    place_radius: f32,
    jump_center: Vec2,
    jump_radius: f32,
    palette_origin: Vec2,
}

fn touch_ui_layout(sw: f32, sh: f32) -> TouchUiLayout {
    let min_dim = sw.min(sh);
    let margin = 24.0;
    let joy_radius = (min_dim * 0.16).clamp(48.0, 96.0);
    let joystick_center = vec2(margin + joy_radius, sh - margin - joy_radius);
    let break_radius = (min_dim * 0.10).clamp(30.0, 56.0) * 1.25;
    let break_center = vec2(sw - margin - break_radius, sh - margin - break_radius);
    let place_radius = break_radius * 0.75;
    let place_center = vec2(break_center.x - 2.6 * break_radius, break_center.y);
    let jump_radius = break_radius * 0.75;
    let jump_center = vec2(break_center.x, break_center.y - (break_radius + jump_radius + 12.0));
    TouchUiLayout {
        joystick_center,
        joystick_radius: joy_radius,
        break_center,
        break_radius,
        place_center,
        place_radius,
        jump_center,
        jump_radius,
        palette_origin: TOUCH_PALETTE_ORIGIN,
    }
}

fn virtual_joystick_axis(anchor: Vec2, current: Vec2, radius: f32) -> Vec2 {
    let d = current - anchor;
    let len = d.length();
    if len <= radius * 0.15 { return vec2(0.0, 0.0); }
    let clamped = d.clamp_length_max(radius);
    let axis = clamped / radius;
    vec2(axis.x, -axis.y) // y positive = forward (up on screen)
}

fn circle_hit(position: Vec2, center: Vec2, radius: f32) -> bool {
    position.distance(center) <= radius
}

fn palette_cell_at(position: Vec2, origin: Vec2, cell_count: usize) -> Option<usize> {
    let cell = TOUCH_PALETTE_CELL + TOUCH_PALETTE_GAP;
    let rel = position - origin;
    if rel.x < 0.0 || rel.y < 0.0 { return None; }
    let col = (rel.x / cell).floor() as i32;
    let row = (rel.y / cell).floor() as i32;
    if row != 0 || col < 0 || col >= cell_count as i32 { return None; }
    let cell_rel_x = rel.x - col as f32 * cell;
    let cell_rel_y = rel.y - row as f32 * cell;
    if cell_rel_x > TOUCH_PALETTE_CELL || cell_rel_y > TOUCH_PALETTE_CELL { return None; }
    Some(col as usize)
}

#[derive(Default)]
struct TouchControls {
    enabled: bool,
    move_touch_id: Option<u64>,
    move_anchor: Vec2,
    move_axis: Vec2,
    look_touch_id: Option<u64>,
    look_last: Vec2,
    look_delta: Vec2,
    break_held: bool,
    break_touch_id: Option<u64>,
    place_requested: bool,
    jump_held: bool,
    jump_touch_id: Option<u64>,
}

impl TouchControls {
    fn update(&mut self, touches: &[Touch], layout: &TouchUiLayout, sw: f32, sh: f32, palette_count: usize) -> Option<usize> {
        let mut palette_select = None;
        for t in touches {
            match t.phase {
                TouchPhase::Started => {
                    self.enabled = true;
                    let pos = t.position;
                    if circle_hit(pos, layout.break_center, layout.break_radius) {
                        self.break_held = true;
                        self.break_touch_id = Some(t.id);
                    } else if circle_hit(pos, layout.place_center, layout.place_radius) {
                        self.place_requested = true;
                    } else if circle_hit(pos, layout.jump_center, layout.jump_radius) {
                        self.jump_held = true;
                        self.jump_touch_id = Some(t.id);
                    } else if let Some(i) = palette_cell_at(pos, layout.palette_origin, palette_count) {
                        palette_select = Some(i);
                    } else if pos.x < sw * 0.45 && pos.y > sh * 0.35 {
                        self.move_touch_id = Some(t.id);
                        self.move_anchor = pos;
                        self.move_axis = vec2(0.0, 0.0);
                    } else {
                        self.look_touch_id = Some(t.id);
                        self.look_last = pos;
                    }
                }
                TouchPhase::Moved | TouchPhase::Stationary => {
                    if Some(t.id) == self.move_touch_id {
                        self.move_axis = virtual_joystick_axis(self.move_anchor, t.position, layout.joystick_radius);
                    }
                    if Some(t.id) == self.look_touch_id {
                        self.look_delta += t.position - self.look_last;
                        self.look_last = t.position;
                    }
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    if Some(t.id) == self.move_touch_id {
                        self.move_touch_id = None;
                        self.move_axis = vec2(0.0, 0.0);
                    }
                    if Some(t.id) == self.look_touch_id {
                        self.look_touch_id = None;
                    }
                    if Some(t.id) == self.break_touch_id {
                        self.break_held = false;
                        self.break_touch_id = None;
                    }
                    if Some(t.id) == self.jump_touch_id {
                        self.jump_held = false;
                        self.jump_touch_id = None;
                    }
                }
            }
        }
        palette_select
    }
}

fn main() {
    macroquad::Window::from_config(conf(), async {
    let t_gen = get_time();
    let mut world = World::generate();
    let gen_ms = (get_time() - t_gen) * 1000.0;
    let mut player = Player::new(&world);
    let mut minimap_image = Image::gen_image_color(MINIMAP_SIZE as u16, MINIMAP_SIZE as u16, Color::new(0.06, 0.06, 0.12, 1.0));
    fill_minimap_image(&mut minimap_image, &world);
    let mut minimap_texture = Texture2D::from_image(&minimap_image);
    let break_sound = load_sound_from_bytes(&tone_wav_bytes(200.0, 0.08)).await.ok();
    let place_sound = load_sound_from_bytes(&tone_wav_bytes(330.0, 0.08)).await.ok();
    let t_mesh = get_time();
    let mut chunks = Chunks::new(&world);
    let mesh_ms = (get_time() - t_mesh) * 1000.0;
    eprintln!("startup: generate {:.1} ms, mesh {:.1} ms, chunks {}", gen_ms, mesh_ms, CHUNKS_X * CHUNKS_Y * CHUNKS_Z);
    let palette: Vec<(Block, &str)> = vec![
        (Block::Grass, "Grass"), (Block::Dirt, "Dirt"), (Block::Stone, "Stone"),
        (Block::Sand, "Sand"), (Block::Wood, "Wood"), (Block::Leaves, "Leaves"),
        (Block::Planks, "Planks"),
        (Block::Brick, "Brick"), (Block::Glass, "Glass"),
        (Block::Lava, "Lava"), (Block::Snow, "Snow"), (Block::Water, "Water"),
    ];
    let mut selected_idx = 0usize;
    let mut show_help = false;
    let mut toast: Option<(String, f32)> = None;
    let mut started = false;
    let mut touch_controls = TouchControls::default();
    let mut fly_mode = false;
    let mut paused = false;
    let mut fullscreen = false;
    let mut render_dist = RENDER_DIST;
    let mut mobile_view_applied = false;
    let mut camera = Camera3D::default();
    camera.fovy = 70.0f32.to_radians();
    camera.z_far = 200.0;
    camera.up = vec3(0.0, 1.0, 0.0);

    let mut last_break = 0.0f64;
    let mut last_place = 0.0f64;
    let mut elapsed = 0.0f32;
    let mut water_timer = 0.0f32;
    let mut debris: Vec<DebrisParticle> = Vec::new();
    let mut perf_timer = 0.0f32;
    let mut perf_frames = 0u32;
    let mut perf_dt = 0.0f32;
    let mut perf_water_max_ms = 0.0f32;

    #[cfg(not(target_arch = "wasm32"))]
    set_cursor_grab(true);

    loop {
        let dt = get_frame_time().min(0.05);
        elapsed += dt;
        if !paused { water_timer += dt; }
        perf_timer += dt;
        perf_frames += 1;
        perf_dt += dt;
        if !paused && water_timer >= WATER_FLOW_TICK_SECONDS {
            water_timer -= WATER_FLOW_TICK_SECONDS;
            let tick_start = get_time();
            let water: Vec<(i32, i32, i32)> = world.water_cells.iter().copied().collect();
            let fall_targets = water_fall_moves_from(&world, &water, WATER_FLOW_MAX_CELLS_PER_TICK);
            let fall_set: std::collections::HashSet<(i32, i32, i32)> = fall_targets.iter().copied().collect();
            let mut changed_cells: Vec<(i32, i32, i32)> = Vec::new();
            for &(x, y, z) in &fall_targets {
                world.set(x, y - 1, z, Block::Water);
                world.set(x, y, z, Block::Air);
                changed_cells.push((x, y - 1, z));
                changed_cells.push((x, y, z));
            }
            let mut water: Vec<(i32, i32, i32)> = water.into_iter().filter(|c| !fall_set.contains(c)).collect();
            for &(x, y, z) in &fall_targets {
                water.push((x, y - 1, z));
            }
            let targets = water_flow_targets_from(&world, &water, WATER_FLOW_MAX_CELLS_PER_TICK);
            for (x, y, z) in targets {
                if world.flow_water_into(x, y, z) {
                    changed_cells.push((x, y, z));
                }
            }
            if !changed_cells.is_empty() {
                chunks.rebuild_cells(&world, &changed_cells);
            }
            let tick_ms = ((get_time() - tick_start) * 1000.0) as f32;
            if tick_ms > perf_water_max_ms { perf_water_max_ms = tick_ms; }
        }
        update_debris(&mut debris, dt);
        let time_of_day = (elapsed / DAY_LENGTH_SECONDS).rem_euclid(1.0);
        clear_background(sky_color_at_time_of_day(time_of_day));

        let sw = screen_width();
        let sh = screen_height();
        let touch_layout = touch_ui_layout(sw, sh);
        let touch_list = touches();
        if let Some(i) = touch_controls.update(&touch_list, &touch_layout, sw, sh, palette.len()) {
            selected_idx = i;
        }
        let touch_mode = touch_controls.enabled;
        if touch_mode && !mobile_view_applied && render_dist == RENDER_DIST {
            render_dist = 100.0;
            mobile_view_applied = true;
            toast = Some(("Mobile view distance: 100".to_string(), TOAST_SECONDS));
        }
        if let Some((sx, sy)) = sun_screen_position(time_of_day, sw, sh) {
            draw_circle(sx, sy, 30.0, Color::new(1.0, 0.95, 0.5, 1.0));
        }
        if let Some((mx, my)) = moon_screen_position(time_of_day, sw, sh) {
            draw_circle(mx, my, 22.0, Color::new(0.9, 0.9, 1.0, 1.0));
        }
        let night = night_factor_at_time_of_day(time_of_day);
        if night > 0.05 {
            for i in 0..80 {
                let x = hash2(i * 17 + 3, 11) * sw;
                let y = hash2(i * 31 + 7, 23) * sh * 0.6;
                draw_circle(x, y, 1.5, Color::new(1.0, 1.0, 1.0, night));
            }
        }

        if is_key_pressed(KeyCode::Escape) || is_quit_requested() { break; }
        #[cfg(target_arch = "wasm32")]
        if is_key_pressed(KeyCode::F5) {
            toast = Some(("save not available in browser".to_string(), TOAST_SECONDS));
        }
        #[cfg(not(target_arch = "wasm32"))]
        if is_key_pressed(KeyCode::F5) {
            let bytes = voxels_to_save_bytes(&world.blocks);
            let _ = std::fs::write(WORLD_STATE_PATH, player_state_text(player.pos, player.yaw, player.pitch, elapsed / DAY_LENGTH_SECONDS));
            match std::fs::write(WORLD_SAVE_PATH, &bytes) {
                Ok(()) => {
                    eprintln!("saved world to {} ({} bytes)", WORLD_SAVE_PATH, bytes.len());
                    toast = Some((format!("Saved world ({} bytes)", bytes.len()), TOAST_SECONDS));
                }
                Err(e) => {
                    eprintln!("save failed: {}", e);
                    toast = Some((format!("Save failed: {}", e), TOAST_SECONDS));
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        if is_key_pressed(KeyCode::F6) {
            toast = Some(("screenshot not available in browser".to_string(), TOAST_SECONDS));
        }
        #[cfg(not(target_arch = "wasm32"))]
        if is_key_pressed(KeyCode::F6) {
            get_screen_data().export_png("screenshot.png");
            toast = Some(("Saved screenshot.png".to_string(), TOAST_SECONDS));
        }
        #[cfg(target_arch = "wasm32")]
        if is_key_pressed(KeyCode::F9) {
            toast = Some(("load not available in browser".to_string(), TOAST_SECONDS));
        }
        #[cfg(not(target_arch = "wasm32"))]
        if is_key_pressed(KeyCode::F9) {
            match std::fs::read(WORLD_SAVE_PATH) {
                Ok(bytes) => {
                    let expected = (WORLD_W * WORLD_H * WORLD_D) as usize;
                    if bytes.len() != expected {
                        eprintln!("load failed: {} has {} bytes, expected {}", WORLD_SAVE_PATH, bytes.len(), expected);
                        toast = Some(("Load failed: wrong file size".to_string(), TOAST_SECONDS));
                    } else if let Some(voxels) = save_bytes_to_voxels(&bytes) {
                        world.blocks = voxels;
                        world.rebuild_water_index();
                        chunks = Chunks::new(&world);
                        eprintln!("loaded world from {}", WORLD_SAVE_PATH);
                        fill_minimap_image(&mut minimap_image, &world);
                        minimap_texture = Texture2D::from_image(&minimap_image);
                        player = Player::new(&world);
                        water_timer = 0.0;
                        if let Ok(text) = std::fs::read_to_string(WORLD_STATE_PATH) {
                            if let Some((x, y, z, yaw, pitch, time_of_day)) = parse_player_state(&text) {
                                player.pos = vec3(x, y, z);
                                player.yaw = yaw;
                                player.pitch = pitch;
                                elapsed = time_of_day * DAY_LENGTH_SECONDS;
                            }
                        }
                        toast = Some(("Loaded world".to_string(), TOAST_SECONDS));
                    } else {
                        eprintln!("load failed: invalid block id in {}", WORLD_SAVE_PATH);
                        toast = Some(("Load failed: invalid block id".to_string(), TOAST_SECONDS));
                    }
                }
                Err(e) => {
                    eprintln!("load failed: {}", e);
                    toast = Some((format!("Load failed: {}", e), TOAST_SECONDS));
                }
            }
        }
        if is_key_pressed(KeyCode::Key1) { selected_idx = 0; }
        if is_key_pressed(KeyCode::Key2) { selected_idx = 1; }
        if is_key_pressed(KeyCode::Key3) { selected_idx = 2; }
        if is_key_pressed(KeyCode::Key4) { selected_idx = 3; }
        if is_key_pressed(KeyCode::Key5) { selected_idx = 4; }
        if is_key_pressed(KeyCode::Key6) { selected_idx = 5; }
        if is_key_pressed(KeyCode::Key7) { selected_idx = 6; }
        if is_key_pressed(KeyCode::Key8) { selected_idx = 7; }
        if is_key_pressed(KeyCode::Key9) { selected_idx = 8; }
        if is_key_pressed(KeyCode::Key0) { selected_idx = 9; }
        if is_key_pressed(KeyCode::H) { show_help = !show_help; }
        if is_key_pressed(KeyCode::P) { paused = !paused; }
        if is_key_pressed(KeyCode::F11) { fullscreen = !fullscreen; set_fullscreen(fullscreen); }
        if is_key_pressed(KeyCode::F2) { render_dist = next_render_distance(render_dist, &RENDER_DISTANCE_PRESETS); }
        if is_key_pressed(KeyCode::F) { fly_mode = !fly_mode; }
        let (_, wheel_y) = mouse_wheel();
        if wheel_y != 0.0 {
            selected_idx = cycle_selection(selected_idx, if wheel_y > 0.0 { -1 } else { 1 }, palette.len());
        }
        let selected_block = palette[selected_idx].0;
        let selected_name = palette[selected_idx].1;

        if !paused {
            if touch_mode {
                let ld = touch_controls.look_delta;
                touch_controls.look_delta = vec2(0.0, 0.0);
                player.yaw -= ld.x * 0.005;
                player.pitch -= ld.y * 0.005;
                player.pitch = player.pitch.clamp(-1.5, 1.5);
            } else {
                let md = mouse_delta_position();
                player.yaw -= md.x * 0.003;
                player.pitch -= md.y * 0.003;
                player.pitch = player.pitch.clamp(-1.5, 1.5);
            }

            let forward = vec3(-player.yaw.sin(), 0.0, -player.yaw.cos());
            let right = vec3(player.yaw.cos(), 0.0, -player.yaw.sin());
            let mut move_dir = vec3(0.0, 0.0, 0.0);
            if touch_mode {
                let axis = touch_controls.move_axis;
                move_dir += forward * axis.y + right * axis.x;
                if move_dir.length() > 1.0 { move_dir = move_dir.normalize(); }
            } else {
                if is_key_down(KeyCode::W) { move_dir += forward; }
                if is_key_down(KeyCode::S) { move_dir -= forward; }
                if is_key_down(KeyCode::D) { move_dir += right; }
                if is_key_down(KeyCode::A) { move_dir -= right; }
                if move_dir.length() > 0.0 { move_dir = move_dir.normalize(); }
            }
            let feet_y = player.pos.y - 0.9;
            let in_water = world.get(player.pos.x.floor() as i32, feet_y.floor() as i32, player.pos.z.floor() as i32) == Block::Water;
            let mut speed = if fly_mode { FLY_SPEED } else { horizontal_speed_for(is_key_down(KeyCode::LeftShift)) };
            if in_water && !fly_mode { speed *= WATER_MOVE_FACTOR; }
            player.vel.x = move_dir.x * speed;
            player.vel.z = move_dir.z * speed;
            let want_up = is_key_down(KeyCode::Space) || touch_controls.jump_held;
            if fly_mode {
                player.vel.y = fly_vertical_velocity(want_up, is_key_down(KeyCode::LeftControl));
                player.on_ground = false;
            } else {
                player.vel.y = water_gravity_step(player.vel.y, dt, in_water, want_up, player.on_ground);
                if want_up && (in_water || player.on_ground) { player.on_ground = false; }
            }

            let new_pos = player.pos + player.vel * dt;
            if !Player::collides(&world, new_pos.x, player.pos.y, player.pos.z) { player.pos.x = new_pos.x; }
            if !Player::collides(&world, player.pos.x, player.pos.y, new_pos.z) { player.pos.z = new_pos.z; }
            if !Player::collides(&world, player.pos.x, new_pos.y, player.pos.z) {
                player.pos.y = new_pos.y;
                player.on_ground = false;
            } else {
                if player.vel.y < 0.0 { player.on_ground = true; }
                player.vel.y = 0.0;
            }
            let feet = player.pos.y - 0.9;
            if Player::collides(&world, player.pos.x, feet - 0.05, player.pos.z) { player.on_ground = true; }
            if fell_out_of_world(player.pos) {
                player = Player::new(&world);
                toast = Some(("Returned to spawn".to_string(), TOAST_SECONDS));
            }
        }

        let eye = player.pos;
        let dir = vec3(
            -player.yaw.sin() * player.pitch.cos(),
            player.pitch.sin(),
            -player.yaw.cos() * player.pitch.cos(),
        );
        camera.position = eye;
        camera.target = eye + dir;
        set_camera(&camera);

        let was_started = started;
        if !started && (touch_controls.enabled || start_on_click(is_mouse_button_pressed(MouseButton::Left), is_mouse_button_pressed(MouseButton::Right))) { started = true; }

        let hit = raycast(&world, eye, dir, VIEW_DIST as f32);

        let now = get_time();
        if was_started && !paused && (touch_controls.break_held || (!touch_mode && is_mouse_button_down(MouseButton::Left))) && now - last_break > 0.25 {
            if let Some((hx, hy, hz, _)) = hit {
                let broken_color = world.get(hx, hy, hz).color();
                let above = world.get(hx, hy + 1, hz);
                let beside_water = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dz)| world.get(hx + dx, hy, hz + dz) == Block::Water);
                world.set(hx, hy, hz, broken_cell_becomes(above, beside_water, hy <= SEA_LEVEL_Y));
                chunks.rebuild_around(&world, hx, hy, hz);
                last_break = now;
                spawn_debris(&mut debris, vec3(hx as f32 + 0.5, hy as f32 + 0.5, hz as f32 + 0.5), broken_color);
                if let Some(sound) = &break_sound {
                    play_sound(sound, PlaySoundParams { looped: false, volume: 0.4 });
                }
            }
        }
        if was_started && !paused && (touch_controls.place_requested || (!touch_mode && is_mouse_button_pressed(MouseButton::Right))) && now - last_place > 0.25 {
            if let Some((hx, hy, hz, face)) = hit {
                let nx = hx as f32 + 0.5 + face.x;
                let ny = hy as f32 + 0.5 + face.y;
                let nz = hz as f32 + 0.5 + face.z;
                let (px, py, pz) = (nx.floor() as i32, ny.floor() as i32, nz.floor() as i32);
                if placement_target_is_free(world.get(px, py, pz)) && !Player::player_overlaps(&player, px, py, pz) {
                    world.set(px, py, pz, selected_block);
                    chunks.rebuild_around(&world, px, py, pz);
                    last_place = now;
                    if let Some(sound) = &place_sound {
                        play_sound(sound, PlaySoundParams { looped: false, volume: 0.4 });
                    }
                }
            }
        }
        touch_controls.place_requested = false;
        if was_started && !paused && is_mouse_button_pressed(MouseButton::Middle) {
            if let Some((hx, hy, hz, _)) = hit {
                let looked_at = world.get(hx, hy, hz);
                if let Some(i) = palette_index_of(&palette, looked_at) {
                    selected_idx = i;
                }
            }
        }

        // render chunks: distance + frustum cull
        let fwd = dir.normalize();
        let chunk_radius = CHUNK as f32 * 1.5;
        let mut chunks_drawn = 0usize;
        let total_chunks = (CHUNKS_X * CHUNKS_Y * CHUNKS_Z) as usize;
        for cy in 0..CHUNKS_Y {
            for cz in 0..CHUNKS_Z {
                for cx in 0..CHUNKS_X {
                    let center = vec3(
                        (cx * CHUNK + CHUNK / 2) as f32,
                        (cy * CHUNK + CHUNK / 2) as f32,
                        (cz * CHUNK + CHUNK / 2) as f32,
                    );
                    let to = center - eye;
                    let dist = to.length();
                    if !chunk_passes_cull(dist, to.dot(fwd), chunk_radius, render_dist) { continue; }
                    let level = lod_level_for_distance(dist, render_dist);
                    let mesh = &chunks.meshes[Chunks::idx(cx, cy, cz)][level];
                    if mesh.vertices.is_empty() { continue; }
                    draw_mesh(mesh);
                    chunks_drawn += 1;
                }
            }
        }

        let cloud_drift = elapsed * 1.5;
        for i in 0..CLOUD_COUNT {
            let p = cloud_position(i, cloud_drift);
            let cloud_color = Color::new(1.0, 1.0, 1.0, 0.75);
            draw_cube(p, vec3(14.0, 2.0, 10.0), None, cloud_color);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            draw_cube(p + vec3(5.0 * side, 1.5, 2.0), vec3(7.0, 2.0, 7.0), None, cloud_color);
            draw_cube(p + vec3(-3.0 * side, 1.0, -2.5), vec3(5.0, 1.5, 5.0), None, cloud_color);
        }

        if let Some((hx, hy, hz, _)) = hit {
            draw_cube_wires(vec3(hx as f32 + 0.5, hy as f32 + 0.5, hz as f32 + 0.5), vec3(1.02, 1.02, 1.02), WHITE);
        }

        for p in &debris {
            let alpha = (p.life / DEBRIS_LIFETIME).clamp(0.0, 1.0);
            let color = Color::new(p.color.r, p.color.g, p.color.b, alpha);
            draw_cube(p.pos, vec3(0.18, 0.18, 0.18), None, color);
        }

        // 2D HUD
        set_default_camera();
        let (sw, sh) = (screen_width(), screen_height());
        let night = night_factor_at_time_of_day(time_of_day);
        if night > 0.01 {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.02, 0.08, 0.55 * night));
        }
        let eye_in_water = world.get(player.pos.x.floor() as i32, player.pos.y.floor() as i32, player.pos.z.floor() as i32) == Block::Water;
        if let Some(tint) = underwater_tint(eye_in_water) {
            draw_rectangle(0.0, 0.0, sw, sh, tint);
        }
        draw_line(sw / 2.0 - 8.0, sh / 2.0, sw / 2.0 + 8.0, sh / 2.0, 2.0, WHITE);
        draw_line(sw / 2.0, sh / 2.0 - 8.0, sw / 2.0, sh / 2.0 + 8.0, 2.0, WHITE);
        let compact = sw < 700.0;
        if touch_mode {
            // palette strip top-left
            let origin = touch_layout.palette_origin;
            for (i, (block, _)) in palette.iter().enumerate() {
                let cell_x = origin.x + i as f32 * (TOUCH_PALETTE_CELL + TOUCH_PALETTE_GAP);
                draw_rectangle(cell_x, origin.y, TOUCH_PALETTE_CELL, TOUCH_PALETTE_CELL, block.color());
                if i == selected_idx {
                    draw_rectangle_lines(cell_x - 1.0, origin.y - 1.0, TOUCH_PALETTE_CELL + 2.0, TOUCH_PALETTE_CELL + 2.0, 2.0, WHITE);
                }
            }
            // joystick
            let jc = if touch_controls.move_touch_id.is_some() { touch_controls.move_anchor } else { touch_layout.joystick_center };
            let jr = touch_layout.joystick_radius;
            draw_circle(jc.x, jc.y, jr, Color::new(0.0, 0.0, 0.0, 0.35));
            draw_circle_lines(jc.x, jc.y, jr, 2.0, Color::new(1.0, 1.0, 1.0, 0.6));
            let knob = jc + vec2(touch_controls.move_axis.x, -touch_controls.move_axis.y) * jr;
            draw_circle(knob.x, knob.y, jr * 0.4, Color::new(1.0, 1.0, 1.0, 0.7));
            // buttons
            let draw_button = |center: Vec2, radius: f32, label: &str| {
                draw_circle(center.x, center.y, radius, Color::new(0.0, 0.0, 0.0, 0.55));
                draw_circle_lines(center.x, center.y, radius, 2.0, WHITE);
                let size = (radius * 0.42).max(12.0);
                let tw = label.chars().count() as f32 * size * 0.55;
                draw_text(label, center.x - tw / 2.0, center.y + size * 0.35, size, WHITE);
            };
            draw_button(touch_layout.break_center, touch_layout.break_radius, "Break");
            draw_button(touch_layout.place_center, touch_layout.place_radius, "Place");
            draw_button(touch_layout.jump_center, touch_layout.jump_radius, "Jump");
        } else {
            draw_rectangle(10.0, sh - 56.0, 364.0, 40.0, Color::new(0.0, 0.0, 0.0, 0.6));
            for (i, (block, _)) in palette.iter().enumerate() {
                let cell_x = 16.0 + i as f32 * 29.0;
                draw_rectangle(cell_x, sh - 50.0, 25.0, 28.0, block.color());
                if i == selected_idx {
                    draw_rectangle_lines(cell_x - 1.0, sh - 51.0, 27.0, 30.0, 2.0, WHITE);
                }
            }
            draw_text(&format!("{}  [{}]", selected_name, selected_idx + 1), 384.0, sh - 28.0, 20.0, WHITE);
            draw_text("WASD move  Shift sprint  Space jump  LMB break  RMB place  1-9 select  Esc quit  F fly", 10.0, 24.0, 16.0, WHITE);
        }
        let fps_text = format!("FPS: {}", get_fps());
        let chunks_text = format!("chunks drawn: {} / {}   view {}", chunks_drawn, total_chunks, render_dist as i32);
        if compact {
            draw_text(&fps_text, sw - 10.0 - fps_text.chars().count() as f32 * 14.0 * 0.55, 62.0, 14.0, WHITE);
            draw_text(&chunks_text, sw - 10.0 - chunks_text.chars().count() as f32 * 14.0 * 0.55, 80.0, 14.0, WHITE);
        } else {
            draw_text(&fps_text, sw - 150.0, 24.0, 20.0, WHITE);
            draw_text(&chunks_text, sw - 310.0, 46.0, 16.0, WHITE);
        }
        let clock_text = clock_label(time_of_day);
        if compact {
            draw_text(&clock_text, sw - 10.0 - clock_text.chars().count() as f32 * 14.0 * 0.55, 98.0, 14.0, WHITE);
        } else {
            draw_text(&clock_text, sw - 150.0, 68.0, 16.0, WHITE);
        }
        if !touch_mode {
            let coords_text = format!("x {:.1}  y {:.1}  z {:.1}", player.pos.x, player.pos.y, player.pos.z);
            draw_text(&coords_text, 10.0, sh - 70.0, 16.0, WHITE);
        }
        if !compact && !touch_mode {
            let map_x = sw - 172.0;
            let map_y = 92.0;
            draw_texture_ex(&minimap_texture, map_x, map_y, WHITE, DrawTextureParams { dest_size: Some(vec2(160.0, 160.0)), ..Default::default() });
            draw_rectangle_lines(map_x - 1.0, map_y - 1.0, 162.0, 162.0, 1.0, WHITE);
            let player_dot_x = map_x + player.pos.x / WORLD_W as f32 * 160.0;
            let player_dot_z = map_y + player.pos.z / WORLD_D as f32 * 160.0;
            draw_circle(player_dot_x, player_dot_z, 3.0, RED);
        }

        if !started {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.55));
            let title = "VOXEL WORLD";
            let title_size = 48.0;
            let title_x = sw / 2.0 - (title.chars().count() as f32 * title_size * 0.55) / 2.0;
            draw_text(title, title_x, sh * 0.32, title_size, WHITE);
            let start = "Click or tap to start";
            let start_size = 24.0;
            let start_x = sw / 2.0 - (start.chars().count() as f32 * start_size * 0.55) / 2.0;
            draw_text(start, start_x, sh * 0.45, start_size, WHITE);
            let (hint1, hint2) = if touch_mode {
                ("Joystick move - drag right side to look - buttons break/place/jump", "")
            } else {
                ("WASD move   Space jump   F fly   Shift sprint", "H controls   F5 save   F9 load   P pause   Esc quit")
            };
            let hint_size = if touch_mode { 13.0 } else { 18.0 };
            let hint1_x = sw / 2.0 - (hint1.chars().count() as f32 * hint_size * 0.55) / 2.0;
            let hint2_x = sw / 2.0 - (hint2.chars().count() as f32 * hint_size * 0.55) / 2.0;
            draw_text(hint1, hint1_x, sh * 0.55, hint_size, WHITE);
            if !hint2.is_empty() {
                draw_text(hint2, hint2_x, sh * 0.62, hint_size, WHITE);
            }
        }

        if paused_overlay_visible(started, paused) {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.4));
            let paused_text = "PAUSED";
            let paused_size = 40.0;
            let paused_x = sw / 2.0 - (paused_text.chars().count() as f32 * paused_size * 0.55) / 2.0;
            draw_text(paused_text, paused_x, sh * 0.45, paused_size, WHITE);
        }

        if let Some((ref text, remaining)) = toast {
            let (tx, ty, tw, th) = if touch_mode {
                let w = (text.chars().count() as f32 * 10.0 + 24.0).min(sw - 20.0);
                (sw / 2.0 - w / 2.0, touch_toast_y(sh), w, 36.0)
            } else {
                toast_layout(text.chars().count(), sw, sh)
            };
            draw_rectangle(tx, ty, tw, th, Color::new(0.0, 0.0, 0.0, 0.7));
            draw_text(text, tx + 12.0, ty + 24.0, 18.0, WHITE);
            let new_remaining = toast_remaining_after_tick(remaining, dt);
            if new_remaining <= 0.0 {
                toast = None;
            } else {
                toast = Some((text.clone(), new_remaining));
            }
        }

        if show_help {
            let (px, py, pw, ph) = help_panel_layout(sw, sh);
            draw_rectangle(px, py, pw, ph, Color::new(0.0, 0.0, 0.0, 0.8));
            draw_text("Controls", px + 20.0, py + 40.0, 28.0, WHITE);
            let lines = [
                "WASD move   Shift sprint   Space jump   F fly",
                "LMB break   RMB place   MMB pick   Wheel cycle",
                "1-9,0 select   H help   P pause   F2 view   F11 fullscreen",
                "F5 save   F9 load   F6 screenshot   Esc quit",
            ];
            for (i, line) in lines.iter().enumerate() {
                draw_text(line, px + 20.0, py + 90.0 + i as f32 * 40.0, 18.0, WHITE);
            }
        }

        if perf_timer >= PERF_LOG_INTERVAL_SECONDS {
            let avg_ms = if perf_frames > 0 { perf_dt / perf_frames as f32 * 1000.0 } else { 0.0 };
            let fps = if perf_timer > 0.0 { perf_frames as f32 / perf_timer } else { 0.0 };
            eprintln!("{}", perf_line(avg_ms, perf_frames, fps, chunks_drawn, perf_water_max_ms));
            perf_timer = 0.0;
            perf_frames = 0;
            perf_dt = 0.0;
            perf_water_max_ms = 0.0;
        }

        next_frame().await
    }
    set_cursor_grab(false);
    });
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn touch_layout_portrait_fits_and_no_overlap() {
        let l = touch_ui_layout(390.0, 844.0);
        for (c, r) in [(l.joystick_center, l.joystick_radius), (l.break_center, l.break_radius), (l.place_center, l.place_radius), (l.jump_center, l.jump_radius)] {
            assert!(c.x - r >= 0.0 && c.x + r <= 390.0);
            assert!(c.y - r >= 0.0 && c.y + r <= 844.0);
        }
        let d_bp = l.break_center.distance(l.place_center);
        assert!(d_bp >= l.break_radius + l.place_radius);
        let d_bj = l.break_center.distance(l.jump_center);
        assert!(d_bj >= l.break_radius + l.jump_radius);
        let d_pj = l.place_center.distance(l.jump_center);
        assert!(d_pj >= l.place_radius + l.jump_radius);
    }

    #[test]
    fn touch_layout_landscape_fits_and_no_overlap() {
        let l = touch_ui_layout(844.0, 390.0);
        for (c, r) in [(l.joystick_center, l.joystick_radius), (l.break_center, l.break_radius), (l.place_center, l.place_radius), (l.jump_center, l.jump_radius)] {
            assert!(c.x - r >= 0.0 && c.x + r <= 844.0);
            assert!(c.y - r >= 0.0 && c.y + r <= 390.0);
        }
        let d_bp = l.break_center.distance(l.place_center);
        assert!(d_bp >= l.break_radius + l.place_radius);
        let d_bj = l.break_center.distance(l.jump_center);
        assert!(d_bj >= l.break_radius + l.jump_radius);
        let d_pj = l.place_center.distance(l.jump_center);
        assert!(d_pj >= l.place_radius + l.jump_radius);
    }

    #[test]
    fn virtual_joystick_axis_deadzone_and_clamp() {
        let anchor = vec2(100.0, 100.0);
        assert_eq!(virtual_joystick_axis(anchor, vec2(105.0, 100.0), 50.0), vec2(0.0, 0.0));
        let axis = virtual_joystick_axis(anchor, vec2(100.0, 50.0), 50.0); // up on screen
        assert!((axis.y - 1.0).abs() < 1e-4);
        assert!(axis.x.abs() < 1e-4);
        let far = virtual_joystick_axis(anchor, vec2(100.0, 0.0), 50.0);
        assert!((far.y - 1.0).abs() < 1e-4);
        let diag = virtual_joystick_axis(anchor, vec2(100.0 + 35.0, 100.0 - 35.0), 50.0);
        let expected = (35.0f32 * 2.0f32.sqrt()) / 50.0;
        assert!((diag.length() - expected).abs() < 1e-4);
        let edge = virtual_joystick_axis(anchor, vec2(100.0 + 50.0, 100.0), 50.0);
        assert!((edge.length() - 1.0).abs() < 1e-4);
    }

    #[test]
    fn palette_cell_at_hits_cells() {
        let origin = vec2(10.0, 10.0);
        assert_eq!(palette_cell_at(vec2(12.0, 12.0), origin, 12), Some(0));
        assert_eq!(palette_cell_at(vec2(10.0 + 29.0 + 2.0, 12.0), origin, 12), Some(1));
        assert_eq!(palette_cell_at(vec2(10.0 + 11.0 * 29.0 + 2.0, 12.0), origin, 12), Some(11));
        assert_eq!(palette_cell_at(vec2(10.0 + 12.0 * 29.0 + 2.0, 12.0), origin, 12), None);
        assert_eq!(palette_cell_at(vec2(5.0, 5.0), origin, 12), None);
    }

    #[test]
    fn touch_controls_break_and_jump_held_lifecycle() {
        let l = touch_ui_layout(390.0, 844.0);
        let mut tc = TouchControls::default();
        let started = Touch { id: 1, phase: TouchPhase::Started, position: l.break_center };
        tc.update(&[started], &l, 390.0, 844.0, 12);
        assert!(tc.enabled);
        assert!(tc.break_held);
        let ended = Touch { id: 1, phase: TouchPhase::Ended, position: l.break_center };
        tc.update(&[ended], &l, 390.0, 844.0, 12);
        assert!(!tc.break_held);
    }

    #[test]
    fn touch_controls_joystick_and_look_lifecycle() {
        let l = touch_ui_layout(390.0, 844.0);
        let mut tc = TouchControls::default();
        let anchor = vec2(100.0, 700.0);
        let started = Touch { id: 2, phase: TouchPhase::Started, position: anchor };
        tc.update(&[started], &l, 390.0, 844.0, 12);
        assert_eq!(tc.move_touch_id, Some(2));
        let moved = Touch { id: 2, phase: TouchPhase::Moved, position: vec2(100.0, 650.0) };
        tc.update(&[moved], &l, 390.0, 844.0, 12);
        assert!(tc.move_axis.y > 0.0);
        let ended = Touch { id: 2, phase: TouchPhase::Ended, position: vec2(100.0, 650.0) };
        tc.update(&[ended], &l, 390.0, 844.0, 12);
        assert_eq!(tc.move_touch_id, None);
        assert_eq!(tc.move_axis, vec2(0.0, 0.0));

        let look_start = Touch { id: 3, phase: TouchPhase::Started, position: vec2(300.0, 200.0) };
        tc.update(&[look_start], &l, 390.0, 844.0, 12);
        assert_eq!(tc.look_touch_id, Some(3));
        let look_moved = Touch { id: 3, phase: TouchPhase::Moved, position: vec2(320.0, 210.0) };
        tc.update(&[look_moved], &l, 390.0, 844.0, 12);
        assert!((tc.look_delta.x - 20.0).abs() < 1e-4);
        assert!((tc.look_delta.y - 10.0).abs() < 1e-4);
    }

    #[test]
    fn touch_controls_palette_select_and_place_request() {
        let l = touch_ui_layout(390.0, 844.0);
        let mut tc = TouchControls::default();
        let cell = vec2(l.palette_origin.x + 2.0, l.palette_origin.y + 2.0);
        let started = Touch { id: 4, phase: TouchPhase::Started, position: cell };
        let sel = tc.update(&[started], &l, 390.0, 844.0, 12);
        assert_eq!(sel, Some(0));
        let place = Touch { id: 5, phase: TouchPhase::Started, position: l.place_center };
        tc.update(&[place], &l, 390.0, 844.0, 12);
        assert!(tc.place_requested);
    }

    #[test]
    fn cloud_positions_in_bounds() {
        for i in 0..CLOUD_COUNT {
            for drift in [0.0, 5000.0] {
                let p = cloud_position(i, drift);
                assert!(p.x >= 0.0 && p.x < WORLD_W as f32);
                assert!(p.z >= 0.0 && p.z < WORLD_D as f32);
                assert!(p.y >= 48.0 && p.y < 56.0);
            }
        }
    }

    #[test]
    fn clock_label_formats_day_fraction() {
        assert_eq!(clock_label(0.5), "12:00");
        assert_eq!(clock_label(0.0), "00:00");
        assert_eq!(clock_label(0.25), "06:00");
    }

    #[test]
    fn perf_line_formats_expected_shape() {
        let line = perf_line(8.25, 100, 60.0, 42, 1.5);
        assert_eq!(line, "perf: avg frame 8.25 ms over 100 frames, fps 60.0, chunks drawn 42, water tick max 1.50 ms");
    }

    #[test]
    fn minimap_cell_color_samples_top_block() {
        let mut w = World::empty();
        w.set(0, 0, 0, Block::Grass);
        w.set(0, 1, 0, Block::Stone);
        assert_eq!(minimap_cell_color(&w, 0, 0), Block::Stone.color());
        assert_eq!(minimap_cell_color(&World::empty(), 5, 5), Color::new(0.06, 0.06, 0.12, 1.0));
        let mut w2 = World::empty();
        w2.set(0, 0, 0, Block::Water);
        assert_eq!(minimap_cell_color(&w2, 0, 0), Block::Water.color());
    }

    #[test]
    fn start_on_click_either_button() {
        assert!(start_on_click(true, false));
        assert!(start_on_click(false, true));
        assert!(start_on_click(true, true));
        assert!(!start_on_click(false, false));
    }

    #[test]
    fn toast_remaining_after_tick_decreases_and_clamps() {
        assert!((toast_remaining_after_tick(2.5, 0.5) - 2.0).abs() < 1e-6);
        assert_eq!(toast_remaining_after_tick(0.1, 0.5), 0.0);
    }

    #[test]
    fn touch_toast_does_not_overlap_controls() {
        let sw = 390.0; let sh = 844.0;
        let l = touch_ui_layout(sw, sh);
        let y = touch_toast_y(sh);
        let toast_bottom = y + 36.0;
        let circles = [
            (l.joystick_center, l.joystick_radius),
            (l.jump_center, l.jump_radius),
            (l.place_center, l.place_radius),
            (l.break_center, l.break_radius),
        ];
        for (c, r) in circles {
            assert!(toast_bottom <= c.y - r, "toast bottom {} overlaps circle top {}", toast_bottom, c.y - r);
        }
    }

    #[test]
    fn toast_layout_is_centred_and_capped() {
        let (x, _y, w, _h) = toast_layout(10, 800.0, 600.0);
        assert!((x + w / 2.0 - 400.0).abs() < 1e-3);
        assert!(w <= 800.0 - 20.0);
        let (_x2, _y2, w2, _h2) = toast_layout(200, 800.0, 600.0);
        assert!(w2 <= 800.0 - 20.0);
    }

    #[test]
    fn underwater_tint_some_in_water_none_otherwise() {
        assert!(underwater_tint(true).is_some());
        assert!(underwater_tint(false).is_none());
    }

    #[test]
    fn paused_overlay_visible_requires_started_and_paused() {
        assert!(!paused_overlay_visible(false, false));
        assert!(!paused_overlay_visible(false, true));
        assert!(!paused_overlay_visible(true, false));
        assert!(paused_overlay_visible(true, true));
    }

    #[test]
    fn fell_out_of_world_bounds() {
        assert!(!fell_out_of_world(vec3(128.0, 30.0, 128.0)));
        assert!(fell_out_of_world(vec3(128.0, -10.0, 128.0)));
        assert!(fell_out_of_world(vec3(-9.0, 30.0, 128.0)));
        assert!(fell_out_of_world(vec3(WORLD_W as f32 + 9.0, 30.0, 128.0)));
        assert!(fell_out_of_world(vec3(128.0, 30.0, -9.0)));
        assert!(fell_out_of_world(vec3(128.0, 30.0, WORLD_D as f32 + 9.0)));
    }

    #[test]
    fn near_spawn_matches_center_box() {
        assert!(near_spawn(WORLD_W / 2, WORLD_D / 2));
        assert!(near_spawn(WORLD_W / 2 + 6, WORLD_D / 2 - 6));
        assert!(!near_spawn(WORLD_W / 2 + 7, WORLD_D / 2));
    }

    #[test]
    fn desert_field_in_unit_range() {
        for i in 0..64 {
            for j in 0..64 {
                let x = (i * 4) as i32;
                let z = (j * 4) as i32;
                let v = desert_field(x, z);
                assert!((0.0..=1.0).contains(&v), "desert_field({}, {}) = {}", x, z, v);
            }
        }
    }

    #[test]
    fn cave_carved_respects_bands() {
        assert!(!cave_carved(10, SEA_LEVEL_Y + 2, 10, 40));
        assert!(!cave_carved(10, 36, 10, 40));
        let mut found = false;
        for x in 0..40 {
            for z in 0..40 {
                for y in (SEA_LEVEL_Y + 3)..36 {
                    if cave_carved(x, y, z, 40) {
                        found = true;
                        break;
                    }
                }
                if found { break; }
            }
            if found { break; }
        }
        assert!(found, "expected at least one carved cell in scan");
        assert_eq!(cave_carved(7, 20, 9, 40), cave_carved(7, 20, 9, 40));
    }

    #[test]
    fn terrain_height_higher_with_higher_continent_noise() {
        let low = terrain_height_for(0.5, 0.0);
        let high = terrain_height_for(0.5, 1.0);
        assert!(high > low, "expected high continent height > low, got {} vs {}", high, low);
    }

    #[test]
    fn terrain_height_within_bounds() {
        for &sn in &[0.0, 0.5, 1.0] {
            for &cn in &[0.0, 0.5, 1.0] {
                let h = terrain_height_for(sn, cn);
                assert!(h >= 1 && h < WORLD_H - 1, "height {} out of bounds (sn={}, cn={})", h, sn, cn);
            }
        }
    }

    #[test]
    fn world_generates_terrain() {
        let w = World::generate();
        let mut solid = 0;
        for y in 0..WORLD_H {
            for x in 0..WORLD_W {
                for z in 0..WORLD_D {
                    if w.get(x, y, z).solid() { solid += 1; }
                }
            }
        }
        assert!(solid > 1000, "expected terrain, got {} solid blocks", solid);
    }

    #[test]
    fn grass_columns_have_stone_outcrops() {
        let w = World::generate();
        let mut found = false;
        for x in 0..WORLD_W {
            for z in 0..WORLD_D {
                for y in 0..WORLD_H {
                    if w.get(x, y, z) == Block::Grass {
                        for dy in 1..=4 {
                            if w.get(x, y + dy, z) == Block::Stone { found = true; break; }
                        }
                        if found { return; }
                        break;
                    }
                }
            }
        }
        assert!(found, "expected at least one Stone outcrop above a Grass column");
    }

    #[test]
    fn cactus_from_id_roundtrip() {
        assert_eq!(Block::from_id(13), Some(Block::Cactus));
        assert_eq!(Block::Cactus.id(), 13);
    }

    #[test]
    fn flower_from_id_roundtrip() {
        assert_eq!(Block::from_id(14), Some(Block::Flower));
        assert_eq!(Block::Flower.id(), 14);
    }

    #[test]
    fn flower_is_not_solid() {
        assert!(!Block::Flower.solid());
    }

    #[test]
    fn generated_world_contains_cactus() {
        let w = World::generate();
        let mut found = false;
        for y in 0..WORLD_H {
            for x in 0..WORLD_W {
                for z in 0..WORLD_D {
                    if w.get(x, y, z) == Block::Cactus { found = true; break; }
                }
                if found { break; }
            }
            if found { break; }
        }
        assert!(found, "expected at least one Cactus in generated world");
    }

    #[test]
    fn generated_world_contains_flower() {
        let w = World::generate();
        let mut found = false;
        for y in 0..WORLD_H {
            for x in 0..WORLD_W {
                for z in 0..WORLD_D {
                    if w.get(x, y, z) == Block::Flower { found = true; break; }
                }
                if found { break; }
            }
            if found { break; }
        }
        assert!(found, "expected at least one Flower in generated world");
    }

    #[test]
    fn generated_world_has_underground_caves() {
        let w = World::generate();
        let mut found = false;
        'outer: for y in (SEA_LEVEL_Y + 3)..(WORLD_H - 5) {
            for x in 0..WORLD_W {
                for z in 0..WORLD_D {
                    if w.get(x, y, z) == Block::Air
                        && w.get(x, y + 1, z).solid()
                        && w.get(x, y - 1, z).solid()
                    {
                        found = true;
                        break 'outer;
                    }
                }
            }
        }
        assert!(found, "expected at least one underground cave pocket");
    }

    #[test]
    fn generated_world_has_cave_lava() {
        let w = World::generate();
        let mut found = false;
        for y in (SEA_LEVEL_Y + 3)..20 {
            for x in 0..WORLD_W {
                for z in 0..WORLD_D {
                    if w.get(x, y, z) == Block::Lava { found = true; break; }
                }
                if found { break; }
            }
            if found { break; }
        }
        assert!(found, "expected at least one Lava pocket in deep caves");
    }

    #[test]
    fn broken_cell_becomes_water_above() {
        assert_eq!(broken_cell_becomes(Block::Water, false, false), Block::Water);
        assert_eq!(broken_cell_becomes(Block::Stone, false, true), Block::Air);
        assert_eq!(broken_cell_becomes(Block::Stone, true, true), Block::Water);
        assert_eq!(broken_cell_becomes(Block::Stone, true, false), Block::Air);
    }

    #[test]
    fn broken_cell_becomes_beside_water() {
        assert_eq!(broken_cell_becomes(Block::Stone, true, true), Block::Water);
        assert_eq!(broken_cell_becomes(Block::Stone, true, false), Block::Air);
    }

    #[test]
    fn raycast_hits_helper() {
        assert!(!raycast_hits(Block::Air));
        assert!(raycast_hits(Block::Water));
        assert!(raycast_hits(Block::Stone));
    }

    #[test]
    fn raycast_hits_terrain() {
        let w = World::generate();
        let cx = WORLD_W / 2;
        let cz = WORLD_D / 2;
        let mut top = 0;
        for y in (0..WORLD_H).rev() {
            if w.get(cx, y, cz).solid() { top = y; break; }
        }
        let origin = vec3(cx as f32 + 0.5, WORLD_H as f32 - 1.0, cz as f32 + 0.5);
        let hit = raycast(&w, origin, vec3(0.0, -1.0, 0.0), 60.0);
        assert!(hit.is_some());
        let (hx, hy, hz, _) = hit.unwrap();
        assert_eq!(hx, cx);
        assert_eq!(hz, cz);
        assert!(hy <= top + 1);
    }

    #[test]
    fn player_spawns_above_ground() {
        let w = World::generate();
        let p = Player::new(&w);
        assert!(p.pos.y > 0.0);
        assert!(!Player::collides(&w, p.pos.x, p.pos.y, p.pos.z));
    }

    #[test]
    fn palette_blocks_are_solid() {
        for b in [Block::Grass, Block::Dirt, Block::Stone, Block::Sand, Block::Wood,
                  Block::Leaves, Block::Planks, Block::Brick, Block::Glass, Block::Snow] {
            assert!(b.solid());
        }
        assert!(!Block::Air.solid());
    }

    #[test]
    fn lava_from_id_roundtrip() {
        assert_eq!(Block::from_id(Block::Lava.id() as u8), Some(Block::Lava));
        assert_eq!(Block::from_id(Block::Snow.id() as u8), Some(Block::Snow));
        assert_eq!(Block::from_id(Block::Water.id() as u8), Some(Block::Water));
    }

    #[test]
    fn block_set_get() {
        let mut w = World::generate();
        w.set(0, 0, 0, Block::Stone);
        assert_eq!(w.get(0, 0, 0), Block::Stone);
        w.set(-1, 0, 0, Block::Stone); // out of bounds, no panic
    }

    #[test]
    fn chunk_mesh_builds() {
        let w = World::generate();
        let mesh = build_chunk(&w, 0, 0, 0);
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
    }

    #[test]
    fn chunk_mesh_lod_builds() {
        let w = World::generate();
        for scale in [2, 4] {
            let mesh = build_chunk_lod(&w, 0, 0, 0, scale);
            assert!(!mesh.vertices.is_empty());
        }
    }

    #[test]
    fn chunk_mesh_rebuild_after_edit() {
        let mut w = World::generate();
        let mut chunks = Chunks::new(&w);
        let cx = WORLD_W / 2; let cz = WORLD_D / 2;
        let mut top = 0;
        for y in (0..WORLD_H).rev() {
            if w.get(cx, y, cz).solid() { top = y; break; }
        }
        w.set(cx, top, cz, Block::Air);
        chunks.rebuild_around(&w, cx, top, cz);
        let mesh = &chunks.meshes[Chunks::idx(cx / CHUNK, top / CHUNK, cz / CHUNK)][0];
        assert!(!mesh.vertices.is_empty());
    }

    #[test]
    fn save_round_trip() {
        let w = World::generate();
        let bytes = voxels_to_save_bytes(&w.blocks);
        assert_eq!(bytes.len(), w.blocks.len());
        let back = save_bytes_to_voxels(&bytes).unwrap();
        assert_eq!(back, w.blocks);
        assert!(save_bytes_to_voxels(&[0, 255]).is_none());
    }

    #[test]
    fn sky_color_noon_brighter_than_midnight() {
        let noon = sky_color_at_time_of_day(0.5);
        let midnight = sky_color_at_time_of_day(0.0);
        assert!(noon.r > midnight.r);
    }

    #[test]
    fn horizontal_speed_for_sprints() {
        assert_eq!(horizontal_speed_for(false), BASE_SPEED);
        assert!((horizontal_speed_for(true) - BASE_SPEED * SPRINT_MULTIPLIER).abs() < 1e-6);
    }

    #[test]
    fn water_gravity_step_in_water_want_up() {
        assert_eq!(water_gravity_step(0.0, 0.016, true, true, false), 3.0);
    }

    #[test]
    fn water_gravity_step_air_jump_on_ground() {
        assert_eq!(water_gravity_step(0.0, 0.016, false, true, true), JUMP_SPEED);
    }

    #[test]
    fn fly_vertical_velocity_signs() {
        assert_eq!(fly_vertical_velocity(true, false), FLY_VERTICAL_SPEED);
        assert_eq!(fly_vertical_velocity(false, true), -FLY_VERTICAL_SPEED);
    }

    #[test]
    fn fly_vertical_velocity_neither_key_is_zero() {
        assert_eq!(fly_vertical_velocity(false, false), 0.0);
    }

    #[test]
    fn cycle_selection_wraps() {
        assert_eq!(cycle_selection(0, -1, 9), 8);
        assert_eq!(cycle_selection(8, 1, 9), 0);
        assert_eq!(cycle_selection(3, 2, 9), 5);
        assert_eq!(cycle_selection(3, -5, 9), 7);
        assert_eq!(cycle_selection(0, 1, 0), 0);
    }

    #[test]
    fn lod_level_for_distance_scales_with_render_distance() {
        assert_eq!(lod_level_for_distance(0.0, 200.0), 0);
        assert_eq!(lod_level_for_distance(39.9, 200.0), 0);
        assert_eq!(lod_level_for_distance(40.0, 200.0), 1);
        assert_eq!(lod_level_for_distance(94.9, 200.0), 1);
        assert_eq!(lod_level_for_distance(95.0, 200.0), 2);
        assert_eq!(lod_level_for_distance(0.0, 100.0), 0);
        assert_eq!(lod_level_for_distance(19.9, 100.0), 0);
        assert_eq!(lod_level_for_distance(20.0, 100.0), 1);
        assert_eq!(lod_level_for_distance(47.4, 100.0), 1);
        assert_eq!(lod_level_for_distance(47.5, 100.0), 2);
    }

    #[test]
    fn next_render_distance_cycles() {
        assert_eq!(next_render_distance(100.0, &RENDER_DISTANCE_PRESETS), 150.0);
        assert_eq!(next_render_distance(200.0, &RENDER_DISTANCE_PRESETS), 100.0);
        assert_eq!(next_render_distance(123.0, &RENDER_DISTANCE_PRESETS), 100.0);
    }

    #[test]
    fn palette_index_of_finds_block() {
        let palette = vec![(Block::Grass, "Grass"), (Block::Stone, "Stone")];
        assert_eq!(palette_index_of(&palette, Block::Stone), Some(1));
        assert_eq!(palette_index_of(&palette, Block::Water), None);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore]
    fn bench_chunk_mesh_and_edit_rebuild() {
        use std::time::Instant;
        let t = Instant::now();
        let mut w = World::generate();
        let gen_ms = t.elapsed().as_secs_f64() * 1000.0;

        let t = Instant::now();
        let mut chunks = Chunks::new(&w);
        let chunks_ms = t.elapsed().as_secs_f64() * 1000.0;

        let cx = WORLD_W / 2; let cz = WORLD_D / 2;
        let mut top = 0;
        for y in (0..WORLD_H).rev() {
            if w.get(cx, y, cz).solid() { top = y; break; }
        }

        let mut total = 0.0;
        for _ in 0..20 {
            let t = Instant::now();
            w.set(cx, top, cz, Block::Air);
            chunks.rebuild_around(&w, cx, top, cz);
            total += t.elapsed().as_secs_f64() * 1000.0;
        }
        let avg = total / 20.0;
        println!("bench: generate {:.1} ms, chunks_new {:.1} ms, rebuild_around avg {:.2} ms over 20", gen_ms, chunks_ms, avg);
    }

    #[test]
    fn water_flow_targets_spreads_onto_floor() {
        let mut w = World::empty();
        w.set(5, 0, 5, Block::Stone);
        w.set(6, 0, 5, Block::Stone);
        w.set(5, 1, 5, Block::Water);
        let cells = water_cells(&w);
        let targets = water_flow_targets_from(&w, &cells, 256);
        assert!(targets.contains(&(6, 1, 5)));
    }

    #[test]
    fn water_from_list_matches_full_scan_two_cell() {
        let mut w = World::empty();
        w.set(5, 0, 5, Block::Stone);
        w.set(6, 0, 5, Block::Stone);
        w.set(5, 1, 5, Block::Water);
        w.set(6, 1, 5, Block::Water);
        let cells = water_cells(&w);
        assert_eq!(water_fall_moves_from(&w, &cells, 256), Vec::new());
        assert_eq!(water_flow_targets_from(&w, &cells, 256), Vec::new());
    }

    #[test]
    fn water_fall_moves_returns_water_above_air() {
        let mut w = World::empty();
        w.set(5, 1, 5, Block::Water);
        w.set(6, 1, 5, Block::Water);
        w.set(6, 0, 5, Block::Stone);
        let cells = water_cells(&w);
        let targets = water_fall_moves_from(&w, &cells, 256);
        assert!(targets.contains(&(5, 1, 5)));
        assert!(!targets.contains(&(6, 1, 5)));
    }

    #[test]
    fn water_index_matches_full_scan_and_updates_on_set() {
        let mut w = World::generate();
        let full = water_cells(&w);
        let indexed: std::collections::HashSet<(i32, i32, i32)> = w.water_cells.iter().copied().collect();
        let full_set: std::collections::HashSet<(i32, i32, i32)> = full.into_iter().collect();
        assert_eq!(indexed, full_set);
        // set to Water then back to Air
        let (x, y, z) = (10, 40, 10);
        w.set(x, y, z, Block::Water);
        assert!(w.water_cells.contains(&(x, y, z)));
        w.set(x, y, z, Block::Air);
        assert!(!w.water_cells.contains(&(x, y, z)));
    }

    #[test]
    fn placement_target_is_free_allows_air_and_water() {
        assert!(placement_target_is_free(Block::Air));
        assert!(placement_target_is_free(Block::Water));
        assert!(!placement_target_is_free(Block::Stone));
    }

    #[test]
    fn sun_at_noon_is_high() {
        let (x, y) = sun_screen_position(0.5, 800.0, 600.0).unwrap();
        assert!(y < 600.0 * 0.2, "y = {}", y);
        let _ = x;
    }

    #[test]
    fn sun_at_midnight_is_none() {
        assert!(sun_screen_position(0.0, 800.0, 600.0).is_none());
    }

    #[test]
    fn shaded_face_color_top_brighter_than_bottom() {
        let base = Block::Grass.color();
        let top = shaded_face_color(base, 2);
        let bottom = shaded_face_color(base, 3);
        assert!(top.r > bottom.r);
    }

    #[test]
    fn shaded_face_color_preserves_alpha_for_water() {
        let base = Block::Water.color();
        for dir in 0..6 {
            assert!((shaded_face_color(base, dir).a - 0.55).abs() < 1e-6);
        }
    }

    #[test]
    fn tone_wav_has_valid_header_and_length() {
        let wav = tone_wav_bytes(220.0, 0.09);
        let sample_count = (0.09 * 22050.0) as u32;
        assert_eq!(sample_count, 1984);
        assert_eq!(wav.len(), 44 + 1984 * 2);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");
    }

    #[test]
    fn moon_at_midnight_high_none_at_noon() {
        let (mx, my) = moon_screen_position(0.0, 800.0, 600.0).unwrap();
        assert!(my < 600.0 * 0.2);
        let _ = mx;
        assert!(moon_screen_position(0.5, 800.0, 600.0).is_none());
    }

    #[test]
    fn rebuild_cells_matches_sequential_rebuild_around() {
        let mut a = World::generate();
        let mut b = World::generate();
        let edits = [(70, 30, 70), (71, 30, 70), (70, 30, 71)];
        let mut ca = Chunks::new(&a);
        let mut cb = Chunks::new(&b);
        for &(x, y, z) in &edits {
            a.set(x, y, z, Block::Stone);
            ca.rebuild_around(&a, x, y, z);
        }
        for &(x, y, z) in &edits {
            b.set(x, y, z, Block::Stone);
        }
        cb.rebuild_cells(&b, &edits);
        for i in 0..ca.meshes.len() {
            for l in 0..3 {
                assert_eq!(ca.meshes[i][l].vertices.len(), cb.meshes[i][l].vertices.len());
                assert_eq!(ca.meshes[i][l].indices.len(), cb.meshes[i][l].indices.len());
            }
        }
    }
    #[test]
    fn initial_spawn_yaw_is_cardinal() {
        let world = World::generate();
        let yaw = initial_spawn_yaw(&world, WORLD_W / 2, WORLD_D / 2);
        let quarter = std::f32::consts::FRAC_PI_2;
        let k = (yaw / quarter).round();
        assert!((yaw - k * quarter).abs() < 1e-4);
    }

    #[test]
    fn find_spawn_column_prefers_dry_grass() {
        let world = World::generate();
        let (x, z, top) = find_spawn_column(&world);
        assert!(is_spawn_ground(world.get(x, top, z)));
        assert!(top >= SEA_LEVEL_Y + 2);
        for oz in -2..=2 {
            for ox in -2..=2 {
                if ox == 0 && oz == 0 {
                    continue;
                }
                let nx = x + ox;
                let nz = z + oz;
                let ntop = column_top_y(&world, nx, nz);
                let nblock = world.get(nx, ntop, nz);
                assert!(nblock.solid() && nblock != Block::Water);
            }
        }
    }

    #[test]
    fn water_spreads_above_sea_level_within_distance_cap() {
        let mut w = World::empty();
        for x in 0..20 {
            w.set(x, 19, 10, Block::Stone);
        }
        w.set(5, 20, 10, Block::Water);
        for _ in 0..10 {
            let cells: Vec<(i32, i32, i32)> = w.water_cells.iter().copied().collect();
            let targets = water_flow_targets_from(&w, &cells, 256);
            for (x, y, z) in targets {
                w.flow_water_into(x, y, z);
            }
        }
        assert_eq!(w.get(10, 20, 10), Block::Water);
        assert_eq!(w.get(11, 20, 10), Block::Air);
    }

    #[test]
    fn player_state_text_round_trips() {
        let text = player_state_text(vec3(12.5, 30.25, 7.75), 1.25, -0.5, 0.625);
        let parsed = parse_player_state(&text).unwrap();
        assert!((parsed.0 - 12.5).abs() < 0.01);
        assert!((parsed.1 - 30.25).abs() < 0.01);
        assert!((parsed.2 - 7.75).abs() < 0.01);
        assert!((parsed.3 - 1.25).abs() < 0.01);
        assert!((parsed.4 + 0.5).abs() < 0.01);
        assert!((parsed.5 - 0.625).abs() < 1e-4);
    }

    #[test]
    fn parse_player_state_rejects_garbage() {
        assert!(parse_player_state("").is_none());
        assert!(parse_player_state("1 2 3 4 5").is_none());
        assert!(parse_player_state("1 2 3 4 5 6 7").is_none());
        assert!(parse_player_state("a b c d e f").is_none());
    }

    #[test]
    fn debris_spawns_and_expires() {
        let mut particles = Vec::new();
        spawn_debris(&mut particles, vec3(1.0, 2.0, 3.0), WHITE);
        assert_eq!(particles.len(), DEBRIS_PER_BREAK);
        update_debris(&mut particles, DEBRIS_LIFETIME + 0.1);
        assert!(particles.is_empty());
    }

    #[test]
    fn debris_falls_under_gravity() {
        let mut particles = vec![DebrisParticle {
            pos: vec3(0.0, 10.0, 0.0),
            vel: vec3(0.0, 0.0, 0.0),
            life: 1.0,
            color: WHITE,
        }];
        update_debris(&mut particles, 0.1);
        assert!(particles[0].pos.y < 10.0);
    }
}

