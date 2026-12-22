//! The corner of W Johnson and N Bassett. The diner occupies the southwest
//! tip of the mapped hotel. Turn its street-level glazing into a usable room.
use crate::World;
const AIR: &str = "air";
const FRAME: &str = "polished_deepslate";
const GLASS: &str = "light_blue_stained_glass";
const WHITE: &str = "smooth_quartz";
const WARM: &str = "ochre_froglight";
fn booth(w: &mut World, x: i32, g: i32, z: i32) {
    for s in 0..=1 {
        w.set(x + s, g + 1, z - 1, "crimson_stairs[facing=north]");
        w.set(x + s, g + 1, z + 1, "crimson_stairs[facing=south]");
        w.set(x + s, g + 1, z, "polished_blackstone_wall");
        w.set(x + s, g + 2, z, "white_carpet");
    }
    for h in 5..=6 {
        w.set(x, g + h, z, "iron_chain[axis=y]");
    }
    w.set(x, g + 4, z, "lantern[hanging=true]");
}
fn patio(w: &mut World, x: i32, g: i32, z: i32, n: usize) {
    let (tile, canvas) = if n.is_multiple_of(2) {
        ("red_carpet", "red_wool")
    } else {
        ("cyan_carpet", "cyan_wool")
    };
    for a in -1i32..=1 {
        for b in -1i32..=1 {
            w.set(x + a, g, z + b, "smooth_stone");
            if a != 0 || b != 0 {
                w.set(x + a, g + 2, z + b, "tripwire[disarmed=true]");
            }
            w.set(
                x + a,
                g + 3,
                z + b,
                if a == 0 && b == 0 { canvas } else { tile },
            );
        }
    }
    for (a, b, f) in [(1, 0, "east"), (-1, 0, "west")] {
        w.set(x + a, g + 1, z + b, &format!("dark_oak_stairs[facing={f}]"));
    }
    w.set(x, g + 1, z, "spruce_planks");
    w.set(x, g + 2, z, "dark_oak_fence");
    w.set(x, g + 4, z, tile);
}
fn planter(w: &mut World, x: i32, g: i32, z: i32, flower: &str) {
    w.set(x, g, z, "smooth_stone");
    w.set(x, g + 1, z, "flowering_azalea_leaves[persistent=true]");
    w.set(x, g + 2, z, flower);
}

pub fn detail(w: &mut World) {
    let g = w.ground(-16, 36);
    // The corner has a two-storey glass lobby and a projecting white canopy.
    let front = |x: i32| 32 - (x + 20).min(0).abs() - (x + 13).max(0);
    for x in -33..=-7 {
        let end = front(x);
        for z in 12..=end {
            for y in 1..=6 {
                let mat = if z == end || x == -33 || x == -7 {
                    if x == -33
                        || (x == -7 && z < 24)
                        || (x <= -22 && (x + 33) % 5 == 0)
                        || x == -12
                    {
                        "bricks"
                    } else if y == 4 || x == -20 || x == -13 {
                        FRAME
                    } else {
                        GLASS
                    }
                } else if z == 12 {
                    if (-18..=-16).contains(&x) && y < 4 {
                        AIR
                    } else if y <= 2 {
                        "dark_oak_planks"
                    } else {
                        "white_terracotta"
                    }
                } else {
                    AIR
                };
                w.set(x, g + y, z, mat)
            }
            w.set(
                x,
                g,
                z,
                if (x + z).rem_euclid(2) == 0 {
                    "smooth_sandstone"
                } else {
                    "polished_diorite"
                },
            );
            w.set(
                x,
                g + 7,
                z,
                if x.rem_euclid(4) == 1 && z % 4 == 3 {
                    WARM
                } else {
                    WHITE
                },
            );
        }
        for z in end + 1..=end + 6 {
            if w.get(x, g, z) == "gray_concrete" || w.get(x, g, z) == "white_concrete" {
                continue;
            }
            for y in g + 1..=g + 6 {
                w.set(x, y, z, AIR)
            }
            w.set(x, g, z, "smooth_stone");
            w.set(x, g - 1, z, "stone");
        }
        for z in end + 1..=end + 2 {
            w.set(
                x,
                g + 4,
                z,
                if x % 4 == 0 && z == end + 1 {
                    WARM
                } else {
                    "smooth_quartz_slab[type=top]"
                },
            );
        }
    }
    for (x, hinge) in [(-17, "right"), (-16, "left")] {
        for (dy, half) in [(1, "lower"), (2, "upper")] {
            w.set(
                x,
                g + dy,
                32,
                &format!("birch_door[facing=north,half={half},hinge={hinge}]"),
            );
        }
        w.set(x, g + 1, 31, "light_gray_carpet");
        w.set(x, g + 1, 33, "cyan_carpet");
    }
    w.inscription(
        [-15.08, g as f64 + 5.03, 35.035],
        [0., 0.],
        [3.04, 3.13],
        "BRUNCH CLUB",
        "#FFC5B1",
        true,
    );
    for (dy, caption) in [(5.46, "BASSETT"), (5.08, "STREET")] {
        w.inscription(
            [-18.99, g as f64 + dy, 35.035],
            [0., 0.],
            [1.32, 1.48],
            caption,
            "#FFF5DC",
            false,
        );
    }
    for x in -20..=-13 {
        w.set(x, g + 5, 34, "cyan_concrete");
        w.set(x, g + 4, 34, WHITE);
        w.set(x, g + 5, 33, "sea_lantern");
    }
    w.sign(
        -20,
        g + 4,
        35,
        "south",
        ["", "444", "W JOHNSON", ""],
        "birch",
        "black",
    );
    w.sign(
        -18,
        g + 2,
        33,
        "south",
        ["BASSETT ST", "Brunch Club", "Coffee &", "Doughnuts"],
        "warped",
        "white",
    );
    // Walnut counter, stools, dishes and a pastry case. Preserve a path
    // from the front doors all the way to the hotel lobby.
    for z in 14..=24 {
        for (x, b) in [(-11, "stripped_warped_hyphae"), (-8, "dark_oak_planks")] {
            w.set(x, g + 1, z, b);
        }
        if z % 2 == 0 {
            w.set(-12, g + 1, z, "red_nether_brick_slab");
        }
        if z % 3 == 1 {
            w.set(-8, g + 2, z, if z % 2 == 0 { "cake" } else { "flower_pot" });
            w.set(-10, g + 6, z, "iron_bars");
            w.set(-10, g + 5, z, "lantern[hanging=true]");
        }
        w.set(-8, g + 4, z, "spruce_slab[type=top]");
    }
    for z in 14..=17 {
        w.set(-11, g + 2, z, if z == 15 { "cake" } else { "glass" });
        w.set(-11, g + 3, z, "smooth_quartz_slab");
    }
    for (x, z) in [
        (-30, 15),
        (-26, 15),
        (-21, 15),
        (-26, 20),
        (-21, 20),
        (-21, 25),
        (-16, 25),
    ] {
        booth(w, x, g, z)
    }
    for x in -29..=-23 {
        w.set(x, g + 3, 12, "warped_planks");
    }
    for (x, l) in [(-28, "Pancakes"), (-26, "Eggs & Toast"), (-24, "Cold Brew")] {
        w.sign(x, g + 3, 13, "south", ["", l, "", ""], "dark_oak", "white");
    }
    for (i, (x, z)) in [(-33, 20), (-29, 24), (-25, 28), (-21, 32)]
        .into_iter()
        .enumerate()
    {
        patio(w, x, g, z, i)
    }
    for x in -34..=-22 {
        let z = x + 56;
        for (u, v) in [(x, z), (x, z + 1)] {
            w.set(u, g, v, "smooth_stone");
            let state = if v == z {
                "iron_bars[north=true,east=true]"
            } else {
                "iron_bars[west=true,south=true]"
            };
            w.set(u, g + 1, v, state);
        }
    }
    for (x, z, f) in [
        (-34, 24, "azalea"),
        (-30, 28, "flowering_azalea"),
        (-26, 32, "azalea"),
        (-22, 36, "flowering_azalea"),
        (-13, 34, "azalea"),
    ] {
        planter(w, x, g, z, f);
    }
    for x in [-20, -13] {
        w.set(x, g + 3, 33, "lantern[hanging=true]");
    }
    for x in -19..=-14 {
        for z in 35..=43 {
            if !matches!(
                w.get(x, g, z),
                "gray_concrete" | "white_concrete" | "yellow_concrete"
            ) {
                w.set(x, g, z, "smooth_stone")
            }
        }
    }
    // A two-metre map case under the canopy, beside the main doors. Its
    // four adjoining item frames are ordinary entities in the same chunk.
    for x in -12..=-11 {
        for h in 1..=2 {
            w.set(x, g + h, 31, "stripped_dark_oak_wood");
            w.set(x, g + h, 32, "air");
        }
        w.set(x, g + 3, 31, "warped_planks");
        w.set(x, g + 3, 32, "air");
    }
    w.inscription(
        [-11.0, g as f64 + 3.24, 32.025],
        [0., 0.],
        [1.35, 1.75],
        "MADISON",
        "#F9F0D3",
        false,
    );
}
