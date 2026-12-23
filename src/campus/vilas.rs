//! Vilas Communication Hall. Dane roof returns and 2024 orthophoto,
//! WHS HI102548 and UW Communication Arts' 2026 renovation photographs.
use crate::{World, buildings::raster};
use std::{
    collections::BTreeMap,
    io::{BufRead, BufReader},
};

const CAST: &str = "light_gray_concrete";
const SILL: &str = "polished_andesite";
const BRICK: &str = "mud_bricks";
const LAMP: &str = "ochre_froglight";
const DIR: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

// Work parallel to Park and University for the roof breaks. The outer
// wall itself follows the surveyed polygon, including the stair returns.
fn level(x: i32, z: i32) -> i32 {
    let u = x + (z as f64 / 22.).round() as i32;
    let v = z - ((x + 540) as f64 / 22.).round() as i32;
    match (u, v) {
        (-554..=-548, -44..=-33 | 5..=16)
        | (-547..=-544, -39..=-33 | 5..=11)
        | (-522..=-517, -39..=-33 | 5..=13) => 93,
        (-545..=-521, -30..=-22 | -5..=2) | (-533..=-519, -21..=-6) => 92,
        (-559..=-551, -20..=-10) => 71, // light well
        (-570..=-510, -35..=7) => 88,
        (-502.., -57..=-27) | (..=-532, 8..) => 75,
        (..=-555, ..=-44) | (-554..=-547, ..=-45) | (-525..=-503, ..=-45) => 67,
        (-493.., ..=1) => 68,
        _ => 71,
    }
}

pub fn detail(w: &mut World) {
    let mut plan = BTreeMap::new();
    let mut cuts = Vec::new();
    for line in BufReader::new(std::fs::File::open("data/ways.jsonl").unwrap()).lines() {
        let line = line.unwrap();
        if !line.contains("\"Vilas Communication Hall\"") {
            continue;
        }
        let way: serde_json::Value = serde_json::from_str(&line).unwrap();
        if way["tags"]["building"] != "university" {
            continue;
        }
        let ring: Vec<[f64; 2]> = serde_json::from_value(way["points"].clone()).unwrap();
        for z in -62..=47 {
            raster(std::slice::from_ref(&ring), z, &mut cuts);
            for pair in cuts.chunks_exact(2) {
                for x in pair[0]..pair[1] {
                    plan.insert((x, z), level(x, z));
                }
            }
        }
        break;
    }
    if plan.is_empty() {
        return;
    }
    let height = |x, z| plan.get(&(x, z)).copied().unwrap_or(64);
    for (&(x, z), &top) in &plan {
        let edge = DIR
            .iter()
            .map(|&(a, b)| height(x + a, z + b))
            .min()
            .unwrap();
        let lamp = x % 6 == 0 && z % 6 == 0;
        let core = top == 93;
        for y in 62..=108 {
            let block = if y > top {
                "air"
            } else if y < 65 {
                "stone_bricks"
            } else if y == 65 {
                "smooth_stone"
            } else if y == top {
                if edge < top {
                    SILL
                } else if lamp && top >= 71 {
                    LAMP
                } else if top <= 71 {
                    "smooth_stone"
                } else {
                    "gray_concrete"
                }
            } else if top <= 68 {
                CAST
            } else if edge < y {
                if core || (top == 75 && y > 69) {
                    if y == top - 1 || y == 70 { CAST } else { BRICK }
                } else if y == 70 || y >= 71 && y % 4 == 3 || y == top - 1 {
                    CAST
                } else if y >= 72 && y % 4 == 0 {
                    SILL
                } else if (x + z).rem_euclid(6) == 0 {
                    BRICK
                } else {
                    "gray_stained_glass"
                }
            } else if y == 71 || (y >= 75 && y % 4 == 3) {
                if lamp { LAMP } else { "smooth_stone" }
            } else {
                "air"
            };
            w.set(x, y, z, block)
        }
    }

    // Deep horizontal brows with shadowed glazing one metre back.
    for (&(x, z), &top) in &plan {
        if !matches!(top, 88 | 92) {
            continue;
        }
        for (dx, dz) in DIR {
            let low = height(x + dx, z + dz);
            if low >= top || height(x - dx, z - dz) < top {
                continue;
            }
            let bay = if dx == 0 { x } else { z };
            for y in low.max(71) + 1..top - 1 {
                if matches!(y % 4, 1 | 2) && bay.rem_euclid(6) != 0 {
                    w.set(x, y, z, "air");
                    w.set(
                        x - dx,
                        y,
                        z - dz,
                        if bay % 3 == 0 {
                            "smooth_stone"
                        } else {
                            "gray_stained_glass"
                        },
                    );
                }
            }
        }
    }

    // Upper pedestrian concourse from University to both east stairs.
    // The west tunnel is down at sidewalk level under the first wing.
    for (&(x, z), &top) in &plan {
        let west = (-569..=-566).contains(&x) && (-46..=-24).contains(&z)
            || (-570..=-566).contains(&x) && (-26..=-24).contains(&z)
            || (-567..=-553).contains(&x) && (-41..=-39).contains(&z);
        let walk = if west {
            65
        } else if (-522..=-520).contains(&x) && (-56..=-54).contains(&z) {
            65 + (x + 522)
        } else if (-522..=-519).contains(&x) && (-58..=-42).contains(&z) {
            67 + ((z + 54) / 2).clamp(0, 4)
        } else if (-493..=-490).contains(&x) && (-25..=-18).contains(&z) {
            68 + ((-18 - z) / 2).min(3)
        } else if (-494..=-491).contains(&x) && (-7..=1).contains(&z) {
            68 + ((z + 7) / 2).min(3)
        } else if x >= -489 && ((-23..=-20).contains(&z) || (-3..=-1).contains(&z)) {
            65 + (-485 - x).clamp(0, 3)
        } else if (-505..=-493).contains(&x) && ((-26..=-24).contains(&z) || (-2..=1).contains(&z))
            || (-508..=-505).contains(&x) && (-42..=0).contains(&z)
            || (-546..=-505).contains(&x) && (-43..=-40).contains(&z)
        {
            71
        } else if (-504..=-503).contains(&x) && (-57..=-55).contains(&z) {
            65 + (-502 - x)
        } else if top == 67 {
            65 + ((z + 61) / 2).clamp(0, 2)
        } else {
            continue;
        };
        for y in 65..=walk {
            w.set(x, y, z, if y == walk { "smooth_stone" } else { CAST })
        }
        for y in walk + 1..=if west { 69 } else { top.max(walk + 3) } {
            w.set(x, y, z, "air")
        }
        if west && (x + z) % 5 == 0 && top >= 71 {
            w.set(x, 70, z, LAMP)
        }
    }

    // Glazed screen separates the west arcade from the lobby.
    for z in -37..=-24 {
        for y in 66..=70 {
            w.set(
                -565,
                y,
                z,
                if z % 4 == 0 || y == 70 {
                    CAST
                } else {
                    "gray_stained_glass"
                },
            )
        }
    }

    // Double doors through the glazing, including the recessed upper
    // lobby. Clear the reveals on both sides of each threshold.
    for (x, z, y, dx, dz, face) in [
        (-569, -13, 65, 1, 0, "east"),
        (-565, -27, 65, 1, 0, "east"),
        (-540, -35, 71, 0, 1, "south"),
        (-509, -17, 71, -1, 0, "west"),
        (-489, -54, 65, 0, 1, "south"),
        (-574, 20, 65, 1, 0, "east"),
        (-549, 45, 65, 0, -1, "north"),
    ] {
        for (i, hinge) in [(0, "left"), (1, "right")] {
            for d in -4..=3 {
                let (a, b) = (x + dx * d - dz * i, z + dz * d + dx * i);
                if !plan.contains_key(&(a, b)) {
                    continue;
                }
                w.set(a, y, b, "smooth_stone");
                for h in 1..=3 {
                    w.set(a, y + h, b, "air")
                }
                if d == 0 {
                    for (h, half) in [(1, "lower"), (2, "upper")] {
                        w.set(
                            a,
                            y + h,
                            b,
                            &format!("dark_oak_door[facing={face},hinge={hinge},half={half}]"),
                        )
                    }
                    w.set(a, y + 3, b, LAMP)
                }
            }
        }
    }
    // Continuous stair from the ground lobby through the teaching floors.
    for (base, rise) in [(65, 6), (71, 4), (75, 4), (79, 4), (83, 4)] {
        for x in -541..=-539 {
            for i in 1..=rise {
                let z = -30 + i;
                for y in base + i..=base + i + 3 {
                    w.set(
                        x,
                        y,
                        z,
                        if y == base + i {
                            "polished_andesite_stairs[facing=south]"
                        } else {
                            "air"
                        },
                    )
                }
            }
        }
    }
    // Three south-facing microwave dishes on the inner roof, with
    // short masts and a service grille behind each mount.
    for x in [-543, -537, -531] {
        w.set(x, 93, -4, "polished_deepslate");
        w.set(x, 94, -4, "iron_bars");
        for a in -1..=1 {
            w.set(x + a, 93, -5, "iron_trapdoor[half=top]");
            w.set(x + a, 95, -4, "smooth_quartz");
            w.set(x + a, 94, -3, "smooth_quartz_slab[type=top]");
        }
        w.set(x, 96, -4, "smooth_quartz_slab");
    }
    east_lobby(w);
    theatre(w);
}

// Interpret the Mitchell's modified thrust in the south volume. Leave
// a circulation aisle behind the banks and open ends at the stage wings.
fn theatre(w: &mut World) {
    for x in -569..=-536 {
        for z in 15..=40 {
            let r = (x + 553i32).abs();
            let stage = z <= 21 || (r <= 6 && z <= 27);
            let seat = (z >= 30 && z % 2 == 0 && r < 14 && r != 7 && r != 0)
                || (22..=28).contains(&z) && (9..=13).contains(&r) && r % 2 == 1;
            for y in 66..=74 {
                // Keep the lamps flush with the visible face of the two-block ceiling.
                let b = if y == 73 && z % 4 == 0 && r % 4 == 0 {
                    LAMP
                } else if y >= 73 || x == -569 || x == -536 || z == 15 && r < 14 {
                    "black_concrete"
                } else if z == 17 && r >= 9 {
                    "red_wool"
                } else if stage && y == 66 {
                    "spruce_planks"
                } else if seat && y == 66 {
                    if z >= 30 {
                        "dark_oak_stairs[facing=south]"
                    } else if x < -553 {
                        "dark_oak_stairs[facing=west]"
                    } else {
                        "dark_oak_stairs[facing=east]"
                    }
                } else {
                    "air"
                };
                w.set(x, y, z, b)
            }
        }
    }
}

// Mall entrance in the low wing. Run the canopy around the chamfer,
// leaving the south side clear for the two flights to the concourse.
fn east_lobby(w: &mut World) {
    for z in -52..=-27 {
        let wall = if z <= -38 { -475 } else { -476 };
        w.set(wall + 1, 70, z, "polished_deepslate_slab[type=top]");
        if matches!(z, -49 | -43) {
            for y in 66..=69 {
                w.set(wall, y, z, BRICK);
            }
            w.set(wall + 1, 69, z, "lantern[hanging=true]");
        }
    }
    for z in -37..=-27 {
        for x in -475..=-474 {
            w.set(
                x,
                69,
                z,
                if x == -475 && matches!(z, -35 | -29) {
                    LAMP
                } else {
                    "polished_deepslate"
                },
            );
        }
        w.set(-474, 70, z, "smooth_stone_slab");
    }
    w.inscription(
        [-472.97, 69.15, -31.5],
        [-90., 0.],
        [2.95, 2.9],
        "VILAS HALL",
        "#FFEDCF",
        false,
    );
    for z in -33..=-30 {
        for y in 66..=68 {
            w.set(
                -476,
                y,
                z,
                if z == -33 || z == -30 {
                    "polished_deepslate"
                } else if y == 68 {
                    LAMP
                } else {
                    "air"
                },
            );
        }
    }
    for (z, hinge) in [(-32, "right"), (-31, "left")] {
        for (y, half) in [(66, "lower"), (67, "upper")] {
            w.set(
                -476,
                y,
                z,
                &format!("dark_oak_door[facing=west,hinge={hinge},half={half},open=true]"),
            );
        }
        for x in -480..=-477 {
            w.set(x, 66, z, "red_carpet");
        }
    }
    // Period cameras on pedestals in the corner window.
    for x in [-480, -477] {
        w.set(x, 66, -28, SILL);
        w.set(x, 67, -28, "nether_brick_fence");
        w.set(x, 68, -28, "black_concrete");
        w.set(
            x,
            68,
            -27,
            "polished_blackstone_button[face=wall,facing=south]",
        );
        w.set(x, 69, -28, "polished_blackstone_slab");
        w.set(x, 70, -28, LAMP);
    }

    // Light the bookcases and provide
    // reading seats opposite the windows, away from the central aisle.
    for z in [-47, -41, -35] {
        for a in -1..=1 {
            w.set(-484, 66, z + a, "stripped_spruce_wood");
            w.set(-484, 67, z + a, "bookshelf");
            w.set(-484, 68, z + a, "smooth_stone_slab");
            w.set(-478, 66, z + a, "spruce_stairs[facing=east]");
        }
        w.set(-484, 70, z, LAMP);
        w.set(-484, 69, z, "lantern[hanging=true]");
        w.set(-478, 66, z + 2, "polished_andesite");
        w.set(-478, 67, z + 2, "potted_fern");
    }
    for z in -33..=-29 {
        w.set(-487, 66, z, "stripped_dark_oak_wood");
        w.set(
            -487,
            67,
            z,
            if z == -31 { "flower_pot" } else { "red_carpet" },
        );
        w.set(-487, 70, z, LAMP);
    }

    // Give the exposed stair cheek a cap and turn the metre jumps into
    // paired half steps, all the way to the elevated walk.
    for z in [-23, -22, -21, -20, -3, -2, -1] {
        for x in -488..=-486 {
            w.set(
                x,
                65 + (-485 - x),
                z,
                "polished_andesite_stairs[facing=west]",
            );
        }
    }
    for (z, y) in [(-20, 69), (-22, 70), (-24, 71)] {
        for x in -493..=-490 {
            w.set(x, y, z, "polished_andesite_stairs[facing=north]");
        }
    }
    for (z, y) in [(-5, 69), (-3, 70), (-1, 71)] {
        for x in -494..=-491 {
            w.set(x, y, z, "polished_andesite_stairs[facing=south]");
        }
    }
    for z in -18..=-6 {
        w.set(-484, 68, z, SILL);
        if z % 5 == 0 {
            w.set(-484, 69, z, BRICK);
            w.set(-484, 70, z, "lantern");
        } else {
            w.set(-484, 69, z, "polished_andesite_slab");
        }
    }
}
