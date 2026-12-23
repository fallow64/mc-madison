//! Small equipment visible on the 2024 Dane County orthophoto.
use crate::World;

pub(crate) fn detail(w: &mut World) {
    launch(w);
    klief(w);
    courtyard_pool(w);
}

// The city paving polygon covers the whole deck as "Playground". The
// OpenStreetMap swimming_pool rectangle inside it runs NE to SW. Its sides
// follow X + Z and Z - X, so sample both at each block to keep the liner sealed.
fn courtyard_pool(w: &mut World) {
    for x in -214..=-184 {
        for z in 765..=795 {
            if w.get(x, 60, z) != "terracotta" || w.get(x, 61, z) != "air" {
                continue;
            }
            let (u, v) = (x + z, z - x);
            let surface = if (575..=584).contains(&u) && (968..=987).contains(&v) {
                let liner = match (u, v) {
                    (577 | 583, 969 | 985) => "sea_lantern",
                    (_, 968..=970) => "white_concrete",
                    _ => "light_blue_concrete",
                };
                w.set(x, 59, z, liner);
                "water"
            } else if (574..=585).contains(&u) && (967..=988).contains(&v) {
                "smooth_quartz"
            } else {
                "smooth_sandstone"
            };
            w.set(x, 60, z, surface);
        }
    }
    // The short sides have openings to the footpath and the lawn.
    super::fence(
        w,
        &[
            (-197, 767),
            (-212, 782),
            (-202, 792),
            (-187, 777),
            (-197, 767),
        ],
        1,
    );
    // Pairs of low loungers leave a continuous walk beside the coping.
    for (x, z) in [(-199, 771), (-201, 773), (-205, 777), (-207, 779)] {
        w.set(x, 61, z, "birch_stairs[facing=west]");
        w.set(x + 1, 61, z, "birch_slab");
    }
    for (x, z) in [(-192, 779), (-196, 783)] {
        w.set(x, 61, z, "smooth_quartz_stairs[facing=east]");
        w.set(x - 1, 61, z, "smooth_quartz_slab");
    }
    // A small striped sunshade between the two white loungers.
    for y in 61..=62 {
        w.set(-194, y, 781, "birch_fence");
    }
    for x in -195..=-193 {
        for z in 780..=782 {
            let cloth = match (x, z) {
                (-194, 781) => "prismarine_bricks",
                (-194, _) | (_, 781) => "smooth_quartz_slab",
                _ => "prismarine_brick_slab",
            };
            w.set(x, 63, z, cloth);
        }
    }
}

// Bernard-Hoover's working apron, separate from the swimming strand.
// The parallel light streaks here are hulls, not parking dividers.
fn launch(w: &mut World) {
    for x in 922..=959 {
        for z in -1063..=-1031 {
            if x + z > -100
                || w.get(x, 61, z) != "air"
                || !matches!(w.get(x, 60, z), "cyan_terracotta" | "light_gray_concrete")
            {
                continue;
            }
            let water = w.get(x - 1, 60, z) == "water" || w.get(x, 60, z - 1) == "water";
            let surface = if x - z < 1964 && w.get(x, 59, z) == "dirt" {
                "sand"
            } else if x - z < 1966 {
                "sandstone"
            } else if water {
                if x % 3 == 0 {
                    "cobblestone"
                } else {
                    "andesite"
                }
            } else if (x - z) % 9 == 0 {
                "polished_andesite"
            } else {
                "smooth_stone"
            };
            w.set(x, 60, z, surface);
        }
    }

    // Two short banks of overturned boats on wooden cradles. Keep
    // the approach from the boat doors across the cycle path open.
    for (x, z, hull) in [
        (944, -1055, "cyan_concrete"),
        (946, -1057, "white_concrete"),
        (948, -1059, "light_blue_concrete"),
        (948, -1051, "yellow_concrete"),
        (950, -1053, "white_concrete"),
        (952, -1055, "cyan_concrete"),
    ] {
        let offsets = [(-2, -1), (-1, -1), (-1, 0), (0, 0), (0, 1), (1, 1), (1, 2)];
        if !offsets.iter().all(|&(a, b)| {
            matches!(
                w.get(x + a, 60, z + b),
                "smooth_stone" | "polished_andesite" | "andesite"
            ) && (61..=63).all(|y| w.get(x + a, y, z + b) == "air")
        }) {
            continue;
        }
        for (i, (a, b)) in offsets.into_iter().enumerate() {
            let (u, v) = (x + a, z + b);
            if i == 1 || i == 5 {
                w.set(u, 61, v, "spruce_fence");
            }
            let block = match i {
                0 | 6 => "smooth_quartz_slab[type=top]",
                _ => hull,
            };
            w.set(u, 62, v, block);
            if i == 2 || i == 4 {
                w.set(u, 63, v, "gray_carpet");
            }
        }
    }
}

fn klief(w: &mut World) {
    // Dark rubber, flush contrasting perimeter and paired wear mats.
    // Collect first so the new border doesn't propagate into the pad.
    let mut pad = Vec::new();
    for x in -1105..=-1073 {
        for z in 627..=660 {
            if w.get(x, 61, z) != "gray_terracotta" {
                continue;
            }
            let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(a, b)| w.get(x + a, 61, z + b) != "gray_terracotta");
            let mat = if edge {
                "polished_tuff"
            } else if ([-1100, -1096].contains(&x) && (648..=654).contains(&z))
                || ((-1086..=-1084).contains(&x) && (638..=640).contains(&z))
            {
                "black_concrete"
            } else {
                "gray_concrete"
            };
            pad.push((x, z, mat));
        }
    }
    for (x, z, mat) in pad {
        w.set(x, 61, z, mat);
    }

    // Red cap, blue rails and a short horizontal ladder on the open
    // west face of the existing tower. Leave its south slide clear.
    for x in -1086..=-1084 {
        for z in 633..=635 {
            if w.get(x, 66, z) == "smooth_sandstone_slab" {
                w.set(x, 66, z, "red_nether_brick_slab");
            }
        }
    }
    w.set(-1085, 66, 634, "red_concrete");
    w.set(-1085, 67, 634, "red_nether_brick_slab");
    for z in [633, 635] {
        for y in 62..=64 {
            w.set(-1091, y, z, "dark_oak_fence");
        }
        for x in -1091..=-1087 {
            w.set(x, 65, z, "blue_concrete");
        }
    }
    for x in -1091..=-1087 {
        w.set(x, 65, 634, "iron_chain[axis=z]");
    }
    w.set(-1091, 62, 634, "red_concrete");
    w.set(-1090, 62, 634, "smooth_red_sandstone_slab");
}
