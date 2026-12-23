//! South Bedford, from West Washington to the Brittingham Park Path. Run before
//! grade finishes the descent and before the Reedsburg rails are laid.
use crate::World;

// Continue the two-metre concrete walk over the driveway aprons. Only
// replace the driveway or ramp surface, leaving the rail bed, trees,
// curb furniture and raised apartment thresholds alone.
fn apron(w: &mut World, x: i32, z: i32) {
    let y = w.ground(x, z);
    if matches!(w.get(x, y, z), "gray_concrete" | "andesite")
        && (1..=3).all(|h| w.get(x, y + h, z) == "air")
    {
        w.set(x, y, z, "smooth_stone");
    }
}

fn sidewalks(w: &mut World) {
    // Match the adjacent sidewalk where the two parking entrances
    // between Washington and Main erased the concrete across the apron.
    for (x, z) in [(107, 472), (121, 488), (186, 559)] {
        for offset in -4..=4 {
            for across in -1..=1 {
                apron(w, x + offset + across, z + offset);
            }
        }
    }
    // OSM sidewalk junctions. The Wilson crossing continues through a
    // second short landing south of the rails before the block turns.
    for (x, z) in [(270, 680), (282, 696), (296, 681)] {
        for i in x - 1..=x + 1 {
            for j in z - 1..=z + 1 {
                apron(w, i, j);
            }
        }
    }
    // Three service entrances between Wilson and North Shore.
    for (x, z) in [(313, 728), (336, 725), (341, 730)] {
        for d in -3..=3 {
            for side in -1..=1 {
                apron(w, x + d + side, z + d);
            }
        }
    }
}

fn north_shore(w: &mut World) {
    // Widen the inside of the turn around the street sign at (344,760).
    for (x, z) in [(342, 762), (343, 763), (345, 760)] {
        let y = w.ground(x, z);
        if w.get(x, y, z) == "grass_block" && w.get(x, y + 1, z) == "air" {
            w.set(x, y, z, "smooth_stone");
        }
    }
    // OSM crossing:markings=surface normally resolves to brick. Here
    // surface:colour=green marks the shared path across Bedford itself.
    for z in 745..=762 {
        for x in 345..=354 {
            let y = w.ground(x, z);
            if w.get(x, y, z) == "bricks" {
                w.set(x, y, z, "green_concrete");
            }
        }
    }

    // Dane 2024, tile 1-2. Two parallel paint lines from the NE corner
    // of Bedford across BOTH halves of North Shore to the park ramp.
    // The footway graph stops at the kerbs. At 45 degrees a constant
    // z-x gives each line a single pixel and keeps the middle clear.
    for z in 743..=772 {
        for offset in -2i32..=2 {
            let x = z - 392 + offset;
            let y = w.ground(x, z);
            if !(1093..=1151).contains(&(x + z)) || (1..=3).any(|h| w.get(x, y + h, z) != "air") {
                continue;
            }
            let surface = match w.get(x, y, z) {
                "gray_concrete" | "grass_block"
                    if offset.abs() == 2 && (1101..=1144).contains(&(x + z)) =>
                {
                    "white_concrete"
                }
                "grass_block" | "andesite" if z <= 746 || z >= 767 => "smooth_stone",
                _ => continue,
            };
            w.set(x, y, z, surface);
        }
    }
}

fn park(w: &mut World) {
    // Along the parking row, beach sand has bled into the grass strip
    // on the inland side of the service lane. Keep the yellow dashes,
    // trees, actual beach and both service crossings untouched.
    for z in 788..=844 {
        let edge = 371 - ((z - 793) * 47 + 50) / 100;
        for x in edge - 8..=edge + 1 {
            let y = w.ground(x, z);
            if w.get(x, y + 1, z) != "air" {
                continue;
            }
            match w.get(x, y, z) {
                "sand" => w.set(x, y, z, "grass_block"),
                "light_gray_concrete" if x <= edge => w.set(x, y, z, "grass_block"),
                _ => {}
            }
        }
    }
    // Two short concrete spurs visible in the 2024 ortho join the path
    // to the parking apron on the north end of the boathouse.
    for (x, z) in [(335, 861), (330, 872)] {
        for offset in 0..=6 {
            for side in 0..=1 {
                let i = x + offset;
                let j = z + offset / 2 + side;
                if w.ground(i, j) == 59
                    && matches!(w.get(i, 59, j), "grass_block" | "moss_block" | "sand")
                    && matches!(w.get(i, 60, j), "air" | "short_grass")
                {
                    w.set(i, 59, j, "smooth_stone");
                    w.set(i, 60, j, "air");
                }
            }
        }
    }
}

pub(crate) fn connect(w: &mut World) {
    sidewalks(w);
    north_shore(w);
    park(w);
}
