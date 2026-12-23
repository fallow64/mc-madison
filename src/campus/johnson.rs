//! Ground floors along the south edge of campus. Room layouts are interpretive.
use crate::World;

const LIGHT: &str = "ochre_froglight";
const WOOD: &str = "stripped_dark_oak_wood";
const DESK: &str = "dark_oak_slab[type=top]";

pub(crate) fn detail(w: &mut World) {
    grainger(w);
    conklin(w);
    humanities(w);
}

fn grainger(w: &mut World) {
    // In the Johnson wing the regular ceiling lights land directly on
    // sandstone piers. Move them into the spans between those piers.
    for x in (-718..=-676).step_by(6) {
        for z in (-15..=33).step_by(6) {
            if w.get(x, 70, z) == "cut_sandstone" && w.get(x, 71, z) == LIGHT {
                w.set(x, 71, z, "smooth_quartz");
            }
            for dx in [2, 3] {
                let (u, v) = (x + dx, z - 3);
                if w.get(u, 71, v) == "smooth_quartz"
                    && w.get(u, 70, v) == "air"
                    && w.get(u, 67, v) == "smooth_stone"
                {
                    w.set(u, 71, v, LIGHT);
                }
            }
        }
    }
    // Keep the stone inlay from the street to the atrium clear. On
    // either side, two structural bays make a glazed seminar room.
    for c in [-706, -682] {
        for i in -5i32..=5 {
            if i == 0 {
                continue;
            }
            for y in 68..=70 {
                for x in [c - 6, c + 6] {
                    w.set(
                        x,
                        y,
                        9 + i,
                        if i.abs() == 5 {
                            WOOD
                        } else {
                            "light_gray_stained_glass"
                        },
                    );
                }
                w.set(
                    c + i,
                    y,
                    3,
                    if i.abs() <= 3 && y >= 69 {
                        "smooth_quartz"
                    } else {
                        WOOD
                    },
                );
                if i.abs() != 3 && i.abs() != 4 {
                    w.set(
                        c + i,
                        y,
                        15,
                        if i.abs() == 5 {
                            WOOD
                        } else {
                            "light_gray_stained_glass"
                        },
                    );
                }
            }
        }
        w.set(c - 2, 68, 5, "lectern[facing=north]");
        for dx in [-4, 4] {
            for y in 68..=69 {
                w.set(c + dx, y, 4, "bookshelf");
            }
            w.set(c + dx, 70, 4, "dark_oak_slab");
        }
        // A pair of projection screens split by the central pier.
        for x in [c - 2, c + 2] {
            w.set(x, 71, 4, LIGHT);
            w.set(x, 71, 14, LIGHT);
        }
        w.sign(
            c,
            69,
            16,
            "south",
            [
                "School of",
                "Business",
                "",
                if c == -706 {
                    "Case studies"
                } else {
                    "Group study"
                },
            ],
            "birch",
            "black",
        );
    }
    // Case teaching benches on one side and facing discussion tables
    // on the other. The centre aisle leads straight to the lectern.
    for z in [7, 10, 13] {
        for dx in [-4, -3, -2, 2, 3, 4] {
            w.set(-706 + dx, 68, z - 1, DESK);
            if dx != -3 && dx != 3 {
                w.set(-706 + dx, 68, z, "mangrove_stairs[facing=south]");
            }
        }
    }
    for x in [-685, -679] {
        for z in 7..=11 {
            w.set(x, 68, z, DESK);
            if z % 2 == 1 {
                w.set(x - 1, 68, z, "mangrove_stairs[facing=west]");
                w.set(x + 1, 68, z, "mangrove_stairs[facing=east]");
            }
        }
        w.set(x, 69, 8, "white_carpet");
    }
    // Reference shelves between the first two piers screen the window
    // seats from the entry. Both faces remain usable.
    for x in -687..=-683 {
        w.set(x, 68, 21, WOOD);
        w.set(
            x,
            69,
            21,
            if x == -685 {
                "red_concrete"
            } else {
                "bookshelf"
            },
        );
        w.set(x, 70, 21, if x == -685 { LIGHT } else { "dark_oak_slab" });
    }
    w.set(-685, 71, 20, LIGHT);
    w.sign(
        -685,
        69,
        20,
        "north",
        ["", "Business", "Reference", ""],
        "birch",
        "black",
    );
    for (x, z) in [(-687, 24), (-685, 30)] {
        for dz in -2i32..=2 {
            if dz.abs() == 2 {
                w.set(x, 68, z + dz, WOOD);
                w.set(x, 69, z + dz, "potted_fern");
            } else {
                w.set(x, 68, z + dz, "mangrove_stairs[facing=west]");
                w.set(x + 2, 68, z + dz, "dark_oak_slab");
            }
        }
    }
}

// Unnamed roof footprint on Conklin. Follow the three pairs of windows
// and the jog at the north corner, leaving the furnished rooms intact.
fn conklin(w: &mut World) {
    for (x, z, dx, dz) in (-9..=2)
        .map(|z| (-764, z, 1, 0))
        .chain((-774..=-766).map(|x| (x, -12, 0, -1)))
        .chain((-765..=-763).map(|x| (x, -11, 0, -1)))
        .chain([(-763, -10, 1, 0)])
    {
        let bay = w.get(x, 72, z).ends_with("_stained_glass");
        if bay {
            for y in [71, 75] {
                w.set(x, y, z, "gray_stained_glass");
                w.set(x + dx, y - 1, z + dz, "smooth_quartz_slab[type=top]");
            }
        } else {
            for y in 67..=78 {
                if w.get(x, y, z) == "light_gray_concrete" {
                    w.set(
                        x,
                        y,
                        z,
                        match y {
                            67 => "polished_andesite",
                            68..=69 if (x + z) % 3 == 0 => "stripped_spruce_wood",
                            _ => "bricks",
                        },
                    );
                }
            }
        }
        w.set(x, 70, z, "polished_deepslate");
        w.set(x + dx, 79, z + dz, "smooth_quartz_slab[type=top]");
    }
    // Turn the dark sill around the corner.
    for z in -10..=-7 {
        for x in -763..=-762 {
            if w.get(x, 70, z) == "air" {
                w.set(x, 70, z, "polished_deepslate_slab[type=top]");
            }
        }
    }
    for (x, z) in [(-765, -8), (-771, -8), (-766, 0)] {
        if w.get(x, 70, z) == "oak_planks" {
            w.set(x, 70, z, LIGHT);
        }
    }
}

fn humanities(w: &mut World) {
    // Mosse's long internal glass return faces the east arcade. Open
    // a pair of bays onto the exhibition floor, retaining the transom.
    for z in [-128, -127, -117, -116] {
        let x = if z < -122 { -527 } else { -528 };
        for y in 66..=67 {
            if w.get(x, y, z) == "gray_stained_glass" {
                w.set(x, y, z, "air");
            }
        }
        w.set(x, 69, z, LIGHT);
    }
    // Freestanding walls carry a sequence of abstract lake landscapes
    // in tile. Breaks between them allow walks across the whole hall.
    for (x, z, sky, water) in [
        (-538, -120, "yellow_terracotta", "cyan_terracotta"),
        (-545, -131, "pink_terracotta", "blue_terracotta"),
        (-538, -143, "light_blue_terracotta", "warped_planks"),
    ] {
        for i in -4i32..=4 {
            for y in 66..=68 {
                let paint = match (i, y) {
                    (-4 | 4, _) => "smooth_quartz",
                    (_, 66) => water,
                    (2, 68) => "ochre_froglight",
                    (-3..=-1, 67) | (3, 67) => "dark_prismarine",
                    (0..=2, 67) => "white_terracotta",
                    _ => sky,
                };
                w.set(x, y, z + i, paint);
            }
            if i.abs() <= 2 {
                w.set(
                    x + 5,
                    66,
                    z + i,
                    if i.abs() == 2 {
                        "stripped_spruce_wood"
                    } else {
                        "spruce_slab[type=top]"
                    },
                );
            }
            if i % 3 == 0 {
                for dx in [1, 6] {
                    w.set(x + dx, 69, z + i, "pearlescent_froglight");
                }
            }
        }
    }
    // Sculpture plinths in the gaps, lit from the soffit.
    for (x, z, metal) in [
        (-533, -131, "waxed_weathered_cut_copper"),
        (-549, -118, "waxed_exposed_cut_copper"),
        (-550, -142, "polished_blackstone"),
    ] {
        for dx in 0..=1 {
            w.set(x + dx, 66, z, "smooth_quartz");
            w.set(x + dx, 69, z, "pearlescent_froglight");
        }
        w.set(x, 67, z, metal);
        w.set(x, 68, z, metal);
        w.set(x + 1, 68, z, metal);
    }
}
