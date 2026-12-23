//! Bolz Gallery, second floor. Exhibit list and salvaged climber parts:
//! https://madisonchildrensmuseum.org/exhibits/possible-opolis/
//! https://greenexhibits.org/dream/exhibits_mcm_possible-opolis.php
use crate::World;

const TEAL: &str = "waxed_oxidized_cut_copper";
const MESH: &str = "waxed_oxidized_copper_grate";
const LIGHT: &str = "ochre_froglight";
const RED: &str = "red_concrete";
const WHITE: &str = "smooth_quartz";

pub fn detail(w: &mut World) {
    // Start just inside the paired Pinckney doors. Keep the rainbow carpet,
    // reception desk and the full-height clubhouse ladder in their own bays.
    for i in 0..7 {
        let x = 739 + i;
        for z in -430..=-429 {
            // Leave the headroom and play props in the cubby beneath the top steps.
            let bottom = if i >= 4 { 77 } else { 75 };
            for y in bottom..75 + i {
                w.set(
                    x,
                    y,
                    z,
                    if y == 74 + i {
                        TEAL
                    } else {
                        "stripped_birch_log"
                    },
                );
            }
            w.set(x, 75 + i, z, "bamboo_stairs[facing=east]");
            if (3..6).contains(&i) {
                w.set(x, 81, z, "air");
            }
        }
        for z in [-431, -428] {
            w.set(x, 75 + i, z, TEAL);
            w.set(
                x,
                76 + i,
                z,
                if i % 3 == 0 {
                    LIGHT
                } else {
                    "yellow_stained_glass"
                },
            );
            if (2..6).contains(&i) {
                w.set(x, 82, z, "yellow_stained_glass");
            }
        }
    }
    for z in -430..=-429 {
        w.set(741, 82, z, "yellow_stained_glass");
    }
    // Mixed timber offcuts lead from the landing to the play mat.
    for z in -443..=-429 {
        for x in 745i32..=746 {
            if z >= -431 && x == 745 {
                continue;
            }
            let wood = match (x + z).rem_euclid(4) {
                0 => "acacia_planks",
                1 => "bamboo_mosaic",
                2 => "oak_planks",
                _ => "jungle_planks",
            };
            w.set(x, 81, z, wood);
        }
    }
    for x in 740..=744 {
        w.set(x, 81, -443, "bamboo_mosaic");
        w.set(x, 81, -442, if x == 742 { LIGHT } else { "acacia_planks" });
    }
    climber(w);
    diner(w);
    workshop(w);
}

fn climber(w: &mut World) {
    // Cut the intermediate deck only. A continuous transparent guard surrounds
    // the opening except at the two ends of the reclaimed-wood catwalk.
    for x in 729..=740 {
        for z in -448..=-439 {
            if x == 729 || x == 740 || z == -448 || z == -439 {
                // The bridge turns south here to clear the rooftop stair rail.
                let landing = x == 740 && z == -443;
                if !(-445..=-444).contains(&z) && !landing {
                    w.set(x, 86, z, "light_blue_stained_glass");
                }
            } else {
                w.set(x, 85, z, "air");
                let mat = match (x + z).rem_euclid(5) {
                    _ if x % 5 == 2 && z % 5 == -2 => LIGHT,
                    0 => "cyan_wool",
                    1 => "light_blue_wool",
                    _ => "blue_wool",
                };
                w.set(x, 81, z, mat);
            }
        }
    }
    for x in 730..=739 {
        for z in -445..=-444 {
            w.set(
                x,
                85,
                z,
                match x % 4 {
                    0 => MESH,
                    1 => "acacia_planks",
                    2 => "bamboo_mosaic",
                    _ => "spruce_planks",
                },
            );
        }
        for z in [-446, -443] {
            w.set(x, 85, z, TEAL);
            w.set(x, 86, z, "oak_fence[east=true,west=true]");
            if x == 733 || x == 736 {
                for y in 87..=88 {
                    w.set(x, y, z, "iron_chain");
                }
            }
        }
    }
    // Broad slide-shaped stair wraps round the west tower to the bridge.
    for z in -442..=-441 {
        for i in 0..4 {
            w.set(735 - i, 82 + i, z, "waxed_cut_copper_stairs[facing=west]");
        }
        for x in 730..=731 {
            w.set(x, 85, z, "bamboo_mosaic");
        }
    }
    for x in 730..=732 {
        w.set(x, 86, -443, "air");
    }
    for x in 730..=735 {
        let y = 82 + (735 - x).min(3);
        w.set(x, y, -440, "orange_concrete");
        w.set(x, y + 1, -440, "yellow_stained_glass");
        if x >= 733 {
            w.set(x, y, -443, "orange_concrete");
        }
    }
    for (x, z) in [
        (730, -446),
        (730, -443),
        (732, -440),
        (736, -443),
        (739, -443),
        (739, -446),
    ] {
        for y in 82..=88 {
            w.set(
                x,
                y,
                z,
                match y {
                    82 | 85 => TEAL,
                    88 => LIGHT,
                    _ => "stripped_mangrove_log",
                },
            );
        }
    }
    // Suspended striped Lake Michigan buoy, with a lamp and a mooring line.
    for (i, m) in [
        "iron_chain",
        RED,
        WHITE,
        RED,
        "yellow_concrete",
        LIGHT,
        "iron_chain",
    ]
    .iter()
    .enumerate()
    {
        w.set(734, 82 + i as i32, -447, m);
    }
    for (x, z) in [(733, -447), (735, -447), (734, -446), (734, -448)] {
        w.set(x, 84, z, "red_concrete");
    }
    // Walk through the salvaged three-wheeler. Its open sides frame the room.
    for x in 737..=739 {
        for z in -446..=-443 {
            w.set(x, 88, z, if x == 738 { LIGHT } else { "lime_concrete" });
            if z == -446 || z == -443 {
                w.set(
                    x,
                    85,
                    z,
                    if x == 737 {
                        "black_concrete"
                    } else {
                        "lime_concrete"
                    },
                );
                w.set(x, 86, z, if x == 739 { LIGHT } else { "lime_concrete" });
                if x != 738 {
                    w.set(x, 87, z, "cyan_stained_glass");
                }
            }
        }
    }
    w.set(739, 85, -444, "black_concrete");
    for z in [-447, -442] {
        w.set(
            737,
            85,
            z,
            if z == -447 {
                "stone_button[face=wall,facing=north]"
            } else {
                "stone_button[face=wall,facing=south]"
            },
        );
    }
    // Second ascent from the mat, exiting through the driver's side.
    for y in 82..=85 {
        w.set(738, y, -448, TEAL);
        w.set(738, y, -447, "ladder[facing=south]");
    }
    w.set(738, 86, -446, "air");
}

fn diner(w: &mut World) {
    // Checker tile, soda fountain taps and a candy-striped lunch counter.
    for z in -444..=-434 {
        for x in 747..=752 {
            w.set(
                x,
                81,
                z,
                if (x + z) % 2 == 0 {
                    WHITE
                } else {
                    "polished_blackstone"
                },
            );
        }
        if z <= -436 {
            w.set(
                752,
                82,
                z,
                match z {
                    -443 | -442 => "smoker[facing=west]",
                    -438 => "water_cauldron[level=3]",
                    -440 => "crafting_table",
                    _ => TEAL,
                },
            );
            w.set(752, 84, z, if z % 3 == 0 { LIGHT } else { "iron_block" });
        }
    }
    for z in -443..=-436 {
        w.set(749, 82, z, if z % 2 == 0 { RED } else { WHITE });
        w.set(
            749,
            84,
            z,
            if z % 2 == 0 { "red_wool" } else { "white_wool" },
        );
        if z % 2 == 0 {
            w.set(747, 82, z, "red_nether_brick_stairs[facing=west]");
        }
    }
    for z in [-443, -436] {
        w.set(749, 83, z, "iron_bars");
    }
    w.set(749, 83, -442, "cake");
    w.set(749, 83, -439, "pink_candle_cake");
    w.set(749, 83, -437, "flower_pot");
    for (z, m) in [
        (-441, "pink_concrete"),
        (-440, "white_concrete"),
        (-439, "brown_concrete"),
    ] {
        w.set(752, 83, z, m);
        w.set(751, 83, z, "tripwire_hook[facing=west]");
    }
}

fn workshop(w: &mut World) {
    // Keep the original seven stacks as the relief face of a studded building
    // wall. Fill behind them with interlocking shapes and add a work island.
    for (i, row) in ["ccyyrrb", "cyygrbb", "ccgggpp"].iter().enumerate() {
        for (j, c) in row.bytes().enumerate() {
            let x = 738 + j as i32;
            let y = 84 - i as i32;
            w.set(
                x,
                y,
                -441,
                match c {
                    b'c' => "cyan_concrete",
                    b'y' => "yellow_concrete",
                    b'r' => RED,
                    b'b' => "blue_concrete",
                    b'g' => "lime_concrete",
                    _ => "purple_concrete",
                },
            );
            let z = if w.get(x, y, -440) == "air" {
                -440
            } else {
                -439
            };
            w.set(x, y, z, "birch_button[face=wall,facing=south]");
        }
    }
    for x in 738..=744 {
        w.set(
            x,
            82,
            -436,
            if x % 2 == 0 {
                "crafting_table"
            } else {
                "bamboo_mosaic"
            },
        );
    }
    for (x, m) in [
        (738, "warped_stairs[facing=east]"),
        (740, "bamboo_slab"),
        (741, "mangrove_stairs[facing=west]"),
        (744, "purpur_slab"),
    ] {
        w.set(x, 83, -436, m);
    }
    // Wayback console. Match the lower lamps to the lit pattern overhead.
    // Each switch directly powers its own lamp, with no clock or wiring.
    for x in 735..=743 {
        w.set(x, 81, -451, TEAL);
        if x % 2 == 0 {
            for y in 82..=84 {
                w.set(x, y, -451, "stripped_dark_oak_log");
            }
        } else {
            w.set(x, 82, -451, "note_block");
            w.set(x, 83, -451, "redstone_lamp");
            w.set(x, 83, -450, "lever[face=wall,facing=south]");
            w.set(
                x,
                84,
                -451,
                if matches!(x, 735 | 739 | 741) {
                    LIGHT
                } else {
                    "brown_stained_glass"
                },
            );
        }
    }
}
