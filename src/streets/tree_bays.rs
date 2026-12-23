//! Sidewalks at street trees, once the curb and driveway grades are in place.
use crate::World;

const WALK: &str = "smooth_stone";
const EDGE: &str = "polished_andesite";
const HALF: &str = "smooth_stone_slab";

fn surface(w: &mut World, x: i32, y: i32, z: i32, from: &str, to: &str) {
    if w.get(x, y, z) == from && (1..=2).all(|h| w.get(x, y + h, z) == "air") {
        w.set(x, y, z, to);
    }
}

fn johnson(w: &mut World) {
    // Keep one curb slab along the asphalt. Lower the second row all the
    // way between trees so the walk stays level past the shop windows.
    for (start, end, curb) in [
        (-846, -831, 50),
        (-830, -811, 51),
        (-810, -791, 52),
        (-790, -777, 53),
    ] {
        for x in start..=end {
            if w.get(x, 64, curb + 1) == WALK {
                surface(w, x, 65, curb + 1, HALF, "air");
            }
        }
    }
    // Some trunks sit in the curb itself and others one block behind it.
    // Keep the stone on the walking side flush, even at the curb offsets.
    for (x, z) in [
        (-840, 50),
        (-830, 52),
        (-822, 51),
        (-813, 52),
        (-804, 52),
        (-794, 53),
        (-785, 53),
    ] {
        if w.get(x, 64, z) != "rooted_dirt" {
            continue;
        }
        for dx in [-1, 1] {
            surface(
                w,
                x + dx,
                64,
                z,
                "waxed_exposed_copper_grate",
                "coarse_dirt",
            );
            surface(w, x + 2 * dx, 64, z, WALK, EDGE);
            surface(w, x + 2 * dx, 65, z, HALF, "polished_andesite_slab");
        }
        for dx in -1..=1 {
            surface(w, x + dx, 64, z + 1, WALK, EDGE);
        }
    }
}

fn butler(w: &mut World) {
    // Round the tree at the tip of the island. Continue the concrete
    // from the lawn down to the crossing, inside a flush diagonal curb.
    for z in -445..=-441 {
        let edge = (z + 1416).min(-z + 531);
        for x in z + 1410..edge {
            surface(w, x, 77, z, "andesite", WALK);
        }
        surface(w, edge, 77, z, WALK, EDGE);
        surface(w, edge, 77, z, "andesite", EDGE);
    }
    surface(w, 968, 77, -442, WALK, "coarse_dirt");
    surface(w, 969, 77, -440, "andesite", "coarse_dirt");
    for (x, z) in [(968, -443), (969, -442), (969, -441), (970, -440)] {
        surface(w, x, 77, z, WALK, EDGE);
    }
}

fn gilman(w: &mut World) {
    // Follow the grass verge around the trunk, then broaden the half
    // step past the lamp without disturbing the gravel path to the house.
    for (x, z) in [(565, -737), (567, -739)] {
        surface(w, x, 78, z, "grass_block", "coarse_dirt");
    }
    for (x, z) in [(565, -736), (566, -737), (567, -738), (568, -739)] {
        surface(w, x, 78, z, WALK, EDGE);
    }
    for z in -731..=-730 {
        if w.get(562, 78, z) == WALK {
            surface(w, 562, 79, z, "air", HALF);
        }
    }
}

pub(crate) fn detail(w: &mut World) {
    johnson(w);
    butler(w);
    gilman(w);
}
