//! Two small pavement repairs off the street grid.
use crate::World;

pub(crate) fn detail(w: &mut World) {
    hawthorne(w);
    butler(w);
}

// At each westward jog of the Theory Madison facade the pavement
// briefly follows the lower windows down into the light well. Bridge
// those gaps level with Hawthorne Court before the stair pass. Leave
// the glass, lower floor and projecting deepslate ledge in place.
fn hawthorne(w: &mut World) {
    for (x, start, end) in [
        (-262, -176, -172),
        (-263, -156, -153),
        (-264, -153, -153),
        (-264, -141, -136),
        (-265, -136, -136),
        (-265, -124, -119),
        (-266, -119, -118),
        (-267, -117, -117),
    ] {
        for z in start..=end {
            if (62..=64).all(|y| w.get(x, y, z) == "air") {
                let deck = if w.get(x, 61, z) == "air" {
                    "waxed_oxidized_copper_grate"
                } else {
                    "smooth_stone"
                };
                w.set(x, 62, z, deck);
            }
        }
    }
    // Continue the lower glazing underneath the projecting sill so the
    // light wells remain visible without an opening into the rooms.
    for x in -268..=-262 {
        for z in -183..=-116 {
            if w.get(x, 63, z) == "polished_deepslate_slab"
                && w.get(x, 64, z) == "light_blue_stained_glass"
                && w.get(x, 62, z) == "air"
            {
                w.set(x, 62, z, "gray_stained_glass");
            }
        }
    }
}

// The 2024 orthophoto shows a diagonal row along the northwest edge
// of the private lot between Butler and Johnson. Keep the middle free
// for turning and the driveway from the southeast clear.
fn butler(w: &mut World) {
    for x0 in [713, 715, 717, 719] {
        for d in 0..=3 {
            let x = x0 + d;
            let z = 40 - x0 + d;
            let y = w.ground(x, z);
            if w.get(x, y, z) == "light_gray_concrete" && w.get(x, y + 1, z) == "air" {
                w.set(x, y, z, "white_concrete");
            }
        }
    }
}
