//! North-up street atlas. Draw the terrain and streets once at each resolution,
//! then position the labels on each sheet to keep them clear of the paper edge.
use crate::{World, inside, world::glyph};
use flate2::{Compression, write::GzEncoder};
use serde_json::Value;
use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Write},
    path::Path,
};

type Point = [f64; 2];
// MapColor id * 4 + brightness (low, normal, high, lowest).
const PAPER: u8 = 14 * 4 + 2;
const INK: u8 = 47 * 4 + 3;
const LAKE: u8 = 17 * 4 + 1;
const PARK: u8 = 1 * 4 + 1;
const GOLD: u8 = 30 * 4 + 2;
const RED: u8 = 52 * 4 + 2;
const TEAL: u8 = 55 * 4 + 1;
const SAGE: u8 = 61 * 4 + 2;
const WHITE: u8 = 8 * 4 + 2;

#[derive(Default)]
struct Features {
    lakes: Vec<Vec<Point>>,
    parks: Vec<Vec<Point>>,
    buildings: Vec<Vec<Point>>,
    // Trails, local streets, collectors, arterials, State Street.
    roads: [Vec<Vec<Point>>; 5],
}
impl Features {
    fn load() -> Self {
        let mut f = Self::default();
        // Use the same UTM origin and shoreline rings as landscape::terrain,
        // including the continuation beyond the playable boundary.
        let water: Value = serde_json::from_slice(&fs::read("data/lakes").unwrap()).unwrap();
        for lake in water["features"].as_array().unwrap() {
            for ring in lake["geometry"]["rings"].as_array().unwrap() {
                f.lakes.push(
                    ring.as_array()
                        .unwrap()
                        .iter()
                        .map(|p| {
                            [
                                p[0].as_f64().unwrap() - 305148.088,
                                4771671.624 - p[1].as_f64().unwrap(),
                            ]
                        })
                        .collect(),
                );
            }
        }
        for line in BufReader::new(File::open("data/ways.jsonl").unwrap()).lines() {
            let mut way: Value = serde_json::from_str(&line.unwrap()).unwrap();
            let t = &way["tags"];
            let h = t["highway"].as_str().unwrap_or("");
            let layer = if !t["building"].is_null() && t["building"] != "no" {
                &mut f.buildings
            } else if matches!(
                t["leisure"].as_str(),
                Some("park" | "garden" | "pitch" | "recreation_ground" | "nature_reserve")
            ) || matches!(
                t["landuse"].as_str(),
                Some("grass" | "forest" | "recreation_ground" | "cemetery")
            ) || t["natural"] == "wood"
            {
                &mut f.parks
            } else {
                if t["tunnel"] == "yes" || t["area"] == "yes" {
                    continue;
                }
                let rank = match h {
                    "motorway" | "trunk" | "primary" | "primary_link" | "trunk_link" => 3,
                    "secondary" | "tertiary" | "secondary_link" | "tertiary_link" => 2,
                    "residential" | "unclassified" | "living_street" | "pedestrian" => 1,
                    "cycleway" | "path" => 0,
                    "footway"
                        if t["footway"].is_null()
                            && (!t["name"].is_null() || t["bicycle"] == "yes") =>
                    {
                        0
                    }
                    _ => continue,
                };
                &mut f.roads[if t["name"] == "State Street" { 4 } else { rank }]
            };
            let points: Vec<Point> = serde_json::from_value(way["points"].take()).unwrap();
            if points.len() > 1 {
                layer.push(points)
            }
        }
        f
    }
}

struct Plate {
    step: i32,
    radius: i32,
    pixels: Vec<u8>,
}
impl Plate {
    fn new(scale: u8) -> Self {
        let step = 1 << scale;
        let radius = 2560 / step;
        Self {
            step,
            radius,
            pixels: vec![PAPER; (4 * radius * radius) as usize],
        }
    }
    fn index(&self, x: i32, z: i32) -> usize {
        ((z + self.radius) * 2 * self.radius + x + self.radius) as usize
    }
    fn put(&mut self, x: i32, z: i32, c: u8) {
        if (-self.radius..self.radius).contains(&x) && (-self.radius..self.radius).contains(&z) {
            let i = self.index(x, z);
            self.pixels[i] = c;
        }
    }
    fn crop(&self, x: i32, z: i32) -> Vec<u8> {
        let mut colors = Vec::with_capacity(16384);
        for row in -64..64 {
            let i = self.index(x / self.step - 64, z / self.step + row);
            colors.extend_from_slice(&self.pixels[i..i + 128]);
        }
        colors
    }
    // Even-odd scan conversion at pixel centers. Group rings for lake islands.
    fn fill(&mut self, rings: &[Vec<Point>], color: u8) {
        let s = self.step as f64;
        let mut rows = std::collections::BTreeMap::<i32, Vec<i32>>::new();
        let bound = |v: f64| ((v / s - 0.5).ceil() as i32).clamp(-self.radius, self.radius);
        for ring in rings {
            if ring.first() != ring.last() {
                continue;
            }
            for pair in ring.windows(2) {
                let [x, z] = pair[0];
                let [a, b] = pair[1];
                for row in bound(z.min(b))..bound(z.max(b)) {
                    let t = ((row as f64 + 0.5) * s - z) / (b - z);
                    rows.entry(row).or_default().push(bound(x + t * (a - x)));
                }
            }
        }
        for (row, mut hits) in rows {
            hits.sort_unstable();
            for span in hits.chunks_exact(2) {
                let lo = self.index(span[0], row);
                let hi = self.index(span[1], row);
                self.pixels[lo..hi].fill(color);
            }
        }
    }
    fn stroke(&mut self, line: &[Point], width: f64, color: u8) {
        let s = self.step as f64;
        let r = width / 2.;
        for pair in line.windows(2) {
            let [[x, z], [a, b]] = [pair[0], pair[1]].map(|p| p.map(|v| v / s - 0.5));
            let (dx, dz) = (a - x, b - z);
            let len = (dx * dx + dz * dz).max(1e-8);
            for j in ((z.min(b) - r).ceil() as i32).max(-self.radius)
                ..=((z.max(b) + r).floor() as i32).min(self.radius - 1)
            {
                for i in ((x.min(a) - r).ceil() as i32).max(-self.radius)
                    ..=((x.max(a) + r).floor() as i32).min(self.radius - 1)
                {
                    let (u, v) = (i as f64 - x, j as f64 - z);
                    let t = ((u * dx + v * dz) / len).clamp(0., 1.);
                    if (u - t * dx).powi(2) + (v - t * dz).powi(2) <= r * r {
                        self.put(i, j, color)
                    }
                }
            }
        }
    }
    fn render(&mut self, w: &World, f: &Features) {
        let detail = self.step == 4;
        for p in &f.parks {
            self.fill(std::slice::from_ref(p), PARK)
        }
        for p in &f.buildings {
            self.fill(std::slice::from_ref(p), 36 * 4 + 2)
        }
        self.fill(&f.lakes, LAKE);
        let base = self.pixels.clone();
        for z in -self.radius..self.radius {
            for x in -self.radius..self.radius {
                let i = self.index(x, z);
                let (a, b) = (x * self.step + self.step / 2, z * self.step + self.step / 2);
                let edge = |r: i32, water: bool| {
                    [(r, 0), (-r, 0), (0, r), (0, -r)].iter().any(|&(dx, dz)| {
                        (x + dx).abs() < self.radius
                            && (z + dz).abs() < self.radius
                            && (base[self.index(x + dx, z + dz)] == LAKE) != water
                    })
                };
                self.pixels[i] = if base[i] == LAKE {
                    if edge(1, true) {
                        31 * 4 + 1
                    } else if edge(if detail { 7 } else { 3 }, true) {
                        17 * 4 + 2
                    } else {
                        LAKE
                    }
                } else if base[i] == PAPER && edge(1, false) {
                    2 * 4 + 2
                } else if base[i] == 36 * 4 + 2 {
                    let tall = w.roof(a, b) - w.ground(a, b) > 24;
                    if !detail {
                        if tall { 3 * 4 + 2 } else { 14 * 4 + 1 }
                    } else if tall {
                        9 * 4 + 2
                    } else {
                        14 * 4 + 1
                    }
                } else if detail && base[i] == PAPER && inside(a, b) {
                    let yard = |x, z| {
                        matches!(
                            w.get(x, w.ground(x, z), z),
                            "grass_block" | "moss_block" | "podzol"
                        )
                    };
                    if yard(a, b)
                        && ((yard(a + 2, b) && yard(a - 2, b))
                            || (yard(a, b + 2) && yard(a, b - 2)))
                    {
                        SAGE
                    } else {
                        PAPER
                    }
                } else {
                    base[i]
                };
            }
        }
        let widths = if self.step == 32 {
            [0., 0., 0.8, 1., 1.1]
        } else if detail {
            [1.15, 2.3, 3.1, 4., 3.]
        } else {
            [1., 1., 1.25, 1.65, 1.45]
        };
        for (rank, lines) in f.roads.iter().enumerate() {
            // At city scale local roads would paint over entire blocks.
            if self.step == 32 && rank < 2 {
                continue;
            }
            if rank == 0 {
                for line in lines {
                    if !detail
                        && line
                            .windows(2)
                            .map(|e| (e[0][0] - e[1][0]).hypot(e[0][1] - e[1][1]))
                            .sum::<f64>()
                            < 75.
                    {
                        continue;
                    }
                    self.stroke(line, widths[rank], 23 * 4 + 1);
                }
                continue;
            }
            if detail || rank >= 3 {
                for line in lines {
                    self.stroke(
                        line,
                        widths[rank]
                            + match self.step {
                                4 => 1.5,
                                32 => 0.42,
                                _ => 1.,
                            },
                        if rank >= 3 { 40 * 4 + 1 } else { 9 * 4 + 1 },
                    )
                }
            }
            for line in lines {
                self.stroke(
                    line,
                    widths[rank],
                    [
                        0,
                        if detail { WHITE } else { 6 * 4 + 1 },
                        if detail { 2 * 4 + 2 } else { 23 * 4 },
                        GOLD,
                        15 * 4 + 2,
                    ][rank],
                )
            }
        }
        // A quieter continuation of the lakes on ruled paper outside the build.
        for z in -self.radius..self.radius {
            for x in -self.radius..self.radius {
                let i = self.index(x, z);
                let (a, b) = (x * self.step + self.step / 2, z * self.step + self.step / 2);
                if !inside(a, b) {
                    if self.step == 32 {
                        self.pixels[i] = 9 * 4 + 2;
                        continue;
                    }
                    let grid = x % 32 == 0 || z % 32 == 0;
                    self.pixels[i] = if base[i] == LAKE {
                        if grid { 17 * 4 } else { LAKE }
                    } else if grid {
                        9 * 4 + 1
                    } else {
                        9 * 4 + 2
                    };
                }
            }
        }
        // The stadium has a particularly large open center. Reading the whole
        // footprint as a solid roof would hide the football field entirely.
        for row in 206 / self.step..=318 / self.step {
            for col in -1610 / self.step..=-1557 / self.step {
                let v = row * self.step + self.step / 2 - 262;
                let u = col * self.step + self.step / 2 + 1584;
                if u.abs() <= 25 && v.abs() <= 55 {
                    let color = if v.abs() > 45 {
                        RED
                    } else if detail && (v + 2).rem_euclid(12) < 4 {
                        PARK
                    } else {
                        1 * 4 + 2
                    };
                    self.put(col, row, color);
                }
            }
        }
    }

    fn sheet(&self, x: i32, z: i32, radius: i32) -> Self {
        let mut paper = Self {
            radius,
            step: self.step,
            pixels: Vec::with_capacity((4 * radius * radius) as usize),
        };
        for row in -radius..radius {
            let i = self.index(x / self.step - radius, z / self.step + row);
            paper
                .pixels
                .extend_from_slice(&self.pixels[i..i + 2 * radius as usize]);
        }
        paper.annotate(x, z);
        paper.legend();
        paper
    }

    // Make each label readable as a whole. A label in the overlap of two
    // sheets can move to the other side of its pin without moving the pin.
    fn annotate(&mut self, cx: i32, cz: i32) {
        let r = self.radius;
        let detail = self.step == 4;
        let step = self.step;
        let local = |x: i32, z: i32| ((x - cx).div_euclid(step), (z - cz).div_euclid(step));
        let mut taken = vec![(-r, -r, -r + 13, -r + 22), (-r, r - 15, -r + 31, r)];
        let room = |x: i32, y: i32, d: i32, h: i32, taken: &[(i32, i32, i32, i32)]| {
            x - d >= -r + 1
                && x + d < r - 1
                && y >= -r + 1
                && y + h < r - 1
                && !taken
                    .iter()
                    .any(|&(a, b, c, e)| x + d >= a && x - d <= c && y + h >= b && y <= e)
        };
        let sites = [
            (754, -196, "CAPITOL"),
            (-503, -450, "UNION"),
            (-1584, 261, "RANDALL"),
            (1059, 137, "TERRACE"),
            (-281, 363, "KOHL"),
            (-439, -142, "CHAZEN"),
            (-16, 22, "BRUNCH"),
            (392, -174, "OVERTURE"),
            (-858, -317, "BASCOM"),
            (-1190, 41, "UNION S"),
            (-1266, -420, "OBSERVATORY"),
            (288, -725, "EDGEWATER"),
            (-108, 518, "DEPOT"),
            (-1310, 144, "ARCH"),
            (738, -430, "MUSEUM"),
            (878, -984, "BEACH"),
            (324, 909, "BOATHOUSE"),
            (-437, 241, "NICK"),
            (-1098, -55, "MORGRIDGE"),
            (1025, -174, "MAJESTIC"),
            (-660, -28, "GRAINGER"),
            (491, -82, "LIBRARY"),
            (623, -111, "GRACE"),
            (-417, -407, "RED GYM"),
            (-624, -477, "COLLEGE LIB"),
            (-1042, 230, "GEOLOGY"),
            (-980, -130, "PHYSICS"),
        ];
        // Pins get priority over lettering. Labels are then tried in order
        // of prominence, retaining the highest-value names on small maps.
        let mut pins = Vec::new();
        for (x, z, name) in sites {
            if !detail
                && !matches!(
                    name,
                    "CAPITOL" | "UNION" | "RANDALL" | "TERRACE" | "KOHL" | "CHAZEN"
                )
            {
                continue;
            }
            let (i, j) = local(x, z);
            let pattern = if step == 32 {
                &[".#.", "#o#", ".#."][..]
            } else if detail {
                &[
                    "..###..", ".#ooo#.", "#ooWoo#", "#oWWWo#", "#ooWoo#", ".#ooo#.", "..#o#..",
                    "...#...",
                ][..]
            } else {
                &[".###.", "#ooo#", "#oWo#", ".#o#.", "..#.."][..]
            };
            let top = j + 1 - pattern.len() as i32;
            let half = pattern[0].len() as i32 / 2;
            if !room(i, top, half, j - top, &taken) {
                continue;
            }
            let hue = match name {
                "CAPITOL" => GOLD,
                "UNION" | "KOHL" | "RANDALL" | "BASCOM" | "NICK" | "RED GYM" => RED,
                _ => 31 * 4 + 2,
            };
            for (v, row) in pattern.iter().enumerate() {
                for (u, c) in row.bytes().enumerate() {
                    let color = match c {
                        b'#' => INK,
                        b'W' => WHITE,
                        b'o' => hue,
                        _ => continue,
                    };
                    self.put(i + u as i32 - half, top + v as i32, color);
                }
            }
            taken.push((i - half, top, i + half, j));
            pins.push((i, j, top, name));
        }
        for (i, j, top, name) in pins {
            // The entire isthmus fits in a few dozen pixels here. Retain
            // the same landmarks, with a single land label for orientation.
            if step == 32 && name != "CAPITOL" {
                continue;
            }
            let d = Self::radius_for(name);
            let centered = i.clamp(-r + 2 + d, r - 3 - d);
            let below = (centered, j + 3);
            let above = (centered, top - 8);
            let candidates = if matches!(name, "CAPITOL" | "CHAZEN") {
                // Leave room for the live player arrow at the rotunda.
                [(i + d + 6, top + 1), (i - d - 6, top + 1), above, below]
            } else if name == "BRUNCH" || name == "RANDALL" && detail {
                [above, below, (i - d - 6, top + 1), (i + d + 6, top + 1)]
            } else {
                [below, above, (i - d - 6, top + 1), (i + d + 6, top + 1)]
            };
            for (x, y) in candidates {
                if room(x, y - 1, d, 6, &taken) {
                    self.label(x, y, name, INK, PAPER);
                    taken.push((x - d - 1, y - 2, x + d + 1, y + 6));
                    break;
                }
            }
        }
        for (x, z, name) in [
            (-330, -890, "MENDOTA"),
            (808, 864, "MONONA"),
            (165, 1150, "MONONA BAY"),
        ] {
            if step == 32 && name == "MONONA BAY" {
                continue;
            }
            let (i, j) = local(x, z);
            let d = Self::radius_for(name);
            if room(i, j - 1, d, 6, &taken) {
                self.label(i, j, name, WHITE, 17 * 4);
                taken.push((i - d - 1, j - 2, i + d + 1, j + 6));
            }
        }
        if detail {
            for (x, z, name) in [
                (-64, -238, "STATE ST"),
                (200, -227, "STATE ST"),
                (470, -210, "STATE ST"),
                (-403, 61, "W JOHNSON"),
                (-136, 78, "W JOHNSON"),
                (-737, 41, "W JOHNSON"),
                (-823, -100, "UNIVERSITY"),
                (-1224, -102, "UNIVERSITY"),
                (-1153, 528, "REGENT"),
                (-764, 538, "REGENT"),
                (-1495, 505, "REGENT"),
                (-81, -347, "LANGDON"),
                (1124, -534, "E WASH"),
                (228, 282, "W WASH"),
            ] {
                let (i, j) = local(x, z);
                let d = Self::radius_for(name);
                if room(i, j - 3, d, 6, &taken) {
                    self.label(i, j - 2, name, TEAL, PAPER);
                    taken.push((i - d - 1, j - 4, i + d + 1, j + 4));
                }
            }
        }
    }
    fn legend(&mut self) {
        let r = self.radius;
        // Compass needle. The upward tip always points toward decreasing Z.
        let x = 7 - r;
        let y = 3 - r;
        for j in -1i32..=15 {
            for i in -5i32..=5 {
                if i.abs() == 5 && !matches!(j, 1..=13) || i.abs() == 4 && (j == -1 || j == 15) {
                    continue;
                }
                self.put(x + i, y + j, INK);
            }
        }
        self.label(x, y, "N", PAPER, INK);
        for j in 0i32..8 {
            let d = j.min(7 - j);
            for i in -d..=d {
                self.put(
                    x + i,
                    y + 6 + j,
                    if j <= 3 {
                        if i < 0 { 28 * 4 + 1 } else { RED }
                    } else if i < 0 {
                        3 * 4 + 2
                    } else {
                        PAPER
                    },
                );
            }
        }
        let (x, z) = (3 - r, r - 6);
        for a in -1..=25 {
            for b in -8..=3 {
                self.put(x + a, z + b, INK)
            }
        }
        self.label(
            x + 12,
            z - 7,
            match self.step {
                4 => "100M",
                8 => "200M",
                16 => "400M",
                _ => "800M",
            },
            WHITE,
            INK,
        );
        for i in 0..25 {
            let hue = if i % 10 < 5 { PAPER } else { 31 * 4 + 2 };
            self.put(x + i, z, hue);
            self.put(x + i, z + 1, hue);
        }
    }
    // With three-pixel glyphs, N looks like H and W becomes a block.
    // Let diagonals use two more pixels, accounting for them in the
    // collision pass as well as the rasterizer.
    fn radius_for(name: &str) -> i32 {
        name.bytes().map(|c| (glyph::width(c) + 1) / 2).sum()
    }
    fn label(&mut self, x: i32, z: i32, name: &str, ink: u8, halo: u8) {
        let mut left = x - Self::radius_for(name) + 1;
        for (n, c) in name.bytes().enumerate() {
            let glyph = glyph::rows(c);
            let width = glyph::width(c);
            for v in -1..=5 {
                for u in -1..width + i32::from(n + 1 == name.len()) {
                    let lit = (0..5).contains(&v)
                        && (0..width).contains(&u)
                        && glyph[v as usize] & (1 << (width - 1 - u)) != 0;
                    self.put(left + u, z + v, if lit { ink } else { halo });
                }
            }
            left += width + 1;
        }
    }
}

// Java 26.3 SavedDataStorage wraps MapItemSavedData and MapIndex in
// gzip-compressed named NBT. All strings used here are ASCII.
struct Nbt(Vec<u8>);
impl Nbt {
    fn string(&mut self, s: &str) {
        self.0.extend((s.len() as u16).to_be_bytes());
        self.0.extend(s.as_bytes());
    }
    fn tag(&mut self, id: u8, key: &str) {
        self.0.push(id);
        self.string(key)
    }
    fn int(&mut self, key: &str, value: i32) {
        self.tag(3, key);
        self.0.extend(value.to_be_bytes())
    }
    fn new() -> Self {
        let mut n = Self(vec![]);
        n.tag(10, "");
        n.int("DataVersion", 5023);
        n.tag(10, "data");
        n
    }
    fn write(mut self, path: &Path) {
        self.0.extend([0, 0]);
        let mut out = GzEncoder::new(File::create(path).unwrap(), Compression::default());
        out.write_all(&self.0).unwrap();
        out.finish().unwrap();
    }
}
fn sheets(scale: u8) -> Vec<(i32, i32, i32)> {
    let mut sheets = vec![];
    if scale == 3 {
        return sheets;
    }
    if scale == 2 {
        for j in -4..=4 {
            for i in -5..=4 {
                sheets.push((1 + (j + 4) * 10 + i + 5, 384 * i, 384 * j))
            }
        }
    } else {
        for j in -1..=1 {
            for i in -1..=1 {
                sheets.push((91 + (j + 1) * 3 + i + 1, 1536 * i, 1536 * j))
            }
        }
        for j in 0..2 {
            for i in 0..2 {
                sheets.push((100 + 2 * j + i, 2048 * i - 1024, 2048 * j - 1024))
            }
        }
    }
    sheets
}
// Vanilla clamps the tracking scale to 16 m/pixel. The city sheet is
// drawn at 32 m/pixel and centered slightly west for the stadium. For
// each occupied 256 m cell, solve (p - native_center) / 16 = (p -
// city_center) / 32 at the cell midpoint. This keeps the vanilla arrow
// within four artwork pixels per axis, with the live vanilla heading. Only
// the center changes between cells, never the drawing.
const CITY_CENTER_X: i32 = -128;
pub(super) const CITY_CELL: i32 = 256;
const SIDE: usize = (4096 / CITY_CELL) as usize;
pub(super) const CITY_HALF: i32 = SIDE as i32 / 2;
pub(super) const OUTSIDE: i32 = 104;
pub(super) fn city_index() -> [[i32; SIDE]; SIDE] {
    let mut index = [[OUTSIDE; SIDE]; SIDE];
    let mut id = OUTSIDE;
    for row in -CITY_HALF..CITY_HALF {
        for col in -CITY_HALF..CITY_HALF {
            let (x, z) = (col * CITY_CELL, row * CITY_CELL);
            // Intersect the square with the two circles of playable land.
            if [(0i32, 0i32), (-1380, 230)]
                .into_iter()
                .any(|(a, b)| inside(a.clamp(x, x + CITY_CELL - 1), b.clamp(z, z + CITY_CELL - 1)))
            {
                id += 1;
                index[(row + CITY_HALF) as usize][col.rem_euclid(SIDE as i32) as usize] = id;
            }
        }
    }
    index
}

fn city_center(col: i32, row: i32) -> (i32, i32) {
    let midpoint = |i| i * CITY_CELL + CITY_CELL / 2;
    ((midpoint(col) + CITY_CENTER_X) / 2, midpoint(row) / 2)
}

fn write_map(root: &Path, (id, x, z): (i32, i32, i32), scale: u8, tracking: bool, pixels: &[u8]) {
    let mut n = Nbt::new();
    n.tag(8, "dimension");
    n.string("minecraft:overworld");
    n.int("xCenter", x);
    n.int("zCenter", z);
    for (key, v) in [
        ("scale", scale),
        ("trackingPosition", u8::from(tracking)),
        ("unlimitedTracking", u8::from(tracking)),
        ("locked", 1),
    ] {
        n.tag(1, key);
        n.0.push(v);
    }
    n.tag(7, "colors");
    assert_eq!(pixels.len(), 128 * 128);
    n.0.extend(16384i32.to_be_bytes());
    n.0.extend_from_slice(pixels);
    n.write(&root.join(format!("{id}.dat")));
}

pub fn save(dir: &str, w: &World) {
    let root = Path::new(dir).join("data/minecraft/maps");
    fs::create_dir_all(&root).unwrap();
    let features = Features::load();
    let export = Path::new(dir).join("madison");
    fs::create_dir_all(&export).unwrap();
    for scale in 2..=4 {
        let mut plate = Plate::new(scale);
        plate.render(w, &features);
        // Cut vanilla sheets before annotating the continuous layer. The 8 m
        // layer is only used by the scrolling renderer.
        let board = (scale == 4).then(|| plate.sheet(0, 0, 128));
        for (id, x, z) in sheets(scale) {
            let pixels = if id >= 100 {
                board.as_ref().unwrap().crop(x, z)
            } else {
                plate.sheet(x, z, 64).pixels
            };
            write_map(&root, (id, x, z), scale, id < 100, &pixels);
        }

        plate.annotate(0, 0);
        fs::write(
            export.join(format!("atlas-{}.bin", plate.step)),
            plate.pixels,
        )
        .unwrap();
        let mut overlay = Plate {
            step: plate.step,
            radius: 64,
            pixels: vec![0; 128 * 128],
        };
        overlay.legend();
        fs::write(
            export.join(format!("legend-{}.bin", plate.step)),
            overlay.pixels,
        )
        .unwrap();
    }
    let mut city = Plate::new(5);
    city.render(w, &features);
    let full = city.sheet(CITY_CENTER_X, 0, 64).pixels;
    fs::write(export.join("atlas-32.bin"), &full).unwrap();
    write_map(&root, (OUTSIDE, CITY_CENTER_X, 0), 4, false, &full);
    let mut last_id = OUTSIDE;
    for (j, row) in city_index().iter().enumerate() {
        for (i, &id) in row.iter().enumerate() {
            if id == OUTSIDE {
                continue;
            }
            let col = if i >= SIDE / 2 {
                i as i32 - SIDE as i32
            } else {
                i as i32
            };
            let (x, z) = city_center(col, j as i32 - CITY_HALF);
            write_map(&root, (id, x, z), 4, true, &full);
            last_id = last_id.max(id);
        }
    }
    let mut counter = Nbt::new();
    counter.int("map", last_id);
    counter.write(&root.join("last_id.dat"));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_playable_cell_has_a_native_city_arrow() {
        // Include the irregular rim of the Camp Randall extension and
        // negative storage indices. Tracking remains inside the paper.
        let table = city_index();
        let mut ids = std::collections::BTreeSet::new();
        for x in -1840..=1610i32 {
            for z in -1610..=1610i32 {
                if !inside(x, z) {
                    continue;
                }
                let (col, row) = (x.div_euclid(CITY_CELL), z.div_euclid(CITY_CELL));
                let id = table[(row + CITY_HALF) as usize][col.rem_euclid(SIDE as i32) as usize];
                assert!(id > OUTSIDE, "uncovered city location {x}, {z}");
                ids.insert(id);
                let (a, b) = city_center(col, row);
                assert!((x - a).abs() < 63 * 16 && (z - b).abs() < 63 * 16);
                assert!((2 * (x - a) - (x - CITY_CENTER_X)).abs() <= 4 * 32);
                assert!((2 * (z - b) - z).abs() <= 4 * 32);
            }
        }
        assert_eq!(ids.len() as i32, *ids.last().unwrap() - OUTSIDE);
        assert_eq!(table[0][SIDE / 2], OUTSIDE);
    }

    #[test]
    fn sheets_align() {
        let all: Vec<_> = sheets(2).into_iter().chain(sheets(4)).collect();
        assert_eq!(all.len(), 103);
        for (i, &(id, _, _)) in all.iter().enumerate() {
            assert_eq!(id, i as i32 + 1)
        }
        assert_eq!(all[45], (46, 0, 0));
        assert_eq!(all[94], (95, 0, 0));
        assert_eq!(
            &all[99..],
            &[
                (100, -1024, -1024),
                (101, 1024, -1024),
                (102, -1024, 1024),
                (103, 1024, 1024)
            ]
        );
        for scale in [2, 4] {
            let mut p = Plate::new(scale);
            for (i, c) in p.pixels.iter_mut().enumerate() {
                *c = (i % 239 + 4) as u8
            }
            let a = p.crop(0, 0);
            let b = p.crop(96 * p.step, 0);
            for row in 0..128 {
                let k = row * 128;
                assert_eq!(&a[k + 96..k + 128], &b[k..k + 32]);
            }
            if scale == 4 {
                for (_, x, z) in sheets(4)[9..].iter().copied() {
                    let tile = p.crop(x, z);
                    for j in 0..128 {
                        for i in 0..128 {
                            let (u, v) = (x / 16 - 64 + i, z / 16 - 64 + j);
                            if (-64..64).contains(&u) && (-64..64).contains(&v) {
                                assert_eq!(
                                    tile[(128 * j + i) as usize],
                                    a[((v + 64) * 128 + u + 64) as usize]
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
