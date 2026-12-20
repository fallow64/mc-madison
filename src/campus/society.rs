//! 816 and 803 State. Coordinates in the east wing are offsets south of
//! the centre portal. Keep the western stack addition and its roof intact.
use crate::World;

const ASHLAR: &str = "smooth_sandstone";
const TRIM: &str = "smooth_quartz";
const GLASS: &str = "light_gray_stained_glass";
const OAK: &str = "dark_oak_planks";

pub fn detail(w: &mut World) {
    // Ground 65, terrace 67, piano nobile 73, eaves 82.
    let mut put = |x, y, d, b: &str| w.set(x, y, d - 311, b);
    // Trim the old rasterized end walls outside the squared-off corners.
    for d in [-35, -34, -33, 33] {
        for x in -530..=-503 {
            for y in 66..=89 {
                put(x, y, d, "air");
            }
        }
    }
    for d in -32i32..=32 {
        let a = d.abs();
        let wing = a >= 20;
        let front = if wing { -505 } else { -508 };
        for x in -530i32..=-503 {
            let end = a == 32;
            let edge = x == front || end || x == -530 || (a == 20 && x >= -508);
            let bay = if end {
                (x + 528).rem_euclid(5)
            } else if wing {
                (a - 20) % 4
            } else {
                (a + 1) % 3
            };
            let window = if wing || end {
                bay == 2 || (end && bay == 3)
            } else {
                bay != 0
            };
            for y in 65..=89 {
                let b = if x > front && y == 65 {
                    "smooth_stone"
                } else if x > front {
                    "air"
                } else if edge {
                    match y {
                        65..=67 => "polished_andesite",
                        68..=70 if window => GLASS,
                        71 | 72 | 82 => TRIM,
                        74..=77 | 79..=80 if window => GLASS,
                        83 if a < 32 && x < front => "smooth_stone",
                        84.. => "air",
                        _ => ASHLAR,
                    }
                } else {
                    match y {
                        65 => "stone_bricks",
                        66 => "smooth_stone",
                        67 if (x + 518).abs() <= 3 || a <= 3 => "polished_diorite",
                        67 => "calcite",
                        73 if a == 20 || matches!(x, -509 | -525) => OAK,
                        73 => "spruce_planks",
                        83 => TRIM,
                        84 => "stone_bricks",
                        85 => "smooth_stone",
                        86 if a < 28 && (-527..=-512).contains(&x) => "smooth_stone_slab",
                        _ => "air",
                    }
                };
                put(x, y, d, b);
            }
            if x <= front && (end || x == front) {
                put(
                    x,
                    84,
                    d,
                    if (x + d) % 3 == 0 {
                        ASHLAR
                    } else {
                        "sandstone_wall"
                    },
                );
                put(x, 85, d, "smooth_sandstone_slab");
            }
            if x <= front && end {
                for (y, b) in [
                    (72, TRIM),
                    (81, "smooth_sandstone_slab[type=top]"),
                    (82, TRIM),
                    (83, "smooth_quartz_slab"),
                ] {
                    put(x, y, d.signum() * 33, b);
                }
            }
        }
        // Deep loggia with dentils, attic balustrade and paired window registers.
        for x in front + 1..=-504 {
            for (y, b) in [(72, TRIM), (82, TRIM), (83, ASHLAR)] {
                put(x, y, d, b);
            }
            if x < -504 {
                put(x, 84, d, "smooth_stone");
            }
        }
        for y in 65..72 {
            put(
                -505,
                y,
                d,
                match y {
                    65..=67 => "polished_andesite",
                    69 | 70 if wing && a % 4 == 2 => GLASS,
                    69 if !wing && a > 8 && a % 3 == 1 => GLASS,
                    _ => ASHLAR,
                },
            );
        }
        put(-504, 71, d, "smooth_sandstone_slab[type=top]");
        put(
            -504,
            81,
            d,
            if a % 2 == 0 {
                "chiseled_quartz_block"
            } else {
                "smooth_quartz_slab[type=top]"
            },
        );
        put(-503, 82, d, "smooth_quartz_slab[type=top]");
        put(
            -504,
            84,
            d,
            if a % 4 == 0 { ASHLAR } else { "sandstone_wall" },
        );
        put(-504, 85, d, "smooth_sandstone_slab");
        if !wing {
            for x in -507..=-506 {
                for y in 65..72 {
                    put(x, y, d, if y <= 67 { "smooth_stone" } else { "air" });
                }
            }
            put(-505, 73, d, "sandstone_wall");
            if a % 3 == 2 {
                for y in 73..=81 {
                    put(
                        -505,
                        y,
                        d,
                        match y {
                            73 => "quartz_bricks",
                            74 | 80 => "chiseled_quartz_block",
                            81 => TRIM,
                            _ => "quartz_pillar",
                        },
                    );
                }
                for s in [-1, 1] {
                    put(-505, 80, d + s, "smooth_quartz_slab[type=top]");
                }
            }
        } else {
            match (a - 20) % 4 {
                2 => {
                    put(-504, 73, d, "smooth_quartz_slab[type=top]");
                    put(-504, 78, d, "chiseled_quartz_block");
                    put(-504, 81, d, "chiseled_sandstone");
                }
                1 | 3 => put(-504, 78, d, "smooth_sandstone_slab"),
                _ => (),
            }
        }
        // Stair apron and low coping. The existing mall drops another
        // block at x=-496, beyond the two new west-facing flights.
        if a <= 10 {
            for x in -504..=-497 {
                let h = if x <= -501 {
                    67
                } else if x <= -499 {
                    66
                } else {
                    65
                };
                for y in 64..=72 {
                    put(
                        x,
                        y,
                        d,
                        if y < h {
                            "polished_andesite"
                        } else if y == h && (x == -501 || x == -499) && a < 10 {
                            "smooth_quartz_stairs[facing=west]"
                        } else if y == h || (a == 10 && y == h + 1) {
                            "smooth_stone"
                        } else {
                            "air"
                        },
                    );
                }
                if a == 10 && x <= -499 {
                    put(x, h + 2, d, "smooth_stone_slab");
                }
            }
        }
        // The stair clearing crosses the balcony lip.
        put(-504, 72, d, TRIM);
        if a <= 20 {
            // Gilded coffers with luminous centres and recessed plaster.
            for x in -529..=-509 {
                let u = (x + 529) % 5;
                let v = (d + 20) % 5;
                let b = match (u, v) {
                    (0, _) | (_, 0) => {
                        if u == v {
                            "chiseled_quartz_block"
                        } else {
                            TRIM
                        }
                    }
                    (2 | 3, 2 | 3) => "ochre_froglight",
                    _ => "waxed_cut_copper",
                };
                put(x, 83, d, b);
                if u * v == 0 {
                    put(x, 82, d, "smooth_quartz_slab[type=top]");
                }
            }
        }
    }
    for c in [-5, 0, 5] {
        for t in -1i32..=1 {
            for x in -508..=-505 {
                for y in 68..=71 {
                    put(
                        x,
                        y,
                        c + t,
                        if y == 71 && t != 0 {
                            "smooth_sandstone_stairs[half=top,facing=west]"
                        } else if x == -508 && y >= 70 {
                            GLASS
                        } else {
                            "air"
                        },
                    );
                }
            }
        }
        put(-505, 72, c, "chiseled_quartz_block");
        put(-506, 71, c, "ochre_froglight");
    }
    for d in [-10, 10] {
        for x in [-503, -499] {
            put(
                x,
                if x == -503 { 69 } else { 68 },
                d,
                "chiseled_stone_bricks",
            );
            put(x, if x == -503 { 70 } else { 69 }, d, "lantern");
        }
    }
    // Grand stair, with an open landing and two side aisles.
    for d in -3i32..=3 {
        for i in 0..6 {
            for y in 68..=74 {
                put(
                    -513 - i,
                    y,
                    d,
                    if y <= 67 + i {
                        ASHLAR
                    } else if d.abs() == 3 && y <= 69 + i {
                        TRIM
                    } else if y == 68 + i {
                        "smooth_quartz_stairs[facing=west]"
                    } else {
                        "air"
                    },
                );
            }
        }
        if d.abs() == 3 {
            for i in 1..=5 {
                put(-511 - i, 73, d, OAK);
                put(-511 - i, 74, d, "birch_fence");
            }
        }
    }
    for d in -2..=2 {
        put(-512, 74, d, "birch_fence");
    }
    for d in (-28..=28).step_by(7) {
        for x in [-526, -511] {
            put(x, 72, d, "ochre_froglight");
        }
        for x in [-523, -514] {
            if d != 0 {
                for y in 68..=72 {
                    put(
                        x,
                        y,
                        d,
                        if y == 72 {
                            "chiseled_quartz_block"
                        } else {
                            "quartz_pillar"
                        },
                    );
                }
            }
        }
    }
    // Pendant globes beneath the two inner rows of coffers.
    for d in (-18..=17).step_by(5) {
        for x in [-522, -512] {
            put(x, 82, d, "iron_chain");
            put(x, 81, d, "lantern[hanging=true]");
        }
    }
    // West gallery, balusters, fluted order and perimeter bookcases.
    for d in -31i32..=31 {
        for x in -529..=-526 {
            put(x, 78, d, TRIM);
        }
        put(-526, 79, d, "birch_fence");
        if d % 5 == 0 {
            for y in 74..=82 {
                put(
                    -525,
                    y,
                    d,
                    match y {
                        74 | 75 => ASHLAR,
                        81 | 82 => "chiseled_quartz_block",
                        _ => "quartz_pillar",
                    },
                );
            }
            put(-527, 77, d, "ochre_froglight");
        }
        if d % 5 != 0 {
            for y in 74..=76 {
                put(-529, y, d, "bookshelf");
            }
        }
        if d.abs() == 21 {
            for x in -524..=-509 {
                if (-518..=-516).contains(&x) {
                    continue;
                }
                for y in 74..=82 {
                    put(
                        x,
                        y,
                        d,
                        match y {
                            74..=76 => "bookshelf",
                            78 | 82 => TRIM,
                            _ if (x + 524) % 4 == 0 => "quartz_pillar",
                            _ => "calcite",
                        },
                    );
                }
                if (x + 524) % 4 == 2 {
                    put(x, 78, d - d.signum(), "ochre_froglight");
                }
            }
        }
    }
    for d in [-28, -24, -18, -14, -10, -6, 6, 10, 14, 18, 24, 28] {
        for start in [-523, -515] {
            for i in 0..6 {
                let x = start + i;
                put(
                    x,
                    74,
                    d,
                    if i == 0 || i == 5 {
                        "stripped_dark_oak_wood"
                    } else {
                        "dark_oak_slab[type=top]"
                    },
                );
                if i % 2 == 0 {
                    for (s, b) in [
                        (-1, "spruce_stairs[facing=north]"),
                        (1, "spruce_stairs[facing=south]"),
                    ] {
                        put(x, 74, d + s, b);
                    }
                } else {
                    put(x, 75, d, "end_rod[facing=up]");
                    put(x, 76, d, "waxed_oxidized_cut_copper_slab");
                    put(x, 73, d, "ochre_froglight");
                }
            }
        }
    }
    club(w);
}

// The Club's north front. Leave the long south service wing in place.
fn club(w: &mut World) {
    let mut put = |u, y, z, b: &str| w.set(u - 478, y, z, b);
    for u in -10i32..=10 {
        let a = u.abs();
        let bay = (a - 7).abs();
        let tower = a >= 4;
        let face = if tower { -243 } else { -241 };
        let ridge = if tower { 82 - bay } else { 79 };
        for z in -245i32..=-226 {
            let roof = if tower && z <= -234 {
                ridge
            } else {
                80 - (z + 234).abs() / 2
            };
            for y in 64..=84 {
                let b = if z < face {
                    "air"
                } else if y > roof {
                    "air"
                } else if y == roof {
                    "deepslate_tiles"
                } else if z == face || a == 10 || z == -226 {
                    let pane = if z == face {
                        if tower { bay <= 1 } else { a == 2 }
                    } else {
                        (z + 243) % 4 == 2
                    };
                    match y {
                        64..=65 => "stone_bricks",
                        66 | 70 | 74 => "mud_bricks",
                        67..=69 | 71..=72 | 75..=76 | 79..=80 if pane => GLASS,
                        _ => "brown_terracotta",
                    }
                } else {
                    match y {
                        64 => "smooth_stone",
                        66 | 70 | 74 => OAK,
                        77 if roof > 77 => "spruce_planks",
                        _ => "air",
                    }
                };
                put(u, y, z, b);
            }
        }
        if tower {
            // Three stacked canted bays, with stone mullions and stepped gables.
            let z = if bay < 2 { -245 } else { -244 };
            if bay <= 2 {
                for y in 64..=77 {
                    for k in z..=-244 {
                        put(
                            u,
                            y,
                            k,
                            if matches!(y, 67..=69 | 71..=73 | 75..=76) {
                                if k != z {
                                    "air"
                                } else if bay == 2 {
                                    ASHLAR
                                } else {
                                    GLASS
                                }
                            } else if y == 77 {
                                "stone_brick_slab"
                            } else {
                                "mud_bricks"
                            },
                        );
                    }
                    if matches!(y, 67..=69 | 71..=73 | 75..=76) {
                        put(u, y, -243, "air");
                    }
                }
            }
            put(u, ridge, -243, "mud_bricks");
            put(u, ridge + 1, -243, "stone_brick_slab");
            if bay == 0 {
                put(u, 83, -243, "stone_brick_wall");
            }
        } else {
            for z in -245..=-242 {
                for y in 64..=66 {
                    put(u, y, z, "stone_bricks");
                }
                put(u, 71, z, "mud_bricks");
                put(u, 72, z, "stone_brick_slab");
            }
            if a <= 1 {
                for y in 67..=69 {
                    put(u, y, -241, "air");
                }
            }
            if a == 1 || a == 3 {
                for y in 67..=70 {
                    put(
                        u,
                        y,
                        -245,
                        if y == 70 {
                            "chiseled_sandstone"
                        } else {
                            ASHLAR
                        },
                    );
                }
            } else {
                put(u, 70, -244, "ochre_froglight");
            }
            if a <= 1 {
                for z in -247..=-246 {
                    let h = z + 312;
                    put(u, h - 1, z, "stone_bricks");
                    put(u, h, z, "stone_brick_stairs[facing=south]");
                    for y in h + 1..=70 {
                        put(u, y, z, "air");
                    }
                }
            }
        }
        if a == 2 || a == 7 {
            for z in [-239, -232] {
                for y in [69, 73, 76] {
                    put(u, y, z, "ochre_froglight");
                }
                put(u, 67, z, "dark_oak_planks");
                put(u, 68, z, "lantern");
                put(u, 67, z - 1, "spruce_stairs[facing=north]");
                put(u, 67, z + 1, "spruce_stairs[facing=south]");
            }
        }
    }
}
