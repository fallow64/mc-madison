//! 333 W Dayton and Capitol Centre Park. The Mifflin end contains the
//! Senior Center. The parking deck along the back is a separate footprint.
use crate::{World, buildings::raster};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufRead, BufReader},
};

type Point = (i32, i32);
type Ring = Vec<[f64; 2]>;
const WALL: &str = "white_terracotta";
const GLASS: &str = "gray_stained_glass";
const FRAME: &str = "polished_blackstone";

// Metres from the Dayton/garage corner, along the garage and toward the park.
fn local(x: i32, z: i32) -> (f64, f64) {
    let (a, b) = (x as f64 - 289., z as f64 + 75.4);
    (0.683 * a + 0.730 * b, 0.683 * b - 0.730 * a)
}

// Break lines in 305771.grid. Both street ends descend in two steps,
// with narrow higher stair heads down their centres.
fn roof(u: f64, v: f64) -> i32 {
    if u < 18.5 && v >= 13.6 {
        let head = (7.5..11.5).contains(&u);
        if v >= 45.0 {
            if head && v < 51.5 { 85 } else { 82 }
        } else if v >= 37.8 {
            if head { 98 } else { 95 }
        } else if (1.5..13.4).contains(&u) && v < 22.9 {
            110
        } else if head && v < 30. {
            107
        } else {
            105
        }
    } else if v < 9.7 || u < 38. {
        if (62.5..71.).contains(&u) && (2.0..8.5).contains(&v) {
            85
        } else {
            80
        }
    } else if u < 47.5 {
        67
    } else if u < 63. {
        70
    } else if v < 38.5 || (v < 47. && (69.5..73.).contains(&u)) {
        80
    } else if v < 45.6 {
        77
    } else if (70.0..74.).contains(&u) {
        75
    } else {
        72
    }
}

fn cells(ring: Ring) -> Vec<Point> {
    let rings = [ring];
    let mut cuts = vec![];
    let mut out = vec![];
    for z in -76..=28 {
        raster(&rings, z, &mut cuts);
        for p in cuts.chunks_exact(2) {
            out.extend((p[0]..p[1]).map(|x| (x, z)))
        }
    }
    out
}

pub fn detail(w: &mut World) {
    let mut tops = BTreeMap::new();
    let mut park = vec![];
    for line in BufReader::new(File::open("data/ways.jsonl").unwrap())
        .lines()
        .map_while(Result::ok)
    {
        if !line.contains("Capitol Centre Apartments") && !line.contains("Capitol Centre Park") {
            continue;
        }
        let v: serde_json::Value = serde_json::from_str(&line).unwrap();
        let ring = serde_json::from_value(v["points"].clone()).unwrap();
        if v["tags"]["name"] == "Capitol Centre Park" {
            park = cells(ring);
            continue;
        }
        if v["tags"]["name"] != "Capitol Centre Apartments" {
            continue;
        }
        for (x, z) in cells(ring) {
            let (u, v) = local(x, z);
            // First returns at (300,0) and along this diagonal are paving at 63.
            // Only trim the park-facing edge, leaving the Mifflin frontage intact.
            if u < 63.15 && v > 31. && u > 61. {
                for y in 64..=81 {
                    w.set(x, y, z, "air")
                }
                w.set(x, 63, z, "smooth_stone");
                continue;
            }
            tops.insert((x, z), roof(u, v));
        }
    }
    if tops.is_empty() {
        return;
    }
    for (&(x, z), &top) in &tops {
        let (u, v) = local(x, z);
        let mut base = top;
        let mut normal = (0, 0);
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let h = tops.get(&(x + dx, z + dz)).copied().unwrap_or(63);
            if h < base {
                base = h;
                normal = (dx, dz)
            } else if h == base {
                normal.0 += dx;
                normal.1 += dz
            }
        }
        for y in top + 1..=112 {
            if w.get(x, y, z) != "air" {
                w.set(x, y, z, "air")
            }
        }
        let side = if normal.0 * normal.1 != 0 {
            normal.0 * normal.1 > 0
        } else if u < 19. {
            !(1.2..=15.8).contains(&u)
        } else {
            v > 10. && (u > 79. || (62.0..64.3).contains(&u))
        };
        let along = if side { v } else { u };
        let bay = along.floor() as i32;
        let tower = u < 19. && v >= 13.;
        let window = if tower && side {
            matches!(
                bay,
                15 | 16 | 20 | 21 | 25 | 28 | 29 | 34 | 35 | 39 | 42 | 43 | 47 | 48 | 50
            )
        } else if tower {
            matches!(bay, 2 | 3 | 6 | 12 | 14 | 15)
        } else {
            matches!(bay.rem_euclid(12), 1 | 2 | 5 | 8 | 9)
        };
        let service =
            (top == 110 && base >= 105) || matches!(top, 98 | 107) || (top == 85 && base >= 80);
        let lobby = (u > 15. && u < 19. && v > 10.)
            || (u > 44. && v > 28.)
            || (u > 79. && v > 12.)
            || v > 51.;
        for y in base + 1..top {
            let block = if y == top - 1 && top >= 80 && base > 63 {
                "smooth_sandstone"
            } else if service {
                if y == top - 2 && bay.rem_euclid(5) < 2 {
                    "polished_basalt"
                } else {
                    WALL
                }
            } else if y <= 66 && lobby {
                if bay.rem_euclid(5) == 0 {
                    FRAME
                } else if y == 66 {
                    "black_stained_glass"
                } else {
                    GLASS
                }
            } else if y >= 68 && (y - 68) % 3 < 2 && window && y < top - 1 {
                if (bay.div_euclid(4) + (y - 68).div_euclid(3)).rem_euclid(5) == 0 {
                    "light_gray_stained_glass"
                } else {
                    GLASS
                }
            } else {
                WALL
            };
            w.set(x, y, z, block)
        }
        let cap = if base < top {
            "smooth_sandstone"
        } else if top >= 105 {
            "gray_concrete"
        } else {
            "smooth_stone"
        };
        w.set(x, top, z, cap);
    }
    for (x, z) in park {
        if !tops.contains_key(&(x, z)) {
            court(w, x, z)
        }
    }
    // Clear the inner corner of the stepped Mifflin wall behind its door.
    for y in 64..=65 {
        w.set(329, y, -4, "air");
    }
    // End of the Dayton walk, park entrance and 333 W Mifflin.
    for (x, z, face) in [(289, -53, "east"), (308, -11, "south"), (329, -3, "south")] {
        for (y, half) in [(64, "lower"), (65, "upper")] {
            w.set(
                x,
                y,
                z,
                &format!("birch_door[facing={face},half={half},hinge=left]"),
            )
        }
        w.set(x, 66, z, "black_stained_glass");
    }
}

// OSM footway centrelines around the asymmetric grass island.
fn walk(u: f64, v: f64, path: &[Point]) -> bool {
    path.windows(2).any(|p| {
        let [(a, b), (c, d)] = [p[0], p[1]];
        let (x, z) = (u - a as f64, v - b as f64);
        let (dx, dz) = ((c - a) as f64, (d - b) as f64);
        let t = ((x * dx + z * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
        (x - t * dx).hypot(z - t * dz) < 1.65
    })
}

fn court(w: &mut World, x: i32, z: i32) {
    let (u, v) = local(x, z);
    let y = w.ground(x, z);
    if !(62..=65).contains(&y) {
        return;
    }
    let path = walk(
        u,
        v,
        &[(31, 55), (39, 52), (47, 48), (55, 41), (59, 35), (60, 30)],
    ) || walk(
        u,
        v,
        &[
            (59, 55),
            (59, 49),
            (57, 43),
            (51, 37),
            (43, 32),
            (37, 31),
            (26, 34),
            (22, 36),
            (20, 43),
            (22, 55),
        ],
    ) || walk(
        u,
        v,
        &[(22, 36), (22, 30), (23, 26), (28, 22), (31, 23), (37, 31)],
    ) || walk(u, v, &[(28, 22), (22, 16), (17, 15)]);
    let apron = v > 54. || u < 20. || v < 16. || (v < 32. && u > 43.) || u > 60.;
    if path || apron {
        w.set(x, y, z, "smooth_stone");
        for h in 1..=2 {
            if matches!(w.get(x, y + h, z), "short_grass" | "tall_grass" | "fern") {
                w.set(x, y + h, z, "air")
            }
        }
    } else if v > 33. && v < 52. && u < 51. && u > 23. {
        w.set(x, y, z, "grass_block")
    }
    if (u < 20. && (v - 15.).abs() < 3.) || ((29.9..32.6).contains(&v) && (u - 59.5).abs() < 2.5) {
        w.set(x, 67, z, "red_concrete");
    }
    if path || apron || w.get(x, y + 1, z) != "air" {
        return;
    }
    let (a, b) = (u.round() as i32, v.round() as i32);
    if matches!(
        (x, z),
        (278, -31) | (291, -21) | (292, -11) | (287, -37) | (292, -3)
    ) && (2..=4).all(|h| w.get(x, y + h, z) == "air")
    {
        for h in 1..=3 {
            w.set(x, y + h, z, "polished_blackstone_wall")
        }
        w.set(x, y + 4, z, "lantern");
    } else if matches!((a, b), (30..=33, 37) | (46..=48, 40) | (34..=36, 49)) {
        w.set(x, y + 1, z, "smooth_sandstone_slab");
    } else if (u < 22. && v > 24.) || ((u - 31.) / 3.).hypot((v - 28.) / 2.) < 1. {
        w.set(x, y + 1, z, "azalea_leaves[persistent=true]");
    }
}
