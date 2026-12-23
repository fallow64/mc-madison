//! Under the trees along the gravel stretch of Howard Temin Lakeshore Path.
use super::{hash, turf};
use crate::World;

fn clear(w: &World, x: i32, y: i32, z: i32) -> bool {
    w.ground(x, z) == y
        && turf(w.get(x, y, z))
        && w.get(x, y + 1, z) == "air"
        && w.get(x, y + 2, z) == "air"
}

fn clearings(w: &mut World) {
    // A windfall at the foot of the slope. Step down onto it from the
    // trail side, with the fireflies on the lower shelf at the waterline.
    let y = w.ground(-1186, -604);
    if (-1188..=-1185).all(|x| clear(w, x, y, -604)) {
        for x in -1188..=-1185 {
            w.set(x, y + 1, -604, "oak_log[axis=x]");
        }
        w.set(-1188, y + 2, -604, "moss_carpet");
        w.set(-1185, y + 2, -604, "lantern");
    }

    // A red and white picnic tucked into the flat below the bend. Keep
    // the cake and light beside the blanket so both rest on solid ground.
    let y = w.ground(-915, -562);
    if (-916..=-913).all(|x| (-563..=-562).all(|z| clear(w, x, y, z))) {
        for x in -916..=-914 {
            for z in -563..=-562 {
                let rug = if (x + z) % 2 == 0 {
                    "red_carpet"
                } else {
                    "white_carpet"
                };
                w.set(x, y + 1, z, rug);
            }
        }
        w.set(-913, y + 1, -563, "lantern");
        w.set(-913, y + 1, -562, "cake[bites=2]");
    }
}

pub fn detail(w: &mut World) {
    clearings(w);
    for x in -1350..=-846 {
        // Leave the surveyed bench, lookout and their approaches open.
        if (-1318..=-1306).contains(&x) || (-993..=-974).contains(&x) {
            continue;
        }
        let Some(lake) = (-710..=-540).rev().find(|&z| w.get(x, 60, z) == "water") else {
            continue;
        };
        let Some(path) = (lake + 3..=lake + 14).find(|&z| w.get(x, w.ground(x, z), z) == "gravel")
        else {
            continue;
        };
        // Let the trail steer the ribbons of plants. Break them into
        // irregular drifts with gaps for views as the shore turns.
        for z in lake + 1..=path + 11 {
            let d = z - path;
            let y = w.ground(x, z);
            if (-1..=4).contains(&d) || !clear(w, x, y, z) {
                continue;
            }
            let h = hash(x, z + 153);
            let patch = hash((x + (h % 5) as i32).div_euclid(9), d.div_euclid(4));
            if h % 100 >= 12 + patch % 47 {
                continue;
            }
            let plant = if d < 0 {
                match (patch / 47 % 5, h / 100 % 9) {
                    (0 | 1, 0..=2) if y <= 61 => "firefly_bush",
                    (2, 0..=3) => "wildflowers[flower_amount=3,facing=west]",
                    (3, 0..=3) => "azure_bluet",
                    (_, 0..=4) => "fern",
                    _ => "short_grass",
                }
            } else {
                // The wooded uphill side has pockets of deeper leaf litter
                // and broad ferns, away from the shoulders of the path.
                match (patch / 47 % 4, h / 100 % 8) {
                    (0, 0..=3) => "leaf_litter[segment_amount=3,facing=south]",
                    (1, 0..=2) if d >= 7 => {
                        w.set(x, y + 2, z, "large_fern[half=upper]");
                        "large_fern[half=lower]"
                    }
                    (2, 0..=1) => "lily_of_the_valley",
                    (_, 0..=4) => "fern",
                    _ => "leaf_litter[segment_amount=2,facing=east]",
                }
            };
            w.set(x, y + 1, z, plant);
        }
    }
}
