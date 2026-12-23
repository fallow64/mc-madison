//! Finish the two visible rooms inside the rotated Ferry & Clas shell.
//! Each span is the clear floor *between* the existing stepped walls.
use crate::World;

fn room(w: &mut World, first: i32, spans: &[(i32, i32)]) {
    for (row, &(west, east)) in spans.iter().enumerate() {
        let z = first + row as i32;
        for x in west..=east {
            w.set(x, 59, z, "spruce_planks");
            for y in 60..=62 {
                w.set(x, y, z, "air");
            }
            // Leave the hips and eaves intact above the cross ties.
            if matches!(
                w.get(x, 63, z),
                "spruce_planks" | "green_terracotta" | "smooth_quartz"
            ) {
                w.set(
                    x,
                    63,
                    z,
                    if row % 4 == 0 {
                        "stripped_dark_oak_log[axis=x]"
                    } else {
                        "oak_planks"
                    },
                );
            }
        }
    }
}

// Five-metre hull cradled on two timber horses. The ends sweep up
// from a shallow keel, with the dark cockpit between the two decks.
fn kayak(w: &mut World, x: i32, z: i32, along_z: bool, paint: &str) {
    let (dx, dz, a, b) = if along_z {
        (0, 1, "north", "south")
    } else {
        (1, 0, "west", "east")
    };
    for i in -2i32..=2 {
        let (u, v) = (x + i * dx, z + i * dz);
        if i.abs() == 1 {
            w.set(u, 60, v, "stripped_spruce_log");
        }
        let hull = match i {
            -2 => format!("{paint}_stairs[facing={a}]"),
            2 => format!("{paint}_stairs[facing={b}]"),
            0 => "polished_blackstone_slab".to_string(),
            _ => format!("{paint}_slab"),
        };
        w.set(u, 61, v, &hull);
    }
}

fn store(w: &mut World) {
    room(
        w,
        906,
        &[
            (321, 326),
            (321, 326),
            (320, 325),
            (320, 325),
            (320, 324),
            (319, 324),
            (319, 324),
            (318, 323),
            (318, 323),
            (317, 322),
        ],
    );
    // Paired leaves fold against the jambs, leaving a straight, level
    // route between the apron and the aisle. The back windows face the path.
    for (z, hinge) in [(910, "left"), (911, "right")] {
        w.set(325, 59, z, "stripped_oak_log[axis=z]");
        for (y, half) in [(60, "lower"), (61, "upper")] {
            w.set(
                325,
                y,
                z,
                &format!("birch_door[facing=east,hinge={hinge},half={half},open=true]"),
            );
        }
        w.set(325, 62, z, "stripped_dark_oak_log[axis=z]");
    }
    for (x, z) in [
        (327, 906),
        (327, 907),
        (326, 908),
        (324, 913),
        (324, 914),
        (323, 915),
    ] {
        w.set(x, 60, z, "birch_planks");
        w.set(x, 61, z, "glass");
        w.set(x, 62, z, "stripped_oak_log[axis=z]");
    }
    kayak(w, 321, 910, true, "smooth_red_sandstone");
    kayak(w, 324, 906, false, "waxed_weathered_cut_copper");
    kayak(w, 320, 914, false, "smooth_quartz");
    // The south window gives the end of the repair bench daylight.
    for x in 322..=323 {
        w.set(x, 60, 913, "spruce_planks");
    }
    w.set(323, 60, 914, "barrel[facing=north]");
    w.set(322, 61, 913, "stone_button[face=floor,facing=north]");
    w.shelf(
        [322, 62, 914],
        "north",
        "spruce",
        ["brush", "shears", "lead"],
    );
    w.set(324, 62, 908, "lantern[hanging=true]");
}

// A real spur from the park path reaches the land side of the workshop.
// Leave a straight aisle at z=907 between the two racks. The open leaf
// folds against the end wall and the porch on the far side faces the bay.
fn path_door(w: &mut World) {
    for x in 318..=320 {
        for z in 906..=907 {
            w.set(x, 59, z, "polished_andesite");
        }
    }
    for (y, half) in [(60, "lower"), (61, "upper")] {
        w.set(
            320,
            y,
            907,
            &format!("birch_door[facing=west,half={half},hinge=left,open=true]"),
        );
    }
    w.set(320, 62, 907, "stripped_dark_oak_log[axis=z]");
    w.set(320, 60, 906, "smooth_quartz");
    w.set(320, 62, 906, "smooth_quartz");
    w.sign(
        319,
        62,
        907,
        "west",
        ["", "BRITTINGHAM", "BOATHOUSE", ""],
        "dark_oak",
        "white",
    );
    w.set(319, 63, 906, "dark_oak_slab");
    w.set(319, 62, 906, "lantern[hanging=true]");
}

fn porch(w: &mut World) {
    // A small patch of worn boards within the line of white columns.
    for z in 906..=916 {
        for x in 324..=330 {
            if w.get(x, 59, z) == "polished_andesite" && w.get(x, 60, z) == "air" {
                w.set(
                    x,
                    59,
                    z,
                    if (x, z) == (327, 910) || (x, z) == (327, 911) {
                        "stripped_oak_log[axis=z]"
                    } else {
                        "oak_planks"
                    },
                );
            }
        }
    }
    // Bridge the two grass cells between the survey footprints of the
    // porch and apron. Keep the double doorway level all the way out.
    for x in 329..=330 {
        for z in 910..=911 {
            w.set(x, 59, z, "polished_andesite");
        }
    }
    w.set(328, 62, 911, "lantern[hanging=true]");
    w.sign(
        326,
        62,
        910,
        "east",
        ["", "BRITTINGHAM", "BOATHOUSE", ""],
        "dark_oak",
        "white",
    );
    // Repaired seams on the existing hardstand; no change to the shore
    // slabs or the path on the other side of the building.
    for (x, z, n) in [(333, 906, 3), (332, 909, 2), (334, 912, 3), (333, 915, 2)] {
        for dz in 0..n {
            if w.get(x, 59, z + dz) == "andesite" {
                w.set(x, 59, z + dz, if dz == 0 { "stone" } else { "tuff" });
            }
        }
    }
}

pub(super) fn evening(w: &mut World) {
    // The end window is the first one visible from the park. A light
    // inside the closed bay catches the white door reveals at a low angle.
    room(
        w,
        879,
        &[
            (334, 338),
            (333, 338),
            (333, 339),
            (332, 339),
            (332, 338),
            (331, 338),
        ],
    );
    kayak(w, 336, 882, false, "smooth_red_sandstone");
    // The sloping wall is three panes deep at the narrow end. Recess
    // the sill so the first boat can be seen from the path.
    for z in 885..=886 {
        w.set(338, 61, z, "air");
    }
    w.set(337, 62, 883, "lantern[hanging=true]");
    store(w);
    path_door(w);
    porch(w);
}
