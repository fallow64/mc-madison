// Camp Randall Memorial Park. Run after art::detail (which also places the
// two field guns and monument) and the generic street furniture and trees.
use crate::World;

fn level(w: &mut World, x: i32, y: i32, z: i32, surface: &str, clearance: i32) {
    for h in w.ground(x, z).min(y)..=y {
        w.set(x, h, z, surface);
    }
    for h in 1..=clearance {
        w.set(x, y + h, z, "air");
    }
}

fn arch(w: &mut World) {
    let y = w.ground(-1310, 145);
    // Include the old south edge at 151. The survey puts the centre of
    // the opening at 144.4, in line with the walk from Randall Avenue.
    for x in -1312..=-1308 {
        for dz in -6i32..=7 {
            let z = 144 + dz;
            let a = dz.abs();
            let face = x != -1310;
            level(
                w,
                x,
                y,
                z,
                match a {
                    0..=1 => "bricks",
                    2..=6 => "smooth_stone",
                    _ => "grass_block",
                },
                18,
            );
            if a > 6 {
                continue;
            }
            // Projecting imposts and a shallow, stepped sheet-metal cap.
            if (-1311..=-1309).contains(&x) {
                for h in 1..=10 {
                    let r2 = a * a + (h - 4) * (h - 4);
                    let block = match h {
                        1..=4 if a < 3 => continue,
                        5..=7 if r2 < 9 => continue,
                        4 => "smooth_stone",
                        5..=8 if r2 <= 19 && face => "polished_andesite",
                        9 if a <= 4 && face => "smooth_stone",
                        10 if face && a % 2 == 0 => "chiseled_stone_bricks",
                        1 | 10 => "polished_andesite",
                        _ => "stone_bricks",
                    };
                    w.set(x, y + h, z, block);
                }
                if a < 6 {
                    w.set(x, y + 11, z, "polished_deepslate_slab");
                }
                if !face && a < 5 {
                    w.set(x, y + 11, z, "polished_deepslate");
                }
            } else {
                if a >= 3 {
                    w.set(x, y + 4, z, "smooth_stone_slab");
                }
                w.set(x, y + 10, z, "polished_andesite_slab[type=top]");
            }
        }
    }
    // Old Abe, with folded wings either side of the central shield.
    for (dz, wing) in [(-1, "south"), (1, "north")] {
        w.set(
            -1309,
            y + 11,
            144 + dz,
            &format!("polished_andesite_stairs[facing={wing}]"),
        );
    }
    w.set(-1309, y + 11, 144, "chiseled_stone_bricks");
    w.set(-1309, y + 12, 144, "andesite_wall");
    w.sign(
        -1308,
        y + 9,
        144,
        "east",
        ["", "CAMP RANDALL", "1912", ""],
        "pale_oak",
        "black",
    );

    for side in [-1, 1] {
        let z = 144 + 4 * side;
        // The recruit and the veteran stand out from the east elevation.
        w.set(-1308, y + 1, z, "polished_andesite");
        w.set(-1308, y + 2, z, "andesite_wall");
        w.set(
            -1308,
            y + 3,
            z,
            "polished_andesite_stairs[facing=west,half=top]",
        );
        w.set(-1308, y + 4, z, "stone_brick_wall");
        w.set(-1308, y + 5, z, "smooth_stone_slab");
        // Keep the shrub border just clear of each low inscription.
        if matches!(w.get(-1306, y + 1, z), "azalea" | "flowering_azalea") {
            w.set(-1306, y + 1, z, "air");
        }
        w.sign(
            -1307,
            y + 1,
            z,
            "east",
            if side > 0 {
                ["", "1861 – 1865", "", ""]
            } else {
                ["", "1912", "", ""]
            },
            "pale_oak",
            "black",
        );
        for x in -1306..=-1299 {
            let z = 144 + 3 * side;
            level(w, x, y, z, "coarse_dirt", 2);
            w.set(
                x,
                y + 1,
                z,
                if (x + 1306) % 3 == 0 {
                    "nether_brick_fence"
                } else {
                    "iron_chain[axis=x]"
                },
            );
        }
        let z = 144 + 8 * side;
        level(w, -1308, y, z, "polished_andesite", 6);
        for h in 1..=3 {
            w.set(-1308, y + h, z, "polished_blackstone_wall");
        }
        w.set(-1308, y + 4, z, "lantern");
    }
}

fn stockade(w: &mut World) {
    let y = w.ground(-1383, 303);
    // A four-metre square turned to face Monroe. Keep the timber walls
    // closed even where adjacent blocks meet diagonally. The protective
    // canopy extends one step past the barred openings.
    for dx in -4i32..=4 {
        for dz in -4i32..=4 {
            let x = -1383 + dx;
            let z = 303 + dz;
            let r = dx.abs() + dz.abs();
            if r > 4 {
                continue;
            }
            if r == 4 {
                w.set(x, y + 4, z, "polished_deepslate_slab");
                continue;
            }
            level(
                w,
                x,
                y,
                z,
                if r == 3 {
                    "polished_andesite"
                } else {
                    "spruce_planks"
                },
                18,
            );
            if r == 3 {
                let beam = if dx * dz > 0 {
                    "spruce_log[axis=x]"
                } else {
                    "spruce_log[axis=z]"
                };
                w.set(x, y + 1, z, beam);
                w.set(
                    x,
                    y + 2,
                    z,
                    if dx == 0 || dz == 0 {
                        "dark_oak_log"
                    } else if dx.abs() == 1 || dx + dz == 3 {
                        "iron_bars[north=true,south=true,east=true,west=true]"
                    } else {
                        "stripped_spruce_log"
                    },
                );
                w.set(x, y + 3, z, beam);
            }
            w.set(
                x,
                y + 4,
                z,
                if r >= 2 {
                    "polished_deepslate_slab[type=top]"
                } else {
                    "polished_deepslate"
                },
            );
            if r < 2 {
                w.set(x, y + 5, z, "polished_deepslate_slab");
            }
        }
    }
    w.sign(
        -1382,
        y + 1,
        306,
        "south",
        ["Camp Randall", "Stockade", "", "Guardhouse"],
        "dark_oak",
        "white",
    );
}

// Follow the two surveyed paths, rounding only at block placement.
fn path(w: &mut World, points: &[(i32, i32)], brick: bool) {
    for pair in points.windows(2) {
        let (x, z) = pair[0];
        let (dx, dz) = (pair[1].0 - x, pair[1].1 - z);
        let n = dx.abs().max(dz.abs());
        for i in 0..=n {
            let t = i as f64 / n as f64;
            let cx = x + (dx as f64 * t).round() as i32;
            let cz = z + (dz as f64 * t).round() as i32;
            let width = if brick { 2 } else { 1 };
            for offset in -width..=width {
                let (x, z) = if dx.abs() >= dz.abs() {
                    (cx, cz + offset)
                } else {
                    (cx + offset, cz)
                };
                let y = w.ground(x, z);
                let block = if brick && offset.abs() < 2 {
                    "bricks"
                } else {
                    "smooth_stone"
                };
                level(w, x, y, z, block, 3);
            }
        }
    }
}

pub fn detail(w: &mut World) {
    path(
        w,
        &[
            (-1296, 144),
            (-1335, 144),
            (-1342, 144),
            (-1351, 142),
            (-1360, 137),
            (-1367, 129),
            (-1371, 127),
            (-1381, 125),
            (-1397, 124),
        ],
        true,
    );
    path(
        w,
        &[
            (-1296, 154),
            (-1304, 156),
            (-1313, 160),
            (-1317, 165),
            (-1324, 178),
            (-1381, 294),
            (-1390, 304),
        ],
        false,
    );
    path(w, &[(-1381, 294), (-1375, 313)], false);
    arch(w);
    stockade(w);

    for x in -1320..=-1318 {
        let y = w.ground(x, 148);
        level(w, x, y, 148, "andesite", 2);
        w.set(x, y + 1, 148, "spruce_stairs[facing=south]");
    }
    let y = w.ground(-1316, 148);
    level(w, -1316, y, 148, "andesite", 2);
    w.set(-1316, y + 1, 148, "composter");
    // Low plantings leave the sight line through the arch open.
    for side in [-1, 1] {
        for x in -1333..=-1323 {
            let z = 144 + 4 * side;
            let y = w.ground(x, z);
            if w.get(x, y + 1, z) == "air" {
                w.set(x, y + 1, z, "azalea_leaves[persistent=true]");
            }
        }
    }
    for (cx, cz) in [(-1303, 150), (-1303, 138), (-1382, 298)] {
        for dx in -2i32..=2 {
            for dz in -1i32..=1 {
                if dx.abs() + dz.abs() > 2 {
                    continue;
                }
                let (x, z) = (cx + dx, cz + dz);
                let y = w.ground(x, z);
                if matches!(w.get(x, y + 1, z), "air" | "short_grass") {
                    w.set(x, y, z, "grass_block");
                    w.set(
                        x,
                        y + 1,
                        z,
                        if dz == 0 { "red_tulip" } else { "white_tulip" },
                    );
                }
            }
        }
    }
}
