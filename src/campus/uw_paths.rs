//! UW–Madison Campus Planning & Landscape Architecture, Accessible
//! Pedestrian Routes Map. After buildings, before street furniture.
//! CAD footprints give the widths, the routes distinguish trail and stair,
//! and the terrain determines every actual riser.
use crate::{World, buildings::frontage::face, buildings::raster, inside};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

type Point = (i32, i32);
type Line = Vec<[f64; 2]>;
const DIR: [Point; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Walk,
    Trail,
    Stair,
}
use Kind::*;

fn layer(name: &str, mut visit: impl FnMut(&str, &[Line])) {
    let data = fs::read(format!("data/uw/{name}.json"))
        .expect("run bash scripts/fetch.sh for campus paths");
    let lines = name == "grades";
    for mut f in serde_json::from_slice::<Vec<Value>>(&data).unwrap() {
        let mut geom: Vec<Line> =
            serde_json::from_value(f["geometry"][if lines { "paths" } else { "rings" }].take())
                .unwrap();
        for [x, z] in geom.iter_mut().flatten() {
            *x -= 305148.088;
            *z = 4771671.624 - *z;
        }
        visit(
            f["attributes"][if lines { "SLOPE_LAYER" } else { "Layer" }]
                .as_str()
                .unwrap(),
            &geom,
        );
    }
}

fn polygon(rings: &[Line], mut paint: impl FnMut(Point)) {
    let (lo, hi) = rings
        .iter()
        .flatten()
        .fold((i32::MAX, i32::MIN), |(lo, hi), p| {
            let z = p[1].ceil() as i32;
            (lo.min(z), hi.max(z))
        });
    let mut cuts = Vec::new();
    for z in lo..hi {
        raster(rings, z, &mut cuts);
        for pair in cuts.chunks_exact(2) {
            for x in pair[0]..pair[1] {
                if inside(x, z) {
                    paint((x, z));
                }
            }
        }
    }
}

// Round-ended stroke. Clip each segment independently so a long diagonal
// does not become a succession of separate touching corners.
fn stroke(line: &[[f64; 2]], radius: f64, mut paint: impl FnMut(Point, f64, Point)) {
    for segment in line.windows(2) {
        let ([x, z], [u, v]) = (segment[0], segment[1]);
        let (dx, dz) = (u - x, v - z);
        let len = dx.hypot(dz);
        if len < 0.001 {
            continue;
        }
        let (a, b) = (dx / len, dz / len);
        let dir = ((a * 100.).round() as i32, (b * 100.).round() as i32);
        for q in (z.min(v) - radius).ceil() as i32..=(z.max(v) + radius).floor() as i32 {
            for p in (x.min(u) - radius).ceil() as i32..=(x.max(u) + radius).floor() as i32 {
                let (i, j) = (p as f64 - x, q as f64 - z);
                let along = (i * a + j * b).clamp(0., len);
                let distance = (i - along * a).hypot(j - along * b);
                if distance <= radius && inside(p, q) {
                    paint((p, q), distance, dir)
                }
            }
        }
    }
}

fn open(w: &World, (x, z): Point) -> bool {
    let g = w.ground(x, z);
    g > 0 && (1..=5).all(|i| w.get(x, g + i, z) == "air")
}
fn surface(w: &World, (x, z): Point) -> &str {
    w.get(x, w.ground(x, z), z)
}
fn turf(block: &str) -> bool {
    matches!(block, "grass_block" | "moss_block")
}
fn pavement(block: &str) -> bool {
    matches!(
        block,
        "smooth_stone" | "polished_andesite" | "stone_bricks" | "bricks" | "packed_mud" | "gravel"
    )
}

fn walks(w: &mut World) -> (usize, usize) {
    let mut mask = BTreeMap::new();
    layer("walks", |tag, rings| {
        let kind = if tag == "C-PAV-STAIRS" { Stair } else { Walk };
        polygon(rings, |p| {
            let cell = mask.entry(p).or_insert(Walk);
            *cell = kind.max(*cell);
        });
    });
    let mut axes = BTreeMap::new();
    layer("grades", |tag, lines| {
        let kind = if tag == "Stair" { Stair } else { Trail };
        for line in lines {
            stroke(line, 1.65, |p, d, axis| {
                if d <= 0.85 || mask.contains_key(&p) {
                    let cell = mask.entry(p).or_insert(Walk);
                    *cell = kind.max(*cell);
                    if kind == Stair {
                        axes.insert(p, axis);
                    }
                }
            });
        }
    });
    let mut paved = 0;
    for (&(x, z), &kind) in &mask {
        let g = w.ground(x, z);
        let old = w.get(x, g, z);
        if !(turf(old) || old == "stone") || !open(w, (x, z)) {
            continue;
        }
        if kind == Walk && turf(old) {
            // Some broad CAD outlines also enclose planted islands. Keep
            // summer turf there, but leave narrow paths under trees intact.
            let [r, green, b] = w.color(x, z).map(i32::from);
            if green > r + 9
                && green > b + 12
                && DIR
                    .iter()
                    .all(|&(a, b)| mask.contains_key(&(x + 2 * a, z + 2 * b)))
            {
                continue;
            }
        }
        w.set(
            x,
            g,
            z,
            match kind {
                Walk => "smooth_stone",
                Trail => "packed_mud",
                Stair => "polished_andesite",
            },
        );
        paved += 1;
    }

    // Decide before writing so a flight can continue through several
    // consecutive rises. Only climb to a walkable, single-block landing.
    let mut steps = Vec::new();
    for (&(x, z), &kind) in &mask {
        if kind != Stair || !pavement(surface(w, (x, z))) || !open(w, (x, z)) {
            continue;
        }
        let g = w.ground(x, z);
        let (a, b) = axes.get(&(x, z)).copied().unwrap_or_default();
        let uphill = DIR
            .into_iter()
            .filter(|&(i, j)| {
                let p = (x + i, z + j);
                w.ground(p.0, p.1) == g + 1
                    && pavement(surface(w, p))
                    && ((a, b) == (0, 0) || (i * a + j * b).abs() >= 35)
                    && (open(w, p)
                        || w.get(p.0, g + 2, p.1)
                            == format!("polished_andesite_stairs[facing={}]", face(i, j))
                            && (3..=5).all(|h| w.get(p.0, g + h, p.1) == "air"))
            })
            .max_by_key(|&(i, j)| (i * a + j * b).abs());
        if let Some((i, j)) = uphill {
            steps.push((x, g + 1, z, face(i, j)));
        }
    }
    // Low stone cheeks flank sustained flights. Require a full metre of
    // exposed verge outside the survey, never narrow a walk or span a path.
    let mut cheeks = BTreeSet::new();
    for (&(x, z), &(a, b)) in &axes {
        let (i, j) = if a.abs() >= 95 {
            (1, 0)
        } else if b.abs() >= 95 {
            (0, 1)
        } else {
            continue;
        };
        let g = w.ground(x, z);
        if !pavement(surface(w, (x, z)))
            || !open(w, (x, z))
            || ![-2, 2]
                .into_iter()
                .all(|n| axes.contains_key(&(x + n * i, z + n * j)))
            || w.ground(x + 2 * i, z + 2 * j) == w.ground(x - 2 * i, z - 2 * j)
        {
            continue;
        }
        for side in [-1, 1] {
            let p = (x + side * j, z + side * i);
            if !mask.contains_key(&p)
                && turf(surface(w, p))
                && open(w, p)
                && w.ground(p.0, p.1) == g
            {
                cheeks.insert(p);
            }
        }
    }
    for &(x, z) in &cheeks {
        if DIR.iter().any(|&(i, j)| {
            cheeks.contains(&(x + i, z + j))
                && (cheeks.contains(&(x - i, z - j)) || cheeks.contains(&(x + 2 * i, z + 2 * j)))
        }) {
            let g = w.ground(x, z);
            w.set(x, g, z, "stone_bricks");
            w.set(x, g + 1, z, "smooth_stone_slab");
        }
    }
    for &(x, y, z, f) in &steps {
        w.set(x, y, z, &format!("polished_andesite_stairs[facing={f}]"));
    }
    (paved, steps.len())
}

// UW maps numerous garden and plaza details in the same layer as walls.
// Only use wall outlines, and only where a drop exposes the slope.
fn walls(w: &mut World) -> usize {
    let mut sites = BTreeSet::new();
    layer("walls", |tag, rings| {
        if !matches!(tag, "C-PAV-WALL" | "C-Retaining-Wall") {
            return;
        }
        for ring in rings {
            stroke(ring, 0.6, |p, _, _| {
                sites.insert(p);
            });
        }
    });
    let mut runs = BTreeMap::new();
    for &(x, z) in &sites {
        if !turf(surface(w, (x, z))) || !open(w, (x, z)) {
            continue;
        }
        let g = w.ground(x, z);
        for (dx, dz) in DIR {
            let (u, v) = (x + dx, z + dz);
            let low = w.ground(u, v);
            if !(1..=3).contains(&(g - low)) || w.ground(x - dx, z - dz) < g || !open(w, (u, v)) {
                continue;
            }
            if !(pavement(surface(w, (u, v))) || turf(surface(w, (u, v)))) {
                continue;
            }
            if (low + 1..g).all(|h| w.get(x, h, z) == "dirt") {
                let toe = runs.entry((x, z)).or_insert(low);
                *toe = (*toe).min(low);
            }
        }
    }
    let mut count = 0;
    for (&(x, z), &lo) in &runs {
        if !DIR.iter().any(|&(i, j)| runs.contains_key(&(x + i, z + j))) {
            continue;
        }
        let g = w.ground(x, z);
        for y in lo + 1..=g {
            w.set(x, y, z, "stone_bricks");
        }
        w.set(x, g + 1, z, "smooth_stone_slab");
        count += 1;
    }
    count
}

pub fn detail(w: &mut World) {
    let (paved, steps) = walks(w);
    let walls = walls(w);
    eprintln!(
        "Campus paths: {paved} additional paving cells, {steps} stair blocks, {walls} retaining wall cells"
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn island_in_apron_remains_unpaved() {
        let ring = |a: f64, b: f64| vec![[a, a], [a, b], [b, b], [b, a], [a, a]];
        let mut cells = BTreeSet::new();
        polygon(&[ring(0., 8.), ring(2., 5.)], |p| {
            cells.insert(p);
        });
        assert_eq!(cells.len(), 55);
        assert!(!cells.contains(&(3, 3)));
    }

    #[test]
    fn diagonal_trail_is_connected_along_faces() {
        let mut cells = BTreeSet::new();
        stroke(&[[0., 0.], [8., 8.]], 0.85, |p, _, _| {
            cells.insert(p);
        });
        for i in 0..8 {
            assert!(cells.contains(&(i, i)) && cells.contains(&(i + 1, i)));
        }
        assert!(!cells.contains(&(2, 0)));
    }
}
