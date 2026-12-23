//! Park Street elevation, Badger Herald, Sept 11 2025 (humanities-1200x960).
//! The tall concrete blades run past the open concourse to a continuous
//! transom. A recessed bank of dark vertical fins screens both upper floors.
use super::{CAST, GLASS, RIB, TRIM, World};

pub(super) fn side(w: &mut World, x: i32, z: i32, u: i32, v: i32, depth: i32, top: i32) {
    let bay = v.rem_euclid(7);
    let joint = matches!(v, -36..=-34 | 13..=15 | 62..=64);
    let blade = bay == 0 || joint;
    let passage = (7..=12).contains(&v);
    let west = u < 0;

    // Battered apron below the arcade. The two end staircases and
    // the covered route through the sunken court interrupt the apron.
    if (-42..=68).contains(&v) && !passage {
        for y in 66..=69 {
            let b = if depth >= 4 {
                if y == 69 { RIB } else { "air" }
            } else if blade {
                RIB
            } else if y == 66 + depth {
                if west {
                    "polished_andesite_stairs[facing=east]"
                } else {
                    "polished_andesite_stairs[facing=west]"
                }
            } else if y < 66 + depth {
                if depth == 3 && y == 68 { GLASS } else { CAST }
            } else {
                "air"
            };
            w.set(x, y, z, b);
        }
        if depth == 0 {
            // Remove the former edge rail above the sloping panels.
            w.set(x, 70, z, "air");
        }
        if depth == 3 && !blade {
            w.set(x, 70, z, "iron_bars[north=true,south=true]");
        }
    }

    if depth <= 1 {
        if blade && (-42..=68).contains(&v) {
            for y in 70..=75 {
                w.set(
                    x,
                    y,
                    z,
                    if joint && bay == 0 {
                        "polished_deepslate"
                    } else {
                        RIB
                    },
                );
            }
        }
        for y in 76..=85 {
            let b = match y {
                // A pale course of masonry caps the two concrete beams.
                84.. => {
                    if joint {
                        TRIM
                    } else {
                        "quartz_bricks"
                    }
                }
                83 if depth == 0 && bay % 2 == 1 && !joint => "air",
                82 | 83 => RIB,
                _ if joint && bay == 0 => "polished_deepslate",
                _ if blade => RIB,
                76 | 81 => {
                    if depth == 0 {
                        "air"
                    } else {
                        "polished_deepslate"
                    }
                }
                _ if depth == 0 => "air",
                // Unconnected fence posts form a continuous slender fin
                // in front of each pane, with daylight between fins.
                _ => "nether_brick_fence",
            };
            w.set(x, y, z, b);
        }
    } else if depth == 2 {
        for y in 77..=81 {
            w.set(
                x,
                y,
                z,
                if y == 77 || y == 81 {
                    "gray_concrete"
                } else {
                    GLASS
                },
            );
        }
    }

    // The equipment screens sit back from a pale, level coping. Keep
    // the surveyed heights of the larger rooftop service enclosures.
    if depth <= 2 {
        w.set(x, 86, z, "smooth_stone_slab");
        for y in 87..=top {
            w.set(x, y, z, "air");
        }
    } else {
        w.set(x, 86, z, TRIM);
        for y in 87..=top {
            let b = if y == top && depth == 3 {
                if west {
                    "waxed_oxidized_cut_copper_stairs[facing=east]"
                } else {
                    "waxed_oxidized_cut_copper_stairs[facing=west]"
                }
            } else if bay == 0 || bay == 4 {
                "polished_deepslate"
            } else {
                "waxed_oxidized_cut_copper"
            };
            w.set(x, y, z, b);
        }
    }
}
