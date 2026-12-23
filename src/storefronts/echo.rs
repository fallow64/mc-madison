//! Echo Tap, Bedford and Main. The corner photo and the owners' description
//! inform the cream parapet, red trim, tiled floor, boxcar wood and patio.
//! https://www.echotapmadison.com/   https://www.echotapmadison.com/about-us/
//! The layout of the counter and tables is an interpretation.
use crate::World;

const TRIM: &str = "red_terracotta";
const OAK: &str = "dark_oak_planks";
const ROOF: &str = "red_concrete_slab";
const SEAT: &str = "mangrove_slab";
const BOARD: &str = "stripped_spruce_wood";
const PENDANT: &str = "lantern[hanging=true]";

// Half diagonals along Bedford and back from the building line. The last
// few bays sit one block closer to the street on the measured footprint.
fn site(u: i32, d: i32) -> (i32, i32) {
    debug_assert_eq!((u + d).rem_euclid(2), 0);
    (140 + (u + d) / 2, 506 + (u - d) / 2)
}

fn room(w: &mut World) {
    for u in 0..=20 {
        for d in -1..=11 {
            let front = if u < 10 { 0 } else { -1 };
            if (u + d) % 2 != 0 || d < front {
                continue;
            }
            let (x, z) = site(u, d);
            let wall = u <= 1 || u >= 19 || d <= front + 1 || d >= 10;
            let corner = u >= 17 && d <= 2;
            let clear = corner && (149..=150).contains(&x) || u <= 1 && (4..=7).contains(&d);
            let window =
                d <= front + 1 && matches!(u,3..=6|11..=14) || u >= 19 && (5..=8).contains(&d);
            w.set(
                x,
                63,
                z,
                if wall && !clear {
                    TRIM
                } else {
                    "polished_granite"
                },
            );
            for y in 64..=66 {
                let block = if clear || !wall {
                    "air"
                } else if d >= 10 {
                    BOARD
                } else if window && y >= 65 {
                    "light_gray_stained_glass"
                } else if corner || y == 66 || window || matches!(d, 4 | 9) && u >= 19 {
                    TRIM
                } else {
                    "stripped_oak_wood"
                };
                w.set(x, y, z, block);
            }
            w.set(
                x,
                67,
                z,
                if wall {
                    "smooth_sandstone"
                } else if u % 6 == 2 {
                    BOARD
                } else {
                    OAK
                },
            );
            w.set(
                x,
                68,
                z,
                if wall {
                    ROOF
                } else {
                    "polished_blackstone_slab"
                },
            );
        }
    }

    // The bar runs along the party wall. Four taps, glassware on two
    // shelves, a blackboard and a pair of little pools of counter light.
    for u in 3..=16 {
        let (x, z) = site(u, 6 + u % 2);
        w.set(
            x,
            64,
            z,
            if u % 2 == 0 {
                "dark_oak_slab[type=top]"
            } else {
                OAK
            },
        );
        if matches!(u, 5 | 9 | 13) {
            let (a, b) = site(u, 5);
            w.set(a, 64, b, SEAT);
        }
        if matches!(u, 6 | 10 | 14) {
            w.set(x, 66, z, PENDANT);
        }
        if matches!(u, 7 | 9 | 11 | 13) {
            w.set(x, 65, z, "tripwire_hook[facing=south]");
            w.set(x, 65, z - 1, "waxed_exposed_cut_copper");
        }
    }
    for u in [4, 8, 12, 16] {
        let (x, z) = site(u, 10);
        w.set(x, 64, z, "barrel[facing=south]");
        w.shelf(
            [x, if matches!(u, 8 | 12) { 66 } else { 65 }, z],
            "south",
            "spruce",
            ["glass_bottle", "honey_bottle", "glass_bottle"],
        );
    }
    for u in [3, 11] {
        let (x, z) = site(u, 3);
        w.set(x, 64, z, "spruce_slab[type=top]");
        w.set(
            x,
            65,
            z,
            if u == 3 {
                "flower_pot"
            } else {
                "white_candle[lit=true,candles=2]"
            },
        );
        for p in [u - 1, u + 1] {
            let (a, b) = site(p, 2);
            w.set(a, 64, b, SEAT);
        }
    }
    // Recessed two-wide corner entry, with its flat signboard facing the
    // sidewalk across Main. The address plate stays on the right jamb.
    for x in 148..=151 {
        w.set(x, 67, 516, "smooth_sandstone");
        w.set(x, 68, 516, ROOF);
        for z in 515..=516 {
            if (149..=150).contains(&x) {
                w.set(x, 63, z, "polished_granite");
                for y in 64..=66 {
                    w.set(x, y, z, "air");
                }
                w.set(x, 67, z, "smooth_sandstone");
            }
        }
        if x == 148 || x == 151 {
            for y in 64..=66 {
                w.set(x, y, 515, TRIM);
            }
        }
    }
    w.set(149, 66, 515, PENDANT);
    w.sign(
        151,
        65,
        516,
        "south",
        ["", "554", "W MAIN", ""],
        "birch",
        "black",
    );
    w.inscription(
        [150., 67.05, 517.025],
        [0., 0.],
        [3.5, 3.5],
        "Echo",
        "#bd221d",
        true,
    );
    // Low, warm marker in the second window for the view up Bedford.
    w.set(146, 66, 511, PENDANT);
    let (x, z) = site(18, 10);
    w.sign(
        x - 1,
        65,
        z,
        "west",
        ["TONIGHT", "Friday fish fry", "  •  ", "Kitchen open"],
        "dark_oak",
        "white",
    );
}

// The northwest patio occupies the gap between the pub and the driveway.
// Keep the sidewalk outside the planters and the party wall to the rear.
fn patio(w: &mut World) {
    for u in -18..=-1 {
        for d in 0..=12 {
            if (u + d) % 2 != 0 {
                continue;
            }
            let (x, z) = site(u, d);
            if !matches!(
                w.get(x, 63, z),
                "grass_block" | "moss_block" | "smooth_stone"
            ) {
                continue;
            }
            w.set(
                x,
                63,
                z,
                if d < 2 || u < -16 {
                    "bricks"
                } else {
                    "smooth_sandstone"
                },
            );
            if w.get(x, 64, z) == "short_grass" {
                w.set(x, 64, z, "air");
            }
            if d < 2 && !(-9..=-6).contains(&u) || u < -16 {
                w.set(
                    x,
                    64,
                    z,
                    if d <= 1 {
                        "dark_oak_planks"
                    } else {
                        "dark_oak_fence[east=true,north=true]"
                    },
                );
                if d <= 1 {
                    w.set(
                        x,
                        65,
                        z,
                        match u {
                            -14 | -4 => "lantern",
                            -12 | -3 => "potted_red_tulip",
                            -13 | -5 => "potted_white_tulip",
                            -18 | -1 => "flowering_azalea",
                            _ => "air",
                        },
                    );
                }
            }
        }
    }
    for (u, d) in [(-13, 5), (-6, 8)] {
        let (x, z) = site(u, d);
        for side in [-1, 1] {
            let seat = if side < 0 {
                "dark_oak_stairs[facing=west]"
            } else {
                "dark_oak_stairs[facing=east]"
            };
            w.set(x + side, 64, z, seat);
        }
        w.set(x, 64, z, "spruce_slab[type=top]");
        for y in 65..=66 {
            w.set(x, y, z, "dark_oak_fence");
        }
        for a in -1..=1 {
            for b in -1..=1 {
                w.set(
                    x + a,
                    67,
                    z + b,
                    if a == 0 && b == 0 {
                        "red_concrete"
                    } else {
                        ROOF
                    },
                );
            }
        }
    }
    let (x, z) = site(-11, 11);
    w.set(x, 64, z, "barrel[facing=up]");
    w.set(x, 65, z, "flowering_azalea_leaves[persistent=true]");
    w.set(x, 66, z, "potted_fern");
    // The two entrances have a continuous stone path between them.
    for u in -9..=-6 {
        for d in -2..=0 {
            if (u + d) % 2 == 0 {
                let (x, z) = site(u, d);
                if w.get(x, 63, z) == "grass_block" {
                    w.set(x, 63, z, "smooth_stone");
                }
            }
        }
    }
}
pub(super) fn detail(w: &mut World) {
    room(w);
    patio(w);
}
