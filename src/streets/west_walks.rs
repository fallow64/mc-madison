//! Local sidewalk grades after the general street and curb passes.
use crate::World;

const WALK: &str = "smooth_stone";
const HALF: &str = "smooth_stone_slab";

// Work on the exposed pavement and its optional half step. Keep higher
// foundations, street furniture and overhanging building details intact.
fn pave(w: &mut World, x: i32, y: i32, z: i32, cap: &str) {
    if matches!(w.get(x, y, z), WALK | "andesite" | "gray_concrete")
        && matches!(
            w.get(x, y + 1, z),
            "air" | HALF | "andesite_slab" | "gray_concrete_slab"
        )
        && (2..=3).all(|h| w.get(x, y + h, z) == "air")
    {
        w.set(x, y, z, WALK);
        w.set(x, y + 1, z, cap);
    }
}

fn vilas(w: &mut World) {
    // A level link between the porch walk and the raised curb, clear of
    // the row of trees. Square the uphill transition across the full width.
    for x in -801..=-800 {
        for z in 1033..=1035 {
            if w.get(x, 62, z) == "grass_block" && (63..=65).all(|y| w.get(x, y, z) == "air") {
                w.set(x, 62, z, WALK);
            }
        }
    }
    for z in 1030..=1032 {
        pave(w, -804, 62, z, WALK);
        pave(w, -803, 62, z, WALK);
        pave(w, -802, 62, z, HALF);
    }
}

fn charter(w: &mut World) {
    // Follow the service drive's two long half steps on both sides of
    // the high point. Shift out one block where the glass facade projects.
    pave(w, -985, 70, -21, HALF);
    for x in -998..=-965 {
        let cap = match x {
            -989..=-986 | -972..=-969 => HALF,
            -985..=-973 => WALK,
            _ => "air",
        };
        for z in -23..=-22 {
            pave(w, x, 70, z, cap);
        }
        if (-983..=-967).contains(&x) {
            pave(w, x, 70, -24, cap);
        }
        if (-985..=-973).contains(&x) {
            pave(w, x, 71, -23, "air");
            if x >= -983 {
                pave(w, x, 71, -24, "air");
            }
        }
    }
}

fn iota(w: &mut World) {
    // Carry the west plaza through the alley mouth at its lower level.
    // Turn the half step around the two uphill exits, leaving the center flat.
    for x in 79..=86 {
        for z in -545..=-541 {
            let cap = if x == 86 || z == -541 && x >= 81 || (x, z) == (85, -542) {
                HALF
            } else {
                "air"
            };
            pave(w, x, 73, z, cap);
        }
    }
}

fn babcock(w: &mut World) {
    // Square off the forecourt between the entry stair and the east
    // landing. Keep the diagonal cycle curb and the lower through walk.
    pave(w, -1495, 68, -164, HALF);
    for x in -1494..=-1488 {
        let edge = if x <= -1490 { -163 } else { -162 };
        for z in -165..=edge + 1 {
            let cap = match z - edge {
                1 => "air",
                0 => HALF,
                _ => WALK,
            };
            pave(w, x, 68, z, cap);
        }
    }
}

// Monroe's parking meters stand in gaps in the raised walk. Mark the
// street edge with a flush stone band through the metered frontage.
fn monroe(w: &mut World) {
    for z in 347..=368 {
        let curb = -1399 - (z - 352) * 5 / 4;
        for x in curb - 1..=curb + 4 {
            if w.get(x, 63, z) != WALK {
                continue;
            }
            if w.get(x, 64, z) == HALF {
                w.set(x, 64, z, "air");
            }
            if w.get(x - 1, 63, z) == "gray_concrete" || w.get(x, 63, z - 1) == "gray_concrete" {
                w.set(x, 63, z, "polished_andesite");
            }
        }
    }
}

// Five treads side by side at the Chamberlin retaining wall. The original
// street grade scattered half steps out onto the approach and cut a full
// two-metre slot through the centre of the flight.
fn chamberlin(w: &mut World) {
    if w.get(-930, 78, -199) != "gray_concrete_stairs[facing=north]"
        || w.get(-929, 78, -199) != "gray_concrete"
    {
        return;
    }
    for x in -933..=-926 {
        for z in -197..=-195 {
            if w.get(x, 77, z) == "gray_concrete_slab" && w.get(x, 76, z) == "gray_concrete" {
                w.set(x, 77, z, "air");
            }
        }
    }
    for x in -932..=-926 {
        let side = matches!(x, -932 | -926);
        w.set(x, 77, -199, "polished_andesite");
        for (y, z) in [(77, -198), (78, -199)] {
            if side {
                w.set(x, y, z, "stone_bricks");
                w.set(x, y + 1, z, "smooth_stone_slab");
            } else {
                w.set(x, y, z, "polished_andesite_stairs[facing=north]");
            }
        }
    }
}

pub(crate) fn detail(w: &mut World) {
    chamberlin(w);
    monroe(w);
    vilas(w);
    charter(w);
    iota(w);
    babcock(w);
}
