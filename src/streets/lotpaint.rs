//! Recover rows of stall dividers in surface lots without mapped aisles.
//! Run after streetlife and medians. Existing 2.9 m rows, cars, accessible
//! bays, meters and wheel stops retain their shared survey alignment.
mod islands;

use crate::{World, inside, landscape::ortho};
use std::collections::HashSet;
type Cell = (i32, i32);
type Point = [f64; 2];

#[derive(Clone, Copy)]
struct Row {
    // Local coordinates in thirds of a metre, the resolution of ortho.sh.
    x: f64,
    z: f64,
    a: f64,
    b: f64,
}
impl Row {
    fn at(self, s: i32, d: i32) -> Point {
        [
            self.x + (self.a * s as f64 - self.b * d as f64) / 3.,
            self.z + (self.b * s as f64 + self.a * d as f64) / 3.,
        ]
    }
    fn cell(self, s: i32, d: i32) -> Cell {
        let [x, z] = self.at(s, d);
        (x.round() as i32, z.round() as i32)
    }
    fn pixel(self, s: i32, d: i32) -> i32 {
        let [x, z] = self.at(s, d);
        ortho::pixel(x, z).map_or(0, |[r, g, b]| (r as i32 + 2 * g as i32 + b as i32) / 4)
    }
    // A painted line is narrow and brighter than the asphalt on BOTH
    // sides. A shadow edge or a bright car roof is usually one-sided.
    fn ridge(self, s: i32, d: i32) -> u8 {
        let center = self.pixel(s, d);
        if center < 126 {
            return 0;
        }
        let left = self.pixel(s - 2, d);
        let right = self.pixel(s + 2, d);
        u8::from(left > 30 && right > 30 && center >= left.max(right) + 13)
    }
    fn stripe(self, s: i32) -> Vec<Cell> {
        // Evaluate at the centers of the major-axis blocks. Reversing
        // a polygon's winding must not shift every diagonal by a pixel.
        let [x, z] = self.at(s, 0);
        let (x0, z0) = self.cell(s, -6);
        let (x1, z1) = self.cell(s, 6);
        if self.a.abs() >= self.b.abs() {
            (z0.min(z1)..=z0.max(z1))
                .map(|v| ((x - (v as f64 - z) * self.b / self.a).round() as i32, v))
                .collect()
        } else {
            (x0.min(x1)..=x0.max(x1))
                .map(|u| (u, (z - (u as f64 - x) * self.a / self.b).round() as i32))
                .collect()
        }
    }
}
struct Candidate {
    score: i32,
    row: Row,
    lines: Vec<i32>,
}

// A parked car is two blocks wide. Leave oblique bays empty: snapping
// a four-metre vehicle to a cardinal direction would cross their paint.
fn occupy(w: &mut World, c: &Candidate, available: &HashSet<Cell>) {
    let row = c.row;
    if row.a.abs().min(row.b.abs()) > 0.21 {
        return;
    }
    for pair in c.lines.windows(2) {
        let s = (pair[0] + pair[1]) / 2;
        let [cx, cz] = row.at(s, 0);
        let hash = (cx.round() as i32 * 4703 + cz.round() as i32 * 163).unsigned_abs();
        let dir = usize::from(row.b.abs() > row.a.abs()) + 2 * (hash as usize % 2);
        let (a, b) = [(0, -1), (1, 0), (0, 1), (-1, 0)][dir];
        let x = (cx + 0.5 * f64::from(a + b)).round() as i32;
        let z = (cz + 0.5 * f64::from(b - a)).round() as i32;
        let y = w.ground(x, z);
        let mut raised = 0;
        let mut clear = true;
        for side in 0..=1 {
            for d in -2..=1 {
                let (i, j) = (x - b * side + a * d, z + a * side + b * d);
                if !available.contains(&(i, j))
                    || w.ground(i, j) != y
                    || w.get(i, y, j) != "light_gray_concrete"
                    || (1..=3).any(|h| w.get(i, y + h, j) != "air")
                {
                    clear = false;
                }
                if (1..=2).contains(&(w.roof(i, j) - y)) {
                    raised += 1;
                }
            }
        }
        if !clear {
            continue;
        }
        // Test for a dark windshield and a distinct body paint color in
        // the central part of the stall. Flights need not agree on occupancy.
        let mut dark = 0;
        let mut rgb = [0i32; 3];
        let mut light = Vec::with_capacity(33);
        for d in -5..=5 {
            for offset in -1..=1 {
                let [u, v] = row.at(s + offset, d);
                let Some(px) = ortho::pixel(u, v) else {
                    continue;
                };
                let [r, g, b] = px.map(i32::from);
                let tone = (r + 2 * g + b) / 4;
                dark += i32::from(tone < 85);
                light.push(tone);
                if d.abs() <= 2 {
                    rgb[0] += r;
                    rgb[1] += g;
                    rgb[2] += b
                }
            }
        }
        if light.len() != 33 {
            continue;
        }
        light.sort_unstable();
        if !(dark >= 7 && light[29] - light[3] >= 43 || dark >= 5 && raised >= 5) {
            continue;
        }
        let [r, g, b] = rgb.map(|n| n / 15);
        let paint = if r > g + 35 && r > b + 20 {
            3
        } else if b > g + 22 && b > r + 25 {
            4
        } else if g > 175 {
            0
        } else if g > 99 {
            1
        } else if g > 60 {
            5
        } else {
            2
        };
        crate::streets::streetlife::parked(w, x, z, dir, (paint << 8) | (hash & 255));
    }
}

// Accumulate the response along four metres of each potential stall.
// A row can have one obscured divider, but never starts or ends on one.
fn scan(cells: &[Cell], a: f64, b: f64, found: &mut Vec<Candidate>) {
    let project = |(x, z): Cell| [a * x as f64 + b * z as f64, a * z as f64 - b * x as f64];
    let (mut left, mut right, mut top, mut bottom) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for &p in cells {
        let [s, d] = project(p);
        left = left.min(s);
        right = right.max(s);
        top = top.min(d);
        bottom = bottom.max(d);
    }
    let origin = Row {
        x: left * a - top * b,
        z: left * b + top * a,
        a,
        b,
    };
    let width = ((right - left) * 3.).ceil() as usize + 1;
    let height = ((bottom - top) * 3.).ceil() as usize + 1;
    if height < 13 || width < 17 {
        return;
    }
    let mut ring = vec![0u8; 13 * width];
    let mut score = vec![0i32; width];
    for d in 0..height {
        for s in 0..width {
            let q = origin.ridge(s as i32, d as i32);
            let old = &mut ring[(d % 13) * width + s];
            score[s] += q as i32 - *old as i32;
            *old = q;
        }
        if d < 12 {
            continue;
        }
        for s in 0..width - 16 {
            if score[s] < 5 || s > 0 && score[s - 1] >= score[s] || score[s + 1] > score[s] {
                continue;
            }
            let [x, z] = origin.at(s as i32, d as i32 - 6);
            for pitch in [7.75, 8.25, 8.75, 9.25] {
                let mut hits = 1;
                let mut sum = score[s];
                let mut lines = vec![0];
                let mut missing = false;
                let mut length = 1;
                for k in 1..=32 {
                    let offset = (pitch * k as f64 + 0.5) as usize;
                    let i = s + offset;
                    if i >= width {
                        break;
                    }
                    let hit = score[i]
                        .max(score[i - 1])
                        .max(*score.get(i + 1).unwrap_or(&0));
                    if hit < 4 {
                        if missing {
                            break;
                        }
                        missing = true;
                    } else {
                        hits += 1;
                        sum += hit;
                        length = k + 1;
                    }
                    lines.push(offset as i32);
                }
                if hits < 3 || (hits == 3 && length > 3) || sum < 18 || sum < hits * 5 {
                    continue;
                }
                lines.truncate(length);
                found.push(Candidate {
                    score: sum,
                    row: Row { x, z, a, b },
                    lines,
                });
            }
        }
    }
}

fn paint(w: &mut World, points: Vec<Point>) -> usize {
    let (len, a, b) = points
        .windows(2)
        .map(|pair| {
            let (a, b) = (pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]);
            (a.hypot(b), a, b)
        })
        .max_by(|l, r| l.0.total_cmp(&r.0))
        .unwrap();
    if len < 7. {
        return 0;
    }
    let bounds = |axis: usize| {
        points
            .iter()
            .map(|p| p[axis])
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| {
                (l.min(v), h.max(v))
            })
    };
    let (x0, x1) = bounds(0);
    let (z0, z1) = bounds(1);
    if (x1 - x0).max(z1 - z0) > 210. {
        return 0;
    }
    let rings = [points];
    let mut cells = vec![];
    let mut cuts = vec![];
    let mut area = 0;
    let mut painted = 0;
    for z in z0.floor() as i32..=z1.ceil() as i32 {
        crate::buildings::raster(&rings, z, &mut cuts);
        for p in cuts.chunks_exact(2) {
            for x in p[0]..p[1] {
                if !inside(x, z) {
                    continue;
                }
                area += 1;
                let y = w.ground(x, z);
                match w.get(x, y, z) {
                    "white_concrete" | "blue_concrete" => painted += 1,
                    "light_gray_concrete" if (1..=4).all(|h| w.get(x, y + h, z) == "air") => {
                        cells.push((x, z))
                    }
                    _ => (),
                }
            }
        }
    }
    if cells.len() < 110
        || cells.len() * 2 < area
        || painted > 10
        || ortho::rgb(cells[0].0, cells[0].1).is_none()
    {
        return 0;
    }
    mark(w, cells, &[(a / len, b / len), (-b / len, a / len)], true)
}

fn mark(w: &mut World, cells: Vec<Cell>, axes: &[(f64, f64)], occupied: bool) -> usize {
    let mut found = vec![];
    for &(a, b) in axes {
        scan(&cells, a, b, &mut found);
    }
    found.sort_by_key(|c| std::cmp::Reverse(c.score));
    let available: HashSet<Cell> = cells.iter().copied().collect();
    let mut free = available.clone();
    let mut count = 0;
    for c in found {
        let last = *c.lines.last().unwrap();
        if !(0..=last).all(|s| {
            (-6..=6)
                .step_by(2)
                .all(|d| free.contains(&c.row.cell(s, d)))
        }) {
            continue;
        }
        let stripes: Vec<_> = c.lines.iter().flat_map(|&s| c.row.stripe(s)).collect();
        if !stripes.iter().all(|p| free.contains(p)) {
            continue;
        }
        // Bare branches and sunlit construction equipment introduce
        // short highlights, especially over the small residential lots.
        if stripes
            .iter()
            .filter(|&&(x, z)| w.roof(x, z) > w.ground(x, z) + 3)
            .count()
            * 10
            > stripes.len()
        {
            continue;
        }
        for s in -4..=last + 4 {
            for d in -9..=9 {
                free.remove(&c.row.cell(s, d));
            }
        }
        for (x, z) in stripes {
            w.set(
                x,
                w.ground(x, z),
                z,
                if occupied {
                    "white_concrete"
                } else {
                    "light_gray_concrete"
                },
            )
        }
        if occupied {
            occupy(w, &c, &available);
        }
        count += c.lines.len();
    }
    count
}

/// Municipal surface polygons reach behind buildings even where there
/// are no mapped parking aisles. Recover only dividers backed by repeated
/// bright ridges in the orthophoto. Leave loading courts and alleys clear.
pub(crate) fn resurface(w: &mut World, asphalt: Vec<usize>) {
    use crate::{N, R};
    const STRIDE: usize = 2 * R as usize;
    let mut exposed = vec![false; N];
    let old = w.id("gray_terracotta");
    let paving = w.id("cyan_terracotta");
    let slab = w.id("deepslate_brick_slab");
    let joint = w.id("stone_slab");
    let mut count = 0;
    for &i in &asphalt {
        let h = usize::from(w.ground[i]);
        let col = &mut w.blocks[i];
        if h == 0 || col[h] != old {
            continue;
        }
        col[h] = paving;
        if col[h + 1] == slab {
            col[h + 1] = joint;
        }
        exposed[i] = col[h + 1..=h + 4] == [0; 4];
        count += 1;
    }
    let mut dividers = 0;
    let d = std::f64::consts::FRAC_1_SQRT_2;
    for i in asphalt {
        if !exposed[i] {
            continue;
        }
        let mut cells = Vec::new();
        let mut stack = vec![i];
        exposed[i] = false;
        let (mut minx, mut maxx, mut minz, mut maxz) = (R, -R, R, -R);
        while let Some(j) = stack.pop() {
            let (x, z) = ((j % STRIDE) as i32 - R, (j / STRIDE) as i32 - R);
            cells.push((x, z));
            minx = minx.min(x);
            maxx = maxx.max(x);
            minz = minz.min(z);
            maxz = maxz.max(z);
            for k in [j - 1, j + 1, j - STRIDE, j + STRIDE] {
                if exposed[k] {
                    exposed[k] = false;
                    stack.push(k);
                }
            }
        }
        let area = ((maxx - minx + 1) * (maxz - minz + 1)) as usize;
        if cells.len() < 125
            || cells.len() * 4 < area
            || area > 16000
            || ortho::rgb(cells[0].0, cells[0].1).is_none()
        {
            continue;
        }
        dividers += mark(w, cells, &[(1., 0.), (0., 1.), (d, d), (-d, d)], false);
    }
    eprintln!("Municipal lots and alleys: {count} exposed cells, {dividers} additional dividers");
    islands::detail(w);
}

pub fn detail(w: &mut World) {
    let mut total = 0;
    let mut lots = 0;
    for line in std::fs::read_to_string("data/ways.jsonl")
        .unwrap()
        .lines()
        .filter(|line| line.contains("parking"))
    {
        let mut way: serde_json::Value = serde_json::from_str(line).unwrap();
        let t = &way["tags"];
        if t["amenity"] != "parking"
            || t["parking"] != "surface"
            || t["access"] == "no"
            || t["covered"] == "yes"
            || t["indoor"] == "yes"
            || t["building"].is_string()
            || t["operator"] == "UW-Madison"
            || t["operator:type"] == "university"
            || !matches!(t["surface"].as_str(), None | Some("asphalt" | "concrete"))
        {
            continue;
        }
        let points: Vec<Point> = serde_json::from_value(way["points"].take()).unwrap();
        if points.len() < 4 || points.first() != points.last() {
            continue;
        }
        // The residence halls' approaches and the capitol grounds have
        // separate, hand-built geometry in the later landmark passes.
        if points.iter().any(|&[x, z]| {
            (-606.0..=-220.0).contains(&x) && (70.0..=270.0).contains(&z)
                || (x - 754.).abs() + (z + 196.).abs() < 160.
        }) {
            continue;
        }
        let n = paint(w, points);
        if n > 0 {
            lots += 1;
            total += n
        }
    }
    eprintln!("Aerial parking markings: {total} dividers in {lots} surface lots");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn narrow_stripes_survive_reversed_winding() {
        for degree in 0..180 {
            let (b, a) = (degree as f64).to_radians().sin_cos();
            let row = Row {
                x: -4.1,
                z: 8.37,
                a,
                b,
            };
            let reverse = Row {
                a: -a,
                b: -b,
                ..row
            };
            let p = row.stripe(9);
            assert_eq!(p, reverse.stripe(-9));
            assert!((3..=5).contains(&p.len()));
            assert!(
                p.windows(2)
                    .all(|v| (v[0].0 - v[1].0).abs().max((v[0].1 - v[1].1).abs()) == 1)
            );
        }
    }
}
