//! Station 1, 316 W Dayton. The city's photograph shows five dark doors,
//! a continuous fascia, yellow bollards and a brick entrance at the right.
//! https://www.cityofmadison.com/fire/stations/station-one
//! The bay assignments and interior are an interpretation. The original
//! footprint, upper block, western corner and stair core stay in place.
use crate::{World, ix};

const LIGHT: &str = "ochre_froglight";
const RED: &str = "red_concrete";
const WHITE: &str = "smooth_quartz";
const TYRE: &str = "black_concrete";
const FRAME: &str = "polished_blackstone";
const WINDOW: &str = "gray_stained_glass";
const AIR: &str = "air";
const YELLOW: &str = "yellow_concrete";

// Half diagonals. U follows the street towards Ovation, D runs into the
// house. Painting whole columns gives a continuous wall at the corners.
fn cell(u: i32, d: i32) -> (i32, i32) {
    debug_assert_eq!((u + d).rem_euclid(2), 0);
    (260 + (u - d) / 2, -80 - (u + d) / 2)
}

// The many crossings in the driveway left the curb staggered through
// the middle of the bays. Set a single lip along the edge of the apron.
// grade::finish supplies the half steps where it meets the street.
fn apron(w: &mut World) {
    for u in 3..=48 {
        for d in -15..=-1 {
            if (u + d) % 2 != 0 {
                continue;
            }
            let (x, z) = cell(u, d);
            let y = w.ground(x, z);
            if !(63..=64).contains(&y)
                || !matches!(
                    w.get(x, y, z),
                    "gray_terracotta" | "gray_concrete" | "light_gray_concrete" | "smooth_stone"
                )
                || w.get(x, y + 1, z) != AIR
            {
                continue;
            }
            let pavement = d >= -8;
            let level = if pavement {
                64
            } else if u < 42 {
                63
            } else {
                y
            };
            let material = if !pavement {
                "gray_concrete"
            } else if d == -8 || d == -7 {
                "polished_andesite"
            } else if d >= -5 && u < 42 {
                "light_gray_concrete"
            } else {
                "smooth_stone"
            };
            if y != level {
                w.set(x, y, z, if y < level { "dirt" } else { AIR });
                w.ground[ix(x, z)] = level as u8;
            }
            w.set(x, level, z, material);
        }
    }
}

fn apparatus(w: &mut World, bay: i32, front: i32, length: i32) {
    let medic = bay == 6;
    let ladder = bay == 22;
    for d in front..=front + length {
        let k = d - front;
        for side in -2_i32..=2 {
            let u = bay + side;
            if (d + u) % 2 != 0 {
                continue;
            }
            let (x, z) = cell(u, d);
            let edge = side.abs() == 2;
            let mut put = |h, b| w.set(x, 64 + h, z, b);
            if k == 0 {
                put(1, "smooth_stone_slab[type=top]");
                put(2, if edge { LIGHT } else { "chiseled_tuff_bricks" });
                put(
                    3,
                    if edge {
                        "black_stained_glass"
                    } else {
                        "light_gray_stained_glass"
                    },
                );
                let brow = match (ladder, edge) {
                    (true, true) => "orange_stained_glass",
                    (true, false) => RED,
                    (false, true) => "redstone_block",
                    (false, false) => WHITE,
                };
                put(4, brow);
                if !edge {
                    w.set(x + 1, 66, z, "iron_bars[west=true,north=true]");
                    w.set(x, 66, z + 1, "iron_bars[west=true,north=true]");
                }
                continue;
            }
            let wheel = edge && (k == 2 || k == length - 2 || (ladder && k == length - 4));
            put(
                1,
                if wheel {
                    TYRE
                } else if edge {
                    "smooth_stone_slab[type=top]"
                } else {
                    FRAME
                },
            );
            if k < 5 {
                put(
                    2,
                    if k == 2 && side == 0 {
                        "polished_andesite"
                    } else {
                        RED
                    },
                );
                put(
                    3,
                    if k == 1 || edge && k == 2 {
                        WINDOW
                    } else if medic {
                        WHITE
                    } else {
                        RED
                    },
                );
                put(4, if k == 1 { "red_stained_glass" } else { WHITE });
            } else if medic {
                put(2, WHITE);
                put(3, if k == length { WINDOW } else { RED });
                put(4, WHITE);
            } else {
                put(
                    2,
                    if edge && k > 5 && k < length - 1 {
                        "waxed_exposed_cut_copper"
                    } else {
                        RED
                    },
                );
                put(
                    3,
                    if edge {
                        RED
                    } else if k % 4 == 1 && !ladder {
                        "yellow_terracotta"
                    } else {
                        "smooth_stone"
                    },
                );
            }
        }
    }
    if ladder {
        // Two continuous light rails with recessed dark gaps between rungs.
        for d in front - 2..=front + length {
            for side in -2_i32..=2 {
                if (d + side) % 2 != 0 {
                    continue;
                }
                let (x, z) = cell(bay + side, d);
                if side.abs() == 2 {
                    continue;
                }
                if side == 0 && d % 4 == 0 {
                    continue;
                }
                w.set(
                    x,
                    if d < front + 5 { 69 } else { 68 },
                    z,
                    if side == 0 {
                        "polished_andesite_slab"
                    } else {
                        "smooth_quartz_slab"
                    },
                );
                if d == front + 5 {
                    w.set(x, 69, z, "smooth_quartz_slab");
                }
            }
        }
    }
}

// Two reels over the worktop and a deep wash tub at the end of the
// clear bay. Pack out the diagonal wall so both drums face the aisle.
fn hose_bench(w: &mut World) {
    for x in 262..=265 {
        for z in 155 - x..=-107 {
            for y in 65..=67 {
                w.set(x, y, z, if y == 65 { FRAME } else { "smooth_stone" });
            }
        }
        w.set(x, 68, -107, if x == 264 { LIGHT } else { RED });
        w.set(x, 65, -106, "smooth_stone_slab[type=top]");
    }
    for (x, color) in [(262, "yellow"), (263, "orange")] {
        w.banner(
            x,
            67,
            -106,
            "south",
            "black",
            &[
                ("flow", color),
                ("border", "gray"),
                ("stripe_bottom", "red"),
            ],
        );
    }
    w.sign(
        264,
        67,
        -106,
        "south",
        ["", "HOSE RACK", "Rinse & roll", ""],
        "dark_oak",
        "white",
    );
    w.set(265, 65, -106, "water_cauldron[level=3]");
    w.set(265, 66, -106, "tripwire_hook[facing=south]");
}

// Orange rescue boat with a high stern and an enclosed fan, on a trailer.
fn boat(w: &mut World) {
    for d in 2..=10 {
        for side in -2_i32..=2 {
            if (d + side) % 2 != 0 || (d == 2 && side != 0) {
                continue;
            }
            let (x, z) = cell(38 + side, d);
            let outside = side.abs() == 2;
            if d == 6 && outside {
                w.set(x, 65, z, TYRE);
            } else if !outside {
                w.set(x, 65, z, "smooth_stone_slab[type=top]");
            }
            w.set(
                x,
                66,
                z,
                if outside || d <= 3 || d == 10 {
                    "orange_concrete"
                } else {
                    "dark_prismarine_slab"
                },
            );
            if d == 6 && !outside {
                w.set(x, 67, z, "dark_oak_stairs[facing=north]");
            }
            if d == 8 {
                w.set(x, 67, z, if outside { "andesite_wall" } else { FRAME });
                w.set(
                    x,
                    68,
                    z,
                    if outside {
                        "andesite_wall"
                    } else {
                        "chiseled_tuff"
                    },
                );
            }
            if (7..=9).contains(&d) && side.abs() < 2 {
                w.set(x, 69, z, "smooth_stone_slab");
            }
        }
    }
}

pub(super) fn detail(w: &mut World) {
    apron(w);
    for u in 2..=52 {
        for d in 0..=26 {
            if (u + d) % 2 != 0 {
                continue;
            }
            let (x, z) = cell(u, d);
            if u > 41 && d > 7 || u > 36 && d >= 12 {
                continue;
            }
            // The centre pier repeats every eight half diagonals. On the
            // return one more cell meets it to stop diagonal gaps.
            let pier = matches!(u % 8, 2 | 3) && u <= 43;
            let near = d < 2;
            let closed = u <= 10 || (34..=41).contains(&u);
            let stripe = matches!(u, 10 | 18 | 26 | 34) && d % 6 != 0;
            w.set(
                x,
                64,
                z,
                if stripe {
                    "yellow_terracotta"
                } else if d == 0 {
                    "polished_andesite"
                } else {
                    "smooth_stone"
                },
            );
            let ceiling = if u >= 42 { 5 } else { 6 };
            for h in 1..ceiling {
                let block = if near && u >= 42 {
                    match (u, h) {
                        (46..=49, 1..=3) => WINDOW,
                        (46..=49, 4) => "green_terracotta",
                        _ => "bricks",
                    }
                } else if near && (pier || h == 5) {
                    if h == 1 && pier { YELLOW } else { FRAME }
                } else if near && closed {
                    if h == 1 || h == 4 {
                        "polished_deepslate"
                    } else {
                        "light_gray_stained_glass"
                    }
                } else if u <= 2 || d == 26 || (u == 36 && d >= 12) || (u >= 37 && d == 11) {
                    if h == 1 {
                        FRAME
                    } else if h == 4 {
                        RED
                    } else {
                        "polished_diorite"
                    }
                } else {
                    AIR
                };
                w.set(x, 64 + h, z, block);
            }
            if u < 42 && d >= 2 {
                let lamp = matches!(u, 6 | 14 | 22 | 30 | 38) && d % 8 <= 2;
                w.set(
                    x,
                    70,
                    z,
                    if lamp {
                        LIGHT
                    } else if d % 8 == 0 {
                        FRAME
                    } else {
                        "smooth_stone"
                    },
                );
            }
            // Bronze parapet and clerestory trim on the setback above
            // the lower garage roof. Keep the measured outline.
            if (8..=14).contains(&d) && u >= 4 {
                for y in 73..=76 {
                    let trim = match w.get(x, y, z) {
                        "white_concrete" | "bricks" => "gray_terracotta",
                        "smooth_quartz_slab" => "polished_blackstone_slab",
                        _ => continue,
                    };
                    w.set(x, y, z, trim);
                }
            }
            if d <= 3 {
                for y in 69..=70 {
                    w.set(
                        x,
                        y,
                        z,
                        if y == 69 && d >= 2 && u % 4 <= 1 {
                            LIGHT
                        } else {
                            TYRE
                        },
                    );
                }
                for y in 71..=72 {
                    w.set(
                        x,
                        y,
                        z,
                        if y == 71 && u < 42 {
                            "polished_blackstone_slab"
                        } else {
                            AIR
                        },
                    );
                }
            }
        }
    }
    for u in [2, 10, 18, 26, 34, 42] {
        let (x, z) = cell(u, -2);
        w.set(x, 65, z, YELLOW);
        w.set(x, 66, z, "yellow_concrete_slab");
    }
    // Small station lettering on the diagonal fascia. All of the
    // apparatus, down to the ladders and running boards, use blocks.
    w.inscription(
        [271.08, 69.53, -88.92],
        [-45., 0.],
        [2.65, 2.3],
        "MADISON  FIRE  DEPARTMENT",
        "#f7f4d9",
        false,
    );
    w.inscription(
        [285.08, 69.28, -102.92],
        [-45., 0.],
        [2.3, 2.4],
        "STATION  1",
        "#f7f4d9",
        false,
    );
    for d in 0..=1 {
        for u in 47..=49 {
            if (u + d) % 2 == 0 {
                let (x, z) = cell(u, d);
                for h in 65..=67 {
                    w.set(x, h, z, AIR);
                }
                w.set(x, 68, z, LIGHT);
            }
        }
    }
    apparatus(w, 6, 6, 12);
    // Pull the engine partway out onto the apron. Its front axle clears
    // the piers while the bumper stays behind the sidewalk.
    apparatus(w, 14, -4, 14);
    apparatus(w, 22, 4, 18);
    boat(w);
    hose_bench(w);
    // A walk between the open bays leads to the turnout gear. Coats
    // hang from a continuous rear bulkhead, with boots in the cubbies.
    for (i, x) in (250..=255).enumerate() {
        let z = 154 - x;
        w.set(x, 65, z, "barrel[facing=south]");
        w.set(x, 66, z, FRAME);
        w.set(x, 67, z, if i % 2 == 0 { LIGHT } else { FRAME });
        w.set(x, 65, z + 1, "spruce_slab");
        w.banner(
            x,
            67,
            z + 1,
            "south",
            "black",
            &[
                ("stripe_bottom", "yellow"),
                ("stripe_middle", "yellow"),
                ("stripe_center", "gray"),
            ],
        );
    }
}
