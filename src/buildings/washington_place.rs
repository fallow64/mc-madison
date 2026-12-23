//! Private parking deck by Washington Place. The aerial shows the long
//! median and mostly empty roof. Ramp grade and individual bays are inferred.
use crate::World;

const DECK: &str = "light_gray_concrete";
const CURB: &str = "polished_andesite_slab";

// From the north corner, u runs southeast across the deck, v southwest.
fn local(x: i32, z: i32) -> (f32, f32) {
    let (a, b) = ((x - 492) as f32, (z - 145) as f32);
    (0.662 * a + 0.750 * b, 0.662 * b - 0.750 * a)
}

pub(crate) fn detail(w: &mut World) {
    for x in 432..=519 {
        for z in 143..=231 {
            let (across, along) = local(x, z);
            let (u, v) = (across.round() as i32, along.round() as i32);
            // Bridge the two-metre step over the lower deck. Open only
            // the inner parapet at the head of the ramp.
            if (27..=36).contains(&u) && (36..=50).contains(&v) {
                if w.get(x, 76, z) == DECK && w.get(x, 77, z) == "smooth_stone_slab" {
                    w.set(x, 77, z, "air");
                }
                if w.get(x, 74, z) == DECK && w.get(x, 75, z) == "air" {
                    let halves = ((52 - v) / 3).min(4);
                    for h in 1..=halves / 2 {
                        w.set(x, 74 + h, z, DECK);
                    }
                    if halves % 2 == 1 {
                        w.set(x, 75 + halves / 2, z, "smooth_stone_slab");
                    }
                }
                if matches!(u, 27 | 36) {
                    let y = if w.get(x, 76, z) == DECK {
                        76
                    } else if w.get(x, 75, z) == DECK {
                        75
                    } else {
                        74
                    };
                    w.set(x, y + 1, z, "polished_andesite");
                }
                continue;
            }
            if (across - 23.).abs() < 0.8 && (13..=60).contains(&v) && w.get(x, 76, z) == DECK {
                w.set(
                    x,
                    77,
                    z,
                    if matches!(v, 13 | 60) {
                        "polished_andesite"
                    } else {
                        CURB
                    },
                );
            }
            // Short, faded bay marks along the outside rows only.
            let end = ((2..=5).contains(&v) && (8..=36).contains(&u) && u % 4 == 0)
                || ((64..=67).contains(&v) && (25..=37).contains(&u) && u % 4 == 1);
            let side = matches!(u, 7..=9 | 36..=38) && (12..=60).contains(&v) && v % 4 == 0;
            if end || side {
                let y = if v >= 39 && u >= 24 { 74 } else { 76 };
                if w.get(x, y, z) == DECK && w.get(x, y + 1, z) == "air" {
                    w.set(x, y, z, "polished_andesite");
                }
            }
        }
    }

    for (x, y, z) in [
        (497, 76, 172),
        (482, 76, 185),
        (465, 76, 199),
        (475, 76, 168),
        (476, 74, 211),
        (504, 76, 187),
    ] {
        if w.get(x, y, z) != DECK || !matches!(w.get(x, y + 1, z), "air" | CURB) {
            continue;
        }
        w.set(x, y + 1, z, "polished_andesite");
        for h in 2..=5 {
            w.set(x, y + h, z, "nether_brick_fence");
        }
        w.set(x, y + 6, z, "sea_lantern");
        w.set(x, y + 7, z, "polished_blackstone_slab");
    }

    // Use the same parked cars as the public garages.
    let southwest = (-0.750_f32).atan2(-0.662);
    let northeast = 0.750_f32.atan2(0.662);
    let southeast = 0.662_f32.atan2(-0.750);
    for (x, y, z, yaw, seed) in [
        (496, 76, 155, southwest, 514),
        (498, 76, 158, southwest, 256),
        (457, 76, 187, southeast, 1027),
        (464, 74, 211, northeast, 1),
        (466, 74, 214, northeast, 1284),
    ] {
        let (s, c) = yaw.sin_cos();
        let mut cells = Vec::new();
        for dx in -2..=2 {
            for dz in -2..=2 {
                let (a, b) = (dx as f32, dz as f32);
                if (c * a + s * b).abs() < 1. && (s * a - c * b).abs() < 2. {
                    cells.push((x + dx, z + dz));
                }
            }
        }
        if cells
            .iter()
            .all(|&(x, z)| w.get(x, y, z) == DECK && (1..=2).all(|h| w.get(x, y + h, z) == "air"))
        {
            w.park_car(cells, y + 1, yaw, seed);
        }
    }
}
