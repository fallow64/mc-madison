//! MacTaggart's Market, 230 West Lakelawn Place. The shop is mapped at
//! level -1. Leave the apartments' separate door up the block on Lakelawn.
use crate::World;

pub(super) fn detail(w: &mut World) {
    // Follow the diagonal party walls under the apartment floor.
    for (z, west, east) in [
        (-431, -46, -40),
        (-430, -46, -39),
        (-429, -46, -38),
        (-428, -46, -38),
        (-427, -46, -38),
        (-426, -46, -38),
        (-425, -46, -38),
        (-424, -45, -38),
        (-423, -44, -38),
        (-422, -43, -38),
    ] {
        for x in west..=east {
            let wall = x == west || x == east || z == -431 || z == -422;
            let tile = if (x + z) % 2 == 0 {
                "polished_diorite"
            } else {
                "smooth_quartz"
            };
            w.set(x, 68, z, tile);
            for y in 69..=71 {
                w.set(
                    x,
                    y,
                    z,
                    if !wall {
                        "air"
                    } else if y == 69 {
                        "dark_oak_planks"
                    } else {
                        "bricks"
                    },
                );
            }
            let strip =
                matches!(x, -44 | -41) && matches!(z, -430..=-429 | -427..=-426 | -424..=-423);
            w.set(
                x,
                72,
                z,
                if strip {
                    "ochre_froglight"
                } else {
                    "stripped_birch_wood[axis=x]"
                },
            );
        }
    }
    entrance(w);
    groceries(w);
    deli(w);
}

fn entrance(w: &mut World) {
    // Carry the double-width landing to the pavement on Lakelawn.
    for x in -32..=-28 {
        for z in -425..=-421 {
            if w.get(x, 73, z) == "grass_block" {
                w.set(
                    x,
                    73,
                    z,
                    if x == -32 {
                        "polished_andesite"
                    } else {
                        "smooth_stone"
                    },
                );
            }
        }
    }
    // Step the soffit with the flight. Three clear blocks over each high
    // tread keep the stairs usable in both directions.
    for x in -38..=-33 {
        let y = 106 + x;
        for z in [-425, -422] {
            for h in 68..=75 {
                w.set(
                    x,
                    h,
                    z,
                    match h - y {
                        0..=1 => "waxed_oxidized_cut_copper",
                        2 if x == -35 => "ochre_froglight",
                        _ => "bricks",
                    },
                );
            }
        }
        for z in [-424, -423] {
            let tread = if x == -38 {
                "polished_andesite"
            } else {
                "polished_andesite_stairs[facing=east]"
            };
            w.set(x, y, z, tread);
            for h in y + 1..=y + 3 {
                w.set(x, h, z, "air");
            }
            w.set(
                x,
                y + 4,
                z,
                if x % 2 == 0 {
                    "ochre_froglight"
                } else {
                    "dark_oak_planks"
                },
            );
            for h in y + 5..=75 {
                w.set(x, h, z, "bricks");
            }
        }
    }
    // Enclose the back of the stairwell in the residential lobby.
    for z in [-424, -423] {
        for y in 73..=74 {
            w.set(-38, y, z, "bricks");
        }
        w.set(-39, 68, z, "green_wool");
    }

    // Green and cream awning, lit display crates and a pair of hours boards.
    for z in -426..=-421 {
        let cream = z % 2 == 0;
        w.set(
            -33,
            76,
            z,
            if z == -424 || z == -423 {
                "air"
            } else {
                "dark_oak_planks"
            },
        );
        w.set(
            -32,
            76,
            z,
            if cream {
                "smooth_quartz_stairs[facing=west]"
            } else {
                "waxed_oxidized_cut_copper_stairs[facing=west]"
            },
        );
        for y in 77..=78 {
            w.set(-33, y, z, "green_concrete");
        }
        w.set(
            -33,
            79,
            z,
            if matches!(z, -424 | -423) {
                "waxed_cut_copper"
            } else {
                "waxed_cut_copper_slab"
            },
        );
    }
    for (z, stock) in [
        (-426, ["apple", "carrot", "apple"]),
        (-421, ["bread", "cookie", "bread"]),
    ] {
        w.set(-33, 73, z, "barrel[facing=east]");
        w.shelf([-33, 74, z], "east", "spruce", stock);
        w.set(-33, 75, z, "ochre_froglight");
        w.set(
            -32,
            75,
            z,
            "spruce_trapdoor[facing=east,half=top,open=true]",
        );
    }
    for z in [-425, -422] {
        w.set(-33, 75, z, "chiseled_tuff_bricks");
        w.set(-32, 75, z, "lantern[hanging=true]");
    }
    w.sign(
        -32,
        74,
        -422,
        "east",
        ["MacTaggart's", "MARKET", "Grocery & Deli", "Downstairs"],
        "dark_oak",
        "white",
    );
    w.sign(
        -32,
        74,
        -425,
        "east",
        ["230", "W. Lakelawn", "Open daily", "7am - midnight"],
        "dark_oak",
        "white",
    );

    // Read TAGG'S from south to north when facing west.
    let g = &[
        "stripe_right",
        "half_horizontal",
        "stripe_middle",
        "stripe_top",
        "stripe_left",
        "stripe_bottom",
    ][..];
    let letters: [&[&str]; 6] = [
        &["stripe_top", "stripe_center"],
        &["stripe_top", "stripe_left", "stripe_middle", "stripe_right"],
        g,
        g,
        &["stripe_center", "half_horizontal_bottom"],
        &["stripe_top", "stripe_downright", "stripe_bottom"],
    ];
    for (i, letter) in letters.iter().enumerate() {
        let mut layers: Vec<_> = letter
            .iter()
            .map(|&p| {
                (
                    p,
                    if p.starts_with("half_") {
                        "green"
                    } else {
                        "white"
                    },
                )
            })
            .collect();
        layers.push(("border", "green"));
        w.banner(-32, 78, -421 - i as i32, "east", "green", &layers);
    }
}

fn groceries(w: &mut World) {
    // Milk and bottled drinks in the bright case on the right as you come down.
    for (z, drink) in [
        (-428, "milk_bucket"),
        (-427, "honey_bottle"),
        (-426, "potion"),
    ] {
        w.set(-39, 69, z, "iron_block");
        w.shelf([-39, 70, z], "west", "pale_oak", [drink; 3]);
        w.set(-39, 71, z, "sea_lantern");
    }
    for (z, stock) in [
        (-427, ["apple", "golden_apple", "apple"]),
        (-426, ["carrot", "beetroot", "potato"]),
        (-425, ["melon_slice", "sweet_berries", "melon_slice"]),
    ] {
        w.set(-45, 69, z, "barrel[facing=east]");
        w.shelf([-45, 70, z], "east", "spruce", stock);
        w.set(-45, 71, z, "spruce_slab[type=top]");
    }
    // Low pastry island below the sight line to the sandwich board.
    for (x, items) in [(-43, ["cookie"; 3]), (-42, ["pumpkin_pie"; 3])] {
        w.shelf([x, 69, -425], "south", "oak", items);
        w.set(x, 70, -425, "spruce_trapdoor[half=bottom]");
    }
    w.set(-40, 69, -422, "polished_blackstone");
    w.set(-40, 70, -422, "lime_terracotta");
    w.sign(
        -40,
        70,
        -423,
        "north",
        ["", "ATM", "Insert card", ""],
        "dark_oak",
        "lime",
    );
}

fn deli(w: &mut World) {
    // Staff aisle opens at the west end of the butcher block.
    for (x, stock) in [
        (-45, ["bread"; 3]),
        (-44, ["cooked_beef"; 3]),
        (-43, ["cooked_chicken"; 3]),
        (-42, ["cooked_porkchop"; 3]),
        (-41, ["baked_potato"; 3]),
    ] {
        w.set(x, 69, -430, "smoker[facing=south]");
        w.shelf([x, 70, -430], "south", "dark_oak", stock);
        w.set(x, 71, -430, "green_concrete");
    }
    for (x, item, label) in [
        (-44, "cake", "Bakery"),
        (-43, "heavy_weighted_pressure_plate", "Sandwiches"),
        (
            -42,
            "polished_blackstone_stairs[facing=north]",
            "Order here",
        ),
        (-41, "brewing_stand", "Coffee"),
    ] {
        w.set(x, 69, -428, "stripped_mangrove_wood");
        w.set(x, 70, -428, item);
        w.sign(x, 69, -427, "south", ["", label, "", ""], "birch", "black");
    }
    for (x, lines) in [
        (-44, ["", "ROAST BEEF", "on rye", ""]),
        (-43, ["MacTaggart's", "DELI", "Made to order", ""]),
        (-42, ["", "CHICKEN", "on wheat", ""]),
    ] {
        w.sign(x, 71, -429, "south", lines, "dark_oak", "white");
    }
    for x in [-45, -41] {
        w.set(x, 71, -428, "lantern[hanging=true]");
    }
}
