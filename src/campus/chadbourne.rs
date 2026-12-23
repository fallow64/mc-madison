//! Chadbourne, 420 N Park. UW Housing's November 2025 exteriors and first
//! floor plan, OSM perimeter and Dane 304771 roof returns.
use crate::{World, buildings::raster};
use std::{
    collections::BTreeSet,
    io::{BufRead, BufReader},
};

const BUFF: &str = "smooth_sandstone";
// Run the fine buff grain across the shaft to keep its diagonal steps subdued.
const SHAFT: &str = "stripped_birch_wood[axis=x]";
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
    drop_off(w);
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
    let mut panels = Vec::new();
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
        // The blind lift tower runs uninterrupted down to the garden.
        // Remove the generic lobby canopy only where it crosses that face.
        let shaft = slot.is_none() && (-650..=-639).contains(&x);
        if shaft && edge == 0 {
            for (a, b) in SIDES {
                if !plan.contains(&(x + a, z + b))
                    && w.get(x + a, 72, z + b) == "polished_deepslate_slab[type=top]"
                {
                    w.set(x + a, 72, z + b, "air");
                }
            }
        }
        let light = (x + 1).rem_euclid(5) == 0 && (z + 3).rem_euclid(5) == 0;
        for y in 68..=108 {
            let block = match y {
                68 if z == -138 || x == -659 && z < -138 => "polished_andesite",
                68 => "smooth_stone",
                _ if y > edge && y <= top && (shaft || y >= 101 && top == 106) => SHAFT,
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
                // Nine inset ribbons above the lobby. The opaque band
                // includes the low wall below each pair of windows.
                _ if y > edge => match (slot, y % 3) {
                    (Some(i), 2) => match i.rem_euclid(5) {
                        0 | 1 if (i.div_euclid(5) + y / 3).rem_euclid(7) == 4 => {
                            "white_stained_glass"
                        }
                        0 | 1 => GLASS,
                        2 => "light_gray_stained_glass",
                        _ => {
                            panels.push((x, y, z));
                            "white_stained_glass"
                        }
                    },
                    (Some(_), 1) => "cut_sandstone",
                    _ => BUFF,
                },
                _ if y % 3 == 0 && y < 101 => "birch_planks",
                _ => "air",
            };
            w.set(x, y, z, block);
        }
    }

    // Frost the green panels with white glass. At a stepped corner
    // there may be no free backing cell, so keep the panel solid there.
    for (x, y, z) in panels {
        let mut backed = false;
        for (a, b) in SIDES {
            if !plan.contains(&(x + a, z + b))
                && plan.contains(&(x - a, z - b))
                && w.get(x - a, y, z - b) == "air"
            {
                w.set(x - a, y, z - b, "oxidized_copper");
                backed = true;
            }
        }
        if !backed {
            w.set(x, y, z, "waxed_weathered_copper");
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

// The drop-off follows the surveyed loop. Lift the margins, leaving
// both mouths and the apron at the accessible unloading bay flush.
fn drop_off(w: &mut World) {
    for x in -660..=-634 {
        for z in -176..=-150 {
            if w.ground(x, z) != 68 || w.get(x, 69, z) != "air" {
                continue;
            }
            let edge = |m: &str| SIDES.iter().any(|&(dx, dz)| w.get(x + dx, 68, z + dz) == m);
            match w.get(x, 68, z) {
                "grass_block" if (-653..=-643).contains(&x) && (-167..=-156).contains(&z) => {
                    if edge("andesite") || edge("gray_concrete") {
                        w.set(x, 69, z, "polished_andesite_slab");
                    } else if !(-648..=-647).contains(&x) || !(-161..=-159).contains(&z) {
                        let plant = match (x * 7 + z * 5).rem_euclid(13) {
                            2 | 9 => "fern",
                            3 | 5 => "short_grass",
                            1 if x % 3 == 0 => "oxeye_daisy",
                            _ => continue,
                        };
                        w.set(x, 69, z, plant);
                    }
                }
                "andesite" if x > -641 && z < -169 => {
                    if x % 4 == 0 || z % 4 == 0 {
                        w.set(x, 68, z, "polished_andesite");
                    }
                }
                "andesite"
                    if edge("gray_concrete") && !(x < -653 && (-164..=-161).contains(&z)) =>
                {
                    if !(-653..=-642).contains(&x) || z > -155 {
                        w.set(x, 69, z, "polished_andesite_slab");
                    }
                }
                "smooth_stone"
                    if edge("gray_concrete") && x < -654 && !(-164..=-161).contains(&z) =>
                {
                    w.set(x, 69, z, "smooth_stone_slab");
                }
                _ => {}
            }
        }
    }
    for (x, z) in [
        (-648, -164),
        (-647, -165),
        (-649, -163),
        (-646, -164),
        (-649, -158),
    ] {
        w.set(x, 69, z, "azalea_leaves[persistent=true]");
    }
    // Low, stepped masonry with a lit residence name facing arriving
    // traffic, and planting behind. Leave the open end of the lawn clear.
    for x in -650..=-646 {
        w.set(x, 69, -165, "smooth_sandstone");
        w.set(
            x,
            70,
            -165,
            if x == -650 || x == -646 {
                "cut_sandstone_slab"
            } else {
                "red_nether_bricks"
            },
        );
        if x > -650 && x < -646 {
            w.set(x, 71, -165, "smooth_sandstone_slab");
            w.set(x, 69, -164, "azalea_leaves[persistent=true]");
        }
    }
    w.inscription(
        [-647.5, 70.25, -165.03],
        [180., 0.],
        [1.46, 1.8],
        "CHADBOURNE",
        "#FFF6E3",
        false,
    );
    for x in [-650, -646] {
        w.set(x, 68, -166, "ochre_froglight");
        w.set(x, 69, -166, "waxed_weathered_copper_grate");
    }
    for z in [-167, -160, -157] {
        w.set(-660, 69, z, "polished_blackstone_wall");
    }
    for h in 69..=71 {
        w.set(-637, h, -165, "andesite_wall");
    }
    w.sign(
        -638,
        71,
        -165,
        "west",
        ["CHADBOURNE", "Loading", "15 min", "No parking"],
        "birch",
        "black",
    );
    for (x, z) in [(-657, -163), (-640, -168), (-645, -152)] {
        w.set(x, 68, z, "waxed_weathered_copper_grate");
    }
}
