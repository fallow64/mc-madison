//! City of Madison Parks shelter and beach photographs, OSM footprints
//! and Dane 2024 orthophoto. Run after lakes, before the final grade pass.
use crate::World;

mod james_beach;

fn picnic(w: &mut World, x: i32, y: i32, z: i32) {
    for i in -1..=1 {
        w.set(x + i, y, z, "spruce_slab[type=top]");
        for j in [-1, 1] {
            w.set(x + i, y, z + j, "oak_slab");
        }
    }
}

// Inclusive scan lines of the two existing shelter roofs. Stay inside the
// original masks, especially along the diagonal Gorham sidewalk.
const MADISON: [(i32, i32); 34] = [
    (939, 942),
    (939, 943),
    (938, 943),
    (938, 944),
    (937, 945),
    (936, 945),
    (936, 945),
    (935, 946),
    (934, 947),
    (934, 948),
    (933, 949),
    (933, 949),
    (933, 950),
    (933, 951),
    (932, 952),
    (932, 953),
    (932, 954),
    (932, 955),
    (932, 956),
    (932, 956),
    (932, 954),
    (933, 953),
    (933, 952),
    (933, 951),
    (934, 950),
    (934, 949),
    (934, 948),
    (935, 947),
    (935, 946),
    (936, 944),
    (936, 943),
    (937, 942),
    (938, 941),
    (939, 940),
];
const BRITTINGHAM: [(i32, i32); 25] = [
    (-398, -392),
    (-401, -390),
    (-403, -388),
    (-404, -387),
    (-404, -385),
    (-405, -385),
    (-406, -385),
    (-407, -384),
    (-407, -384),
    (-407, -383),
    (-407, -383),
    (-407, -383),
    (-407, -383),
    (-407, -383),
    (-407, -384),
    (-407, -384),
    (-406, -384),
    (-406, -384),
    (-405, -385),
    (-405, -386),
    (-404, -386),
    (-402, -387),
    (-401, -388),
    (-400, -390),
    (-396, -393),
];

fn madison(w: &mut World) {
    // Dug into the hillside. The lower room opens to the lakeside walk
    // through raised overhead doors. Narrow lights between the bays.
    for (i, (lo, hi)) in MADISON.into_iter().enumerate() {
        let z = i as i32 - 998;
        for x in lo..=hi {
            let d = x - lo;
            let back = x >= hi - 1 || x >= 946 || !(-993..=-970).contains(&z);
            let bay = matches!(z,-991..=-988|-982..=-979|-973..=-971);
            let radius = ((958 - x) as f32).hypot((z + 982) as f32);
            w.set(x, 63, z, "smooth_stone");
            for y in 64..=66 {
                let mat = if back {
                    "light_gray_concrete"
                } else if d == 1 && !bay {
                    if y == 65 && z % 2 == 0 {
                        "light_gray_stained_glass"
                    } else {
                        "dark_oak_planks"
                    }
                } else if d == 0 && matches!(z, -992 | -987 | -983 | -978 | -974 | -970) {
                    "smooth_stone"
                } else {
                    "air"
                };
                w.set(x, y, z, mat);
            }
            let ceiling = if d <= 1 {
                "light_gray_concrete"
            } else if bay && d <= 4 {
                "iron_block"
            } else if x == 942 && z % 6 == 0 {
                "sea_lantern"
            } else {
                "smooth_stone"
            };
            w.set(x, 67, z, ceiling);
            // Planted outer band and curved pedestrian terrace above.
            let roof = if d == 0 {
                "light_gray_concrete"
            } else if radius > 22.5 {
                "moss_block"
            } else if radius > 18.0 {
                "smooth_stone"
            } else if radius > 16.5 {
                "gray_stained_glass"
            } else {
                "stone_bricks"
            };
            w.set(x, 68, z, roof);
            w.set(x, 69, z, if d == 0 { "smooth_stone_slab" } else { "air" });
            w.set(x, 70, z, "air");
        }
    }
    for (x, z) in [
        (939, -990),
        (943, -990),
        (938, -985),
        (943, -985),
        (937, -980),
        (943, -980),
        (939, -975),
        (943, -975),
        (940, -971),
    ] {
        picnic(w, x, 64, z);
    }
    // OSM drinking fountain by the south approach.
    let y = w.ground(933, -962);
    if matches!(w.get(933, y, -962), "grass_block" | "moss_block")
        && matches!(w.get(933, y + 1, -962), "air" | "short_grass")
    {
        w.set(933, y + 1, -962, "water_cauldron[level=3]");
    }
}

fn brittingham(w: &mut World) {
    // Twelve facets meet at a raised, capped vent above the closed hearth.
    for (i, (lo, hi)) in BRITTINGHAM.into_iter().enumerate() {
        let z = i as i32 + 1023;
        for x in lo..=hi {
            let (a, b) = (x + 395, z - 1035);
            let (u, v) = (a.abs() as f32, b.abs() as f32);
            let r = u.max(v).max(0.866 * u + 0.5 * v).max(0.5 * u + 0.866 * v);
            let h = 67.0 - r * 0.32;
            let top = h.floor() as i32;
            let core = (-9..=-3).contains(&a) && b.abs() <= 4;
            let post = matches!(
                (a, b.abs()),
                (-9, 5) | (-5, 9) | (0, 10) | (5, 9) | (9, 5) | (10, 0)
            );
            let stack = a.abs() <= 1 && b.abs() <= 1;
            w.set(x, 59, z, "smooth_stone");
            for y in 60..=68 {
                let mat = if stack {
                    match y {
                        68 => "polished_blackstone_slab",
                        67 => "polished_blackstone_bricks",
                        60..=61 if a == 1 && b == 0 => "chiseled_tuff_bricks",
                        _ => "bricks",
                    }
                } else if y == top {
                    "mud_bricks"
                } else if y == top + 1 && h.fract() >= 0.5 {
                    "mud_brick_slab"
                } else if y == top - 1 && (a == 0 || b == 0 || a.abs() == b.abs()) {
                    "dark_oak_planks"
                } else if y < top && core {
                    if a == -9 && b.abs() == 2 && y <= 61 {
                        "dark_oak_planks"
                    } else {
                        "packed_mud"
                    }
                } else if y < top && post {
                    "stripped_dark_oak_log"
                } else {
                    "air"
                };
                w.set(x, y, z, mat);
            }
        }
    }
    for b in [-7i32, -3, 2, 6] {
        for a in [-6, -2, 3, 7] {
            if a < 0 && b.abs() < 5 {
                continue;
            }
            picnic(w, a - 395, 60, b + 1035);
        }
    }
    for (x, z) in [(-395, 1029), (-395, 1041), (-389, 1035)] {
        w.set(x, 63, z, "lantern[hanging=true]");
    }
}

fn beaches(w: &mut World) {
    // Empty high chair on the lawn beside the path in the City's beach
    // photo. Neither beach currently has a staffed post or swim ropes.
    let y = w.ground(882, -977);
    if (882..=883).all(|x| {
        (-978..=-977).all(|z| {
            w.ground(x, z) == y
                && matches!(w.get(x, y, z), "grass_block" | "moss_block")
                && (1..=3).all(|i| matches!(w.get(x, y + i, z), "air" | "short_grass"))
        })
    }) {
        for x in 882..=883 {
            w.set(x, y + 1, -977, "oak_fence");
            w.set(x, y + 2, -977, "oak_stairs[facing=south]");
            w.set(x, y + 1, -978, "oak_stairs[facing=south]");
        }
    }
    // Pale timber apron from the small shed to the floating pier, leaving
    // the east side of Brittingham's sand strip open to the bay.
    for z in 1045..=1056 {
        let start = 129 - (z - 1045) / 4;
        for x in start..start + 5 {
            if w.ground(x, z) == 59
                && matches!(w.get(x, 59, z), "grass_block" | "moss_block" | "sand")
                && matches!(w.get(x, 60, z), "air" | "short_grass")
            {
                w.set(x, 60, z, "air");
                w.set(
                    x,
                    59,
                    z,
                    if x == start || x == start + 4 {
                        "oak_planks"
                    } else {
                        "birch_planks"
                    },
                );
            }
        }
    }
}

pub fn detail(w: &mut World) {
    madison(w);
    brittingham(w);
    beaches(w);
    james_beach::detail(w);
}
