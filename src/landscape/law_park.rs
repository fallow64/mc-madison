//! Law Park, between the launch and the east parking lot.
use crate::World;

fn lawn(w: &World, x: i32, y: i32, z: i32) -> bool {
    matches!(w.get(x, y, z), "grass_block" | "moss_block")
        && matches!(w.get(x, y + 1, z), "air" | "short_grass")
        && w.get(x, y + 2, z) == "air"
}

pub fn detail(w: &mut World) {
    // Dane 2024 leaf-off ortho, tile 2-1. Silver and dark red banks
    // parallel to the lot. City Law Park preliminary report, fig. B.59.
    // x-z runs along the seats, x+z increases toward Monona. Two
    // diagonals per row keep each half-height tread edge-connected.
    for (start, end, seat, upper) in [
        (
            1636,
            1641,
            "smooth_stone_slab",
            "smooth_stone_slab[type=top]",
        ),
        (1643, 1653, "mangrove_slab", "mangrove_slab[type=top]"),
    ] {
        let cells = (1221..=1228).flat_map(|depth| {
            (start..=end).filter_map(move |along| {
                ((depth + along) % 2 == 0).then_some((
                    (depth + along) / 2,
                    (depth - along) / 2,
                    (1228 - depth) / 2,
                ))
            })
        });
        let y = w.ground(1435, -211);
        if !cells.clone().all(|(x, z, _)| lawn(w, x, y, z)) {
            continue;
        }
        for (x, z, row) in cells {
            if row >= 2 {
                let leg = (x - z - start) / 2 % 3 == 0 || x - z >= end - 1;
                w.set(x, y + 1, z, if leg { "iron_bars" } else { "air" });
            }
            w.set(
                x,
                y + 1 + row / 2,
                z,
                if row % 2 == 0 { seat } else { upper },
            );
        }
    }

    // OSM drinking_water (bubbler) and picnic_table west of the slipway.
    let y = w.ground(1365, -167);
    if lawn(w, 1365, y, -167) {
        w.set(1365, y + 1, -167, "water_cauldron[level=3]");
    }
    let y = w.ground(1337, -125);
    if (1336..=1338).all(|x| (-126..=-124).all(|z| lawn(w, x, y, z))) {
        for x in 1336..=1338 {
            w.set(
                x,
                y + 1,
                -125,
                if x == 1337 {
                    "spruce_slab[type=top]"
                } else {
                    "spruce_planks"
                },
            );
            for z in [-126, -124] {
                w.set(x, y + 1, z, "spruce_slab");
            }
        }
    }
}
