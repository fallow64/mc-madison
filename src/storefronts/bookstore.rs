//! 711 State Street. The OSM shop polygon wraps behind MOKA on the west.
//! Only the bay between the two concrete piers faces the mall here.
use crate::World;

pub fn detail(w: &mut World) {
    // The rasterized north wall steps south at x=-351. Recess both pairs
    // of doors under the existing overhang, keeping the upper ribbon windows.
    for x in -357..=-352 {
        for y in 64..=66 {
            w.set(x, y, -243, "air");
        }
    }
    for dx in -6_i32..=6 {
        let x = -352 + dx;
        if dx.abs() == 6 {
            for y in 64..=71 {
                w.set(x, y, -242, "smooth_stone");
                if y <= 66 {
                    w.set(x, y, -241, "smooth_stone");
                }
            }
            continue;
        }
        for y in 64..=65 {
            w.set(x, y, -242, "air");
        }
        w.set(x, 66, -242, "red_concrete");
        w.set(x, 66, -241, "red_wool");
        match dx.abs() {
            4 | 5 => {
                let hinge = if dx == -5 || dx == 4 { "left" } else { "right" };
                for (y, half) in [(64, "lower"), (65, "upper")] {
                    w.set(
                        x,
                        y,
                        -241,
                        &format!("dark_oak_door[facing=north,half={half},hinge={hinge}]"),
                    );
                }
                w.set(x, 64, -240, "red_carpet");
            }
            3 => {
                for y in 64..=65 {
                    w.set(x, y, -241, "polished_blackstone");
                }
            }
            _ => {
                for y in 64..=65 {
                    w.set(x, y, -241, "glass");
                }
                w.set(
                    x,
                    64,
                    -240,
                    if dx == 0 {
                        "stripped_birch_wood"
                    } else {
                        "bookshelf"
                    },
                );
                w.set(
                    x,
                    65,
                    -240,
                    match dx.abs() {
                        0 => "potted_red_tulip",
                        1 => "white_carpet",
                        _ => "red_wool",
                    },
                );
                w.set(
                    x,
                    66,
                    -240,
                    if dx.abs() == 1 {
                        "ochre_froglight"
                    } else {
                        "spruce_planks"
                    },
                );
            }
        }
    }
    w.inscription(
        [-351.5, 66.25, -242.04],
        [180., 0.],
        [1.95, 2.1],
        "the university book store",
        "#FFF9EF",
        false,
    );
    for x in [-356., -347.] {
        w.inscription(
            [x, 66.12, -242.04],
            [180., 0.],
            [0.69, 0.77],
            "uwbookstore.com",
            "#FFFFFF",
            false,
        );
    }

    // Low feature tables between the two entry aisles. Leave the east
    // aisle open all the way to the existing stair rail at z=-217.
    for z in [-237, -232] {
        for x in -354..=-350 {
            w.set(x, 64, z, "bookshelf");
            w.set(
                x,
                65,
                z,
                if x == -352 {
                    "red_carpet"
                } else {
                    "spruce_slab"
                },
            );
        }
        w.set(-352, 67, z, "ochre_froglight");
    }

    // Checkout and a staff aisle behind the counter.
    for z in -235..=-230 {
        w.set(-359, 64, z, "stripped_spruce_wood");
    }
    w.set(-359, 65, -235, "potted_fern");
    w.set(-359, 65, -232, "polished_blackstone_stairs[facing=east]");
    w.set(-359, 65, -230, "lantern");

    // Stacks behind the cafe, broken into short runs between the structural
    // columns. The cross aisles connect the reading tables to the entrance.
    for x in [-380, -376, -372, -368, -364, -360, -356, -352] {
        for z0 in [-231, -223] {
            if x == -360 && z0 == -231 {
                continue;
            }
            for z in z0..z0 + 5 {
                for y in 64..=65 {
                    w.set(x, y, z, "bookshelf");
                }
                w.set(x, 66, z, "spruce_slab");
            }
            w.set(x + 2, 67, z0 + 2, "ochre_froglight");
        }
    }
    for x in [-377, -370, -363] {
        for i in 0..3 {
            w.set(x + i, 64, -213, "spruce_planks");
            w.set(
                x + i,
                65,
                -213,
                if i == 1 { "lantern" } else { "white_carpet" },
            );
            if i != 1 {
                w.set(x + i, 64, -214, "dark_oak_stairs[facing=north]");
                w.set(x + i, 64, -212, "dark_oak_stairs[facing=south]");
            }
        }
    }
}
