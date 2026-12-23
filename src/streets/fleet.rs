//! University fleet yard off the Southwest Path. The mapped private
//! filling point lies in the through aisle. The pump spine is visible
//! just west of it on the Dane 2024 orthophoto, at x=-982.
use crate::World;
use std::f32::consts::FRAC_PI_2;

fn clear(w: &World, x: i32, z: i32) -> bool {
    w.get(x, 60, z) == "light_gray_concrete" && (61..=64).all(|y| w.get(x, y, z) == "air")
}

pub(crate) fn detail(w: &mut World) {
    // Five spaces inside the tree strip. Keep the cross aisle and the
    // building's doors accessible, including behind the end spaces.
    for z in (436..=451).step_by(3) {
        for x in -1007..=-1003 {
            if clear(w, x, z) {
                w.set(x, 60, z, "smooth_stone");
            }
        }
    }
    for z in (437..=449).step_by(3) {
        for v in z..=z + 1 {
            if clear(w, -1007, v) {
                w.set(-1007, 61, v, "polished_andesite_slab");
            }
        }
        if matches!(z, 443 | 449) {
            continue;
        }
        let cells: Vec<_> = (-1006..=-1003).flat_map(|x| [(x, z), (x, z + 1)]).collect();
        if cells.iter().all(|&(x, z)| clear(w, x, z)) {
            w.park_car(
                cells,
                61,
                if z == 440 { -FRAC_PI_2 } else { FRAC_PI_2 },
                if z == 446 { 256 } else { 4 },
            );
        }
    }
    let x = -982;
    if !(437..=451).all(|z| clear(w, x, z)) {
        return;
    }
    for z in 437..=451 {
        w.set(x, 60, z, "polished_andesite");
        w.set(x, 61, z, "smooth_stone_slab");
    }
    for z in [437, 443, 445, 451] {
        w.set(x, 61, z, "yellow_terracotta");
    }
    for (z, n) in [(440, "1"), (448, "2")] {
        w.set(x, 61, z, "red_terracotta");
        w.set(x, 62, z, "polished_blackstone");
        w.set(x, 63, z, "smooth_quartz_slab");
        for off in [-1, 1] {
            w.set(x, 62, z + off, "iron_chain");
            w.set(x, 63, z + off, "smooth_quartz_slab");
        }
        if clear(w, x + 1, z) {
            w.sign(
                x + 1,
                62,
                z,
                "east",
                ["", "UW Fleet", n, ""],
                "dark_oak",
                "white",
            );
        }
    }
    w.set(x, 61, 444, "polished_andesite");
    for y in 62..=65 {
        w.set(x, y, 444, "nether_brick_fence");
    }
    w.set(x, 66, 444, "sea_lantern");
    w.set(x, 67, 444, "polished_blackstone_slab");
}
