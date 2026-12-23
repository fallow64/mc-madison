//! Short parking and drop-off edges where the paving meets a public path.
use super::{World, courts};

pub(crate) fn detail(w: &mut World) {
    hilton(w);
    art_lofts(w);
    southwest_path(w);
}

fn plant(w: &mut World, x: i32, z: i32, plant: &str) {
    if w.get(x, 61, z) == "grass_block" && w.get(x, 62, z) == "air" {
        w.set(x, 62, z, plant);
    }
}

fn hilton(w: &mut World) {
    // Tie the loop into the two service drives. Keep the white crossing
    // and the stone path that continues south between the two gardens.
    for z in 467..=486 {
        for x in -416..=-387 {
            if w.get(x, 61, z) == "cyan_terracotta" && w.get(x, 62, z) == "air" {
                w.set(x, 61, z, "gray_concrete");
            }
        }
    }

    // Flush concrete apron along the angled face of the hotel.
    for x in -414..=-395 {
        let z = 466 + (x + 414) * 4 / 10;
        for v in z - 2..=z {
            if matches!(w.get(x, 61, v), "gray_concrete" | "cyan_terracotta")
                && w.get(x, 62, v) == "air"
            {
                w.set(x, 61, v, "smooth_stone");
            }
        }
    }

    // Keep the paved cut-through beside the west island clear.
    for (x, z) in [
        (-414, 481),
        (-413, 481),
        (-413, 482),
        (-401, 487),
        (-402, 490),
    ] {
        plant(w, x, z, "azalea");
    }
    for (x, z) in [(-414, 482), (-412, 482), (-402, 487), (-403, 490)] {
        plant(w, x, z, "allium");
    }
}

fn art_lofts(w: &mut World) {
    // Two short bays between the service aisle and the rising walk.
    // Stop at the foot of the existing half-step up to the building.
    for z in 397..=403 {
        for x in -222..=-218 {
            if w.get(x, 61, z) == "andesite" && w.get(x, 62, z) == "air" {
                let paint = matches!(z, 397 | 400 | 403) && x < -218;
                w.set(
                    x,
                    61,
                    z,
                    if paint {
                        "white_concrete"
                    } else {
                        "light_gray_concrete"
                    },
                );
            }
        }
    }
    // The planting bed turns along the backs of the existing parked cars.
    for z in 404..=406 {
        for x in -219..=-215 {
            if w.get(x, 61, z) == "andesite" && w.get(x, 62, z) == "air" {
                let edge = z == 404 || x == -219 || x == -215;
                w.set(x, 61, z, if edge { "smooth_stone" } else { "grass_block" });
            }
        }
    }
    for z in 407..=415 {
        if w.get(-215, 61, z) == "cyan_terracotta" && w.get(-215, 62, z) == "air" {
            w.set(-215, 61, z, "smooth_stone");
        }
    }
    for (x, z) in [
        (-218, 405),
        (-217, 405),
        (-216, 406),
        (-214, 408),
        (-214, 409),
        (-214, 413),
    ] {
        plant(w, x, z, "azalea");
    }
    plant(w, -217, 406, "flowering_azalea");
}

fn southwest_path(w: &mut World) {
    // Finish the narrow seam on the lot side of the cycleway. Leave the
    // existing centreline, path shoulders and driveway across the end open.
    for z in 661..=701 {
        for x in z - 605..=z - 599 {
            if w.get(x, 62, z) == "cyan_terracotta" && w.get(x, 63, z) == "air" {
                w.set(x, 62, z, "smooth_stone");
            }
        }
    }
    // Two runs of diagonal bays. The second steps west as the path bends.
    courts::bank(w, 62, -605, 732, 760, true);
    courts::bank(w, 62, -607, 764, 780, true);
    courts::park(w, 62, -605, 742, true);
    courts::park(w, 62, -605, 754, true);
}
