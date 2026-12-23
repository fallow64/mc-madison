//! Surface lots where the surveyed aisles surround planted ground. Finish
//! after the municipal pavement pass so it cannot stripe the new islands.
//! The downtown grid uses u = x - z and v = x + z, as in streets::courts.
use crate::{
    World,
    landscape::trees::Tree,
    streets::courts::{bank, cell, park},
};

const LOT: &str = "light_gray_concrete";

fn plant(w: &mut World, x: i32, z: i32, edge: bool) {
    let y = w.ground(x, z);
    // Limit removal to paint and the matching pavement risers. In
    // particular, keep active drives, walkways and vehicle barriers.
    if !matches!(
        w.get(x, y, z),
        LOT | "smooth_stone" | "cyan_terracotta" | "grass_block"
    ) || !matches!(
        w.get(x, y + 1, z),
        "air" | "light_gray_concrete_slab" | "smooth_stone_slab"
    ) || w.get(x, y + 2, z) != "air"
    {
        return;
    }
    let step = w.get(x, y + 1, z) != "air";
    if edge {
        w.set(x, y, z, "polished_andesite");
        if step {
            w.set(x, y + 1, z, "polished_andesite_slab");
        }
        return;
    }
    w.set(x, y, z, "grass_block");
    let cover = match (x * 73 + z * 37 + x * z).rem_euclid(31) {
        0..=2 => "short_grass",
        3 => "azalea",
        4 => "oxeye_daisy",
        _ => "air",
    };
    w.set(x, y + 1, z, cover);
}

fn shade(w: &mut World, x: i32, z: i32, height: i32) {
    let y = w.ground(x, z);
    if w.get(x, y, z) != "grass_block" || !(2..=height).all(|dy| w.get(x, y + dy, z) == "air") {
        return;
    }
    let species = if height >= 9 { "Honeylocust" } else { "Maple" };
    let mut tree = Tree::new(x, z, height, species, true);
    w.set(x, y + 1, z, "air");
    let crown = tree
        .connected(|a, h, b| w.get(x + a, y + h, z + b) == "air" && ((a, b) == (0, 0) || h >= 4));
    if crown.len() < 20 {
        return;
    }
    w.set(x, y, z, "rooted_dirt");
    for (a, h, b, block) in crown {
        w.set(x + a, y + h, z + b, block);
    }
}

fn island(w: &mut World, u: i32, v: i32, width: i32, depth: i32, height: i32) {
    for a in -width..=width {
        for b in -depth..=depth {
            if (u + v + a + b) % 2 != 0 || (a.abs() == width && b.abs() == depth) {
                continue;
            }
            let (x, z) = cell(u + a, v + b);
            plant(w, x, z, a.abs() == width || b.abs() == depth);
        }
    }
    if height > 0 {
        let (x, z) = cell(u, v);
        shade(w, x, z, height);
    }
}

fn braxton(w: &mut World) {
    // The central lawn sits above the parked rows. Keep their existing
    // bumpers and the open strip between the island and each end row.
    for z in 736..=768 {
        let inset = (738 - z).max(z - 766).max(0);
        let west = -589 + inset;
        let east = -575 - inset;
        for x in west..=east {
            plant(w, x, z, x == west || x == east || z == 736 || z == 768);
        }
    }
    shade(w, -586, 742, 8);
    shade(w, -580, 748, 9);
    shade(w, -585, 759, 10);
    shade(w, -579, 764, 7);
}

fn east_side(w: &mut World) {
    // South Franklin. Preserve the thin shade strip at the building,
    // and give the two longer banks separate canopy breaks.
    island(w, 1735, 959, 4, 4, 9);
    island(w, 1758, 952, 4, 5, 8);
    island(w, 1759, 979, 4, 5, 9);
    for (y, u, v) in [
        (62, 1716, 932),
        (62, 1716, 936),
        (61, 1740, 940),
        (61, 1740, 944),
        (61, 1730, 970),
        (61, 1730, 974),
        (61, 1739, 977),
        (60, 1765, 963),
        (60, 1765, 967),
        (60, 1782, 948),
        (60, 1782, 976),
    ] {
        park(w, y, u, v, true);
    }

    // East Washington. The two parking aisles share a narrow green seam.
    island(w, 2057, 657, 3, 4, 8);
    island(w, 2054, 686, 3, 4, 9);
    for (u, v) in [
        (2035, 659),
        (2035, 675),
        (2050, 668),
        (2050, 672),
        (2063, 673),
        (2063, 677),
        (2061, 693),
        (2078, 690),
    ] {
        park(w, 59, u, v, true);
    }
}

fn proudfit(w: &mut World) {
    // The Southwest Path runs alongside the oblique row. Keep the full
    // travel lane free and split the wider central bank with a tree island.
    island(w, -688, 608, 5, 16, 10);
    let (x, z) = cell(-688, 598);
    shade(w, x, z, 8);
    island(w, -716, 574, 4, 4, 8);
    island(w, -660, 576, 4, 4, 9);

    // Pedestrian cut-through across the rows to the long cross aisle.
    // Keep grade changes and the dark drive surfaces themselves intact.
    for u in -721..=-619 {
        for v in 579..=581 {
            if (u + v) % 2 != 0 {
                continue;
            }
            let (x, z) = cell(u, v);
            if matches!(w.get(x, 62, z), LOT | "smooth_stone") && w.get(x, 63, z) == "air" {
                w.set(x, 62, z, "andesite");
            }
        }
    }
    for (u, v) in [
        (-720, 584),
        (-720, 588),
        (-722, 604),
        (-709, 613),
        (-709, 617),
        (-695, 589),
        (-695, 601),
        (-677, 615),
        (-677, 619),
        (-666, 588),
        (-664, 600),
        (-664, 604),
        (-660, 616),
        (-653, 595),
        (-653, 599),
        (-649, 611),
        (-641, 559),
        (-641, 563),
        (-637, 583),
        (-637, 587),
        (-635, 591),
        (-629, 607),
        (-629, 611),
        (-623, 623),
    ] {
        park(w, 62, u, v, true);
    }
    for u in [-710, -706, -690, -682] {
        park(w, 62, u, 644, false);
    }
}

fn brittingham(w: &mut World) {
    // A short pair of rows within the park loop. The two islands face
    // the playground and the beach. Both paths remain outside the banks.
    for u in [-1475, -1465] {
        bank(w, 59, u, 522, 562, true);
    }
    for (u, v) in [
        (-1475, 528),
        (-1475, 536),
        (-1475, 540),
        (-1465, 548),
        (-1465, 556),
    ] {
        park(w, 59, u, v, true);
    }
    for v in [519, 565] {
        island(w, -1470, v, 7, 3, 0);
    }
}

fn back_lots(w: &mut World) {
    // West Mifflin. Carry the L-shaped drive to a turning head between
    // short runs of employee spaces. Stop before the gravel footpath.
    for u in -217..=-204 {
        for v in 380..=384 {
            if (u + v) % 2 == 0 {
                let (x, z) = cell(u, v);
                if w.get(x, 61, z) == LOT && w.get(x, 62, z) == "air" {
                    w.set(x, 61, z, "gray_concrete");
                }
            }
        }
    }
    bank(w, 61, -199, 366, 378, true);
    bank(w, 61, -185, 368, 388, true);
    bank(w, 61, 369, -217, -205, false);
    for (u, v) in [(-199, 372), (-185, 374), (-185, 378), (-185, 386)] {
        park(w, 61, u, v, true);
    }
    park(w, 61, -215, 369, false);
    island(w, -215, 377, 3, 2, 7);

    // North Bedford. Keep the existing diagonal paint and leave the
    // garage aprons clear on both sides of the small rear garden.
    for u in [-290, -281] {
        park(w, 61, u, 229, false);
    }
    island(w, -274, 236, 4, 5, 8);

    // North Henry. These rows are level inside the sloping outer drive.
    for (u, v) in [(441, 301), (445, 301), (449, 311), (440, 326), (457, 325)] {
        park(w, 64, u, v, false);
    }
    park(w, 65, 470, 300, true);
}

fn gilman(w: &mut World) {
    // The high and low drives behind the houses meet on a steep bank.
    // Keep the slope unpainted, with two level stalls at its lower end.
    for u in 1060..=1069 {
        for v in -138..=-123 {
            if (u + v) % 2 != 0 {
                continue;
            }
            let (x, z) = cell(u, v);
            let y = w.ground(x, z);
            if !(76..=77).contains(&y)
                || !matches!(w.get(x, y, z), LOT | "white_concrete")
                || !matches!(
                    w.get(x, y + 1, z),
                    "air" | "white_concrete_slab" | "light_gray_concrete_slab"
                )
                || w.get(x, y + 2, z) != "air"
            {
                continue;
            }
            let step = w.get(x, y + 1, z) != "air";
            w.set(x, y, z, LOT);
            if y == 76 && (1061..=1065).contains(&u) && (-132..=-124).contains(&v) {
                w.set(x, y + 1, z, "air");
            } else if step {
                w.set(x, y + 1, z, "light_gray_concrete_slab");
            }
        }
    }
    bank(w, 76, 1063, -132, -124, true);
    park(w, 76, 1063, -126, true);
}

pub(super) fn detail(w: &mut World) {
    braxton(w);
    east_side(w);
    proudfit(w);
    brittingham(w);
    back_lots(w);
    gilman(w);
}
