//! Small planted spaces beside paths and service lanes.
use crate::World;

pub(crate) fn detail(w: &mut World) {
    nolen_shore(w);
    hub(w);
    mills(w);
    dayton(w);
}

// The paving layer still marks two old parking pads between West Johnson
// and West Dayton. The 2024 aerial shows open ground here. Retain the
// diagonal walk, the street terrace and the paved approach to the building.
fn dayton(w: &mut World) {
    use crate::landscape::hash;
    for x in 514..=566 {
        for z in -410..=-356 {
            let y = w.ground(x, z);
            if !(70..=71).contains(&y)
                || w.get(x, y, z) != "cyan_terracotta"
                || w.get(x, y + 1, z) != "air"
            {
                continue;
            }
            let patch = hash(x / 4, z / 4);
            let seed = hash(x, z);
            let soil = match patch % 9 {
                0 if !seed.is_multiple_of(3) => "coarse_dirt",
                1 | 2 => "moss_block",
                _ => "grass_block",
            };
            w.set(x, y, z, soil);
            // A loose bank of shrubs on the high edge, with patches of
            // ferns and wildflowers lower down. Leave both walk edges open.
            let plant = match (patch % 9, seed % 12) {
                _ if (929..=931).contains(&(x - z)) && patch % 5 < 2 => "azalea",
                (1 | 2, 0..=3) => "fern",
                (3, 0 | 1) => "oxeye_daisy",
                (4, 0 | 1) => "dandelion",
                (_, 4 | 5) => "short_grass",
                _ => continue,
            };
            w.set(x, y + 1, z, plant);
        }
    }
}

fn nolen_shore(w: &mut World) {
    // The two garden strips follow the arc of the drive. The sandy
    // patches on the backs of the beds are inland of the rail ballast.
    for x in 700..=723 {
        for z in 400..=425 {
            let y = w.ground(x, z);
            if (59..=60).contains(&y) && w.get(x, y, z) == "sand" && w.get(x, y + 1, z) == "air" {
                w.set(x, y, z, "grass_block");
            }
        }
    }
    // Low drifts behind the existing flowers and around the street tree.
    for (x, z, len) in [
        (704, 423, 4),
        (709, 420, 4),
        (713, 416, 3),
        (717, 412, 3),
        (719, 408, 3),
    ] {
        for i in 0..len {
            for j in 0..=1 {
                let (u, v) = (x + i + j, z - i);
                if w.get(u, 60, v) != "grass_block"
                    || !matches!(w.get(u, 61, v), "air" | "short_grass")
                {
                    continue;
                }
                let plant = match (i, j) {
                    (0, 0) => "allium",
                    (1, 0) => "flowering_azalea",
                    (_, 0) => "azalea",
                    (1, 1) => "azalea_leaves[persistent=true]",
                    _ => "fern",
                };
                w.set(u, 61, v, plant);
            }
        }
    }
}

// A pair of seating bays on the lower deck. Keep the central aisle,
// façade access and the existing chairs near the south parapet clear.
fn hub(w: &mut World) {
    for (x, z, dir) in [(-156, -185, 1), (-133, -175, -1)] {
        for i in 0..=8 {
            for j in 0..=5 {
                let (u, v) = (x + dir * j, z + i);
                if w.get(u, 70, v) != "smooth_stone" || w.get(u, 71, v) != "air" {
                    continue;
                }
                if j == 0 || (j < 3 && (i == 0 || i == 8)) {
                    w.set(u, 71, v, "polished_andesite");
                    let top = match (i, j) {
                        (_, 2) => "lantern",
                        (2 | 6, 0) => "flowering_azalea_leaves[persistent=true]",
                        _ => "azalea_leaves[persistent=true]",
                    };
                    w.set(u, 72, v, top);
                } else {
                    w.set(u, 70, v, "stripped_spruce_log[axis=x]");
                    if j == 1 && (2..=6).contains(&i) {
                        let seat = if dir == 1 {
                            "oak_stairs[facing=west]"
                        } else {
                            "oak_stairs[facing=east]"
                        };
                        w.set(u, 71, v, seat);
                    } else if j == 3 && (3..=5).contains(&i) {
                        w.set(u, 71, v, "smooth_sandstone_slab");
                    }
                }
            }
        }
    }
}

fn mills(w: &mut World) {
    // Keep the shared asphalt lane and room to turn at the garage
    // door (-939,987). Square up the gravel along the house foundation.
    for x in -938..=-930 {
        for z in 981..=989 {
            if !matches!(w.get(x, 66, z), "grass_block" | "gravel") || w.get(x, 67, z) != "air" {
                continue;
            }
            let surface = if x >= -931 {
                "grass_block"
            } else if x == -932 || z == 989 {
                "stone_bricks"
            } else if x <= -936 && (986..=988).contains(&z) {
                "smooth_stone"
            } else {
                "gravel"
            };
            w.set(x, 66, z, surface);
        }
    }
    // A narrow trellis against the blank bay beside the paired windows.
    for z in 982..=988 {
        if w.get(-929, 66, z) != "grass_block" || w.get(-929, 67, z) != "air" {
            continue;
        }
        if z == 983 || z == 987 {
            for y in 67..=69 {
                w.set(-929, y, z, "oak_fence");
            }
        } else {
            let plant = match z {
                985 => "pink_tulip",
                986 => "oxeye_daisy",
                _ => "azalea",
            };
            w.set(-929, 67, z, plant);
        }
        if (983..=987).contains(&z) {
            w.set(-929, 70, z, "oak_slab");
        }
    }
    for z in [983, 987] {
        w.set(-930, 67, z, "flowering_azalea_leaves[persistent=true]");
        w.set(-930, 68, z, "azalea_leaves[persistent=true]");
    }
}
