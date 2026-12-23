//! University Square on East Campus Mall. The parking footprint overlaps
//! the retail podium. Keep the upper decks and replace the two low half
//! levels along the west wall with a single row of full-height shop bays.
use crate::World;

const INK: &str = "polished_blackstone";
const STONE: &str = "polished_andesite";
const TILE: &str = "smooth_quartz";
const GLOW: &str = "ochre_froglight";
const LAMP: &str = "lantern[hanging=true]";
const REGISTER: &str = "polished_blackstone_stairs[facing=west]";

pub(crate) fn detail(w: &mut World) {
    // Party walls and setback changes follow the surveyed returns. The
    // entrance between pitaya and Walgreens leads up to the parking deck.
    for (x, north, south, door, name, band, ink, floor) in [
        (
            -454,
            -52,
            -41,
            -46,
            "VALENTIA   COFFEE",
            "brown_terracotta",
            "#FFE7BA",
            "spruce_planks",
        ),
        (
            -455,
            -41,
            -30,
            -36,
            "U.S. Bank",
            "blue_terracotta",
            "#FFFFFF",
            "polished_diorite",
        ),
        (
            -454,
            -30,
            -18,
            -23,
            "Milio's   Sandwiches",
            "red_concrete",
            "#FFFFD4",
            "birch_planks",
        ),
        (
            -455,
            -18,
            3,
            -7,
            "A V E D A     I N S T I T U T E",
            "black_concrete",
            "#FFF9EB",
            "pale_oak_planks",
        ),
        (
            -461,
            3,
            13,
            7,
            "p i t a y a",
            "white_terracotta",
            "#72283E",
            "birch_planks",
        ),
        (
            -458,
            13,
            22,
            17,
            "University Square",
            "cyan_terracotta",
            "#FFFFFF",
            "smooth_stone",
        ),
        (
            -457,
            22,
            37,
            30,
            "Walgreens",
            "red_concrete",
            "#FFFFFF",
            TILE,
        ),
        (
            -458,
            37,
            48,
            41,
            "ANYTIME   FITNESS",
            "purple_terracotta",
            "#FFFFFF",
            "gray_concrete",
        ),
    ] {
        for z in north..=south {
            let end = z == north || z == south;
            let entry = z == door || z == door + 1;
            let jamb = z == door - 1 || z == door + 2;
            for a in x..=-439 {
                for y in 65..=70 {
                    let block = if y == 65 {
                        if a == x || end { STONE } else { floor }
                    } else if y == 70 {
                        if a == x {
                            STONE
                        } else if (a - x) % 5 == 2 && (z - north) % 4 == 2 {
                            GLOW
                        } else if north == -52 || north == 3 {
                            "stripped_oak_wood"
                        } else {
                            "smooth_stone"
                        }
                    } else if a == -439 {
                        "white_concrete"
                    } else if end {
                        if matches!(z, -52 | 48)
                            && (1..12).contains(&(a - x))
                            && (a - x) % 4 != 0
                            && y < 69
                        {
                            "glass"
                        } else if a <= x + 1 {
                            "bricks"
                        } else {
                            "white_terracotta"
                        }
                    } else if a == x && !entry {
                        if jamb || y == 69 { INK } else { "glass" }
                    } else if a == x + 1 && entry && y >= 68 {
                        if y == 68 { "glass" } else { GLOW }
                    } else {
                        "air"
                    };
                    w.set(a, y, z, block);
                }
            }
            if !end {
                w.set(x - 1, 69, z, band);
                w.set(x - 1, 70, z, "polished_andesite_slab");
                w.set(x - 2, 69, z, band);
                if entry || jamb || matches!(north, -52 | -30 | 3 | 13) {
                    w.set(
                        x - 2,
                        68,
                        z,
                        if jamb {
                            LAMP
                        } else {
                            "polished_blackstone_slab[type=top]"
                        },
                    );
                }
                if entry && north != 3 {
                    let hinge = if z == door { "left" } else { "right" };
                    for (y, half) in [(66, "lower"), (67, "upper")] {
                        w.set(
                            x + 1,
                            y,
                            z,
                            &format!(
                                "dark_oak_door[facing=east,hinge={hinge},half={half},open=true]"
                            ),
                        );
                    }
                    // Recess the entrance mat so it clears the two-block lintel.
                    w.set(x + 2, 65, z, "black_wool");
                }
            }
        }
        // The sign must be on the outermost edge of the canopy. A
        // projecting lip can hide the letters from eye level, even when
        // they are a whole block higher than the overhang.
        w.inscription(
            [x as f64 - 2.035, 69.12, (north + south + 1) as f64 / 2.],
            [90., 0.],
            [if south - north <= 10 { 2.85 } else { 3.25 }, 3.05],
            name,
            ink,
            false,
        );
    }
    // Trim only the protruding corners of the old deck. Keep the
    // recessed entrance canopies above the glass.
    for (x, start, end) in [(-456, 1, 2), (-462, 11, 13)] {
        for z in start..=end {
            for y in 66..=68 {
                w.set(x, y, z, "air");
            }
            w.set(x, 65, z, "smooth_stone");
        }
    }
    for z in -52..=48 {
        let x = match z {
            -52..=-35 | -30..=-18 => -454,
            -34..=-31 | -17..=0 => -455,
            1..=2 => -456,
            3..=13 => -461,
            14..=19 | 38..=48 => -458,
            20..=22 => -455,
            _ => -457,
        };
        // Thin masonry piers carry the top trim. Dark louvres screen
        // the deck openings. Keep the tower window bays above the shops.
        for y in 71..=75 {
            let pier =
                matches!(z, -52 | -41 | -30 | -18 | 2 | 3 | 13 | 19 | 22 | 37 | 48) || z % 6 == 0;
            w.set(
                x,
                y,
                z,
                if pier {
                    "bricks"
                } else if y == 73 {
                    STONE
                } else if matches!(z, 3..=13 | 23..=47) {
                    "gray_stained_glass"
                } else if y == 71 || y == 74 {
                    "polished_deepslate_slab"
                } else {
                    "iron_bars"
                },
            );
        }
        w.set(x - 1, 76, z, "polished_andesite_slab[type=top]");
    }

    // Low planter boxes stay on the shop side of the tree grates and
    // bike stands, away from the band of dark paving down the mall.
    for (x, z) in [(-457, -14), (-457, -1), (-463, 4), (-459, 26), (-460, 46)] {
        for i in 0..=1 {
            w.set(x, 66, z + i, "stripped_spruce_log[axis=z]");
            w.set(
                x,
                67,
                z + i,
                if i == 0 {
                    "flowering_azalea_leaves[persistent=true]"
                } else {
                    "azalea_leaves[persistent=true]"
                },
            );
        }
    }
    food(w);
    services(w);
    retail(w);
    // End the stair flush with the first deck. Open its landing under
    // the next slab and fill beneath the steps.
    for z in 17..=18 {
        for x in -448..=-446 {
            for y in 71..=72 {
                w.set(x, y, z, "air");
            }
        }
        for i in 1..=5 {
            for y in 66..65 + i {
                w.set(-454 + i, y, z, STONE);
            }
            for y in 65 + i..=(68 + i).min(72) {
                w.set(
                    -454 + i,
                    y,
                    z,
                    if y == 65 + i {
                        "polished_andesite_stairs[facing=east]"
                    } else {
                        "air"
                    },
                );
            }
        }
    }
}

fn table(w: &mut World, x: i32, z: i32) {
    for (a, face) in [(-1, "north"), (1, "south")] {
        w.set(x, 66, z + a, &format!("spruce_stairs[facing={face}]"));
    }
    w.set(x, 66, z, "dark_oak_fence");
    w.set(x, 67, z, "white_carpet");
}

fn food(w: &mut World) {
    for z in [-49, -43, -27, -20] {
        table(w, -451, z);
        table(w, -447, z);
        w.set(-451, 69, z, "iron_chain");
        w.set(-451, 68, z, LAMP);
    }
    // Sidewalk seating between the grates and the corner glazing.
    for z in [-49, -43, -25] {
        table(w, -457, z);
    }
    for (start, coffee) in [(-50, true), (-28, false)] {
        for i in 0..7 {
            let z = start + i;
            w.set(
                -444,
                66,
                z,
                if coffee {
                    "stripped_spruce_wood"
                } else {
                    "mangrove_planks"
                },
            );
            let top = match i {
                0 => "potted_fern",
                1 => REGISTER,
                2 => "heavy_weighted_pressure_plate",
                3 if coffee => "cake",
                3 => "sea_pickle[pickles=4,waterlogged=false]",
                4 | 5 => "glass",
                _ => "flower_pot",
            };
            w.set(-444, 67, z, top);
            w.set(-440, 66, z, "barrel[facing=west]");
            let stock = if coffee {
                ["cookie", "honey_bottle", "pumpkin_pie"]
            } else {
                ["bread", "cooked_beef", "carrot"]
            };
            w.shelf([-440, 68, z], "west", "spruce", stock);
            w.set(
                -440,
                67,
                z,
                if i % 3 == 0 {
                    "brewing_stand"
                } else {
                    "flower_pot"
                },
            );
            w.set(-444, 69, z, if i % 3 == 0 { LAMP } else { "air" });
        }
    }
}

fn services(w: &mut World) {
    // Teller windows, a walk-up ATM and a waiting bench.
    for z in -40..=-34 {
        w.set(-446, 66, z, "stripped_oak_wood");
        w.set(
            -446,
            67,
            z,
            if z % 3 == 0 { REGISTER } else { "glass_pane" },
        );
        w.set(-446, 68, z, "glass_pane");
        w.set(-440, 67, z, "iron_block");
        w.set(-441, 67, z, "stone_button[face=wall,facing=west]");
    }
    for z in -34..=-32 {
        w.set(-452, 66, z, "dark_oak_stairs[facing=west]");
    }
    for (y, b) in [
        (66, INK),
        (67, "observer[facing=west]"),
        (68, "blue_concrete"),
    ] {
        w.set(-455, y, -39, b);
    }
    w.sign(
        -456,
        68,
        -39,
        "west",
        ["", "ATM", "", ""],
        "dark_oak",
        "white",
    );

    // Salon stations in two rows with mirror lights and wash basins.
    for z in [-15, -11, -3, 1] {
        for x in [-450, -443] {
            w.set(x - 2, 66, z, REGISTER);
            w.set(x, 66, z, "water_cauldron[level=3]");
            w.set(x, 67, z, "light_blue_stained_glass");
            w.set(x, 68, z, GLOW);
            w.set(x, 66, z - 1, "birch_planks");
            w.set(x, 67, z - 1, "white_candle[candles=3]");
            w.set(x, 67, z + 1, "bookshelf");
            w.set(x, 66, z + 1, "birch_planks");
            w.set(x, 68, z + 1, "potted_bamboo");
        }
    }
    for z in -9..=-5 {
        w.set(-446, 66, z, "stripped_dark_oak_wood");
        w.set(-446, 67, z, if z == -7 { REGISTER } else { "white_carpet" });
    }
    // East-facing treadmills and free weights.
    for x in [-455, -451, -447, -443] {
        for z in [39, 45] {
            w.set(x, 66, z, "polished_blackstone_slab");
            w.set(x + 1, 66, z, "polished_blackstone_slab");
            w.set(x + 2, 66, z, "iron_bars");
            w.set(x + 2, 67, z, REGISTER);
        }
        w.set(x, 69, 43, "sea_lantern");
    }
    for x in [-453, -447] {
        for a in -1..=1 {
            w.set(
                x + a,
                66,
                47,
                if a == 0 {
                    "iron_chain[axis=x]"
                } else {
                    "anvil"
                },
            );
        }
    }
}

fn retail(w: &mut World) {
    // The projecting boutique has a pair of dressed windows. Banners
    // hung below a rail read as fabric against the pale timber.
    for z in [5, 10] {
        for (i, color) in ["pink", "cyan", "white", "red", "yellow"]
            .iter()
            .enumerate()
        {
            let x = -455 + i as i32;
            w.set(x, 68, z, "stripped_spruce_log[axis=x]");
            w.banner(x, 68, z + 1, "south", color, &[("stripe_bottom", "white")]);
            if i == 0 || i == 4 {
                w.set(x, 69, z, "iron_chain");
            }
        }
        for x in -448..=-446 {
            w.set(x, 66, z, "birch_planks");
            w.set(
                x,
                67,
                z,
                if x == -447 {
                    "pink_carpet"
                } else {
                    "cyan_carpet"
                },
            );
        }
    }
    for z in 6..=10 {
        w.set(-443, 66, z, "stripped_oak_wood");
        w.set(-443, 67, z, if z == 7 { REGISTER } else { "pink_carpet" });
    }
    // Face the two centre runs toward the prescription desk aisle.
    // End shelves look west toward the shopfront, so the first thing
    // seen from the door is merchandise, not a row of cabinet backs.
    for (z, face, accent, stock) in [
        (
            24,
            "south",
            "orange_concrete",
            ["pumpkin_pie", "cookie", "bread"],
        ),
        (
            28,
            "south",
            "red_concrete",
            ["honey_bottle", "glass_bottle", "honey_bottle"],
        ),
        (33, "north", "cyan_concrete", ["paper", "book", "paper"]),
        (
            36,
            "north",
            "green_concrete",
            ["apple", "carrot", "melon_slice"],
        ),
    ] {
        for x in -452..=-447 {
            let end = x == -452;
            w.set(x, 66, z, if end { accent } else { "polished_diorite" });
            w.shelf([x, 67, z], if end { "west" } else { face }, "spruce", stock);
            if end {
                w.set(x, 68, z, "smooth_quartz_slab");
            } else {
                w.set(
                    x,
                    68,
                    z,
                    if x % 2 == 0 {
                        "white_carpet"
                    } else {
                        "light_gray_carpet"
                    },
                );
            }
        }
    }
    for z in [28, 33] {
        for x in -452..=-447 {
            let back = if z == 28 { 27 } else { 34 };
            w.set(x, 66, back, "polished_diorite");
            w.shelf(
                [x, 67, back],
                if z == 28 { "north" } else { "south" },
                "spruce",
                ["cookie", "honey_bottle", "cookie"],
            );
            w.set(x, 68, back, "red_carpet");
        }
        for x in [-452, -448] {
            w.set(x, 69, z, "sea_lantern");
        }
    }
    for x in -455..=-444 {
        for z in [29, 32] {
            w.set(x, 65, z, "polished_diorite");
        }
    }
    for z in 25..=34 {
        w.set(-443, 66, z, TILE);
        w.set(
            -443,
            67,
            z,
            if matches!(z, 26 | 33) {
                REGISTER
            } else if z == 29 {
                "flower_pot"
            } else {
                "red_carpet"
            },
        );
        w.shelf(
            [-440, 67, z],
            "west",
            "birch",
            ["glass_bottle", "honey_bottle", "glass_bottle"],
        );
        w.set(-440, 66, z, "barrel[facing=west]");
        w.set(-440, 68, z, "red_concrete");
    }
    w.inscription(
        [-440.04, 68.18, 30.],
        [90., 0.],
        [2.5, 2.5],
        "PHARMACY",
        "#FFFFFF",
        false,
    );
}

/// Join the shopfront to the glazed public walk after street fixtures
/// have cut the north-south passage. Keep all three lanes clear.
pub(crate) fn arcade(w: &mut World) {
    for z in 4..=12 {
        let entry = matches!(z, 7 | 8);
        let post = matches!(z, 6 | 9);
        for x in [-461, -457] {
            for y in 66..=68 {
                let b = if entry {
                    if y == 68 { GLOW } else { "air" }
                } else if post {
                    INK
                } else if x == -461 {
                    "air"
                } else {
                    "glass"
                };
                w.set(x, y, z, b);
            }
            w.set(x, 69, z, "stripped_oak_wood");
        }
        if entry {
            let hinge = if z == 7 { "left" } else { "right" };
            for (y, half) in [(66, "lower"), (67, "upper")] {
                w.set(
                    -457,
                    y,
                    z,
                    &format!("dark_oak_door[facing=east,hinge={hinge},half={half},open=true]"),
                );
            }
            w.set(-456, 65, z, "pink_wool");
        }
    }
    for z in [5, 10, 12] {
        w.set(-456, 66, z, TILE);
        w.shelf(
            [-456, 67, z],
            "west",
            "birch",
            ["leather_boots", "leather_chestplate", "leather_helmet"],
        );
        w.set(-456, 69, z, LAMP);
    }
}
