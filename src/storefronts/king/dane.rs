//! Great Dane, 123 E Doty. Dimensions from the OSM building and garden
//! rings. Corner blade and paired bays from the pub's GreatDane062321237-1
//! exterior photograph (linked by the OSM pub node).
use super::{BULB, CREAM, World, front};

const TEAL: &str = "dark_prismarine";
const FRAME: &str = "dark_oak_planks";
const SASH: &str = "light_gray_stained_glass";
const LAMP: &str = "lantern[hanging=true]";

pub(super) fn detail(w: &mut World) {
    let g = w.ground(1091, -172);
    pool_hall(w, g);
    doty(w, w.ground(1077, -166));
    blade(w, g);
    garden(w);
}

fn pool_hall(w: &mut World, g: i32) {
    // The lower, cream-coloured wing turns the corner onto King. Leave
    // the existing basement rails and the street tree at 1102 in place.
    for x in 1084..=1102 {
        let bay = (x - 1084) % 4;
        let window = bay == 1 || bay == 2;
        for h in 1..=8 {
            let b = match h {
                1 if window => FRAME,
                2..=3 if window => SASH,
                1..=3 if bay == 0 => "stripped_dark_oak_log",
                4 => FRAME,
                6..=7 if bay == 1 => SASH,
                _ => CREAM,
            };
            w.set(x, g + h, -171, b);
        }
        if x == 1102 {
            continue;
        }
        for (h, b) in [
            (4, "dark_oak_slab[type=top]"),
            (5, "smooth_sandstone_slab"),
            (
                8,
                if bay == 1 {
                    "cut_sandstone"
                } else {
                    "smooth_sandstone_stairs[facing=south,half=top]"
                },
            ),
            (9, "dark_oak_slab"),
        ] {
            if w.get(x, g + h, -172) == "air" {
                w.set(x, g + h, -172, b);
            }
        }
        if (1092..=1095).contains(&x) {
            w.set(x, g + 4, -172, FRAME);
        }
        if bay == 0 && x > 1084 {
            w.set(x, g + 4, -172, FRAME);
            w.set(x, g + 3, -172, LAMP);
        }
        if bay == 1 && w.get(x, g + 7, -169) == "air" {
            w.set(x, g + 7, -169, LAMP);
        }
    }
    front(
        w,
        1094.,
        g as f64 + 4.07,
        -172,
        [2.15, 2.9],
        "GREAT DANE",
        "#FFE4B3",
    );
    // Green baize and suspended lights just inside the tall windows.
    for x in [1087, 1099] {
        let clear =
            (x..x + 4).all(|i| (-168..=-167).all(|z| (1..=3).all(|h| w.get(i, g + h, z) == "air")));
        if !clear {
            continue;
        }
        for i in x..x + 4 {
            for z in -168..=-167 {
                w.set(i, g + 1, z, "green_wool");
            }
            for (z, facing) in [(-169, "north"), (-166, "south")] {
                rail(w, i, g + 1, z, facing);
            }
            w.set(
                i,
                g + 3,
                -168,
                if i == x || i == x + 3 {
                    LAMP
                } else {
                    "dark_oak_slab[type=top]"
                },
            );
        }
        for z in -168..=-167 {
            rail(w, x - 1, g + 1, z, "west");
            rail(w, x + 4, g + 1, z, "east");
        }
    }
}

fn rail(w: &mut World, x: i32, y: i32, z: i32, face: &str) {
    if w.get(x, y, z) == "air" {
        w.set(
            x,
            y,
            z,
            &format!("dark_oak_trapdoor[facing={face},open=true]"),
        );
    }
}

fn doty(w: &mut World, g: i32) {
    // The existing door and address plate are on x+z=912 and 911.
    // Replace the striped canopy, keeping both in their surveyed positions.
    for x in 1073..=1081 {
        let z = 912 - x;
        w.set(x, g + 3, z - 1, TEAL);
        w.set(x, g + 3, z - 2, TEAL);
        if x != 1077 {
            let material = if matches!(x, 1074 | 1076 | 1079 | 1080) {
                SASH
            } else {
                FRAME
            };
            w.set(x, g + 1, z, material);
            w.set(x, g + 2, z, material);
        }
    }
    // A recessed light in the underside of the canopy marks the turn
    // into the diagonal entrance without lowering the headroom.
    w.set(1077, g + 3, -166, BULB);
    w.inscription(
        [1076.96, g as f64 + 3.17, -167.04],
        [135., 0.],
        [2.32, 2.25],
        "THE GREAT DANE PUB & BREWING CO.",
        "#FFF4D6",
        false,
    );
    // Each three-sided oriel has a cast-metal skirt, dark timber mullions
    // and a shallow projecting cornice under the third-floor parapet.
    for cx in [1075, 1079] {
        let cz = 912 - cx;
        for dx in -2..=0 {
            for dz in -2..=0 {
                if dx + dz > -2 {
                    continue;
                }
                let x = cx + dx;
                let z = cz + dz;
                for h in 4..=11 {
                    let b = match h {
                        4 | 8 => TEAL,
                        7 => "waxed_cut_copper",
                        11 => "dark_prismarine_slab",
                        _ if dx == -2 && dz == -2 => "stripped_dark_oak_log",
                        _ => SASH,
                    };
                    w.set(x, g + h, z, b);
                }
            }
        }
        for h in [5, 9] {
            for dx in -1..=1 {
                let x = cx + dx;
                w.set(x, g + h, 912 - x, SASH);
                w.set(x, g + h + 1, 912 - x, SASH);
            }
            w.set(cx, g + h + 1, cz - 1, BULB);
        }
    }
}

fn blade(w: &mut World, g: i32) {
    // A double-sided vertical sign at the hinge between the two wings.
    for h in 4..=11 {
        w.set(1084, g + h, -172, "pearlescent_froglight");
    }
    w.set(1084, g + 12, -172, "red_nether_brick_slab");
    for x in [1083, 1085] {
        w.set(x, g + 4, -172, "pearlescent_froglight");
    }
    for (x, z, yaw) in [(1084.5, -172.04, 180.), (1083.96, -171.5, 90.)] {
        w.inscription(
            [x, g as f64 + 5.14, z],
            [yaw, 0.],
            [4.42, 3.88],
            "B\nR\nE\nW\nP\nU\nB",
            "#9F1726",
            false,
        );
    }
    front(
        w,
        1084.5,
        g as f64 + 4.1,
        -172,
        [3.6, 3.25],
        "POOL",
        "#9F1726",
    );
}

fn garden(w: &mut World) {
    // Between the rear wall, the alley and the two mature trees. The
    // grade drops a block towards the centre of the courtyard.
    for (x, z) in [(1084, -139), (1096, -137), (1100, -135)] {
        let g = w.ground(x, z);
        let clear = (x - 1..=x + 1).all(|i| {
            (z..=z + 1).all(|k| {
                w.ground(i, k) == g
                    && w.get(i, g, k) == "grass_block"
                    && w.get(i, g + 1, k) == "air"
                    && w.get(i, g + 2, k) == "air"
            })
        });
        if !clear {
            continue;
        }
        for k in z..=z + 1 {
            w.set(x - 1, g + 1, k, "spruce_stairs[facing=west]");
            w.set(x, g + 1, k, "spruce_slab[type=top]");
            w.set(x + 1, g + 1, k, "spruce_stairs[facing=east]");
        }
        w.set(x, g + 2, z, "lantern");
        w.set(x, g + 2, z + 1, "flower_pot");
    }
}
