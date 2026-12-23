//! University Avenue and Bascom Mall. Roof breaks follow the Dane 2024
//! orthophoto. Facade references: UW News, "Curtain rises on new music
//! center", Explore UW's Hamel gallery, and UW's Music Hall fall view.
use crate::{World, buildings::raster};
use std::{
    collections::BTreeSet,
    io::{BufRead, BufReader},
};

type Plan = BTreeSet<(i32, i32)>;
const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const FRAME: &str = "polished_deepslate";
const LAMP: &str = "ochre_froglight";
const WOOD: &str = "stripped_spruce_wood";
const STONE: &str = "smooth_stone";

pub fn detail(w: &mut World) {
    let mut cuts = Vec::new();
    for line in BufReader::new(std::fs::File::open("data/ways.jsonl").unwrap()).lines() {
        let line = line.unwrap();
        if !line.contains("\"Hamel Music Center\"") && !line.contains("\"Music Hall\"") {
            continue;
        }
        let way: serde_json::Value = serde_json::from_str(&line).unwrap();
        if way["tags"]["building"] != "university" {
            continue;
        }
        let hamel = way["tags"]["name"] == "Hamel Music Center";
        let rings = [serde_json::from_value::<Vec<[f64; 2]>>(way["points"].clone()).unwrap()];
        let mut plan = Plan::new();
        for z in -242..=-83 {
            raster(&rings, z, &mut cuts);
            for pair in cuts.chunks_exact(2) {
                plan.extend((pair[0]..pair[1]).map(|x| (x, z)));
            }
        }
        let floor = if hamel { 65 } else { 72 };
        for &(x, z) in &plan {
            for y in floor + 1..=100 {
                w.set(x, y, z, "air")
            }
            for y in floor - 2..floor {
                w.set(x, y, z, "stone_bricks")
            }
            for (a, b) in SIDES {
                if plan.contains(&(x + a, z + b)) {
                    continue;
                }
                for y in floor + 3..=98 {
                    if matches!(
                        w.get(x + a, y, z + b),
                        "smooth_stone_slab" | "polished_deepslate_slab"
                    ) {
                        w.set(x + a, y, z + b, "air");
                    }
                }
            }
        }
        if hamel {
            center(w, &plan)
        } else {
            hall(w, &plan)
        }
    }
}

fn height(x: i32, z: i32) -> i32 {
    // Main hall, flanking service penthouses, east recital room and lobby.
    if (-383..=-364).contains(&x) && z <= -105 {
        84
    } else if (-391..=-356).contains(&x) && (-141..=-121).contains(&z) {
        82
    } else if x >= -363 && z >= -112 {
        79
    } else if x <= -389 && z >= -112 {
        76
    } else {
        75
    }
}

fn center(w: &mut World, p: &Plan) {
    for &(x, z) in p {
        let top = height(x, z);
        let low = SIDES
            .iter()
            .map(|&(a, b)| {
                if p.contains(&(x + a, z + b)) {
                    height(x + a, z + b)
                } else {
                    65
                }
            })
            .min()
            .unwrap();
        let front = !p.contains(&(x, z + 1));
        let bay = if front || !p.contains(&(x, z - 1)) {
            x + 400
        } else {
            z + 148
        };
        let lobby = (-389..=-363).contains(&x) && z >= -87;
        let fold = z >= -112 && !lobby && (front || x <= -402 || x >= -346);
        let light = x % 6 == 0 && z % 6 == 0;
        w.set(
            x,
            65,
            z,
            if light {
                LAMP
            } else if z >= -103 {
                STONE
            } else {
                "oak_planks"
            },
        );
        for y in low + 1..top {
            let panel = if x == -377 && z == -85 && y <= 68 {
                FRAME
            } else if lobby {
                if bay % 4 == 0 || y == 69 || y == 73 {
                    FRAME
                } else {
                    "light_blue_stained_glass"
                }
            } else if fold {
                // Vertical pleats lean across the precast joints. Vary the
                // projection as well as the tone of the two facets.
                let phase = (bay + (y - 66) / 6).rem_euclid(4);
                if y == top - 1 && phase != 0 {
                    "gray_stained_glass"
                } else if phase == 0 {
                    "smooth_quartz"
                } else if phase == 1 {
                    "light_gray_concrete"
                } else if phase == 2 {
                    "polished_andesite"
                } else {
                    STONE
                }
            } else if y >= 81 && top == 82 {
                "polished_basalt"
            } else if y % 5 == 0 || bay % 8 == 0 {
                "polished_andesite"
            } else if y < 74 && bay % 8 < 3 {
                "gray_stained_glass"
            } else {
                "light_gray_concrete"
            };
            w.set(x, y, z, panel);
            if fold && (bay + (y - 66) / 6).rem_euclid(4) == 0 && y < top - 1 {
                let (a, b) = if front {
                    (0, 1)
                } else if x <= -402 {
                    (-1, 0)
                } else {
                    (1, 0)
                };
                if w.get(x + a, y, z + b) == "air" {
                    w.set(x + a, y, z + b, STONE)
                }
            }
        }
        w.set(
            x,
            top,
            z,
            if low < top {
                FRAME
            } else if x % 9 == 0 {
                "polished_andesite"
            } else {
                "gray_concrete"
            },
        );
        if low == top {
            w.set(
                x,
                top - 1,
                z,
                if light || (z >= -103 && x % 5 == 0) {
                    LAMP
                } else {
                    "birch_planks"
                },
            );
        }
    }
    // Entry canopy spans the two banks of doors beside the existing sign.
    for x in -384..=-368 {
        for z in -85..=-82 {
            w.set(
                x,
                69,
                z,
                if z == -82 {
                    FRAME
                } else if x % 4 == 0 {
                    LAMP
                } else {
                    "gray_stained_glass"
                },
            );
        }
        if matches!(x,-384..=-382 | -373..=-371) {
            for z in -86..=-84 {
                for y in 66..=68 {
                    w.set(x, y, z, "air")
                }
            }
        }
    }
    w.inscription(
        [-375.5, 69.12, -80.96],
        [0., 0.],
        [3.2, 3.2],
        "HAMEL MUSIC CENTER",
        "#F4D7A1",
        true,
    );
    // Warm timber room behind the glazed foyer. Side aisles continue
    // behind the last row, connecting both pairs of acoustic doors.
    for x in -387..=-360 {
        for z in -141..=-102 {
            let side = x == -387 || x == -360;
            let back = z == -102;
            if side || back || z == -141 {
                for y in 66..height(x, z) {
                    if back && matches!(x,-384..=-382 | -365..=-363) && y <= 68 {
                        continue;
                    }
                    let u = if side { z } else { x };
                    w.set(
                        x,
                        y,
                        z,
                        if u % 5 == 0 && matches!(y, 68 | 73) {
                            LAMP
                        } else if y % 5 == 0 {
                            "dark_oak_planks"
                        } else if u % 4 == 0 {
                            "stripped_birch_wood"
                        } else {
                            WOOD
                        },
                    );
                }
            } else if z <= -129 {
                w.set(x, 66, z, "birch_planks");
                if z == -129 && x % 4 == 0 {
                    w.set(x, 66, z, LAMP)
                }
            } else if (-126..=-106).contains(&z)
                && z % 2 == 0
                && z != -116
                && matches!(x,-381..=-376 | -371..=-366)
            {
                w.set(x, 66, z, "dark_oak_stairs[facing=south]");
            }
        }
    }
    piano(w, -374, 67, -135);
    // Recital room inside the east pleated box. Leave a passage between
    // the two rooms and a pair of openings onto the south lobby.
    for x in -359..=-347 {
        for z in -111..=-89 {
            if x == -359 || z == -111 || z == -89 {
                for y in 66..79 {
                    if x == -359 && matches!(z, -99 | -98 | -93 | -92) && y < 69 {
                        continue;
                    }
                    let bay = if x == -359 { z } else { x };
                    w.set(
                        x,
                        y,
                        z,
                        if y == 69 && bay % 4 == 0 {
                            LAMP
                        } else if bay % 3 == 0 {
                            "oak_planks"
                        } else {
                            WOOD
                        },
                    );
                }
            } else if z <= -106 {
                w.set(x, 66, z, "birch_planks");
            } else if (-104..=-92).contains(&z)
                && z % 2 == 0
                && (-356..=-349).contains(&x)
                && x != -353
            {
                w.set(x, 66, z, "dark_oak_stairs[facing=south]");
            }
        }
    }
    piano(w, -354, 67, -108);
    // Low ticket counter and benches, clear of both door banks.
    for x in -379..=-375 {
        w.set(x, 66, -96, WOOD);
        w.set(x, 67, -96, "smooth_quartz_slab");
    }
    for x in [-388, -367] {
        for z in -96..=-91 {
            w.set(x, 66, z, "spruce_slab");
        }
    }
    // Suspended acoustic clouds and their rods.
    for z in (-137..=-109).step_by(7) {
        for x in -381..=-366 {
            w.set(
                x,
                76,
                z,
                if x % 5 == 0 {
                    LAMP
                } else {
                    "birch_slab[type=top]"
                },
            );
            if matches!(x, -380 | -367) {
                for y in 77..83 {
                    w.set(x, y, z, "iron_bars")
                }
            }
        }
    }
    for x in [-397, -393, -354, -350] {
        for z in (-138..=-118).step_by(6) {
            for d in 0..3 {
                w.set(x, 76, z + d, "polished_andesite");
                w.set(x, 77, z + d, "iron_trapdoor[half=top]")
            }
        }
    }
}

fn piano(w: &mut World, x: i32, y: i32, z: i32) {
    for i in 0..3 {
        w.set(x + i, y, z, "black_concrete");
        w.set(x + i, y, z + 1, "quartz_slab[type=top]");
        if i < 2 {
            w.set(x + i, y, z - 1, "black_concrete")
        }
    }
    w.set(x + 1, y, z + 2, "dark_oak_slab");
}

// Cross gables above the east auditorium and the smaller west wing.
fn ridge(x: i32, z: i32) -> i32 {
    let east = 89 - (z + 229).abs();
    let west = 88 - (x + 662).abs();
    let cross = 90 - (x + 638).abs();
    if x < -648 {
        west.max(east - 4).max(81)
    } else {
        east.max(cross).max(81)
    }
}

fn hall(w: &mut World, p: &Plan) {
    for &(x, z) in p {
        let top = ridge(x, z);
        let edge = SIDES.iter().any(|&(a, b)| !p.contains(&(x + a, z + b)));
        let bay = if !p.contains(&(x, z - 1)) || !p.contains(&(x, z + 1)) {
            x + 672
        } else {
            z + 244
        };
        w.set(
            x,
            72,
            z,
            if x % 5 == 0 && z % 5 == 0 {
                LAMP
            } else {
                "spruce_planks"
            },
        );
        if edge {
            for y in 73..top {
                let arch = bay % 5;
                let b = if z == -239 && x == -659 {
                    "cut_sandstone"
                } else if matches!(arch, 1..=3) && (y == 79 && arch != 2 || y == 80 && arch == 2) {
                    "terracotta"
                } else if (matches!(arch, 1 | 3) && (74..=78).contains(&y))
                    || (top >= 86 && matches!(arch, 1 | 3) && (82..=84).contains(&y))
                {
                    "gray_stained_glass"
                } else if matches!(y, 73 | 81 | 85) {
                    "granite"
                } else if arch == 0 || y % 3 == 0 {
                    "cut_sandstone"
                } else {
                    "sandstone"
                };
                w.set(x, y, z, b);
            }
        }
        // Return the slate down the step between the two halls. The
        // high ridge can be four metres above its adjoining roof.
        let low = SIDES
            .iter()
            .map(|&(a, b)| ridge(x + a, z + b))
            .min()
            .unwrap();
        if !edge && low < top - 1 {
            // Overlap the lower ridge by one course at the valley.
            for y in low..top - 1 {
                w.set(x, y, z, "deepslate_tiles");
            }
        }
        // Close the stepped roof from below, with pale stone bargeboards.
        w.set(
            x,
            top - 1,
            z,
            if edge {
                "smooth_sandstone"
            } else if low < top - 1 {
                "deepslate_tiles"
            } else if x % 5 == 0 && z % 5 == 0 {
                LAMP
            } else {
                WOOD
            },
        );
        w.set(
            x,
            top,
            z,
            if edge {
                "polished_andesite"
            } else {
                "deepslate_tiles"
            },
        );
    }
    for x in -640..=-636 {
        for y in 73..=76 {
            w.set(
                x,
                y,
                -241,
                if x == -640 || x == -636 || y == 76 {
                    "dark_oak_planks"
                } else {
                    "air"
                },
            );
        }
    }
    for x in -666..=-631 {
        for z in -235..=-223 {
            if x <= -659 {
                w.set(x, 73, z, "oak_planks");
            } else if x >= -655 && x % 2 == 0 && x != -638 && (z + 229_i32).abs() > 1 {
                w.set(x, 73, z, "spruce_stairs[facing=east]");
            }
        }
    }
    piano(w, -664, 74, -230);
    // Clock and paired belfry louvers on all four faces. The shaft
    // projects above the northeast corner, inside the surveyed footprint.
    for x in -630..=-624 {
        for z in -241..=-235 {
            let dx: i32 = x + 627;
            let dz: i32 = z + 238;
            let r = dx.abs().max(dz.abs());
            let u = if dx.abs() == 3 { dz } else { dx };
            for y in 73..=94 {
                let b = if y == 94 || y == 88 || y == 82 {
                    "granite"
                } else if r < 3 {
                    "sandstone"
                } else if (y - 91_i32).abs() + u.abs() <= 3 && u.abs() <= 2 && y >= 89 {
                    if u == 0 && y >= 91 || y == 91 && u >= 0 {
                        "black_concrete"
                    } else {
                        "pearlescent_froglight"
                    }
                } else if u.abs() == 1 && (84..=87).contains(&y) {
                    "dark_oak_planks"
                } else if u.abs() == 3 || y % 3 == 0 {
                    "cut_sandstone"
                } else {
                    "sandstone"
                };
                w.set(x, y, z, b);
            }
            for y in 95..=101 - r * 2 {
                w.set(x, y, z, "deepslate_tiles")
            }
        }
    }
    w.set(-627, 102, -238, "iron_bars");
}
