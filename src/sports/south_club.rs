//! South end zone hospitality level. The room sits between the two rakes
//! in randall::south, with the field to the north and Field House to the south.
use crate::World;

const X: i32 = -1586;
const WALNUT: &str = "stripped_dark_oak_wood";
const OAK: &str = "stripped_spruce_wood";
const LIGHT: &str = "ochre_froglight";
const RED: &str = "red_concrete";
const DARK: &str = "polished_blackstone";
const SEAT: &str = "red_nether_brick_stairs[facing=south]";

fn portals(w: &mut World) {
    // Only cut the two-block-thick end walls. The outside walks are a
    // metre higher. Leave the stairs up through the seating rake alone.
    for (outer, inward, stair) in [
        (-1619, 1, "smooth_quartz_stairs[facing=west]"),
        (-1553, -1, "smooth_quartz_stairs[facing=east]"),
    ] {
        for z in 361..=363 {
            w.set(outer, 71, z, "smooth_quartz");
            w.set(outer + inward, 71, z, stair);
            for x in [outer, outer + inward] {
                for y in 72..=74 {
                    w.set(x, y, z, "air");
                }
                w.set(x, 75, z, if z == 362 { LIGHT } else { WALNUT });
            }
        }
        for z in [360, 364] {
            for y in 71..=74 {
                w.set(outer + inward, y, z, if y == 73 { LIGHT } else { RED });
            }
        }
    }
}

// Waterfall ends and thin tops, with the dark stools tucked under the lip.
fn high_top(w: &mut World, x: i32, z: i32) {
    for i in -2i32..=2 {
        w.set(
            x + i,
            71,
            z,
            if i.abs() == 2 {
                OAK
            } else {
                "spruce_slab[type=top]"
            },
        );
    }
    for i in [-1, 1] {
        w.set(x + i, 71, z - 1, "polished_blackstone_stairs[facing=north]");
        w.set(x + i, 71, z + 1, "polished_blackstone_stairs[facing=south]");
        w.set(x + i, 74, z, "end_rod[facing=down]");
    }
    w.set(x, 74, z, RED);
    w.set(x, 73, z, "end_rod[facing=down]");
}

// Central spine of the double-sided bar. A backlit varsity W in cardinal
// enamel is readable from both the bowl and the cross-concourse.
fn bar(w: &mut World) {
    for i in -10i32..=10 {
        let x = X + i;
        let a = i.abs();
        for (row, pixels) in ["##     ##", " #  #  # ", "  ## ##  ", "  #   #  "]
            .iter()
            .enumerate()
        {
            let b = match a {
                0..=4 if pixels.as_bytes()[(i + 4) as usize] == b'#' => "pearlescent_froglight",
                0..=4 => RED,
                5 | 10 => WALNUT,
                _ if row == 3 => DARK,
                _ if row == 0 => "black_concrete",
                _ => LIGHT,
            };
            w.set(x, 74 - row as i32, 357, b);
        }
        for d in [-1, 1] {
            let z = 357 + d * 3;
            w.set(x, 71, z, if a == 10 { DARK } else { WALNUT });
            w.set(x, 72, z, "smooth_quartz_slab");
            if a % 2 == 1 {
                w.set(
                    x,
                    71,
                    z + d,
                    if d < 0 {
                        "red_nether_brick_stairs[facing=north]"
                    } else {
                        SEAT
                    },
                );
            }
            w.set(
                x,
                74,
                z,
                if a % 4 == 0 {
                    "lantern[hanging=true]"
                } else {
                    "dark_oak_slab[type=top]"
                },
            );
            if (6..=9).contains(&a) {
                let shelf = 357 + d;
                w.set(x, 71, shelf, "polished_blackstone");
                w.set(
                    x,
                    72,
                    shelf,
                    match a {
                        6 => "brewing_stand",
                        7 => "flower_pot",
                        8 => "sea_pickle[pickles=3,waterlogged=false]",
                        _ => "heavy_weighted_pressure_plate",
                    },
                );
                w.set(
                    x,
                    73,
                    shelf,
                    "black_stained_glass_pane[east=true,west=true]",
                );
                w.set(x, 74, shelf, WALNUT);
            }
        }
    }
}

fn back_wall(w: &mut World) {
    // Follow the stepped south return inside the OSM outline.
    for i in -31i32..=26 {
        let x = X + i;
        let z = 372;
        if w.get(x, 71, 373) == "air" {
            for y in 71..=74 {
                w.set(x, y, 373, WALNUT);
            }
        }
        let a = i.abs();
        for y in 71..=74 {
            let b = match a {
                0..=5 | 14..=20 => "black_concrete",
                6 | 13 | 21 => WALNUT,
                7 | 12 | 22 if y == 73 => LIGHT,
                9 | 10 => RED,
                _ => OAK,
            };
            w.set(x, y, z, b);
        }
    }
    // Smoked screens with a narrow score strip over low media cabinets.
    for (x, r) in [(X - 17, 3), (X, 5), (X + 17, 3)] {
        for i in -r..=r {
            w.set(x + i, 71, 371, WALNUT);
            for y in 72..=74 {
                w.set(
                    x + i,
                    y,
                    371,
                    if y == 72 && i < -r + 2 {
                        "red_terracotta"
                    } else {
                        "black_stained_glass"
                    },
                );
            }
        }
    }
}

pub fn detail(w: &mut World) {
    portals(w);
    // Inlaid aisle borders, woven charcoal seating areas, and timber
    // ceiling battens running across the long axis of the room.
    for i in -31i32..=31 {
        let x = X + i;
        for z in 346..=372 {
            if w.get(x, 70, z) != "smooth_stone" || w.get(x, 71, z) != "air" {
                continue;
            }
            let a = i.abs();
            let floor = match z {
                360 | 364 => WALNUT,
                361..=363 | 349..=350 => "oak_planks",
                346..=348 => "polished_andesite",
                _ if a == 12 || a == 28 => "gray_concrete",
                _ if a >= 13 || z >= 365 => {
                    if (i + z).rem_euclid(4) == 0 {
                        "tuff"
                    } else {
                        "polished_tuff"
                    }
                }
                _ => "spruce_planks",
            };
            w.set(x, 70, z, floor);
            if w.get(x, 75, z) == "smooth_stone" {
                let ceiling = if a % 6 == 0 && z == 362 {
                    LIGHT
                } else if (352..=360).contains(&z) && a <= 11 {
                    WALNUT
                } else if i % 3 == 0 {
                    "stripped_spruce_log[axis=z]"
                } else {
                    "smooth_quartz"
                };
                w.set(x, 75, z, ceiling);
            }
        }
    }
    // Low viewing ledges only in glazed bays, clear of open vomitories.
    for x in [-1608, -1597, -1585, -1574, -1563] {
        for i in -1..=1 {
            w.set(
                x + i,
                71,
                347,
                if i == 0 {
                    WALNUT
                } else {
                    "dark_oak_slab[type=top]"
                },
            );
            if i != 0 {
                w.set(x + i, 71, 348, SEAT);
            }
        }
    }
    for side in [-1, 1] {
        for offset in [16, 25] {
            high_top(w, X + side * offset, 352);
            high_top(w, X + side * offset, 357);
        }
        // Pairs of low banquettes and marble coffee tables facing the TVs.
        for offset in [5, 17, 25] {
            let x = X + side * offset;
            for i in -2..=2 {
                w.set(x + i, 71, 365, "red_nether_brick_stairs[facing=north]");
                if i.abs() < 2 {
                    w.set(x + i, 71, 367, "smooth_quartz_slab");
                }
            }
            for i in [-3, 3] {
                w.set(x + i, 71, 365, WALNUT);
                w.set(x + i, 72, 365, "potted_fern");
            }
        }
        high_top(w, X + side * 10, 368);
    }
    bar(w);
    back_wall(w);
}
