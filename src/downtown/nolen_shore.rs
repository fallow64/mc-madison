//! 350 S Hamilton. OSM outline, 305771 first returns and the Founders 3
//! Nolen Shore exterior (east entrance). Coordinates are absolute block metres.
use crate::{World, buildings::raster};

const STONE: &str = "smooth_sandstone";
const GLASS: &str = "light_blue_stained_glass";
const TRIM: &str = "prismarine_bricks";
const ROOF: &str = "gray_concrete";
const RAIL: &str = "iron_bars";
const BRICK: &str = "bricks";

fn footprint() -> Vec<[f64; 2]> {
    vec![
        [697.9395, 415.8327],
        [675.5082, 414.8947],
        [675.4269, 416.8930],
        [661.7287, 416.3256],
        [631.1541, 383.1123],
        [634.8690, 379.7058],
        [639.6627, 375.3296],
        [644.1889, 371.1904],
        [648.0874, 367.6335],
        [651.6432, 364.3780],
        [656.1691, 360.2498],
        [660.9296, 355.8949],
        [664.2175, 352.8875],
        [676.6749, 366.4237],
        [678.0471, 365.1623],
        [687.1452, 375.0463],
        [699.6142, 375.5677],
        [699.4047, 380.6411],
        [700.3837, 381.7470],
        [701.2872, 382.9287],
        [701.9753, 383.9485],
        [702.5892, 384.9997],
        [703.1454, 386.0714],
        [703.6196, 387.1630],
        [704.0361, 388.2752],
        [704.4376, 389.6314],
        [704.7639, 391.0523],
        [704.9699, 392.4030],
        [705.1079, 394.1408],
        [705.1088, 395.5413],
        [705.0912, 395.8742],
        [705.0221, 396.8726],
        [704.8643, 398.1240],
        [704.6163, 399.3951],
        [704.2326, 400.8514],
        [703.7528, 402.2493],
        [703.2374, 403.4683],
        [702.6415, 404.6518],
        [702.0070, 405.7563],
        [701.2755, 406.8359],
        [700.5814, 407.7497],
        [699.7550, 408.7266],
        [698.8989, 409.6025],
        [698.1666, 410.4264],
        [697.9395, 415.8327],
    ]
}

// The bow faces slightly south of east. Keep the straight brick returns
// at either side of the inset balcony stacks.
fn tower(x: i32, z: i32) -> bool {
    match z {
        376..=382 => x >= 677,
        383..=405 => x >= 668,
        406..=414 => x >= 677,
        415 => x >= 682,
        _ => false,
    }
}

fn balcony(x: i32, z: i32) -> bool {
    let d = (z - 395).abs();
    (9..=14).contains(&d) && x >= 697 - (d - 9) / 2
}

fn edge(x: i32, z: i32, inside: impl Fn(i32, i32) -> bool) -> bool {
    [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .any(|(a, b)| !inside(x + a, z + b))
}

// Two nested penthouse terraces and the raised central mechanical roof.
fn cap(x: i32, z: i32) -> i32 {
    let d = (z - 395).abs();
    if x >= 673 && d <= 6 && x <= 701 - d / 4 {
        105
    } else if x >= 681 && d <= 13 && (x - 685).pow(2) + d * d <= 16 * 16 {
        if x <= 682 || d == 13 || (x - 685).pow(2) + d * d >= 14 * 14 {
            104
        } else {
            102
        }
    } else if x >= 671 && d <= 17 && (x - 684).pow(2) + d * d <= 19 * 19 {
        101
    } else {
        99
    }
}

pub fn detail(w: &mut World) {
    let rings = [footprint()];
    let mut cuts = Vec::new();
    let mut cells = std::collections::BTreeSet::new();
    for z in 353..=416 {
        raster(&rings, z, &mut cuts);
        for p in cuts.chunks_exact(2) {
            cells.extend((p[0]..p[1]).map(|x| (x, z)));
        }
    }
    let inside = |x, z| cells.contains(&(x, z));
    let wing = |x, z| inside(x, z) && x + z <= 1034;
    let body = |x, z| inside(x, z) && tower(x, z) && !balcony(x, z);
    for &(x, z) in &cells {
        let g = w.ground(x, z);
        let outer = edge(x, z, inside);

        let d = (z - 395).abs();
        let front = x >= 700 && d <= 8;
        let top = if tower(x, z) {
            cap(x, z)
        } else if wing(x, z) {
            73
        } else {
            66
        };
        // Remove the generic extrusion, including parapets and vents.
        for y in g + 1..=115 {
            w.set(x, y, z, "air");
        }
        // Shared parking podium and the diagonal row of Hamilton homes.
        for y in g + 1..=66 {
            let block = if y == 66 {
                if outer { STONE } else { "smooth_stone" }
            } else if !outer {
                continue;
            } else if front {
                if y == 65 { "cyan_stained_glass" } else { GLASS }
            } else if x >= 698 && (12..=16).contains(&d) && y <= 63 {
                "gray_stained_glass"
            } else if wing(x, z) && (x - z).rem_euclid(8) < 5 && y >= 63 {
                GLASS
            } else {
                STONE
            };
            w.set(x, y, z, block);
        }
        if wing(x, z) {
            let bay = (x - z).rem_euclid(8);
            for y in 67..=73 {
                let block = if y == 73 {
                    if edge(x, z, wing) {
                        "stone_brick_slab"
                    } else {
                        ROOF
                    }
                } else if !edge(x, z, wing) {
                    continue;
                } else if bay < 5 && y % 3 != 0 {
                    GLASS
                } else {
                    BRICK
                };
                w.set(x, y, z, block);
            }
        }
        if !tower(x, z) {
            continue;
        }
        let wall = edge(x, z, body);
        for y in 67..=top {
            let band = matches!(y, 69 | 72 | 75 | 78 | 81 | 84 | 87 | 90 | 93 | 96 | 99);
            let block = if y == top {
                if y == 104 || y == 105 && edge(x, z, |a, b| cap(a, b) == 105) {
                    "smooth_stone_slab"
                } else {
                    ROOF
                }
            } else if y >= 99 {
                if y == 99 || y == 102 {
                    ROOF
                } else if edge(x, z, |a, b| body(a, b) && cap(a, b) >= y) {
                    "gray_stained_glass"
                } else {
                    continue;
                }
            } else if balcony(x, z) {
                if band {
                    "smooth_stone_slab[type=top]"
                } else if outer && y % 3 == 1 {
                    RAIL
                } else {
                    continue;
                }
            } else if !wall {
                continue;
            } else if front {
                if d % 4 == 0 {
                    "gray_stained_glass"
                } else if band {
                    "cyan_stained_glass"
                } else {
                    GLASS
                }
            } else if x >= 697 && d >= 17 {
                if band { TRIM } else { GLASS }
            } else if (x >= 694 && d >= 15) || (x < 694 && (x + z) % 7 < 2) {
                BRICK
            } else if band {
                TRIM
            } else {
                GLASS
            };
            w.set(x, y, z, block);
        }
        // Recess the glazed vestibule so its suspended canopy can remain
        // entirely on the building side of the Hamilton property line.
        if front && x >= 703 {
            for y in g + 1..=64 {
                let block = if y == 64 {
                    if d <= 3 {
                        "smooth_quartz_slab"
                    } else {
                        "cyan_stained_glass"
                    }
                } else if x == 703 || d == 8 {
                    if d == 3 {
                        "polished_andesite"
                    } else {
                        "gray_stained_glass"
                    }
                } else if d == 7 {
                    RAIL
                } else {
                    "air"
                };
                w.set(x, y, z, block);
            }
            w.set(x, g, z, "smooth_stone");
            if x == 703 && (394..=395).contains(&z) {
                let hinge = if z == 394 { "left" } else { "right" };
                for (dy, half) in [(1, "lower"), (2, "upper")] {
                    w.set(
                        x,
                        g + dy,
                        z,
                        &format!("iron_door[facing=east,half={half},hinge={hinge}]"),
                    );
                }
            }
        }
    }
    // Paired housings and small fan curbs visible in the orthophoto.
    for x in [675, 679, 681] {
        for z in [393, 397] {
            w.set(x, 106, z, "light_gray_concrete");
            w.set(x + 1, 106, z, "polished_andesite_slab");
        }
    }
}
