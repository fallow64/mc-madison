//! Ground, vegetation, parks, beaches and water.
pub(crate) mod gardens;
pub(crate) mod lakes;
pub(crate) mod law_park;
pub(crate) mod ortho;
mod overview;
pub(crate) use overview::render as overview;
pub(crate) mod parks;
pub(crate) mod parkshore;
pub(crate) mod regatta;
pub(crate) mod waterfront;

use crate::world::gis;
use crate::{N, R, WEST, World, inside, ix};
use serde_json::Value;
use std::fs;
fn polygons(j: Value, mut draw: impl FnMut(usize, &str, i32, i32)) {
    for (num, f) in j["features"].as_array().unwrap().iter().enumerate() {
        let tag = f["attributes"]["source_area_desc"].as_str().unwrap_or("");
        let mut cuts: Vec<Vec<i32>> = vec![vec![]; 2 * R as usize];
        for ring in f["geometry"]["rings"].as_array().unwrap() {
            let mut last = None;
            for pt in ring.as_array().unwrap() {
                let (x, z) = (
                    pt[0].as_f64().unwrap() - 305148.088,
                    4771671.624 - pt[1].as_f64().unwrap(),
                );
                if let Some((a, b)) = last {
                    for row in (z.min(b).ceil() as i32).max(-R)..(z.max(b).ceil() as i32).min(R) {
                        let hit: f64 = a + (x - a) * (row as f64 - b) / (z - b);
                        cuts[(row + R) as usize].push(hit.ceil() as i32);
                    }
                }
                last = Some((x, z));
            }
        }
        for (i, hits) in cuts.iter_mut().enumerate() {
            hits.sort_unstable();
            for p in hits.chunks_exact(2) {
                for x in p[0].max(-R)..p[1].min(R) {
                    draw(num, tag, x, i as i32 - R)
                }
            }
        }
    }
}
// Fill lidar shadows from a coarse-to-fine elevation pyramid. Keep the
// measured samples fixed while relaxing the gaps, including large roofs.
fn fill(h: &mut [f32], n: usize) {
    if n == 1 {
        if h[0] == 0. {
            h[0] = 60.
        }
        return;
    }
    let m = n.div_ceil(2);
    let mut low = vec![0.; m * m];
    let mut cnt = vec![0u8; m * m];
    for (i, &a) in h.iter().enumerate() {
        if a > 0. {
            let j = i / n / 2 * m + i % n / 2;
            low[j] += a;
            cnt[j] += 1
        }
    }
    for (a, c) in low.iter_mut().zip(cnt) {
        *a /= c.max(1) as f32
    }
    fill(&mut low, m);
    let mut holes = vec![];
    for (i, a) in h.iter_mut().enumerate() {
        if *a == 0. {
            *a = low[i / n / 2 * m + i % n / 2];
            if i >= n && i + n < n * n && i % n > 0 && i % n < n - 1 {
                holes.push(i)
            }
        }
    }
    for _ in 0..5 {
        for &i in &holes {
            h[i] = (h[i - 1] + h[i + 1] + h[i - n] + h[i + n]) * 0.25
        }
    }
}
// Smooth centimetre-scale variations *before* rounding. Work in two
// directions and reject large steps so walls along the shore stay steep.
fn contour(h: &mut [f32], water: &[u8], n: usize) {
    let mut tmp = h.to_vec();
    for step in [1, n, 1, n] {
        tmp.copy_from_slice(h);
        for i in 2 * n..h.len() - 2 * n {
            if water[i] != 0 {
                continue;
            }
            let c = tmp[i];
            let (mut sum, mut weight) = (c * 6., 6.);
            for (j, w) in [
                (i - step, 4.),
                (i + step, 4.),
                (i - 2 * step, 1.),
                (i + 2 * step, 1.),
            ] {
                let d = (tmp[j] - c).abs();
                if water[j] == 0 && d < 1.45 {
                    let w = w * (1. - (d / 1.45).powi(2));
                    weight += w;
                    sum += w * tmp[j];
                }
            }
            h[i] = sum / weight;
        }
    }
}
pub fn terrain(w: &mut World) {
    let mut h = vec![0f32; N];
    for line in include_str!("../../references/tiles.txt").lines() {
        let (id, _) = line.split_once(' ').unwrap();
        let grid = fs::read(format!("data/{id}.grid")).unwrap();
        let surfaces = fs::read(format!("data/{id}.surface"))
            .expect("run cargo run --release --bin surfaces to index last returns");
        assert_eq!(surfaces.len(), 4_000_000);
        let x0 = id[..3].parse::<i32>().unwrap() * 1000 - 305148;
        let z0 = 771671 - id[3..].parse::<i32>().unwrap() * 1000;
        for (i, v) in grid.chunks_exact(5).enumerate() {
            let (x, z) = (x0 + i as i32 % 1000, z0 - i as i32 / 1000);
            if !inside(x, z) {
                continue;
            }
            let j = ix(x, z);
            w.measured[j] = u16::from_le_bytes([v[0], v[1]]);
            h[j] = w.measured[j] as f32 / 100.;
            w.roof[j] = (u16::from_le_bytes([v[2], v[3]]) as f32 / 100.).round() as u8;
            w.class[j] = v[4];
            w.surfaces[j].copy_from_slice(&surfaces[4 * i..4 * i + 4]);
        }
    }
    let mut water = vec![0u8; N];
    polygons(gis::read("data/lakes"), |num, _, x, z| {
        let i = ix(x, z);
        water[i] = if num == 1 { 60 } else { 58 };
        h[i] = water[i] as f32;
    });
    let mut paving = vec![0; N];
    for layer in gis::pages("data/city", "").chain(gis::civic("west")) {
        polygons(layer, |_, t, x, z| {
            let b = match t {
                "Streets" => "gray_concrete",
                "Sidewalks" => "smooth_stone",
                "Driveways" => "andesite",
                "Alleys" | "Parking" => "gray_terracotta",
                "Other Impervious Areas" => "stone",
                "Playground" => "terracotta",
                "Unpaved Parking" => "gravel",
                _ => return,
            };
            paving[ix(x, z)] = w.id(b);
        })
    }
    fill(&mut h, (2 * R) as usize);
    let n = 2 * R as usize;
    contour(&mut h, &water, n);
    let mut depth = water.clone();
    for i in n..N {
        depth[i] = depth[i].min(depth[i - n].min(depth[i - 1]) + 1)
    }
    for i in (0..N - n).rev() {
        depth[i] = depth[i].min(depth[i + n].min(depth[i + 1]) + 1)
    }
    let [rock, dirt, base, lake, sand, grass, moss, pebble] = [
        "stone",
        "dirt",
        "bedrock",
        "water",
        "sand",
        "grass_block",
        "moss_block",
        "gravel",
    ]
    .map(|b| w.id(b));
    for z in -1610..=1610 {
        for x in WEST..=1610 {
            if !inside(x, z) {
                continue;
            }
            let i = ix(x, z);
            let y = if water[i] != 0 {
                water[i]
            } else {
                // Place the metre grid so that the street crowns and gutters
                // of the flat central isthmus fall in the same block row.
                // Apply a single datum offset across land to avoid discontinuities.
                let ground = ((h[i] * 4. + h[i - n] + h[i + n] + h[i - 1] + h[i + 1]) / 8. + 0.145)
                    .round() as u8;
                // A submerged bank in a low-return strip would let water
                // flow out of the surveyed lake on the first block update.
                ground
                    .max(water[i - n])
                    .max(water[i + n])
                    .max(water[i - 1])
                    .max(water[i + 1])
            };
            w.ground[i] = y;
            w.roof[i] = w.roof[i].max(y);
            let [r, g, b] = w.color(x, z).map(i32::from);
            let block = &mut w.blocks[i];
            let y = y as usize;
            block[0] = base;
            block[1..y].fill(rock);
            if water[i] != 0 {
                let bed = y - (1 + depth[i] as usize / 3).min(15);
                block[bed] = if hash(x, z) % 7 < 2 { pebble } else { sand };
                block[bed + 1..=y].fill(lake);
            } else {
                block[y - 3..y].fill(dirt);
                block[y] = if paving[i] != 0 {
                    paving[i]
                } else if g >= r + 3 && g > b + 4 && g < 87 && hash(x / 3, z / 3).is_multiple_of(4)
                {
                    moss
                } else if r > 172 && g > 158 && b < g - 22 && y <= 62 {
                    sand
                } else {
                    grass
                };
            }
        }
    }
    eprintln!(
        "ground {}..{}, center {}, dome site {}",
        w.ground.iter().filter(|&&h| h > 0).min().unwrap(),
        w.ground.iter().max().unwrap(),
        w.ground(0, 0),
        w.ground(754, -196)
    );
}
fn hash(x: i32, z: i32) -> u32 {
    let a = (x as u32).wrapping_mul(73856093) ^ (z as u32).wrapping_mul(19349663);
    let b = (a ^ (a >> 16)).wrapping_mul(0x7feb352d);
    b ^ (b >> 15)
}
fn turf(block: &str) -> bool {
    matches!(block, "grass_block" | "moss_block")
}
fn plaza(x: i32, z: i32) -> bool {
    ((-37..=-7).contains(&x) && (16..=41).contains(&z))
        || ((-539..=-465).contains(&x) && (-486..=-438).contains(&z))
        // The Union's flag balcony opens onto a broad, treeless landing.
        || ((-489..=-473).contains(&x) && (-391..=-385).contains(&z))
}
fn entrance(w: &World, x: i32, z: i32) -> bool {
    (-2..=2).any(|a| {
        (-2..=2).any(|b| {
            let g = w.ground(x + a, z + b);
            (1..=3).any(|y| w.get(x + a, g + y, z + b).contains("_door["))
        })
    })
}

// Cache the built skyline lazily, before the first tree writes a column.
// Otherwise the next crown would treat its neighbour as a building. The
// ground grid alone misses glass galleries, bridge decks and roof overhangs.
struct Sites {
    // Fit flush tree wells only after the planting pass so the metalwork
    // cannot change which surveyed trees find room along a shared walk.
    paved: Vec<(i32, i32, i32)>,
    taken: Vec<u8>,
    clearance: Vec<u8>,
}
const CROWN: u8 = 1;
const SIGN_VIEW: u8 = 2;

impl Sites {
    fn new() -> Self {
        Self {
            paved: Vec::new(),
            taken: vec![0; N],
            clearance: vec![0; N],
        }
    }

    fn protect_signs(&mut self, w: &World) {
        for sign in w.signs.values() {
            let [x, y, z] = sign.pos;
            if sign.patterns.is_some() || w.get(x, y, z) != sign.block {
                continue;
            }
            let Some((_, facing)) = sign.block.split_once("_wall_sign[facing=") else {
                continue;
            };
            let (dx, dz) = match facing {
                "north]" => (0, -1),
                "south]" => (0, 1),
                "west]" => (-1, 0),
                "east]" => (1, 0),
                _ => continue,
            };
            // Keep just the two cells directly in front clear for reading.
            // Branches may still arch over the viewer and the sign.
            for d in 1..=2 {
                let (a, b) = (x + d * dx, z + d * dz);
                if inside(a, b) {
                    let i = ix(a, b);
                    self.taken[i] |= SIGN_VIEW;
                    self.clearance[i] = self.limit(w, a, b).max(y + 1) as u8;
                }
            }
        }
    }

    fn limit(&mut self, w: &World, x: i32, z: i32) -> i32 {
        if !inside(x, z) {
            return 0;
        }
        let i = ix(x, z);
        if self.clearance[i] == 0 {
            let g = w.ground(x, z);
            let surface = w.get(x, g, z);
            let gap = match surface {
                "grass_block" | "moss_block" => 2,
                "water" => 3,
                "gray_concrete" | "white_concrete" | "yellow_concrete" | "green_terracotta"
                | "gray_terracotta" => 5,
                _ => 4,
            };
            let top = w.blocks[i].iter().rposition(|&b| b != 0).unwrap_or(0) as i32;
            // A raised path may have a low kerb or the occasional half-step.
            let extra = if top <= g + 2 && !turf(surface) { 3 } else { 1 };
            self.clearance[i] = (g + gap).max(top + extra) as u8;
        }
        i32::from(self.clearance[i])
    }
}

fn grow(w: &mut World, sites: &mut Sites, x: i32, z: i32, height: i32, species: &str) -> bool {
    if !inside(x, z) || sites.taken[ix(x, z)] != 0 || plaza(x, z) {
        return false;
    }
    let g = w.ground(x, z);
    let surface = w.get(x, g, z);
    // Only specifically mapped trees get paved tree pits. Leave a walkable
    // strip at the side of the pit, never cut into a road or driveway.
    if !turf(surface)
        && (species.is_empty()
            || surface != "smooth_stone"
            || ![(1, 0), (0, 1)].iter().any(|&(a, b)| {
                [-1, 1].iter().any(|s| {
                    let (u, v) = (x + a * s, z + b * s);
                    // Require enough width to pass the trunk on this side.
                    (-1..=1).all(|offset| {
                        let (p, q) = (u + b * offset, v + a * offset);
                        w.get(p, w.ground(p, q), q) == surface && w.get(p, g + 1, q) == "air"
                    })
                })
            }))
    {
        return false;
    }
    if w.blocks[ix(x, z)][g as usize + 1..].iter().any(|&b| b != 0) || entrance(w, x, z) {
        return false;
    }
    let seed = hash(x, z);
    let has = |names: &[&str]| names.iter().any(|s| species.contains(s));
    let pine = has(&["Pine", "Fir", "Spruce", "Cedar", "needleleaved"]);
    let small = has(&[
        "Apple",
        "apple",
        "Lilac",
        "Serviceberry",
        "Dogwood",
        "Hawthorn",
    ]);
    let vase = has(&["Elm", "Hackberry", "Honeylocust", "Coffeetree"]);
    let narrow = has(&["Birch", "Ginkgo", "Pear", "Poplar", "Street Keeper"]);
    let h = height.clamp(5, if small { 10 } else { 27 });
    let spread = if pine {
        2
    } else if narrow {
        3
    } else if vase || has(&["Oak", "Maple"]) {
        4
    } else {
        3 + (seed % 2) as i32
    };
    let r = ((h * spread + 5) / 10).clamp(2, if pine { 4 } else { 8 });
    let (wood, leaf) = if pine {
        ("spruce_wood", "spruce_leaves[persistent=true]")
    } else if species.contains("Birch") {
        ("birch_wood", "birch_leaves[persistent=true]")
    } else if has(&["Honeylocust", "Ginkgo", "Ash"]) || species.is_empty() && seed % 11 == 1 {
        ("oak_wood", "birch_leaves[persistent=true]")
    } else if small || has(&["Linden", "Basswood"]) {
        ("oak_wood", "azalea_leaves[persistent=true]")
    } else if has(&["Maple", "Elm"]) || seed % 5 == 2 {
        ("dark_oak_wood", "dark_oak_leaves[persistent=true]")
    } else {
        ("oak_wood", "oak_leaves[persistent=true]")
    };

    // Build in a padded local volume. 1 = foliage, 2 = bark on all faces,
    // including stair-stepped limbs. No exposed rings on diagonal branches.
    const SIDE: usize = 25;
    const LAYER: usize = SIDE * SIDE;
    const MID: i32 = (SIDE / 2) as i32;
    let index = |a: i32, y: i32, b: i32| {
        y as usize * LAYER + (b + MID) as usize * SIDE + (a + MID) as usize
    };
    let mut shape = [0u8; LAYER * 29];
    let fork = if vase { h * 4 / 10 } else { h / 3 }.max(3);
    let leader = if pine {
        h - 2
    } else if h < 7 {
        h - 1
    } else {
        h - (h / 4).max(2)
    };
    for y in 1..=leader {
        shape[index(0, y, 0)] = 2;
    }
    if pine {
        for y in 3..=h {
            let span = r as f32 * (h - y) as f32 / (h - 3) as f32
                + if y % 3 == 0 || h < 7 { 0.45 } else { -0.18 };
            for a in -r - 1..=r + 1 {
                for b in -r - 1..=r + 1 {
                    let tip = (hash(x + a + 31 * y, z + b) % 9) as f32 * 0.09 - 0.31;
                    if a * a + b * b <= (span + tip).max(0.).powi(2) as i32 {
                        shape[index(a, y, b)] = shape[index(a, y, b)].max(1);
                    }
                }
            }
        }
    } else {
        // Overlap irregular ellipsoids around the ends of ascending boughs.
        // The uppermost lobe covers the leader even on young street trees.
        let limbs = if h < 7 { 0 } else { r + 2 };
        // Vary the outline without sprinkling loose leaf blocks. Wide
        // vase-shaped elms carry a second, higher tier at the outer tips.
        // Broad oaks put more of their mass low on the spreading branches.
        let full = !small && !narrow && h >= 10;
        let tilt = if full { (r / 4) as f64 } else { 0. };
        let lean = (seed >> 8) as f64;
        for k in 0..=limbs {
            let variant = hash(x + 23 * k, z - 73 * k);
            let angle = seed as f64 + 2.39996 * k as f64;
            let reach = if k == 0 {
                0.
            } else {
                let spread = if vase {
                    0.53
                } else if narrow {
                    0.36
                } else {
                    0.45
                };
                r as f64 * (spread + 0.045 * (variant % 5) as f64)
            };
            let shift = if k == 0 { tilt } else { 0. };
            let ax = (angle.sin() * reach + shift * lean.sin()).round() as i32;
            let bz = (angle.cos() * reach + shift * lean.cos()).round() as i32;
            let ry = if k == 0 { h - leader } else { (h / 5).max(2) };
            let cy = if k == 0 {
                leader
            } else {
                let lift = ((variant >> 8) as i32) % (h / 3);
                (fork + ry + lift).min(h - ry - 1).max(fork)
            };
            let width = if k == 0 && limbs == 0 {
                r
            } else {
                (r * 3 / 5).max(2) + i32::from(full && r < 8 && variant.is_multiple_of(3))
            };
            let width_z = if full && variant % 4 == 1 {
                (width - 1).max(2)
            } else {
                width
            };
            for y in (cy - ry).max(3)..=cy + ry {
                for a in ax - width..=ax + width {
                    for b in bz - width_z..=bz + width_z {
                        // Flatten the small crown of newly planted street
                        // trees so the foliage is carried above the sidewalk.
                        let dy = if limbs == 0 { 0.52 } else { 1. };
                        let d = (a - ax).pow(2) as f32 / (width * width) as f32
                            + (b - bz).pow(2) as f32 / (width_z * width_z) as f32
                            + dy * (y - cy).pow(2) as f32 / (ry * ry) as f32;
                        let fringe = (hash(x + a + y * 31, z + b - y * 71) % 41) as f32 * 0.01;
                        if d <= 0.80 + fringe || (a == ax && b == bz) {
                            let cell = &mut shape[index(a, y, b)];
                            *cell = (*cell).max(1);
                        }
                    }
                }
            }
            let mut a = 0;
            let mut b = 0;
            for y in fork..=cy {
                let t = (y - fork + 1) as f32 / (cy - fork + 1) as f32;
                shape[index(a, y, b)] = 2;
                while a != (ax as f32 * t).round() as i32 {
                    a += ax.signum();
                    shape[index(a, y, b)] = 2;
                }
                while b != (bz as f32 * t).round() as i32 {
                    b += bz.signum();
                    shape[index(a, y, b)] = 2;
                }
            }
        }
    }

    // Flood only through free, face-connected cells. This removes detached
    // fringes and stops a canopy at walls, overhangs and neighboring trees.
    sites.limit(w, x, z);
    let mut stack = vec![index(0, 1, 0)];
    let mut connected = Vec::new();
    let mut leaves = 0;
    while let Some(i) = stack.pop() {
        let part = std::mem::take(&mut shape[i]);
        if part == 0 {
            continue;
        }
        let u = x + (i % SIDE) as i32 - MID;
        let v = z + (i % LAYER / SIDE) as i32 - MID;
        let y = g + (i / LAYER) as i32;
        if !inside(u, v) || y >= 192 || w.get(u, y, v) != "air" {
            continue;
        }
        if u != x || v != z {
            // Maintain a one-block shoulder beside each clear route and
            // keep a strip of daylight immediately outside windows.
            if y <= sites.limit(w, u, v)
                || [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|&(a, b)| y < sites.limit(w, u + a, v + b))
            {
                continue;
            }
        }
        connected.push((u, y, v, part));
        leaves += usize::from(part == 1);
        stack.extend([i - 1, i + 1, i - SIDE, i + SIDE, i - LAYER, i + LAYER]);
    }
    if leaves < (r * r * 2) as usize {
        return false;
    }
    if surface == "smooth_stone" {
        sites.paved.push((x, g, z));
    }
    for (u, y, v, part) in connected {
        w.set(u, y, v, if part == 2 { wood } else { leaf });
    }
    w.set(x, g, z, "rooted_dirt");
    for a in -r..=r {
        for b in -r..=r {
            if a * a + b * b <= (r + 1).pow(2) {
                sites.taken[ix(x + a, z + b)] |= CROWN;
            }
        }
    }
    true
}

// Survey/pavement registration is not always exact. Preserve the original
// search order, extending it to two metres only for a sign conflict. Lidar
// trees already have alternative peaks in the same canopy.
fn mapped_tree(
    w: &mut World,
    sites: &mut Sites,
    x: i32,
    z: i32,
    height: i32,
    species: &str,
    street: bool,
) -> bool {
    let mut blocked = false;
    for (a, b) in [
        (0, 0),
        (1, 0),
        (0, 1),
        (-1, 0),
        (0, -1),
        (1, 1),
        (-1, -1),
        (1, -1),
        (-1, 1),
        (2, 0),
        (0, 2),
        (-2, 0),
        (0, -2),
    ] {
        let distance = a * a + b * b;
        if !blocked && (distance > 2 || !street && distance > 0) {
            break;
        }
        if !inside(x + a, z + b) {
            continue;
        }
        if sites.taken[ix(x + a, z + b)] & SIGN_VIEW != 0 {
            blocked = true;
        } else if grow(w, sites, x + a, z + b, height, species) {
            return true;
        }
    }
    false
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Planting {
    Lawn,
    Wood,
    Meadow,
    Garden,
    Flowerbed,
    Hedge,
    Mown,
}

// Rasterize planted areas separately from the canopy. A mapped pocket
// garden can sit under the edge of a tree, but never replace a walkway.
fn mapped_plants(w: &mut World, sites: &mut Sites) -> Vec<Planting> {
    use Planting::*;
    let mut beds = vec![Lawn; N];
    let mut count = 0;
    for line in fs::read_to_string("data/ways.jsonl").unwrap().lines() {
        let mut feature: Value = serde_json::from_str(line).unwrap();
        let t = &feature["tags"];
        let bed = if t["natural"] == "tree"
            && feature["points"].as_array().is_some_and(|p| p.len() == 1)
        {
            let point = &feature["points"][0];
            let x = point[0].as_f64().unwrap().round() as i32;
            let z = point[1].as_f64().unwrap().round() as i32;
            if !inside(x, z) || sites.taken[ix(x, z)] & CROWN != 0 {
                continue;
            }
            let name = t["species:en"]
                .as_str()
                .or(t["leaf_type"].as_str())
                .unwrap_or("tree");
            let h = (-1..=1)
                .flat_map(|a| (-1..=1).map(move |b| (a, b)))
                .map(|(a, b)| w.roof(x + a, z + b) - w.ground(x, z))
                .max()
                .unwrap();
            let h = if (4..=26).contains(&h) {
                h
            } else {
                6 + (hash(x, z) % 4) as i32
            };
            count += usize::from(mapped_tree(w, sites, x, z, h, name, false));
            continue;
        } else if t["leisure"] == "pitch" || t["leisure"] == "outdoor_seating" {
            Mown
        } else if t["natural"] == "wood" || t["natural"] == "scrub" || t["landuse"] == "forest" {
            Wood
        } else if t["natural"] == "grassland" || t["landuse"] == "meadow" {
            Meadow
        } else if t["leisure"] == "garden" {
            Garden
        } else if t["landuse"] == "flowerbed" {
            Flowerbed
        } else if t["barrier"] == "hedge" || t["natural"] == "shrub" {
            Hedge
        } else {
            continue;
        };
        let points: Vec<[f64; 2]> = serde_json::from_value(feature["points"].take()).unwrap();
        let mut draw = |x, z| {
            if inside(x, z) {
                beds[ix(x, z)] = beds[ix(x, z)].max(bed);
            }
        };
        if points.len() == 1 {
            draw(points[0][0].round() as i32, points[0][1].round() as i32);
        } else if bed == Hedge {
            for edge in points.windows(2) {
                let [x, z] = edge[0];
                let (dx, dz) = (edge[1][0] - x, edge[1][1] - z);
                let n = dx.hypot(dz).ceil().max(1.) as i32;
                for i in 0..=n {
                    let t = i as f64 / n as f64;
                    draw((x + dx * t).round() as i32, (z + dz * t).round() as i32);
                }
            }
        } else if points.len() >= 4 && points.first() == points.last() {
            let mut hits = vec![];
            let lo = points.iter().map(|p| p[1].ceil() as i32).min().unwrap();
            let hi = points.iter().map(|p| p[1].ceil() as i32).max().unwrap();
            for z in lo..hi {
                hits.clear();
                for e in points.windows(2) {
                    let [x0, z0] = e[0];
                    let [x1, z1] = e[1];
                    if (z0 > z as f64) != (z1 > z as f64) {
                        hits.push((x0 + (x1 - x0) * (z as f64 - z0) / (z1 - z0)).ceil() as i32);
                    }
                }
                hits.sort_unstable();
                for pair in hits.chunks_exact(2) {
                    for x in pair[0]..pair[1] {
                        draw(x, z);
                    }
                }
            }
        }
    }
    eprintln!("{count} additional mapped trees");
    beds
}

fn understory(w: &mut World, beds: &[Planting], taken: &[u8]) {
    use Planting::*;
    for z in -1609..=1609 {
        for x in WEST..=1609 {
            if !inside(x, z) || plaza(x, z) {
                continue;
            }
            let i = ix(x, z);
            let bed = beds[i];
            let g = w.ground(x, z);
            if bed == Mown
                || taken[i] & SIGN_VIEW != 0
                || !turf(w.get(x, g, z))
                || w.get(x, g + 1, z) != "air"
            {
                continue;
            }
            let roll = hash(x + 137, z - 41) % 100;
            // Color drifts across adjacent plants, with ragged edges between
            // groups. Ferns prefer shade. Leave bright, open lawns mown.
            let patch = hash(
                (x + (roll % 3) as i32).div_euclid(4),
                (z + (roll % 2) as i32).div_euclid(4),
            );
            let plant = if matches!(bed, Wood | Meadow) {
                // Keep banks that touch the water for lakes::detail. Leave
                // trail margins low and preserve sight lines into the woods.
                if roll >= 42
                    || [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(a, b)| {
                        let (u, v) = (x + a, z + b);
                        !turf(w.get(u, w.ground(u, v), v))
                    })
                    || entrance(w, x, z)
                {
                    continue;
                }
                if bed == Wood {
                    if roll < 9 && patch.is_multiple_of(5) {
                        "azalea"
                    } else if roll < 24 {
                        "fern"
                    } else {
                        "short_grass"
                    }
                } else if !patch.is_multiple_of(4) && roll < 14 {
                    ["oxeye_daisy", "dandelion", "azure_bluet", "cornflower"]
                        [(patch / 4 % 4) as usize]
                } else {
                    "short_grass"
                }
            } else if bed != Lawn {
                if entrance(w, x, z) {
                    continue;
                }
                let border = bed == Garden
                    && [(0, 1), (1, 0), (-1, 0), (0, -1)].iter().any(|&(a, b)| {
                        let (u, v) = (x + a, z + b);
                        matches!(
                            w.get(u, w.ground(u, v), v),
                            "smooth_stone" | "stone_bricks" | "bricks"
                        )
                    });
                if bed == Hedge || border && !patch.is_multiple_of(3) {
                    if roll < 8 {
                        "flowering_azalea_leaves[persistent=true]"
                    } else {
                        "azalea_leaves[persistent=true]"
                    }
                } else if bed == Garden && patch.is_multiple_of(5) {
                    if roll < 15 {
                        "flowering_azalea"
                    } else if roll < 60 {
                        "azalea"
                    } else {
                        "fern"
                    }
                } else if roll < if bed == Flowerbed { 80 } else { 38 } {
                    [
                        "oxeye_daisy",
                        "dandelion",
                        "allium",
                        "cornflower",
                        "poppy",
                        "azure_bluet",
                        "orange_tulip",
                        "pink_tulip",
                    ][patch as usize % 8]
                } else if roll < 88 {
                    "short_grass"
                } else {
                    continue;
                }
            } else {
                let [r, c, b] = w.color(x, z).map(i32::from);
                if c <= r + 3 || c <= b + 6 {
                    continue;
                }
                let shade = taken[i] != 0 && c < 95;
                if shade && roll < 7 {
                    "fern"
                } else if !shade && patch % 23 == 1 && roll < 15 {
                    ["oxeye_daisy", "dandelion", "azure_bluet", "cornflower"]
                        [(patch / 23 % 4) as usize]
                } else if roll
                    < if shade {
                        15
                    } else if patch % 5 == 1 {
                        9
                    } else {
                        3
                    }
                {
                    "short_grass"
                } else {
                    continue;
                }
            };
            w.set(x, g + 1, z, plant);
        }
    }
}
pub fn trees(w: &mut World) {
    let mut sites = Sites::new();
    sites.protect_signs(w);
    let mut count = 0;
    for line in fs::read_to_string("data/trees.jsonl")
        .unwrap()
        .lines()
        .chain(fs::read_to_string("data/west-trees.jsonl").unwrap().lines())
    {
        let v: Value = serde_json::from_str(line).unwrap();
        let s = v[2].as_str().unwrap_or("");
        if v[4] != "Active" || s.contains("Vacant") || s.contains("Stump") {
            continue;
        }
        let x = v[0].as_f64().unwrap().round() as i32;
        let z = v[1].as_f64().unwrap().round() as i32;
        let estimate = (4. + v[3].as_f64().unwrap_or(8.) * 0.52).min(22.) as i32;
        let mut h = 0;
        for a in -1..=1 {
            for b in -1..=1 {
                h = h.max(w.roof(x + a, z + b) - w.ground(x, z))
            }
        }
        if h < 4 || h > estimate + 7 {
            h = estimate
        }
        count += usize::from(mapped_tree(w, &mut sites, x, z, h, s, true));
    }
    eprintln!("{count} street trees");
    let beds = mapped_plants(w, &mut sites);
    // Favor local maxima of the canopy model. Suppress roofs, lake glints,
    // and pavement with the summer aerial green channel and mapped ground.
    let mut peaks = vec![];
    for z in -1609..=1609 {
        for x in WEST..=1609 {
            if !inside(x, z) {
                continue;
            }
            let i = ix(x, z);
            let g = w.ground(x, z);
            if !matches!(w.get(x, g, z), "grass_block" | "moss_block")
                || w.get(x, g + 1, z) != "air"
            {
                continue;
            }
            let [r, c, b] = w.color(x, z).map(i32::from);
            let h = w.roof(x, z) - g;
            if (4..=33).contains(&h)
                && sites.taken[i] == 0
                && beds[i] != Planting::Mown
                && c > r + 3
                && c > b + 5
                && c < 151
                && w.class(x, z) != 6
            {
                peaks.push((h, x, z));
            }
        }
    }
    peaks.sort_unstable();
    for (h, x, z) in peaks.into_iter().rev() {
        if sites.taken[ix(x, z)] != 0 {
            continue;
        }
        let mut near = 0;
        for a in -2..=2 {
            for b in -2..=2 {
                if w.roof(x + a, z + b) > w.ground(x, z) + h / 2 {
                    near += 1
                }
            }
        }
        if near >= 9 && grow(w, &mut sites, x, z, h, "") {
            count += 1
        }
    }
    eprintln!("{count} inventory and lidar trees");
    understory(w, &beds, &sites.taken);
    tree_wells(w, &sites.paved);
}

// Small paired grates, parallel to the longer stretch of sidewalk. Match
// Madison's concrete terrace planting detail without a raised planter that
// would narrow the route. A plain earth pit still fits beside a curb ramp.
fn tree_wells(w: &mut World, trees: &[(i32, i32, i32)]) {
    let mut count = 0;
    for &(x, g, z) in trees {
        let clear = |a, b| {
            w.ground(a, b) == g
                && w.get(a, g, b) == "smooth_stone"
                && w.get(a, g + 1, b) == "air"
                && w.get(a, g + 2, b) == "air"
        };
        let axis = [(1, 0), (0, 1)]
            .into_iter()
            .filter(|&(a, b)| {
                [-1, 1].into_iter().all(|k| {
                    let (u, v) = (x + k * a, z + k * b);
                    clear(u, v)
                        && w.get(u, g - 1, v) == "dirt"
                        && [(1, 0), (0, 1), (-1, 0), (0, -1)]
                            .into_iter()
                            .all(|(da, db)| {
                                w.ground(u + da, v + db) == g
                                    && !matches!(
                                        w.get(u + da, g, v + db),
                                        "yellow_concrete" | "white_concrete" | "green_terracotta"
                                    )
                            })
                })
            })
            .max_by_key(|&(a, b)| {
                [-1, 1]
                    .into_iter()
                    .flat_map(|k| (2..=4).map(move |d| k * d))
                    .filter(|k| clear(x + a * k, z + b * k))
                    .count()
            });
        let Some((a, b)) = axis else { continue };
        for k in [-1, 1] {
            let (u, v) = (x + a * k, z + b * k);
            w.set(u, g - 1, v, "rooted_dirt");
            w.set(u, g, v, "waxed_exposed_copper_grate");
        }
        count += 1;
    }
    eprintln!("{count} street tree grates");
}

pub(crate) fn shore_and_gardens(w: &mut World) {
    lakes::detail(w);
    parkshore::detail(w);
    gardens::detail(w);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lidar_shadow_is_bounded() {
        let mut samples = vec![0.; 81];
        samples[0] = 64.;
        samples[80] = 82.;
        fill(&mut samples, 9);
        assert!(samples.iter().all(|v| (64.0..=82.0).contains(v)));
        assert_eq!((samples[0], samples[80]), (64., 82.));
    }
}
