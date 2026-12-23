//! Low roofs whose finishes and fittings are particularly visible from above.
use super::{AIR, World, solar};

pub(crate) fn detail(w: &mut World) {
    van_hise(w);
    brooks(w);
}

fn clear(w: &World, x: i32, y: i32, z: i32, width: i32, depth: i32, roof: &str) -> bool {
    let panels = solar();
    (x..x + width).all(|u| {
        (z..z + depth).all(|v| {
            w.get(u, y, v) == roof
                && !panels.contains(&(u, v))
                && w.get(u, y + 1, v) == AIR
                && w.get(u, y + 2, v) == AIR
        })
    })
}

fn van_hise(w: &mut World) {
    const DECK: &str = "white_terracotta";
    // Follow the stepped podium, stopping at the tower and the west wing.
    for x in -1092..=-1054 {
        for z in -359..=-315 {
            if clear(w, x, 86, z, 1, 1, DECK)
                && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|&(dx, dz)| w.get(x + dx, 86, z + dz) == AIR)
            {
                w.set(x, 87, z, "polished_tuff_slab");
            }
        }
    }

    // Two rows of pale hoods with dark curbs and a vent slot on the south.
    for (x, z) in [
        (-1082, -333),
        (-1073, -333),
        (-1064, -333),
        (-1082, -325),
        (-1073, -325),
        (-1064, -325),
        (-1064, -341),
    ] {
        if clear(w, x, 86, z, 2, 2, DECK) {
            for u in x..=x + 1 {
                w.set(u, 87, z, "polished_andesite");
                w.set(u, 87, z + 1, "polished_tuff");
                w.set(u, 88, z, "smooth_quartz_slab");
                w.set(u, 88, z + 1, "iron_trapdoor");
            }
        }
    }
}

fn brooks(w: &mut World) {
    const DARK: &str = "gray_concrete";
    const LIGHT: &str = "white_concrete";
    // The long east strip is a separate white membrane. Leave the existing
    // curb, glazed opening and southwest condenser pad intact.
    for x in -748..=-713 {
        for z in 482..=509 {
            if clear(w, x, 65, z, 1, 1, "light_gray_concrete") {
                w.set(x, 65, z, if x >= -724 { LIGHT } else { DARK });
            }
        }
    }

    // Complete the row west of the existing light at (-731,498).
    for x in [-742, -737] {
        if clear(w, x, 65, 497, 3, 3, DARK) {
            for u in x..x + 3 {
                w.set(u, 66, 497, "smooth_quartz_slab");
                w.set(u, 65, 498, "light_blue_stained_glass");
                w.set(u, 66, 498, "light_blue_stained_glass");
                w.set(u, 66, 499, "smooth_quartz_slab");
            }
        }
    }

    // Paired fans just west of the membrane seam. The low duct turns
    // in steps as it crosses the roof to a smaller intake by Brooks Street.
    if clear(w, -743, 65, 488, 18, 9, DARK) {
        for z in 491..=496 {
            for x in -728..=-726 {
                let fan = x == -727 && matches!(z, 492 | 495);
                w.set(
                    x,
                    66,
                    z,
                    if fan {
                        "polished_blackstone"
                    } else {
                        "polished_andesite"
                    },
                );
                w.set(
                    x,
                    67,
                    z,
                    if fan {
                        "waxed_weathered_copper_grate"
                    } else {
                        "polished_andesite_slab"
                    },
                );
            }
        }
        for x in -743..=-742 {
            w.set(x, 66, 488, "polished_tuff");
            w.set(x, 67, 488, "iron_trapdoor");
            w.set(x, 66, 489, "smooth_stone");
        }
        for (z, start, end) in [
            (490, -742, -740),
            (491, -740, -740),
            (492, -740, -740),
            (493, -740, -736),
            (494, -736, -736),
            (495, -736, -729),
        ] {
            for x in start..=end {
                w.set(x, 66, z, "polished_andesite_slab");
            }
        }
    }

    // Narrow raised ridge light on the white wing.
    if clear(w, -721, 65, 491, 3, 4, LIGHT) {
        for z in 491..=494 {
            w.set(-721, 66, z, "smooth_quartz_stairs[facing=east]");
            w.set(-720, 65, z, "gray_stained_glass");
            w.set(-720, 66, z, "gray_stained_glass");
            w.set(-719, 66, z, "smooth_quartz_stairs[facing=west]");
        }
    }
}
