//! Small landings on exposed pavement after grading and curb placement.
use crate::World;

// Only fill over the matching pavement. A post, threshold, overhang or
// existing stair interrupts the run.
fn raise(w: &mut World, x: i32, y: i32, z: i32, full: bool) {
    let (floor, slab) = match w.get(x, y - 1, z) {
        "gray_concrete" => ("gray_concrete", "gray_concrete_slab"),
        "smooth_stone" => ("smooth_stone", "smooth_stone_slab"),
        "andesite" => ("andesite", "andesite_slab"),
        "polished_andesite" => ("polished_andesite", "polished_andesite_slab"),
        _ => return,
    };
    let top = w.get(x, y, z);
    if (top == "air" || full && top == slab) && (1..=3).all(|i| w.get(x, y + i, z) == "air") {
        w.set(x, y, z, if full { floor } else { slab });
    }
}

pub(crate) fn detail(w: &mut World) {
    // St James Court. The awning hides the high doorstep from the grading
    // pass. Join the half-height curbs on either side of the entrance.
    for x in -1257..=-1255 {
        if w.get(x, 61, 732) == "polished_andesite" && w.get(x, 62, 733) == "smooth_stone" {
            raise(w, x, 62, 732, false);
        }
    }

    // Lathrop. The lane ends against a blank wall. Carry the east
    // landing back to the wall and step down toward the south walk.
    for x in -723..=-717 {
        for z in -191..=-187 {
            raise(w, x, 73, z, z != -187);
        }
    }

    // Observatory. Both andesite shoulders should climb at the same
    // point as the road. Continue the upper tread across the bend.
    for x in -1478..=-1474 {
        for z in -431..=-424 {
            raise(w, x, 75, z, false);
        }
    }
    for x in -1465..=-1461 {
        for z in -430..=-425 {
            raise(w, x, 76, z, false);
        }
    }

    // West Wilson. Extend the short diagonal tread to the alley mouth.
    for z in 334..=340 {
        for x in 961 - z..=966 - z {
            if w.get(x, 61, z) == "gray_concrete" {
                raise(w, x, 62, z, false);
            }
        }
    }

    // John Nolen. Continue the smooth stone half-curb past the hedge,
    // then carry the adjoining road's half-step across the travel lanes.
    for z in -212..=-207 {
        raise(w, 1186 - z, 60, z, false);
    }
    for z in -216..=-202 {
        for x in 1590 + z..=1599 + z {
            if (1169..=1185).contains(&(x + z)) && w.get(x, 59, z) == "gray_concrete" {
                raise(w, x, 60, z, false);
            }
        }
    }
}
