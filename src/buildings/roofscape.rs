//! Small features lost to the terrace median. Locate plant by residual
//! height and contrast against the surrounding membrane. Solar is mapped
//! separately, since a cast shadow can look just like a blue panel.
pub(crate) mod low_wings;
mod service;
use crate::World;
pub(crate) use service::service;
use std::{collections::HashSet, sync::OnceLock};
type Cell = (i32, i32);
const AIR: &str = "air";

fn solar() -> &'static HashSet<Cell> {
    static PANELS: OnceLock<HashSet<Cell>> = OnceLock::new();
    PANELS.get_or_init(|| {
        let mut panels = HashSet::new();
        let mut cuts = vec![];
        for line in std::fs::read_to_string("data/ways.jsonl")
            .unwrap()
            .lines()
            .filter(|s| s.contains("photovoltaic"))
        {
            let mut obj: serde_json::Value = serde_json::from_str(line).unwrap();
            if obj["tags"]["generator:source"] != "solar" {
                continue;
            }
            let pts: Vec<[f64; 2]> = serde_json::from_value(obj["points"].take()).unwrap();
            if pts.len() < 4 || pts.first() != pts.last() {
                continue;
            }
            let lo = pts.iter().map(|p| p[1].floor() as i32).min().unwrap();
            let hi = pts.iter().map(|p| p[1].ceil() as i32).max().unwrap();
            let rings = [pts];
            for z in lo..hi {
                crate::buildings::raster(&rings, z, &mut cuts);
                for pair in cuts.chunks_exact(2) {
                    for x in pair[0]..pair[1] {
                        panels.insert((x, z));
                    }
                }
            }
        }
        panels
    })
}

struct Roof<'a> {
    width: usize,
    origin: Cell,
    depth: &'a [u8],
    levels: &'a [i32],
}
impl Roof<'_> {
    fn index(&self, (x, z): Cell) -> Option<usize> {
        let (x, z) = (x - self.origin.0, z - self.origin.1);
        if x < 0 || z < 0 || x as usize >= self.width {
            return None;
        }
        let i = z as usize * self.width + x as usize;
        (i < self.levels.len()).then_some(i)
    }
}

#[derive(Clone, Copy)]
struct Pad {
    center: Cell,
    y: i32,
    axis: Cell,
}
impl Pad {
    fn at(self, u: i32, v: i32) -> Cell {
        let (a, b) = self.axis;
        (self.center.0 + a * u - b * v, self.center.1 + b * u + a * v)
    }
    fn put(self, w: &mut World, u: i32, v: i32, h: i32, b: &str) {
        let (x, z) = self.at(u, v);
        w.set(x, self.y + h, z, b)
    }
    fn clear(self, w: &World, r: &Roof, half: i32, side: i32) -> bool {
        (-half - 1..=half + 1).all(|u| {
            (-side - 1..=side + 1).all(|v| {
                let (x, z) = self.at(u, v);
                r.index((x, z))
                    .is_some_and(|i| r.depth[i] >= 2 && r.levels[i] == self.y)
                    && (1..=4).all(|h| w.get(x, self.y + h, z) == AIR)
            })
        })
    }
    fn facing(self) -> &'static str {
        match self.axis {
            (1, 0) => "south",
            (-1, 0) => "north",
            (0, 1) => "west",
            _ => "east",
        }
    }
    // Insulated plenum with a low intake, contrasting grille and a
    // paired fan bank. Put the return duct on the plant side of the pad.
    fn chiller(self, w: &mut World, long: bool, pale: bool) {
        let half = if long { 2 } else { 1 };
        let jacket = if pale {
            "smooth_quartz"
        } else {
            "polished_andesite"
        };
        let lid = if pale {
            "smooth_quartz_slab"
        } else {
            "polished_andesite_slab"
        };
        for u in -half..=half {
            for v in -1..=0 {
                self.put(
                    w,
                    u,
                    v,
                    1,
                    if u.abs() == half || v == 0 && u == 0 {
                        jacket
                    } else {
                        "polished_deepslate"
                    },
                );
                self.put(
                    w,
                    u,
                    v,
                    2,
                    if v == -1 && (if long { u.abs() == 1 } else { u == 0 }) {
                        "waxed_exposed_copper_grate"
                    } else {
                        lid
                    },
                );
            }
        }
        for u in 0..=half {
            self.put(
                w,
                u,
                1,
                1,
                if u == 0 {
                    "smooth_stone"
                } else {
                    "smooth_stone_slab"
                },
            )
        }
    }
    // Low rectangular air handler with a service aisle, two return ducts
    // and banding across the plenum, for long institutional roof decks.
    fn plenum(self, w: &mut World, path: &str) {
        for u in -4i32..=4 {
            let band = u.abs() == 2;
            self.put(w, u, 2, 0, path);
            for v in -1..=0 {
                if u.abs() <= 3 {
                    self.put(
                        w,
                        u,
                        v,
                        1,
                        if band {
                            "smooth_stone"
                        } else if v == 0 {
                            "polished_deepslate"
                        } else {
                            "light_gray_concrete"
                        },
                    );
                    self.put(
                        w,
                        u,
                        v,
                        2,
                        if band {
                            "polished_andesite_slab"
                        } else {
                            "smooth_stone_slab"
                        },
                    );
                }
            }
            if u.abs() >= 3 {
                self.put(w, u, 1, 1, "smooth_stone_slab");
                if u.abs() == 4 {
                    self.put(w, u, 0, 1, "smooth_stone");
                    self.put(w, u, -1, 1, "smooth_stone_slab");
                }
            }
        }
    }
    // An enclosed lift or air-handling headhouse. Dark side vents,
    // coping with a finer central deck, and a service door on the lit side.
    fn housing(self, w: &mut World, pale: bool, linked: bool, path: &str) {
        let jacket = if pale {
            "light_gray_concrete"
        } else {
            "polished_andesite"
        };
        for u in -2i32..=2 {
            for v in -1i32..=1 {
                let edge = u.abs() == 2 || v.abs() == 1;
                if edge {
                    for h in 1..=2 {
                        let b = if v == -1 && u.abs() < 2 || u.abs() == 2 && v == 0 && h == 2 {
                            "polished_deepslate"
                        } else {
                            jacket
                        };
                        self.put(w, u, v, h, b);
                    }
                }
                self.put(
                    w,
                    u,
                    v,
                    3,
                    if edge {
                        "smooth_stone_slab"
                    } else {
                        "smooth_stone"
                    },
                );
            }
        }
        for (h, half) in [(1, "lower"), (2, "upper")] {
            self.put(
                w,
                -1,
                1,
                h,
                &format!("iron_door[half={half},facing={}]", self.facing()),
            )
        }
        self.put(w, 0, 1, 2, "ochre_froglight");
        self.put(w, 1, 0, 4, "iron_trapdoor");
        for u in -2..=if linked { 6 } else { 2 } {
            self.put(w, u, 2, 0, path)
        }
        if linked {
            // Dogleg duct. Keep both grilles clear of the service strip.
            for u in 3..=5 {
                self.put(
                    w,
                    u,
                    0,
                    1,
                    if u == 4 {
                        "polished_andesite"
                    } else {
                        "smooth_stone"
                    },
                )
            }
            for u in 5..=7 {
                self.put(w, u, -1, 1, "polished_andesite");
                self.put(
                    w,
                    u,
                    -1,
                    2,
                    if u == 6 {
                        "smooth_stone_slab"
                    } else {
                        "waxed_exposed_copper_grate"
                    },
                );
                self.put(w, u, 1, 0, path);
            }
            self.put(w, 7, 0, 1, "smooth_stone_slab");
        }
    }
    fn lights(self, w: &mut World) {
        for u in -3i32..=3 {
            for v in -1i32..=1 {
                if u.abs() % 2 == 0 {
                    self.put(w, u, v, 0, "light_blue_stained_glass");
                    self.put(w, u, v, 1, "light_blue_stained_glass");
                } else {
                    self.put(w, u, v, 1, "smooth_quartz_slab")
                }
            }
        }
    }
    fn garden(self, w: &mut World) {
        for u in -3i32..=3 {
            for v in -2i32..=2 {
                if v == -2 || u.abs() == 3 {
                    self.put(w, u, v, 1, "moss_block");
                    if v == -2 || v == 1 {
                        self.put(w, u, v, 2, "azalea_leaves[persistent=true]")
                    }
                } else {
                    self.put(w, u, v, 0, "spruce_planks")
                }
            }
        }
        let back = Pad {
            axis: (-self.axis.0, -self.axis.1),
            ..self
        }
        .facing();
        let seat = format!("oak_stairs[facing={back}]");
        for u in -1..=1 {
            self.put(w, u, -1, 1, &seat)
        }
        self.put(w, -2, -1, 1, "potted_fern");
    }
}

#[derive(Default, Clone, Copy)]
struct Sample {
    rise: i32,
    light: i32,
    green: bool,
    cool: bool,
    // Second highest and second lowest of nine sub-metre samples.
    // A single white pixel or an antenna cannot create a new vent.
    bright: u8,
    dark: u8,
    aerial: bool,
    neutral: bool,
    deck: u8,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Feature {
    Lift,
    Plant,
    Glass,
    Rooflight,
    Vent,
    Terrace,
}

impl Sample {
    fn read(w: &World, x: i32, z: i32, rise: i32) -> Self {
        let [r, g, b] = w.color(x, z).map(i32::from);
        // Summer imagery still identifies planted beds better than the
        // April flight, especially when a tree shades part of the roof.
        let green = g > r + 9 && g > b + 10 && g > 50;
        let Some(mut px) = crate::landscape::ortho::block(x, z) else {
            return Self {
                rise,
                light: (r + g * 2 + b) / 4,
                green,
                cool: b > r + 18 && g > r + 7 && b > 130,
                ..Self::default()
            };
        };
        let luma = |&[r, g, b]: &[u8; 3]| ((r as u16 + g as u16 * 2 + b as u16) / 4) as u8;
        px.sort_unstable_by_key(luma);
        let [r, g, b] = px[4].map(i32::from);
        Self {
            rise,
            green,
            aerial: true,
            bright: luma(&px[7]),
            dark: luma(&px[1]),
            deck: 0,
            light: luma(&px[4]) as i32,
            cool: b > r + 10 && g > r + 5 && b > 140,
            neutral: r.max(g).max(b) - r.min(g).min(b) < 26 && r >= 47 && !(r < 66 && b > r + 17),
        }
    }
}

// A single roof often combines pale membrane, dark bitumen and masonry
// wings. Select finishes per connected deck, never per pixel. Skip colored
// roofs and decks with insufficient unshadowed, level, neutral samples.
fn finishes(w: &mut World, r: &Roof, cells: &[Cell], samples: &mut [Sample], roof: &str) {
    let mut visited = vec![false; samples.len()];
    let mut group = vec![];
    let mut colors = vec![];
    for &cell in cells {
        let i = r.index(cell).unwrap();
        if visited[i] {
            continue;
        }
        let y = r.levels[i];
        visited[i] = true;
        group.clear();
        colors.clear();
        group.push(cell);
        let mut next = 0;
        let mut rim = 0;
        let mut bright_rim = 0;
        while next < group.len() {
            let (x, z) = group[next];
            next += 1;
            let i = r.index((x, z)).unwrap();
            let p = samples[i];
            if p.aerial
                && r.depth[i] >= 3
                && p.neutral
                && p.rise.abs() <= 1
                && p.bright - p.dark < 45
            {
                colors.push(p.light);
            }
            let mut edge = false;
            for c in [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)] {
                let Some(j) = r.index(c) else { continue };
                if r.levels[j] != y {
                    edge = true;
                    continue;
                }
                if !visited[j] {
                    visited[j] = true;
                    group.push(c)
                }
            }
            if edge && p.aerial {
                rim += 1;
                if p.bright >= 184 {
                    bright_rim += 1
                }
            }
        }
        if colors.len() < 36 || colors.len() * 4 < group.len() {
            continue;
        }
        colors.sort_unstable();
        let mid = colors[colors.len() / 2];
        if colors[3 * colors.len() / 4] - colors[colors.len() / 4] > 44 {
            continue;
        }
        let finish = match mid {
            0..=94 => "gray_terracotta",
            95..=134 => "stone",
            135..=166 => "light_gray_concrete",
            167..=199 => "smooth_stone",
            _ => "white_concrete",
        };
        let generic = matches!(
            roof,
            "stone" | "light_gray_concrete" | "smooth_stone" | "deepslate_tiles"
        );
        for &(x, z) in &group {
            let i = r.index((x, z)).unwrap();
            samples[i].deck = mid as u8;
            if generic && w.get(x, y, z) == roof {
                w.set(x, y, z, finish);
            }
            if generic
                && rim >= 16
                && bright_rim * 2 >= rim
                && w.get(x, y + 1, z) == "smooth_stone_slab"
            {
                w.set(x, y + 1, z, "smooth_quartz_slab");
            }
        }
    }
}

fn classify(patch: [Sample; 9], background: i32) -> Option<(Feature, i32)> {
    let center = patch[4];
    let background = if center.deck > 0 {
        center.deck as i32
    } else {
        background
    };
    let mut high = 0;
    let mut raised = 0;
    let mut green = 0;
    let mut bright = 0;
    let mut cool = 0;
    let mut noise = 0;
    let mut lo = 255;
    let mut hi = 0;
    for p in patch {
        if !(-1..=4).contains(&p.rise) {
            noise += 1;
        }
        if (2..=4).contains(&p.rise) {
            high += 1
        }
        if (1..=4).contains(&p.rise) {
            raised += 1
        }
        if p.green {
            green += 1
        }
        if p.light > background + 42 && p.light > 165 {
            bright += 1
        }
        if p.cool {
            cool += 1
        }
        hi = hi.max(p.light);
        lo = lo.min(p.light);
    }
    if noise > 2 {
        return None;
    }
    let contrast = (hi - lo).min(125);
    if green >= 6 {
        return Some((Feature::Terrace, 900 + green));
    }
    if high >= 5 || high >= 3 && raised >= 7 && contrast >= 48 {
        return Some((Feature::Lift, 600 + high * 20 + contrast));
    }
    if !center.aerial && raised < 5 && (cool >= 5 && bright >= 2 || bright >= 6 && contrast >= 48) {
        return Some((Feature::Glass, 380 + bright * 10 + contrast));
    }
    // A uniformly elevated one-metre plateau may be rounding on the
    // membrane. Ask for local relief or a corresponding aerial edge.
    if (raised >= 4 && (raised < 9 || contrast >= 30)) || contrast > 80 && raised >= 2 {
        let detail = if center.aerial {
            (center.bright - center.dark) as i32 / 2 + (center.light - background).abs() / 2
        } else {
            0
        };
        return Some((Feature::Plant, 220 + contrast + raised * 14 + detail));
    }
    None
}

// Compare highlights with a collar on the SAME terrace. A shadow boundary
// generally crosses the entire collar, while a hatch or fan housing forms
// an island with two or more distinct bright edges at this resolution.
fn small_feature(
    r: &Roof,
    samples: &[Sample],
    x: i32,
    z: i32,
    patch: [Sample; 9],
) -> Option<(Feature, i32)> {
    let p = patch[4];
    if !p.aerial || p.green || p.light < 122 || p.rise.abs() > 2 || p.bright < 152 {
        return None;
    }
    let y = r.levels[r.index((x, z))?];
    let mut collar = [0; 16];
    for (k, (dx, dz)) in [
        (-3, -3),
        (-1, -3),
        (1, -3),
        (3, -3),
        (3, -1),
        (3, 1),
        (3, 3),
        (1, 3),
        (-1, 3),
        (-3, 3),
        (-3, 1),
        (-3, -1),
        (-4, 0),
        (4, 0),
        (0, -4),
        (0, 4),
    ]
    .into_iter()
    .enumerate()
    {
        let i = r.index((x + dx, z + dz))?;
        if r.levels[i] != y || r.depth[i] < 2 || !samples[i].aerial {
            return None;
        }
        collar[k] = samples[i].light;
    }
    collar.sort_unstable();
    if collar[7] < 45 || collar[12] - collar[3] > 65 || p.light < collar[12] + 30 {
        return None;
    }
    let lit = patch.iter().filter(|s| s.light > collar[12] + 24).count();
    let detailed = patch.iter().filter(|s| s.bright - s.dark > 34).count();
    let relief = patch.iter().filter(|s| (1..=2).contains(&s.rise)).count();
    let score = (p.light - collar[7]).min(120);
    // Small frosted lights often have a neutral white top rather than
    // a blue tint. Require an isolated, bright, low-profile rectangle.
    if lit >= 3
        && relief <= 2
        && (patch.iter().filter(|s| s.cool).count() >= 2
            || p.neutral && p.light >= 165 && p.bright >= 184 && detailed >= 2)
        && patch.iter().all(|s| s.rise.abs() <= 1)
    {
        return Some((Feature::Rooflight, 420 + score));
    }
    if lit >= 2 && detailed >= 2 && relief >= 1 && patch.iter().all(|s| s.rise.abs() <= 3) {
        return Some((Feature::Vent, 205 + score));
    }
    None
}

#[allow(clippy::too_many_arguments)]
pub fn build(
    w: &mut World,
    cells: &[Cell],
    depth: &[u8],
    heights: &[i32],
    raw: &[i32],
    width: usize,
    origin: Cell,
    base: i32,
    angle: f64,
    roof: &str,
    residential: bool,
    seed: usize,
    allow_service: bool,
) {
    let r = Roof {
        width,
        origin,
        depth,
        levels: heights,
    };
    let mut samples = vec![Sample::default(); raw.len()];
    let mut values = vec![];
    let panels = solar();
    for &(x, z) in cells {
        let i = r.index((x, z)).unwrap();
        let y = heights[i];
        if y < base + 4 {
            continue;
        }
        if depth[i] >= 2 && panels.contains(&(x, z)) && y < 191 && w.get(x, y + 1, z) == AIR {
            w.set(x, y + 1, z, "daylight_detector[inverted=true]");
        }
        samples[i] = Sample::read(w, x, z, raw[i] - y);
        if depth[i] >= 3 {
            values.push(samples[i].light)
        }
    }
    if values.len() < 45 {
        return;
    }
    let mid = values.len() / 2;
    let background = *values.select_nth_unstable(mid).1;
    if samples.iter().any(|p| p.aerial) {
        finishes(w, &r, cells, &mut samples, roof);
    }
    let mut proposals = vec![];
    let mut fallback = None;
    for &(x, z) in cells {
        let i = r.index((x, z)).unwrap();
        let y = heights[i];
        if depth[i] < 4 || y < base + 5 || y > 187 {
            continue;
        }
        let patch = std::array::from_fn(|j| samples[i - width - 1 + j / 3 * width + j % 3]);
        if let Some((kind, score)) =
            classify(patch, background).or_else(|| small_feature(&r, &samples, x, z, patch))
        {
            proposals.push((score + depth[i] as i32, kind, (x, z), y))
        } else if depth[i] >= 6 && y >= base + 9 && patch.iter().all(|p| p.rise.abs() <= 1) {
            let score = depth[i] as i32 * 8 + (background - samples[i].light).abs().min(60);
            if fallback.is_none_or(|(prev, _, _, _)| prev < score) {
                fallback = Some((score, Feature::Plant, (x, z), y));
            }
        }
    }
    // On large unbroken decks a single low service unit is plausible.
    // Never fill empty space with a repeating lattice of equipment.
    if cells.len() >= 800 {
        proposals.extend(fallback)
    }
    proposals.sort_by_key(|p| std::cmp::Reverse(p.0));
    let limit = (cells.len() / 500 + 1).min(10);
    let path = if matches!(roof, "smooth_stone" | "light_gray_concrete" | "stone") {
        "polished_andesite"
    } else {
        "smooth_stone"
    };
    let mut placed: Vec<Cell> = vec![];
    let mut lifts = 0;
    let mut gardens = 0;
    let axis = if angle.cos().abs() >= angle.sin().abs() {
        (1, 0)
    } else {
        (0, 1)
    };
    let mut plenums = 0;
    for (score, feature, center, y) in proposals {
        if score < 200 && !placed.is_empty() {
            break;
        }
        if placed.len() >= limit {
            break;
        }
        if placed
            .iter()
            .any(|&(x, z)| (x - center.0).pow(2) + (z - center.1).pow(2) < 81)
        {
            continue;
        }
        let surface = samples[r.index(center).unwrap()].deck;
        let pale = if surface > 0 {
            surface < 145
        } else {
            (background < 145) ^ seed.is_multiple_of(3)
        };
        let mut pad = Pad { center, y, axis };
        if (seed + placed.len()) % 2 == 1 {
            pad.axis = (-axis.0, -axis.1)
        }
        match feature {
            Feature::Rooflight => {
                if !pad.clear(w, &r, 1, 1) {
                    continue;
                }
                for u in -1..=1 {
                    pad.put(w, u, 0, 0, "light_blue_stained_glass");
                    pad.put(w, u, 0, 1, "light_blue_stained_glass");
                    for v in [-1, 1] {
                        pad.put(w, u, v, 1, "smooth_quartz_slab")
                    }
                }
            }
            Feature::Vent => {
                if !pad.clear(w, &r, 1, 1) {
                    continue;
                }
                pad.put(
                    w,
                    0,
                    0,
                    1,
                    if pale {
                        "smooth_stone"
                    } else {
                        "polished_andesite"
                    },
                );
                pad.put(w, 0, 0, 2, "iron_trapdoor");
                pad.put(w, 1, 0, 1, "smooth_stone_slab");
            }
            Feature::Terrace => {
                // Require a contiguous bed set back from the eaves. Reject
                // canopy returns and vegetation overhanging a lower wing.
                if gardens != 0 || y - base < 9 || !pad.clear(w, &r, 3, 2) {
                    continue;
                }
                let mut count = 0;
                for u in -3..=3 {
                    for v in -2..=2 {
                        let p = samples[r.index(pad.at(u, v)).unwrap()];
                        if p.green && (-1..=2).contains(&p.rise) {
                            count += 1
                        }
                    }
                }
                if count < 21 {
                    continue;
                }
                pad.garden(w);
                gardens += 1;
            }
            Feature::Glass => {
                if !pad.clear(w, &r, 3, 1) {
                    continue;
                }
                pad.lights(w);
            }
            Feature::Lift if lifts < 1 + cells.len() / 3200 && pad.clear(w, &r, 2, 2) => {
                let mut linked = false;
                if cells.len() > 650 {
                    for _ in 0..2 {
                        let sweep = Pad {
                            center: pad.at(3, 0),
                            ..pad
                        };
                        if sweep.clear(w, &r, 5, 2) {
                            linked = true;
                            break;
                        }
                        pad.axis = (-pad.axis.0, -pad.axis.1);
                    }
                }
                pad.housing(w, pale, linked, path);
                lifts += 1;
            }
            Feature::Plant
                if !residential
                    && cells.len() >= 600
                    && plenums < 1 + cells.len() / 2500
                    && pad.clear(w, &r, 4, 2) =>
            {
                pad.plenum(w, path);
                plenums += 1;
            }
            _ => {
                if !pad.clear(w, &r, 1, 1) {
                    continue;
                }
                let long = !residential
                    && !(seed + placed.len()).is_multiple_of(3)
                    && pad.clear(w, &r, 2, 1);
                pad.chiller(w, long, pale)
            }
        }
        placed.push(center)
    }
    if allow_service && cells.len() >= 750 && placed.len() < limit {
        let decks: Vec<_> = cells
            .iter()
            .filter_map(|&cell| {
                let i = r.index(cell).unwrap();
                (depth[i] >= 2 && heights[i] >= base + 3).then_some((cell, heights[i]))
            })
            .collect();
        service(
            w,
            &decks,
            axis,
            (1 + cells.len() / 2500).min(3).min(limit - placed.len()),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn submeter_highlight_needs_a_quiet_surround() {
        let r = Roof {
            width: 11,
            origin: (0, 0),
            depth: &[5; 121],
            levels: &[80; 121],
        };
        let mut deck = [Sample {
            aerial: true,
            light: 85,
            bright: 95,
            dark: 73,
            neutral: true,
            ..Sample::default()
        }; 121];
        let lit = Sample {
            light: 188,
            bright: 204,
            dark: 118,
            ..deck[0]
        };
        let detect = |deck: &[Sample; 121]| {
            let patch = std::array::from_fn(|k| deck[48 + k / 3 * 11 + k % 3]);
            small_feature(&r, deck, 5, 5, patch).map(|p| p.0)
        };
        deck[59..=61].fill(lit);
        assert_eq!(detect(&deck), Some(Feature::Rooflight));
        deck[59..=61].fill(Sample { rise: 2, ..lit });
        assert_eq!(detect(&deck), Some(Feature::Vent));
        // Uniform white, or a white roof split in two by a tower's
        // shadow, must never trigger either of those two treatments.
        deck[55..].fill(lit);
        assert_eq!(detect(&deck), None);
        deck.fill(lit);
        assert_eq!(detect(&deck), None);
    }

    #[test]
    fn suppress_flat_decks_and_returns_from_branches() {
        let mut patch = [Sample {
            rise: 1,
            light: 130,
            ..Sample::default()
        }; 9];
        assert_eq!(classify(patch, 130), None);
        patch.fill(Sample {
            rise: 0,
            light: 130,
            ..Sample::default()
        });
        patch[4].rise = 4;
        patch[4].light = 238;
        assert_eq!(classify(patch, 130), None);
        patch[..6].fill(Sample {
            rise: 12,
            green: true,
            ..Sample::default()
        });
        assert_eq!(classify(patch, 130), None);
    }
    #[test]
    fn returns_separate_glazing_from_headhouse() {
        let mut patch = [Sample {
            light: 130,
            ..Sample::default()
        }; 9];
        patch[..6].fill(Sample {
            light: 215,
            cool: true,
            ..Sample::default()
        });
        assert_eq!(classify(patch, 130).unwrap().0, Feature::Glass);
        for p in &mut patch[..6] {
            p.rise = 2
        }
        assert_eq!(classify(patch, 130).unwrap().0, Feature::Lift);
    }
}
