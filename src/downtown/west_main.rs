//! Capitol Lakes, 333 W Main. The southwest wing has its own black roof
//! (Dane 2024 ortho, 305771 returns at Y88), distinct from the low link
//! and tower sharing the same OSM outline. Bay widths estimated from
//! https://cms.capitollakes.org/wp-content/uploads/sites/11/2024/08/CL_051319_BLP_Exterior_Web_Final-32.jpg
//! https://cms.capitollakes.org/wp-content/uploads/sites/11/2024/09/CLK_Entrance-scaled.jpg
use crate::{World, buildings::raster};
use std::{
    collections::BTreeSet,
    fs::File,
    io::{BufRead, BufReader},
};

type Cell = (i32, i32);
type Mask = BTreeSet<Cell>;
const BUFF: &str = "smooth_sandstone";
const PEACH: &str = "terracotta";
const FRAME: &str = "polished_blackstone";
const GLASS: &str = "gray_stained_glass";
const AIR: &str = "air";

fn outline() -> Mask {
    let mut cells = Mask::new();
    for line in BufReader::new(File::open("data/ways.jsonl").unwrap()).lines() {
        let line = line.unwrap();
        if !line.contains("Capitol Lakes") {
            continue;
        }
        let mut v: serde_json::Value = serde_json::from_str(&line).unwrap();
        if v["tags"]["name"] != "Capitol Lakes" || v["tags"]["addr:street"] != "West Main Street" {
            continue;
        }
        let mut ring: Vec<[f64; 2]> = serde_json::from_value(v["points"].take()).unwrap();
        // A short second member closes the ring on the Doty side.
        if ring.len() < 3 {
            continue;
        }
        ring.push(ring[0]);
        let rings = [ring];
        let mut cuts = vec![];
        for z in 180..250 {
            raster(&rings, z, &mut cuts);
            for pair in cuts.chunks_exact(2) {
                cells.extend((pair[0]..pair[1]).map(|x| (x, z)));
            }
        }
    }
    cells
}

// Metres along Main from the garage end and centimetres toward the courtyard.
fn local((x, z): Cell) -> (i32, i32) {
    let (a, b) = (x - 496, z - 232);
    ((74 * a - 67 * b + 50).div_euclid(100), 67 * a + 74 * b)
}
fn edge(mask: &Mask, (x, z): Cell) -> bool {
    [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)]
        .iter()
        .any(|p| !mask.contains(p))
}
fn balcony(u: i32) -> bool {
    matches!(u,1..=3|17..=20|29..=32|41..=44)
}
fn setback(u: i32) -> i32 {
    match u {
        _ if balcony(u) => 345,
        4..=12 | 49..=57 => 180,
        _ => 75,
    }
}
fn upper(u: i32, y: i32) -> &'static str {
    let wide = matches!(u,22..=27|34..=39);
    let single = matches!(u,5..=7|9..=11|14..=15|46..=47|50..=52|54..=56);
    if balcony(u) {
        return if matches!(y, 77 | 81 | 85 | 88) {
            FRAME
        } else {
            GLASS
        };
    }
    if single || wide {
        match y {
            75..=76 | 79..=80 | 82..=83 => return GLASS,
            81 => return "cyan_terracotta",
            86..=87 if !wide || !matches!(u, 24 | 25 | 36 | 37) => return GLASS,
            _ => (),
        }
    }
    if y == 85 {
        BUFF
    } else if matches!(u,4..=12|49..=57) {
        "cut_sandstone"
    } else {
        PEACH
    }
}

pub fn detail(w: &mut World) {
    let lot = outline();
    // Offset the filled polygon before finding its perimeter so stair-step
    // corners and the balcony returns stay closed on the diagonal.
    let rooms: Mask = lot
        .iter()
        .copied()
        .filter(|&p| {
            let (u, d) = local(p);
            d >= setback(u)
        })
        .collect();
    for &p @ (x, z) in &lot {
        let (u, d) = local(p);
        if !(-1..=57).contains(&u) || d >= 730 {
            continue;
        }
        let front = edge(&lot, p);
        let inside = rooms.contains(&p);
        let wall = inside && edge(&rooms, p);
        let loggia = balcony(u) && !inside && d >= 85;
        let cap = match u {
            13..=16 | 45..=48 => 91,
            21..=28 | 33..=40 => 90,
            _ => 89,
        };
        for y in 74..=91 {
            let block = if !inside && y == 88 && d >= setback(u) - 110 {
                "nether_brick_slab"
            } else if loggia && matches!(y, 77 | 81 | 85) {
                "polished_andesite"
            } else if loggia && (front || d < 175) && matches!(y, 74 | 78 | 82 | 86) {
                "black_stained_glass"
            } else if !inside {
                AIR
            } else if y >= 89 {
                if !wall || d > 460 || y > cap {
                    AIR
                } else if y == cap {
                    "nether_brick_slab"
                } else {
                    BUFF
                }
            } else if wall {
                upper(u, y)
            } else if y == 88 {
                "gray_concrete"
            } else if matches!(y, 77 | 81 | 85) {
                "smooth_stone"
            } else {
                AIR
            };
            w.set(x, y, z, block);
        }
        // The street rises two metres between the private garage and
        // the automatic main doors. Retain the existing stepped foundation.
        if (43..=57).contains(&u) {
            let portal = (48..=53).contains(&u);
            let opening = (49..=52).contains(&u);
            w.set(x, 70, z, "polished_diorite");
            for y in 71..=73 {
                let block = if y == 73 && portal && d < 180 {
                    "nether_bricks"
                } else if y == 73 && d > 300 && d < 440 && matches!(u, 47 | 51 | 55) {
                    "sea_lantern"
                } else if y == 73 {
                    "smooth_quartz"
                } else if front && !opening {
                    if matches!(u, 43 | 48 | 53 | 54 | 57) {
                        BUFF
                    } else {
                        GLASS
                    }
                } else if (120..225).contains(&d) && matches!(u, 49 | 52) {
                    GLASS
                } else if (620..730).contains(&d) && (44..=47).contains(&u) && y == 71 {
                    "stripped_dark_oak_wood"
                } else {
                    AIR
                };
                w.set(x, y, z, block);
            }
        } else if front {
            for y in 69..=73 {
                let block = if y == 73 {
                    BUFF
                } else if (12..=16).contains(&u) {
                    if y == 71 { GLASS } else { "polished_deepslate" }
                } else if y >= 71 && matches!(u,5..=7|9..=10|22..=24|26..=27|34..=35|38..=39) {
                    GLASS
                } else {
                    "mud_bricks"
                };
                w.set(x, y, z, block);
            }
        }
    }
}
