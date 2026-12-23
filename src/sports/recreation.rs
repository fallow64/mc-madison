//! The Nick and LaBahn. UW RecWell's Nick-Floor-Maps.pdf has east at
//! the top. Roof breaks and plant locations follow the 2024 Dane ortho
//! and 304771 returns. Both buildings have sunken competition floors.
mod recwell;
use crate::{World, buildings::raster};
use std::{
    collections::BTreeSet,
    fs::File,
    io::{BufRead, BufReader},
};
type Plan = BTreeSet<(i32, i32)>;
const AIR: &str = "air";
const RED: &str = "red_concrete";
const WHITE: &str = "white_concrete";
const TILE: &str = "smooth_quartz";
const STEEL: &str = "polished_andesite";
const DARK: &str = "polished_deepslate";
const LIGHT: &str = "sea_lantern";
const GLASS: &str = "light_blue_stained_glass";
const BLUE: &str = "blue_concrete";

fn plans() -> [Plan; 2] {
    let mut plans = [Plan::new(), Plan::new()];
    let mut cuts = vec![];
    for line in BufReader::new(File::open("data/ways.jsonl").unwrap()).lines() {
        let line = line.unwrap();
        let i = if line.contains("\"name\":\"Nicholas Recreation Center\"") {
            0
        } else if line.contains("\"name\":\"LaBahn Arena\"") {
            1
        } else {
            continue;
        };
        let value: serde_json::Value = serde_json::from_str(&line).unwrap();
        let ring: Vec<[f64; 2]> = serde_json::from_value(value["points"].clone()).unwrap();
        for z in 190..365 {
            raster(std::slice::from_ref(&ring), z, &mut cuts);
            for pair in cuts.chunks_exact(2) {
                plans[i].extend((pair[0]..pair[1]).map(|x| (x, z)));
            }
        }
        if plans.iter().all(|p| !p.is_empty()) {
            break;
        }
    }
    plans
}

fn edge(p: &Plan, x: i32, z: i32) -> bool {
    [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter()
        .any(|&(a, b)| !p.contains(&(x + a, z + b)))
}

// Court coordinates run across the short axis of the building.
fn court(w: &mut World, x: i32, z: i32, y: i32, c: i32) {
    let a = (x - c).abs();
    let b = (z - 239).abs();
    if a > 7 || b > 14 {
        return;
    }
    let line = a == 7
        || b == 14
        || b == 0
        || (a * a + b * b - 4).abs() <= 1
        || a == 3 && b >= 9
        || b == 9 && a <= 3;
    w.set(
        x,
        y,
        z,
        if line {
            WHITE
        } else if b > 9 && a < 3 {
            RED
        } else {
            "birch_planks"
        },
    );
    if a <= 1 && b == 13 {
        for h in 4..=(if y == 64 { 10 } else { 11 }) {
            w.set(
                x,
                y + h,
                z,
                if h <= 5 {
                    "glass"
                } else if a == 0 {
                    DARK
                } else {
                    AIR
                },
            );
        }
    }
    if a == 0 && b == 12 {
        w.set(x, y + 3, z, "red_stained_glass");
    } else if a == 0 && b == 13 {
        w.set(x, y + 3, z, WHITE);
    }
}

fn nick(w: &mut World, p: &Plan, x: i32, z: i32) {
    let wall = edge(p, x, z);
    let front = z <= 210;
    let entry = z == 199 && (-465..=-464).contains(&x);
    let side = x >= -348 || x <= -467;
    let bay = if front || z >= 253 { x } else { z };
    let west = x <= -435;
    let atrium = z < 222;
    let grade = if x <= -458 && z <= 202 { 65 } else { 64 };
    let track = (x + 392).abs();
    let radius = (track - 33).max(0).pow(2) + ((z - 232).abs() - 17).max(0).pow(2);
    let plant = ((-413..=-385).contains(&x) && (206..=213).contains(&z))
        || ((-375..=-363).contains(&x) && (211..=216).contains(&z));
    let skylight = [
        (-465, 217),
        (-454, 217),
        (-425, 229),
        (-415, 229),
        (-410, 229),
        (-360, 215),
        (-351, 215),
        (-427, 248),
    ]
    .iter()
    .any(|&(a, b)| (x - a).abs() <= 1 && (z - b).abs() <= 1);
    for y in 52..=95 {
        let block = if y > 88 {
            if wall && y == 89 {
                STEEL
            } else if plant && y <= 91 {
                if y == 91 {
                    STEEL
                } else if x % 4 == 0 {
                    DARK
                } else {
                    "gray_concrete"
                }
            } else if skylight && y == 89 {
                GLASS
            } else if y == 89
                && ((z == 223 && (-454..=-370).contains(&x))
                    || (x == -422 && (223..=245).contains(&z)))
            {
                "smooth_stone_slab"
            } else {
                AIR
            }
        } else if y == 88 {
            if skylight {
                "glass"
            } else if wall {
                DARK
            } else if x % 12 == 0 {
                "gray_wool"
            } else {
                "gray_concrete"
            }
        } else if wall {
            if y <= grade {
                "smooth_stone"
            } else if entry && y <= 68 {
                AIR
            } else if entry && y == 69 {
                LIGHT
            } else if front || side && z < 222 {
                if matches!(y, 69 | 70 | 86 | 87) {
                    STEEL
                } else if bay % 5 == 0 && (y >= 77 || y <= 68) || bay % 15 == 0 {
                    DARK
                } else if y == 76 || y == 82 {
                    "cyan_stained_glass"
                } else if y <= 68 {
                    "glass"
                } else {
                    GLASS
                }
            } else if matches!(y, 68 | 75 | 85 | 87) {
                STEEL
            } else if bay.rem_euclid(14) < 4 && (69..=84).contains(&y) {
                "gray_stained_glass"
            } else if y < 68 {
                "smooth_stone"
            } else if y >= 85 || bay.rem_euclid(14) == 4 {
                "gray_concrete"
            } else {
                "light_gray_concrete"
            }
        } else if y < 58 {
            "stone"
        } else if y == 58 || y == grade && (west || atrium) || y == 75 || y == 69 && z < 216 {
            "smooth_stone"
        } else if y == 81 && (9..=50).contains(&radius) {
            if matches!(radius, 9 | 10 | 25 | 26 | 49 | 50) {
                WHITE
            } else {
                RED
            }
        } else if y == 81 && x < -432 && z < 222 {
            "smooth_stone"
        } else if y == 82 && (9..=12).contains(&radius) {
            "glass"
        } else if y == 73 && !west && z >= 222 && x % 7 == 0 {
            if z.rem_euclid(10) < 5 { LIGHT } else { STEEL }
        } else if y == 87 || y == 74 && !west && z >= 222 {
            if x % 7 == 0 && z % 5 == 0 {
                LIGHT
            } else if x % 7 == 0 || z % 15 == 0 {
                WHITE
            } else {
                AIR
            }
        } else if matches!(y, 63 | 68 | 74 | 80)
            && x % 6 == 0
            && z % 6 == 0
            && (atrium || west)
            && (y != 80 || x < -432 && z < 222)
            && (y != 68 || z < 216)
        {
            LIGHT
        } else if x % 20 == 0 && z == 218 {
            WHITE
        } else {
            AIR
        };
        w.set(x, y, z, block);
    }
    if wall {
        return;
    }
    // Switchback circulation, with a shared landing at either end.
    for (i, (lo, hi)) in [(58, 64), (64, 69), (69, 75), (75, 81)]
        .into_iter()
        .enumerate()
    {
        let left = -449 + 2 * (i as i32 % 2);
        if (left..=left + 1).contains(&x) {
            let step = if i % 2 == 0 { z - 208 } else { 215 - z };
            if (1..=hi - lo).contains(&step) {
                for y in lo + 1..=hi + 2 {
                    let stair = if i % 2 == 0 {
                        "polished_andesite_stairs[facing=south]"
                    } else {
                        "polished_andesite_stairs[facing=north]"
                    };
                    w.set(x, y, z, if y == lo + step { stair } else { AIR });
                }
            }
        }
    }
    if (-433..=-351).contains(&x) && (222..=229).contains(&z) {
        let h = 64 - (z - 222) * 6 / 7;
        for y in 59..=h {
            w.set(x, y, z, "smooth_stone")
        }
        if x.rem_euclid(14) > 2 && z < 229 {
            w.set(x, h + 1, z, "red_nether_brick_slab");
        }
    }
    let lap = (-433..=-384).contains(&x);
    let dive = (-378..=-356).contains(&x);
    if (lap || dive) && (232..=256).contains(&z) {
        let bed = if dive { 53 } else { 56 };
        let lane = (z - 232) % 3;
        for y in bed..=58 {
            w.set(
                x,
                y,
                z,
                if y == bed {
                    if lap && lane == 1 {
                        DARK
                    } else if x % 8 == 0 && lane == 2 {
                        LIGHT
                    } else {
                        TILE
                    }
                } else if y == 58 && lap && lane == 0 {
                    if !(-429..=-388).contains(&x) || x % 2 == 0 {
                        RED
                    } else {
                        WHITE
                    }
                } else {
                    "water"
                },
            );
        }
    }
    if matches!(x, -434 | -383) && (233..=254).contains(&z) && (z - 233) % 3 == 0 {
        w.set(x, 59, z, "smooth_quartz_slab");
    }
    if (-354..=-353).contains(&x) && (240..=247).contains(&z) {
        for y in 59..=68 {
            w.set(x, y, z, WHITE)
        }
    }
    for (y, b) in [(61, 240), (63, 245), (68, 242)] {
        if (-359..=-355).contains(&x) && (b..=b + 1).contains(&z) {
            w.set(x, y, z, TILE)
        }
    }
    for c in [-459, -443] {
        court(w, x, z, 64, c);
    }
    for c in [-459, -443, -417, -401, -385, -369] {
        court(w, x, z, 75, c);
    }
}

// Rotate into the rink frame. Rounded corners leave room for an aisle
// behind the end seats even at the clipped southwest corner.
fn rink(x: i32, z: i32) -> (i32, i32) {
    let (a, b) = ((x + 446) as f64, (z - 318) as f64);
    (
        (a * 0.912 + b * 0.410).round() as i32 - 2,
        (b * 0.912 - a * 0.410).round() as i32,
    )
}
fn ice(a: i32, v: i32) -> &'static str {
    let b = v.abs();
    let circle = |x: i32, z: i32| ((a - x).pow(2) + (b - z).pow(2) - 16).abs() <= 3;
    if b == 8 {
        BLUE
    } else if a <= 3 && b <= 2 {
        if matches!((v, a), (-2 | -1, 3) | (0, 0 | 2) | (1, 1 | 2) | (2, 1)) {
            RED
        } else {
            WHITE
        }
    } else if circle(0, 0) {
        BLUE
    } else if b == 0 || b == 26 || circle(7, 20) || a == 7 && matches!(b, 5 | 20) {
        RED
    } else {
        "packed_ice"
    }
}
fn labahn(w: &mut World, p: &Plan, x: i32, z: i32) {
    let (u, v) = rink(x, z);
    let (a, b) = (u.abs(), v.abs());
    let wall = edge(p, x, z);
    let d = (((a - 6).max(0).pow(2) + (b - 23).max(0).pow(2)) as f64)
        .sqrt()
        .round() as i32;
    let front = v <= -37 || u >= 25;
    let entry = (x == -467 && z == 313) || (u >= 39 && (-34..=-29).contains(&v));
    let top = if v < -32 || u.abs() > 21 { 74 } else { 76 };
    let bay = if !(-36..=33).contains(&v) { u } else { v };
    let aisle = if b > 27 {
        a <= 1 || a == 11
    } else {
        (b % 12) <= 1
    };
    for y in 56..=84 {
        let block = if y > top {
            if y == top + 1 && wall
                || y <= 76
                    && top == 74
                    && ((u.abs() == 22 && v >= -33) || (v == -33 && u.abs() <= 22))
            {
                STEEL
            } else if (28..=36).contains(&u) && (-25..=-19).contains(&v) && y <= 78 {
                if y == 78 { "smooth_stone" } else { STEEL }
            } else {
                AIR
            }
        } else if y == top {
            if wall {
                STEEL
            } else if top == 74 {
                "light_gray_concrete"
            } else if u % 8 == 0 {
                "gray_wool"
            } else {
                "gray_concrete"
            }
        } else if wall {
            if y <= 63 {
                "smooth_stone"
            } else if entry && y <= 66 {
                AIR
            } else if entry && y == 67 {
                RED
            } else if front {
                if y == 67 || y == 73 {
                    STEEL
                } else if y <= 66 {
                    if bay % 6 == 0 {
                        RED
                    } else if bay.rem_euclid(6) < 3 || y == 66 {
                        "glass"
                    } else {
                        "light_gray_concrete"
                    }
                } else if y == 71 && bay.rem_euclid(13) < 7 {
                    "cyan_stained_glass"
                } else if y == 69 {
                    DARK
                } else {
                    "gray_concrete"
                }
            } else if y == 71 && bay.rem_euclid(8) < 4 {
                GLASS
            } else if y == 68 || y == 74 {
                RED
            } else {
                WHITE
            }
        } else if y == 56 {
            "stone"
        } else if y == 57 && d <= 7 {
            ice(a, v)
        } else if y <= 63 && d >= 15 {
            "smooth_stone"
        } else if d == 8 && !(a >= 13 && b <= 2) {
            match y {
                57 => WHITE,
                58 => {
                    if b == 26 && a <= 2 {
                        RED
                    } else {
                        WHITE
                    }
                }
                59 | 60 => "glass",
                _ => AIR,
            }
        } else if d <= 7 && b == 26 && a <= 1 && y == 58 {
            if a == 1 { RED } else { "white_stained_glass" }
        } else if d <= 7 && b == 27 && a <= 1 && y == 58 {
            "white_stained_glass"
        } else if (9..15).contains(&d) && y <= 57 + (d - 9) {
            "smooth_stone"
        } else if (9..15).contains(&d) && y == 58 + (d - 9) && !aisle && !(a >= 13 && b <= 2) {
            "red_nether_brick_slab"
        } else if y == 57 {
            "smooth_stone"
        } else if y == top - 1 && v % 6 == 0 {
            WHITE
        } else if (top - 5..=top - 2).contains(&y) && v % 6 == 0 && u % 5 == 0 {
            if y == top - 5 { LIGHT } else { WHITE }
        } else if y == 71 && b == 31 && a <= 6 {
            DARK
        } else if (68..=70).contains(&y) && b == 31 && a <= 6 {
            if a == 6 || y == 68 {
                RED
            } else {
                "black_concrete"
            }
        } else if b == 31 && a == 5 && y > 71 {
            STEEL
        } else if y == 68 && (14..=15).contains(&d) {
            RED
        } else if (y == 69 && d == 15 && bay % 5 == 0) || (y == top - 1 && v < -32 && u % 6 == 0) {
            LIGHT
        } else {
            AIR
        };
        w.set(x, y, z, block);
    }
}

pub fn detail(w: &mut World) {
    let [n, l] = plans();
    w.lettering.retain(|label| {
        !matches!(
            label.text.as_str(),
            "NICHOLAS RECREATION CENTER" | "LABAHN ARENA"
        )
    });
    w.inscription(
        [-464., 69.52, 196.95],
        [180., 0.],
        [2.1, 2.6],
        "NICHOLAS RECREATION CENTER",
        "#FFFFFF",
        true,
    );
    w.inscription(
        [-392.2, 68.12, 305.8],
        [-66., 0.],
        [3., 3.],
        "LaBAHN ARENA",
        "#FFFFFF",
        true,
    );
    for &(x, z) in &n {
        nick(w, &n, x, z)
    }
    if n.contains(&(-464, 199)) {
        recwell::finish(w, &n);
    }
    for &(x, z) in &l {
        labahn(w, &l, x, z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires data/ways.jsonl from scripts/fetch.sh"]
    fn surveyed_limits() {
        let [n, l] = plans();
        assert!(n.is_disjoint(&l));
        assert!(n.contains(&(-464, 199)) && l.contains(&(-467, 313)));
        for x in -434..=-355 {
            for z in 231..=257 {
                assert!(n.contains(&(x, z)) && !edge(&n, x, z));
            }
        }
        for x in -490..=-390 {
            for z in 270..=365 {
                let (u, v) = rink(x, z);
                if (u.abs() - 6).max(0).pow(2) + (v.abs() - 23).max(0).pow(2) <= 64 {
                    assert!(l.contains(&(x, z)) && !edge(&l, x, z));
                }
            }
        }
    }
}
