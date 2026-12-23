//! Madtown Wash, 220 N Bassett. The shop runs diagonally away from
//! the door. Step the machines in threes to give each drum a flat face.
use crate::World;

const TEAL: &str = "cyan_concrete";
const WHITE: &str = "smooth_quartz";

pub(super) fn detail(w: &mut World) {
    // Inside edges of the existing shell, north to south. Leave the
    // shared wall with the next building and the flat roof intact.
    let spans = [
        (-15, -14),
        (-16, -14),
        (-17, -13),
        (-19, -12),
        (-20, -11),
        (-20, -10),
        (-19, -9),
        (-18, -8),
        (-17, -7),
        (-16, -6),
        (-15, -5),
        (-14, -4),
        (-13, -5),
        (-12, -6),
        (-11, -7),
        (-11, -8),
        (-10, -9),
    ];
    for (i, (left, right)) in spans.into_iter().enumerate() {
        let z = 81 + i as i32;
        for x in left..=right {
            let tile = match (x, z) {
                (-14..=-12, 83..=84) => "blue_wool",
                _ if (x + z) % 2 == 0 => "quartz_bricks",
                _ => "smooth_stone",
            };
            w.set(x, 61, z, tile);
            w.set(x, 62, z, "air");
            w.set(x, 63, z, "air");
            w.set(x, 65, z, WHITE);
        }
    }
    for (x, z) in [(-17, 84), (-14, 87), (-11, 90), (-8, 93)] {
        for dx in -1..=1 {
            w.set(x + dx, 65, z, "sea_lantern");
        }
    }
    frontage(w);
    machines(w);
    change(w);
    folding(w);
}

fn frontage(w: &mut World) {
    // Complete the landing across the planting strip to the sidewalk.
    for (x, z) in [(-12, 82), (-11, 83)] {
        w.set(x, 61, z, "polished_andesite");
    }
    // A striped, shallow canopy steps along the street side only.
    for z in 81..=91 {
        let x = (z - 95).max(-13);
        if z != 83 {
            let pier = matches!(z, 82 | 84 | 86 | 89);
            for y in 62..=63 {
                w.set(x, y, z, if pier { TEAL } else { "glass" });
            }
            w.set(x, 64, z, if pier { "sea_lantern" } else { TEAL });
        }
        let awning = if z % 2 == 0 {
            "prismarine_brick_slab[type=top]"
        } else {
            "smooth_quartz_slab[type=top]"
        };
        w.set(x + 1, 64, z, awning);
        w.set(x + 2, 64, z, awning);
    }
    for (y, half) in [(62, "lower"), (63, "upper")] {
        w.set(
            -12,
            y,
            83,
            &format!("oak_door[facing=west,half={half},hinge=left,open=true]"),
        );
    }
    w.sign(
        -10,
        63,
        84,
        "east",
        ["220 N Bassett", "MADTOWN", "WASH", "6 AM - 9 PM"],
        "warped",
        "white",
    );
    for (x, z) in [(-8, 86), (-5, 89)] {
        w.banner(
            x,
            63,
            z,
            "east",
            "blue",
            &[
                ("circle", "white"),
                ("flow", "light_blue"),
                ("stripe_bottom", "yellow"),
            ],
        );
    }
    // Two seats by the front windows with a little table between.
    for (x, z) in [(-11, 85), (-10, 86)] {
        w.set(x, 62, z, "bamboo_stairs[facing=east]");
    }
    w.set(-9, 62, 87, "bamboo_slab[type=top]");
    w.set(-9, 63, 87, "potted_azalea_bush");
}

fn machines(w: &mut World) {
    // Cool wash, warm dry. The flower behind the roundel leaves a
    // metal rim, with the flow pattern visible through the door.
    for (start, z) in [(-20, 87), (-17, 90), (-14, 93), (-11, 96)] {
        let (band, drum, label) = if z <= 90 {
            ("cyan", "light_blue", "WASH")
        } else {
            ("orange", "yellow", "DRY")
        };
        for i in 0..3 {
            let x = start + i;
            // Close off the wedge behind the bank up to the side wall.
            for dz in 0..=if z == 96 { 0 } else { i } {
                for y in 62..=64 {
                    w.set(x, y, z + dz, if y == 64 { TEAL } else { WHITE });
                }
            }
            w.set(x, 62, z, "iron_block");
            w.set(x, 63, z, "iron_block");
            w.banner(
                x,
                63,
                z - 1,
                "north",
                "white",
                &[
                    ("flower", "gray"),
                    ("border", "white"),
                    ("circle", "black"),
                    ("flow", drum),
                    ("stripe_top", band),
                    ("stripe_bottom", "light_gray"),
                ],
            );
            if i == 1 {
                w.sign(
                    x,
                    64,
                    z - 1,
                    "north",
                    ["", label, "COINS ONLY", ""],
                    "warped",
                    "white",
                );
            } else {
                w.set(x, 64, z - 1, "iron_trapdoor[facing=north,open=true]");
            }
        }
    }
}

fn change(w: &mut World) {
    // Change and detergent just inside the door.
    for x in -16..=-14 {
        w.set(x, 62, 82, TEAL);
        w.set(x, 64, 82, WHITE);
    }
    w.shelf(
        [-16, 63, 82],
        "south",
        "birch",
        ["glass_bottle", "bone_meal", "light_blue_dye"],
    );
    w.shelf(
        [-15, 63, 82],
        "south",
        "birch",
        ["white_dye", "blue_dye", "glass_bottle"],
    );
    w.set(-14, 63, 82, "yellow_concrete");
    w.set(
        -14,
        63,
        83,
        "polished_blackstone_button[face=wall,facing=south]",
    );
    w.sign(
        -14,
        64,
        83,
        "south",
        ["", "CHANGE", "Quarters", ""],
        "birch",
        "black",
    );
}

fn folding(w: &mut World) {
    for (start, z, towel) in [(-11, 89, "yellow_carpet"), (-7, 92, "pink_carpet")] {
        for x in start..=start + 2 {
            w.set(x, 62, z, "smooth_quartz_slab[type=top]");
        }
        w.set(start, 62, z, "bamboo_planks");
        w.set(start, 63, z, towel);
        w.set(start + 2, 62, z, "bamboo_planks");
        w.set(start + 2, 63, z, "white_carpet");
        w.set(start + 3, 62, z, "composter[level=0]");
    }
    w.set(-7, 62, 95, TEAL);
    w.set(-7, 64, 95, WHITE);
    w.shelf(
        [-7, 63, 95],
        "north",
        "birch",
        ["leather_boots", "leather_chestplate", "leather_helmet"],
    );
    w.sign(
        -7,
        64,
        94,
        "north",
        ["", "LOST & FOUND", "", ""],
        "birch",
        "black",
    );
}
