//! George L. Mosse Humanities, 455 N Park. OSM layer 2 walks and layer 0
//! passage, Dane 304771 returns, WROC 2024 and UW Badger Talks (April 2021).
mod bridge;
mod elevations;

use crate::{World, buildings::raster};
use std::{
    collections::BTreeMap,
    io::{BufRead, BufReader},
};

const CAST: &str = "light_gray_concrete";
const RIB: &str = "smooth_stone";
const TRIM: &str = "polished_andesite";
const GLASS: &str = "gray_stained_glass";
const LIGHT: &str = "ochre_froglight";
const DIR: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

// Local metres east and south of the sunken court. Only the bay layout
// uses this frame. Keep both boundaries of the actual multipolygon.
fn local(x: i32, z: i32) -> (i32, i32) {
    (
        x + 540 + ((z + 191) as f64 / 20.).round() as i32,
        z + 191 - ((x + 540) as f64 / 20.).round() as i32,
    )
}

fn roof(u: i32, v: i32) -> i32 {
    let d = u.abs();
    if d <= 12 {
        return match v {
            -38..=-18 | 18..=67 => 77,
            6..=12 => 65,
            13..=17 => 69,
            _ => 86,
        };
    }
    if (15..=23).contains(&d) && matches!(v,-41..=-35|16..=22|65..=71) {
        90
    } else if d >= 16 && v.rem_euclid(7) < 5 {
        88
    } else {
        86
    }
}

pub fn detail(w: &mut World) {
    let mut plan = BTreeMap::new();
    let mut cuts = Vec::new();
    for line in BufReader::new(std::fs::File::open("data/ways.jsonl").unwrap()).lines() {
        let line = line.unwrap();
        if !line.contains("\"Mosse Humanities Building\"") {
            continue;
        }
        let way: serde_json::Value = serde_json::from_str(&line).unwrap();
        if way["tags"]["building"] != "university" {
            continue;
        }
        let mut rings: Vec<Vec<[f64; 2]>> = serde_json::from_value(way["holes"].clone()).unwrap();
        rings.push(serde_json::from_value(way["points"].clone()).unwrap());
        for z in -247..=-107 {
            raster(&rings, z, &mut cuts);
            for pair in cuts.chunks_exact(2) {
                for x in pair[0]..pair[1] {
                    let (u, v) = local(x, z);
                    plan.insert((x, z), roof(u, v));
                }
            }
        }
        break;
    }
    let height = |x, z| plan.get(&(x, z)).copied().unwrap_or(0);
    for (&(x, z), &top) in &plan {
        let (u, v) = local(x, z);
        let d = u.abs();
        let edge = DIR
            .iter()
            .map(|&(a, b)| height(x + a, z + b))
            .min()
            .unwrap();
        // Remove only the generic building's projecting drip edge and its
        // occasional vertical return. Keep the original pavement and planting.
        if edge == 0 {
            for (a, b) in DIR {
                let (p, q) = (x + a, z + b);
                if height(p, q) == 0 && w.get(p, 69, q).starts_with("polished_deepslate_slab") {
                    w.set(p, 69, q, "air");
                    if w.get(p, 86, q) == TRIM && (70..86).all(|y| w.get(p, y, q) == RIB) {
                        for y in 70..=86 {
                            w.set(p, y, q, "air")
                        }
                    }
                }
            }
        }
        let along = if d >= 23 { v } else { u };
        let rib = along.rem_euclid(7) <= 1;
        let pier = d == 14 && matches!(v, -3 | 6 | 14);
        let lamp = u.rem_euclid(6) == 2 && v.rem_euclid(6) == 2;
        // Stairs are inside the footprint. Leave three clear blocks beneath
        // the upper deck where the northern sidewalk passes below it.
        let stair = match (u, v) {
            (16..=20, -49..=-46) => Some((v + 50, "south")),
            (10..=14, 80..=83) => Some((84 - v, "north")),
            (-24..=-21, -47..=-44 | 70..=73) => Some((u + 25, "east")),
            _ => None,
        };
        let crossing = v <= -50 || (7..=12).contains(&v);
        let gallery =
            d >= 17 || (d >= 13 && (6..=17).contains(&v)) || matches!(v,-50..=-43|13..=17|74..=84);
        for y in 65..=94 {
            let block = if y == 70 && v == 13 && d <= 12 {
                "iron_bars"
            } else if y > top {
                "air"
            } else if y == 65 {
                if v == 10 || u % 7 == 0 { TRIM } else { RIB }
            } else if let Some((rise, face)) = stair.filter(|_| y <= 69) {
                if y == 65 + rise {
                    w.set(x, y, z, &format!("polished_andesite_stairs[facing={face}]"));
                    continue;
                }
                if y < 65 + rise { CAST } else { "air" }
            } else if y <= 69 && u <= -25 && matches!(v, -47..=-44 | 70..=73) {
                "air"
            } else if y == 69 {
                if lamp {
                    LIGHT
                } else if edge == 0 {
                    TRIM
                } else {
                    RIB
                }
            } else if y < 69 {
                if crossing {
                    "air"
                } else if pier {
                    RIB
                } else if edge == 0 || d == 16 {
                    if rib { CAST } else { GLASS }
                } else {
                    "air"
                }
            } else if y == top {
                if edge < top {
                    TRIM
                } else if top == 77 {
                    "stone"
                } else {
                    RIB
                }
            } else if y < 77 && gallery {
                if pier {
                    RIB
                } else if y == 76 && lamp {
                    LIGHT
                } else if y == 76 && (rib || d == 23) {
                    CAST
                } else if y == 70
                    && edge == 0
                    && !matches!(v,-50..=-43|69..=74|78..=84)
                    && !(v >= 6 && d <= 13)
                {
                    "iron_bars"
                } else {
                    "air"
                }
            } else if d == 16 && matches!(v, -31 | 32 | 60) && matches!(y, 70 | 71) {
                let half = if y == 70 { "lower" } else { "upper" };
                let facing = if u > 0 { "east" } else { "west" };
                w.set(
                    x,
                    y,
                    z,
                    &format!("dark_oak_door[facing={facing},half={half}]"),
                );
                continue;
            } else if matches!(y, 73 | 77 | 81 | 85) {
                if lamp && edge >= y {
                    LIGHT
                } else if edge < y {
                    CAST
                } else {
                    RIB
                }
            } else if edge < y {
                if (-17..=-10).contains(&v) && d < 13 && y < 77 {
                    "smooth_sandstone"
                } else if y >= 86 || rib {
                    CAST
                } else if y >= 78 {
                    "air"
                } else {
                    GLASS
                }
            } else if y >= 78
                && DIR
                    .iter()
                    .any(|&(a, b)| DIR.iter().any(|&(c, e)| height(x + a + c, z + b + e) < y))
            {
                GLASS
            } else if y < 77 && (d == 16 || matches!(v, -42 | 18 | 73)) {
                if rib { CAST } else { GLASS }
            } else {
                "air"
            };
            w.set(x, y, z, block);
        }
        // Work inward from each rasterised edge. The building is oblique
        // to the block grid, so neither arcade has a fixed x coordinate.
        if d >= 17 {
            let depth = (0..10)
                .take_while(|i| height(x + u.signum() * (i + 1), z) > 0)
                .count();
            elevations::side(w, x, z, u, v, depth as i32, top);
        }
    }
    court(w);
    bridge::detail(w);
}

// A broad stair descends from the through path to the original garden
// walks. Keep the lawn, the diagonal paths and both glazed returns.
fn court(w: &mut World) {
    for x in -546..=-535 {
        for z in -187..=-185 {
            let top = 63 + z + 187;
            for y in 63..=top {
                let b = if matches!(x, -546 | -535) {
                    TRIM
                } else if y == top {
                    "polished_andesite_stairs[facing=south]"
                } else {
                    CAST
                };
                w.set(x, y, z, b);
            }
            if matches!(x, -546 | -535) {
                w.set(x, top + 1, z, "smooth_stone_slab");
            }
        }
    }
}
