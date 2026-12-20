//! Chadbourne, 420 N Park. UW Housing's November 2025 exteriors and first
//! floor plan, OSM perimeter and Dane 304771 roof returns.
use crate::{World, buildings::raster};
use std::{
    collections::BTreeSet,
    io::{BufRead, BufReader},
};

const BUFF: &str = "smooth_sandstone";
const SILL: &str = "smooth_quartz";
const GLASS: &str = "gray_stained_glass";
const LAMP: &str = "ochre_froglight";
const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

// Project along each wing. The end stairs step back behind solid masonry
// blades. At the south fork the taller, blind lift shaft breaks the ribbons.
fn bay(x: i32, z: i32) -> Option<i32> {
    let (u, v) = (x + 632, z + 138);
    if v < -7 && u > -6 {
        let run = (10 * u - 16 * v + 9).div_euclid(19);
        return (run < 25
            || (25..=27).contains(&run) && 16 * u + 10 * v > -25 && 16 * u + 10 * v < 30)
            .then_some(run);
    }
    if v > 6 && u >= -6 {
        let run = (9 * u + 18 * v + 10).div_euclid(20);
        return (run < 25
            || (25..=27).contains(&run) && 18 * u - 9 * v > -45 && 18 * u - 9 * v < 12)
            .then_some(run);
    }
    if x <= -664 || (z >= -133 && (-650..=-639).contains(&x)) {
        return None;
    }
    Some(if u >= 5 { v } else { u })
}

fn roof(x: i32, z: i32) -> i32 {
    let (u, v) = (x + 635, z + 138);
    if u * u + v * v <= 26 {
        107
    } else if (-649..=-640).contains(&x) && z >= -138 && 2 * x + z <= -1403 {
        106
    } else if x >= -625 && (-140..=-136).contains(&z) {
        72
    } else {
        101
    }
}

pub fn detail(w: &mut World) {
    let mut plan = BTreeSet::new();
    let mut cuts = Vec::new();
    for line in BufReader::new(std::fs::File::open("data/ways.jsonl").unwrap()).lines() {
        let line = line.unwrap();
        if !line.contains("\"Chadbourne Residence Hall\"") {
            continue;
        }
        let way: serde_json::Value = serde_json::from_str(&line).unwrap();
        if way["tags"]["building"] != "dormitory" {
            continue;
        }
        let ring: Vec<[f64; 2]> = serde_json::from_value(way["points"].clone()).unwrap();
        for z in -168..=-109 {
            raster(std::slice::from_ref(&ring), z, &mut cuts);
            for p in cuts.chunks_exact(2) {
                plan.extend((p[0]..p[1]).map(|x| (x, z)))
            }
        }
        break;
    }
    if plan.is_empty() {
        return;
    }
    for &(x, z) in &plan {
        let top = roof(x, z);
        let edge = SIDES
            .iter()
            .map(|&(a, b)| {
                if plan.contains(&(x + a, z + b)) {
                    roof(x + a, z + b)
                } else {
                    0
                }
            })
            .min()
            .unwrap();
        let slot = bay(x, z);
        let porch = top == 72;
        let light = (x + 1).rem_euclid(5) == 0 && (z + 3).rem_euclid(5) == 0;
        for y in 68..=108 {
            let block = match y {
                68 if z == -138 || x == -659 && z < -138 => "polished_andesite",
                68 => "smooth_stone",
                69..=71 if edge == 0 => {
                    if porch && y == 71 {
                        SILL
                    } else if slot.is_none() || (x, z) == (-620, -137) {
                        BUFF
                    } else if slot.is_some_and(|i| i.rem_euclid(5) == 0) {
                        "polished_deepslate"
                    } else {
                        "light_gray_stained_glass"
                    }
                }
                69..=71 => "air",
                72 if porch && light => LAMP,
                72 if porch => SILL,
                72 if edge == 0 => SILL,
                72 if light || z == -138 && x.rem_euclid(6) == 0 => LAMP,
                72 => "birch_planks",
                _ if !porch && y == top + 1 && edge < top => "smooth_sandstone_slab",
                _ if y > top => "air",
                _ if y == top && edge < top => BUFF,
                _ if y == top => "stone",
                _ if y > 101 && y > edge => {
                    if y == 105 && top == 107 {
                        "polished_andesite"
                    } else {
                        BUFF
                    }
                }
                101 => "stone",
                _ if y > edge => match (slot, (y - 72) % 3) {
                    (Some(i), 1 | 2) => match i.rem_euclid(5) {
                        // Pale enamel panels between dark paired sashes. Keep
                        // the ribbons continuous, with the occasional blind.
                        0 | 1 if (i / 5 + y / 3).rem_euclid(7) == 4 => "light_gray_stained_glass",
                        0 | 1 => GLASS,
                        2 => "light_gray_stained_glass",
                        3 => "white_concrete",
                        _ => "pale_oak_planks",
                    },
                    _ => BUFF,
                },
                _ if y % 3 == 0 && y < 101 => "birch_planks",
                _ => "air",
            };
            w.set(x, y, z, block);
        }
    }

    // Keep the Park Street stair and its existing wall plaque. The plan's
    // west corridor turns north to Rheta's. It opens to a paved
    // court leading to the existing dining building door at (-664,-158).
    for (x, z, face, hinge) in [
        (-620, -138, "west", "left"),
        (-620, -139, "west", "right"),
        (-659, -145, "south", "left"),
        (-660, -145, "south", "right"),
    ] {
        for (y, half) in [(69, "lower"), (70, "upper")] {
            w.set(
                x,
                y,
                z,
                &format!("birch_door[facing={face},hinge={hinge},half={half}]"),
            );
        }
        w.set(x, 71, z, GLASS);
    }
    w.set(-659, 71, -145, "dark_oak_planks");
    w.sign(
        -659,
        71,
        -144,
        "south",
        ["", "Rheta's", "Market", ""],
        "dark_oak",
        "white",
    );

    // Carry the stair across both door leaves and turn the lip of the
    // vestibule out over the entry. The plaque remains on its stone jamb.
    for z in -140..=-136 {
        if w.get(-619, 67, z) == "smooth_stone"
            && matches!(
                w.get(-619, 68, z),
                "air" | "polished_andesite_stairs[facing=west]"
            )
        {
            w.set(-619, 68, z, "polished_andesite_slab");
        }
        w.set(
            -619,
            72,
            z,
            if z == -139 || z == -138 { LAMP } else { SILL },
        );
        w.set(-618, 72, z, "smooth_sandstone_slab");
    }
    // The long, low hedges break around the Park Street walk. Trace the two
    // sloping lawns without extending the bed over a path or a bicycle rack.
    for (a, b, z) in [
        (-625, -620, -144),
        (-619, -616, -145),
        (-622, -618, -143),
        (-624, -620, -133),
        (-619, -615, -132),
        (-623, -620, -132),
    ] {
        for x in a..=b {
            let h = w.ground(x, z);
            if w.get(x, h, z) == "grass_block" && w.get(x, h + 1, z) == "air" {
                let shrub = if (x + z) % 11 == 0 {
                    "flowering_azalea"
                } else if (x + z) % 7 == 0 {
                    "azalea"
                } else {
                    "azalea_leaves[persistent=true]"
                };
                w.set(x, h + 1, z, shrub);
            }
        }
    }

    // Hall desk, glazing along the classroom corridor and lounge benches.
    for x in -656..=-646 {
        for z in [-141, -136] {
            for y in 69..=71 {
                w.set(
                    x,
                    y,
                    z,
                    if y == 69 || x % 5 == 0 {
                        "oak_planks"
                    } else {
                        GLASS
                    },
                );
            }
        }
    }
    for x in -644..=-640 {
        w.set(x, 69, -141, "dark_oak_planks");
        w.set(x, 70, -141, "smooth_quartz_slab");
        w.set(x, 72, -141, LAMP);
    }
    for x in -634..=-629 {
        w.set(x, 69, -133, "spruce_stairs[facing=south]");
        w.set(x, 69, -134, "lime_carpet");
    }
}
