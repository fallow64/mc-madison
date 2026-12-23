//! Hamilton and Pinckney storefronts of the old Montgomery Ward.
//! Limestone piers, green spandrels and the projecting triangular overlook
//! follow the street photographs in Architect Magazine's project gallery.
//! https://www.architectmagazine.com/project-gallery/madison-childrens-museum/
use super::*;
use std::collections::BTreeSet;

const CAP: &str = "smooth_sandstone_slab[type=top]";
const SILL: &str = "cut_sandstone_slab";
const VIOLET: &str = "purple_concrete";

pub(super) fn bay(
    w: &mut World,
    (x, z): (i32, i32),
    cells: &BTreeSet<(i32, i32)>,
    pinckney: bool,
    window: bool,
    entry: bool,
) {
    // Two faces can be exposed on the diagonal. Trim both, without
    // projecting trim through a return into a neighbouring display window.
    let side = if pinckney { -1 } else { 1 };
    for (a, b) in [(x + side, z), (x, z + 1)] {
        if cells.contains(&(a, b)) {
            continue;
        }
        let relief = if window { CAP } else { "cut_sandstone" };
        w.set(a, 90, b, relief);
        if window {
            w.set(a, 85, b, "waxed_weathered_cut_copper_slab[type=top]");
            w.set(a, 81, b, SILL);
        } else {
            w.set(a, 89, b, "chiseled_quartz_block");
            if !entry && z < -412 {
                w.set(a, 81, b, "polished_blackstone_slab[type=top]");
                w.set(a, 80, b, "light[level=13]");
            }
        }
    }
}

pub(super) fn entrances(w: &mut World) {
    // Hamilton. Recessed double doors under a broad, illuminated hood.
    for z in -436..=-431 {
        for x in 755..=758 {
            w.set(x, 79, z, if x == 758 { VIOLET } else { "smooth_quartz" });
            w.set(x, 80, z, "smooth_sandstone_slab");
        }
        for x in 756..=757 {
            w.set(
                x,
                78,
                z,
                if z == -435 || z == -432 {
                    LIGHT
                } else {
                    "smooth_quartz_slab[type=top]"
                },
            );
        }
    }
    for z in [-435, -432] {
        post(w, 755, z, 75, 77, "waxed_oxidized_cut_copper");
        w.set(755, 78, z, LIGHT);
        w.set(756, 77, z, "lantern[hanging=true]");
    }
    for z in -434..=-433 {
        for x in 754..=758 {
            if w.get(x, 74, z).starts_with("smooth_stone") || w.get(x, 74, z) == "stone_bricks" {
                w.set(
                    x,
                    74,
                    z,
                    if x % 2 == 0 {
                        "bamboo_mosaic"
                    } else {
                        "smooth_quartz"
                    },
                );
            }
        }
    }
    w.inscription(
        [759.03, 79.18, -433.],
        [-90., 0.],
        [1.65, 2.1],
        "Children’s Museum",
        "#fff8c9",
        false,
    );
    // Pinckney. The entrance cuts through a diagonal corner. Leave both
    // sides open at head height and carry the lobby stripes out to the walk.
    for x in 734..=738 {
        for z in -427..=-424 {
            if x - z >= 1163 {
                continue;
            }
            let edge = z == -424 || x == 734;
            w.set(x, 79, z, if edge { VIOLET } else { "smooth_quartz" });
            w.set(x, 80, z, CAP);
            if matches!(w.get(x, 74, z), "smooth_stone" | "stone_bricks")
                && (735..=737).contains(&x)
            {
                w.set(
                    x,
                    74,
                    z,
                    if (x + z) % 2 == 0 {
                        "bamboo_mosaic"
                    } else {
                        "smooth_quartz"
                    },
                );
            }
        }
    }
    for (x, z) in [(734, -427), (738, -424)] {
        w.set(x, 78, z, "lantern[hanging=true]");
    }
    w.inscription(
        [736.5, 79.25, -422.97],
        [0., 0.],
        [1.9, 2.2],
        "Welcome!",
        "#fff8c9",
        false,
    );
    w.inscription(
        [733.97, 79.23, -425.],
        [90., 0.],
        [1.45, 2.1],
        "Museum",
        "#fff8c9",
        false,
    );

    // Pinched end of the flatiron. Two stacked windows, a coloured
    // triptych and a canopy over the low window facing the Square.
    for x in 751..=753 {
        let center = x == 752;
        w.set(
            x,
            80,
            -410,
            [TEAL, "lime_concrete", "yellow_concrete"][(x - 751) as usize],
        );
        for y in 81..=89 {
            let block = if center {
                match y {
                    82..=84 | 86..=88 => "light_blue_stained_glass",
                    _ => "cut_sandstone",
                }
            } else if y == 89 || y == 81 {
                "chiseled_sandstone"
            } else {
                "quartz_pillar"
            };
            w.set(x, y, -410, block);
        }
        for y in [81, 85] {
            w.set(x, y, -409, SILL);
        }
        for z in -409..=-408 {
            w.set(x, 79, z, if z == -408 { VIOLET } else { "smooth_quartz" });
        }
    }
    w.inscription(
        [752.5, 79.19, -406.97],
        [0., 0.],
        [1.85, 2.1],
        "M C M",
        "#fff8c9",
        false,
    );
    // Light the sign panels from the undersides of the upper sills.
    for z in [-425, -419, -413] {
        w.set(755, 80, z, "light[level=14]");
    }
}
