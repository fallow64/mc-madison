//! Regent's small commercial bays, 1443 through 1431. The addresses and
//! doors follow the mapped shops. Finishes and window displays are illustrative.
use crate::World;

pub(crate) fn detail(w: &mut World) {
    // The two halves of 1443 step back with the street. Keep the timber
    // ledge as a sill for two pairs of upstairs windows.
    for (left, z) in [(-1446, 517), (-1442, 518)] {
        for x in left..left + 4 {
            for y in 66..=67 {
                let panel = if x == left || x == left + 3 {
                    "bricks"
                } else {
                    "light_gray_stained_glass"
                };
                w.set(x, y, z, panel);
            }
            w.set(x, 68, z - 1, "smooth_sandstone_slab[type=top]");
        }
    }

    // Brick piers carry the coping down between the shops. Preserve the
    // sandstone reveals on both sides of the narrow central entry.
    for x in [-1430, -1424, -1418] {
        for y in 62..=65 {
            w.set(x, y, 519, "bricks");
        }
        w.set(x, 66, 519, "smooth_sandstone_slab");
        w.set(x, 65, 518, "smooth_sandstone_stairs[facing=south,half=top]");
    }

    // Fold the shades over the existing entrance lights. The outer edge
    // stays half a block higher than the doors above the raised sidewalk.
    for x in -1436..=-1431 {
        w.set(x, 65, 519, "bricks");
        if x != -1433 {
            w.set(x, 64, 519, "light_blue_stained_glass");
        }
        w.set(
            x,
            65,
            518,
            "waxed_weathered_cut_copper_stairs[facing=south]",
        );
        w.set(x, 64, 518, "waxed_weathered_cut_copper_slab[type=top]");
    }
    for x in -1428..=-1426 {
        w.set(x, 64, 518, "dark_oak_slab[type=top]");
        w.set(x, 65, 518, "spruce_stairs[facing=south]");
    }

    // A striped shade over Kosharie's four windows and doorway.
    for x in -1423..=-1419 {
        w.set(x, 65, 519, "smooth_sandstone");
        if x != -1421 {
            w.set(x, 64, 519, "stripped_dark_oak_log[axis=x]");
        }
        let (slope, hem) = if x % 2 == 0 {
            (
                "smooth_sandstone_stairs[facing=south]",
                "smooth_sandstone_slab[type=top]",
            )
        } else {
            ("brick_stairs[facing=south]", "brick_slab[type=top]")
        };
        w.set(x, 65, 518, slope);
        w.set(x, 64, 518, hem);
    }

    // Follow the step at the last two entries. The lower roof has room
    // for a slim fascia and just a flat hood over the threshold.
    for x in -1417..=-1412 {
        let z = if x < -1413 { 519 } else { 520 };
        w.set(x, 64, z, "stripped_spruce_log[axis=x]");
        if x == -1417 {
            for y in 62..=63 {
                w.set(x, y, z, "stripped_spruce_log");
            }
        } else if x != -1414 {
            w.set(x, 63, z, "light_gray_stained_glass");
        }
    }
    for x in -1416..=-1414 {
        w.set(x, 64, 518, "smooth_sandstone_slab[type=top]");
    }
    for x in -1411..=-1405 {
        w.set(x, 65, 520, "bricks");
        if x != -1407 {
            w.set(x, 64, 520, "stripped_spruce_log[axis=x]");
        }
        if (-1409..=-1406).contains(&x) {
            w.set(x, 64, 519, "waxed_weathered_cut_copper_slab[type=top]");
            w.set(
                x,
                65,
                519,
                "waxed_weathered_cut_copper_stairs[facing=south]",
            );
        }
    }

    // Low counters and pendant lights in the empty display bays.
    for (x, z, plant) in [
        (-1435, 520, "potted_fern"),
        (-1423, 520, "potted_red_tulip"),
        (-1410, 521, "potted_bamboo"),
    ] {
        for pane in [x, x + 1] {
            for y in 62..=63 {
                w.set(pane, y, z - 1, "light_gray_stained_glass");
            }
        }
        w.set(x, 62, z, "spruce_slab[type=top]");
        w.set(x, 63, z, plant);
        w.set(x + 1, 64, z, "lantern[hanging=true]");
    }
}
