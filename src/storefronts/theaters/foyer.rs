//! The Orpheum lobby. Gilt trim, pendant lights and the stair end take
//! cues from the lobby photograph on page 51 of the FPC Live proposal.
//! https://aecstudy.danecounty.gov/documents/FPC-Live---Live-Nation---RFP-Response.pdf
use super::{DARK, GOLD, LIGHT, VELVET, WHITE, World};

/// Loom posters with a spotlight on a gold disc above the curtains.
fn poster(w: &mut World, x: i32, y: i32, z: i32, face: &str, color: &str) {
    w.banner(
        x,
        y,
        z,
        face,
        color,
        &[
            ("gradient", "black"),
            ("triangle_top", "white"),
            ("circle", "yellow"),
            ("triangles_bottom", "red"),
            ("border", "black"),
        ],
    );
}

fn chandelier(w: &mut World, y: i32, z: i32) {
    // Plaster rosette in the coffer, then four arms with dangling crystals.
    for dx in -2_i32..=2 {
        for dz in -2_i32..=2 {
            let r = dx * dx + dz * dz;
            let trim = match r {
                0 | 5 => GOLD,
                1 | 2 => "chiseled_sandstone",
                4 => "chiseled_quartz_block",
                _ => continue,
            };
            w.set(378 + dx, y + 8, z + dz, trim);
            if r == 1 {
                w.set(378 + dx, y + 5, z + dz, "waxed_cut_copper_slab[type=top]");
                w.set(378 + dx, y + 6, z + dz, "white_candle[candles=3,lit=true]");
                w.set(378 + dx, y + 4, z + dz, "end_rod[facing=down]");
            }
        }
    }
    for h in 6..=7 {
        w.set(378, y + h, z, "iron_chain");
    }
    w.set(378, y + 5, z, LIGHT);
    w.set(378, y + 4, z, "lantern[hanging=true]");
}

pub(super) fn orpheum(w: &mut World, y: i32) {
    // Prop both doors open for the evening. Extend the carpet under the
    // marquee, keeping the street paving intact outside the reveal.
    for x in [377, 379] {
        let hinge = if x == 377 { "right" } else { "left" };
        for (h, half) in [(1, "lower"), (2, "upper")] {
            w.set(
                x,
                y + h,
                -223,
                &format!("dark_oak_door[facing=south,hinge={hinge},half={half},open=true]"),
            );
        }
    }
    for x in 377..=379 {
        for z in -224..=-222 {
            w.set(x, y, z, VELVET);
        }
    }
    for (x, color) in [(374, "cyan"), (382, "purple")] {
        for h in 1..=2 {
            w.set(x, y + h, -223, LIGHT);
        }
        poster(w, x, y + 2, -222, "south", color);
        for dx in [-1, 1] {
            w.set(x + dx, y + 1, -222, "polished_blackstone");
            w.set(x + dx, y + 2, -222, "lantern");
        }
    }
    // Walnut lining, moulded wainscot and a rib at each pier.
    for z in -241..=-226 {
        for (wall, inner, side) in [(375, 376, "west"), (381, 380, "east")] {
            w.set(
                wall,
                y + 2,
                z,
                if z % 5 == 0 {
                    "chiseled_quartz_block"
                } else {
                    "stripped_dark_oak_log"
                },
            );
            w.set(
                wall,
                y + 5,
                z,
                if z % 5 == 0 {
                    "chiseled_sandstone"
                } else {
                    WHITE
                },
            );
            w.set(
                inner,
                y + 7,
                z,
                &format!("smooth_sandstone_stairs[half=top,facing={side}]"),
            );
            if z % 5 == 0 {
                w.set(inner, y + 6, z, "chiseled_sandstone");
            }
        }
        if z % 5 == 0 {
            for x in 377..=379 {
                w.set(x, y + 7, z, "smooth_quartz_slab[type=top]");
            }
        }
        if z % 3 != 0 {
            for x in [377, 379] {
                w.set(x, y, z, "red_terracotta");
            }
        }
    }
    for z in [-228, -235, -241] {
        chandelier(w, y, z);
    }
    for (z, color) in [(-228, "blue"), (-233, "red"), (-238, "purple")] {
        w.set(381, y + 3, z, LIGHT);
        poster(w, 380, y + 3, z, "west", color);
        for dz in [-1, 1] {
            w.set(380, y + 1, z + dz, "dark_oak_stairs[facing=east]");
        }
    }
    // Tickets at the old desk, lit from the transom above the cashier.
    for z in -234..=-230 {
        w.set(375, y + 3, z, if z == -232 { LIGHT } else { "bookshelf" });
        w.set(376, y + 4, z, DARK);
    }
    w.sign(
        376,
        y + 4,
        -229,
        "south",
        ["", "TICKETS", "", ""],
        "dark_oak",
        "yellow",
    );
    w.sign(
        377,
        y + 4,
        -232,
        "east",
        ["", "BOX OFFICE", "Tickets", ""],
        "dark_oak",
        "yellow",
    );
    w.shelf(
        [376, y + 2, -233],
        "east",
        "dark_oak",
        ["paper", "gold_nugget", "paper"],
    );
    w.set(376, y + 2, -232, "polished_blackstone_stairs[facing=east]");
    w.set(376, y + 2, -231, "light_weighted_pressure_plate");
    // Set stone treads on the existing supports. The landing and two
    // parallel through aisles stay open to the auditorium at ground level.
    for i in 1..=5 {
        for x in [380, 381] {
            w.set(x, y + i, -242 - i, "polished_diorite_stairs[facing=north]");
        }
    }
}
