//! 1415 Engineering Drive and the summer 2026 work across the street.
//! OSM outline, Dane 2024 ortho and 303771.grid. The imagery still has
//! 1410 and Máquina. Neither survived site preparation for the Levy Center.
use crate::{World, buildings::raster};
use std::io::{BufRead, BufReader};

const PANEL: &str = "light_gray_concrete";
const TRIM: &str = "smooth_stone";
const GLASS: &str = "light_blue_stained_glass";
const METAL: &str = "polished_andesite";
const DARK: &str = "polished_deepslate";
const RED: &str = "red_concrete";
const AIR: &str = "air";
const GOLD: &str = "yellow_concrete";

fn post(w: &mut World, x: i32, z: i32, a: i32, b: i32, m: &str) {
    for y in a..=b {
        w.set(x, y, z, m);
    }
}

// Coordinates along the angled north frontage and back from its leading edge.
fn local(x: i32, z: i32) -> (i32, i32) {
    (
        x + 1384 + ((z - 22) as f64 * 0.043).round() as i32,
        z - 22 - ((x + 1384) as f64 * 0.043).round() as i32,
    )
}

fn top(x: i32, z: i32) -> i32 {
    let (u, d) = local(x, z);
    match (u, d) {
        (-36..=36, ..=5) => 88,
        (-36..=36, 6..=26) | (-36..=-26, 27..=37) => 93,
        (-40..=-37, 6..=75) => 85,
        (-25..=36, 27..=32) | (15..=36, 33..=66) => 86,
        (-34..=-21, 38..=52) => 81,
        (-34..=14, 33..=66) => 74,
        (-34..=27, 67..) => 76,
        _ => 81,
    }
}

fn hall(w: &mut World, outline: &[[f64; 2]]) {
    let rings = [outline.to_vec()];
    let mut cuts = Vec::new();
    let mut plan = [[0; 168]; 96];
    for z in 20..112 {
        raster(&rings, z, &mut cuts);
        for pair in cuts.chunks_exact(2) {
            for x in pair[0]..pair[1] {
                plan[(z - 18) as usize][(x + 1466) as usize] = top(x, z);
            }
        }
    }
    let mut decks = vec![];
    let height = |x: i32, z: i32| plan[(z - 18) as usize][(x + 1466) as usize];
    for z in 20..112 {
        for x in -1464..=-1301 {
            let h = height(x, z);
            if h == 0 {
                continue;
            }
            if h != 93 {
                decks.push(((x, z), h));
            }
            let (u, d) = local(x, z);
            let north = height(x, z - 1);
            let back = height(x, z + 1);
            let side = height(x - 1, z).min(height(x + 1, z));
            let low = north.min(back).min(side);
            let front = u.abs() <= 35 && d <= 6;
            let modern = u.abs() <= 36 && d < 33;
            let bay = if front || north.min(back) <= side {
                u
            } else {
                d
            }
            .rem_euclid(6);
            post(w, x, z, 67, 105, AIR);
            w.set(x, 66, z, TRIM);
            for (dx, dz) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                if height(x + dx, z + dz) == 0 {
                    for y in 70..100 {
                        if matches!(
                            w.get(x + dx, y, z + dz),
                            "smooth_stone_slab" | "polished_deepslate_slab"
                        ) {
                            w.set(x + dx, y, z + dz, AIR)
                        }
                    }
                }
            }
            for y in 67..=h {
                let level = (y - 66) % 5;
                if front && north == 0 && matches!(y, 78 | 83 | 87) {
                    continue;
                }
                let block = if y == h {
                    if low < h {
                        METAL
                    } else if h == 93 {
                        "light_gray_terracotta"
                    } else {
                        "gray_concrete"
                    }
                } else if front && y <= 76 {
                    // Open two-storey arcade with a recessed glass lobby.
                    if d <= 1 && u != 0 && u % 8 == 0 {
                        "iron_block"
                    } else if d == 6 {
                        if u % 8 == 0 || y == 72 { METAL } else { GLASS }
                    } else if y == 76 && u % 4 == 0 && d == 3 {
                        "sea_lantern"
                    } else {
                        continue;
                    }
                } else if front && y == 77 {
                    TRIM
                } else if front && d <= 1 && y >= 78 {
                    match y {
                        78 | 83 => "gray_concrete",
                        80 | 81 | 85 | 86 if matches!(bay, 1 | 2 | 4) => GLASS,
                        87 => DARK,
                        _ => PANEL,
                    }
                } else if y > low {
                    if y == 67 || y == h - 1 {
                        TRIM
                    } else if modern && d <= 7 {
                        PANEL
                    } else if (1..=4).contains(&bay) && (2..=4).contains(&level) {
                        if bay == 3 {
                            METAL
                        } else {
                            "gray_stained_glass"
                        }
                    } else if level == 1 && bay != 0 {
                        TRIM
                    } else if modern {
                        PANEL
                    } else {
                        "bricks"
                    }
                } else if level == 1 && y >= 72 && y < h - 2 {
                    TRIM
                } else {
                    continue;
                };
                w.set(x, y, z, block);
            }
            // Four short translucent roof monitors, with metal end caps.
            for c in [-16, 2, 13, 35] {
                if h == 93 && (u - c).abs() <= 2 && (10..=16).contains(&d) {
                    let edge = (u - c).abs() == 2;
                    post(
                        w,
                        x,
                        z,
                        93,
                        if edge { 94 } else { 95 },
                        if edge || d == 10 || d == 16 {
                            METAL
                        } else {
                            GLASS
                        },
                    );
                }
            }
            if h == 93 && (23..=26).contains(&u) && (13..=16).contains(&d) {
                post(w, x, z, 94, 96, PANEL);
                w.set(x, 97, z, "polished_blackstone_slab");
            }
            if h == 86 && (-8..=2).contains(&u) && d <= 31 {
                w.set(x, h, z, GLASS)
            }
        }
    }
    crate::buildings::roofscape::service(w, &decks, (1, 0), 4);
}

fn entry(w: &mut World) {
    for x in -1417..=-1351 {
        let u = x + 1384;
        let face = (20..26).find(|&z| local(x, z).1 == 0).unwrap();
        for z in face - 4..=face + 5 {
            let d = z - face;
            if d < 0 && z >= 18 {
                let y = w.ground(x, z);
                if (65..=67).contains(&y) {
                    w.set(
                        x,
                        y,
                        z,
                        if u % 8 == 0 || d == -4 {
                            TRIM
                        } else {
                            "bricks"
                        },
                    );
                    if d == -3 && u % 4 == 0 && u.abs() > 5 && w.get(x, y + 1, z) == AIR {
                        w.set(x, y + 1, z, "andesite_wall");
                    }
                }
            }
            if d >= 0 {
                w.set(x, 66, z, if u % 8 == 0 { METAL } else { TRIM });
                if d == 0 && (26..=31).contains(&u.abs()) {
                    w.set(x, 67, z, "oak_leaves[persistent=true]");
                } else if d == 0 && u % 8 != 0 && u.abs() > 5 {
                    w.set(x, 67, z, "smooth_stone_slab")
                }
                if u != 0 && u % 8 == 0 && d <= 1 {
                    post(w, x, z, 67, 76, "iron_block")
                }
            }
        }
        // Central vestibule. Keep the two passages all the way through the
        // curtain wall open even where its rasterization steps by a metre.
        if u.abs() <= 6 {
            for z in 26..=31 {
                post(
                    w,
                    x,
                    z,
                    67,
                    71,
                    if u.abs() == 6 || z == 26 && matches!(u.abs(), 1 | 5) {
                        RED
                    } else if z == 26 && u.abs() <= 1 {
                        GLASS
                    } else {
                        AIR
                    },
                );
            }
        }
    }
    for x in -1394..=-1374 {
        for z in 20..=27 {
            w.set(
                x,
                71,
                z,
                if z == 20 || x == -1394 || x == -1374 {
                    RED
                } else if z == 23 && x % 4 == 0 {
                    "sea_lantern"
                } else {
                    METAL
                },
            );
        }
    }
    w.inscription(
        [-1383.5, 71.08, 19.96],
        [180., 0.],
        [4.2, 3.8],
        "ENGINEERING HALL",
        "#FFFFFF",
        true,
    );
    for u in [-28, -20, -12, 12, 20, 28] {
        let x = u - 1384;
        let z = 25 + u / 20;
        w.set(x, 67, z, "iron_bars");
        w.set(x, 68, z, "smooth_stone_slab");
        for dx in [-2, 2] {
            w.set(
                x + dx,
                67,
                z,
                if dx < 0 {
                    "spruce_stairs[facing=west]"
                } else {
                    "spruce_stairs[facing=east]"
                },
            );
        }
    }
}

// The 253-foot tower crane reported in UW CBE's spring 2026 newsletter.
// Position, slewing angle and extent of formwork are illustrative.
fn crane(w: &mut World) {
    use crate::world::models::Part;
    let mut add = |[x, y, z]: [f64; 3], size, yaw, tilt, material| {
        w.parts.push(Part::new(
            [-1361.5 + x, y, -18.5 + z],
            material,
            size,
            yaw,
            tilt,
            4.,
        ));
    };
    // The mast and triangular jib share a square-section truss.
    let mut beam = |[x, y, z]: [f64; 3], [u, v, t]: [f64; 3], width, material| {
        let (dx, dy, dz) = (u - x, v - y, t - z);
        let run = dx.hypot(dz);
        add(
            [(x + u) / 2., (y + v) / 2., (z + t) / 2.],
            [run.hypot(dy) as f32, width, width],
            dz.atan2(dx) as f32,
            dy.atan2(run) as f32,
            material,
        );
    };
    for side in [-1., 1.] {
        for corner in [-1., 1.] {
            beam([side, 69., corner], [side, 144., corner], 0.36, GOLD);
        }
        for i in 0..15 {
            let y = 69. + 5. * i as f64;
            let a = if i % 2 == 0 { 1. } else { -1. };
            beam([a, y, side], [-a, y + 5., side], 0.22, GOLD);
            beam([side, y, a], [side, y + 5., -a], 0.22, GOLD);
        }
        beam([-51., 134., side], [16., 134., side], 0.36, GOLD);
        for i in 0..16 {
            let x = -51. + 4. * i as f64;
            beam([x, 134., side], [x + 2., 136., 0.], 0.22, GOLD);
            beam([x + 2., 136., 0.], [x + 4., 134., side], 0.22, GOLD);
        }
    }
    beam([-51., 136., 0.], [13., 136., 0.], 0.35, GOLD);
    for x in [-39., 13.] {
        beam([0., 144., 0.], [x, 136., 0.], 0.16, DARK);
    }
    beam([-28., 134., 0.], [-28., 101., 0.], 0.14, DARK);
    add([-28., 100.5, 0.], [1., 1., 1.], 0., 0., GOLD);
    add([-27.75, 99.65, 0.], [0.65, 0.7, 0.35], 0., 0., DARK);
    add([13.5, 132.5, 0.], [5., 3., 2.4], 0., 0., METAL);
    add([-3., 132.5, 0.], [3., 2.6, 2.2], 0., 0., GLASS);
    add([-3., 131., 0.], [3.3, 0.4, 2.4], 0., 0., GOLD);
    add([0., 144., 0.], [2.4, 0.4, 2.4], 0., 0., GOLD);
    add([0., 144.6, 0.], [0.8, 0.8, 0.8], 0., 0., RED);
}

fn site(w: &mut World) {
    // Stay inside the OSM construction polygon, south of the diagonal
    // rail corridor and clear of Engineering Drive and the Randall walk.
    for x in -1422..=-1299 {
        let start = -88 + (x + 1422) * 48 / 100;
        for z in start..=3 {
            let y = w.ground(x, z).clamp(65, 68);
            post(w, x, z, y + 1, 108, AIR);
            let edge = x == -1422 || x == -1299 || z == start || z == 3;
            let deck = (-1414..=-1310).contains(&x) && z >= start + 7 && z <= -6;
            let pier = (x + 1414) % 8 == 0 && (z + 6) % 8 == 0;
            if edge && (z != 3 || !(-1389..=-1380).contains(&x)) {
                w.set(x, y + 1, z, "gray_concrete");
                w.set(
                    x,
                    y + 2,
                    z,
                    if x % 7 == 0 && z == 3 {
                        "orange_concrete"
                    } else if x == -1422 || x == -1299 {
                        "iron_bars[north=true,south=true]"
                    } else {
                        "iron_bars[east=true,west=true]"
                    },
                );
            }
            if deck {
                post(w, x, z, 64, 68, PANEL);
                let floors = if x < -1374 {
                    1
                } else if x < -1342 {
                    2
                } else {
                    3
                };
                for f in 0..floors {
                    let h = 68 + f * 5;
                    if pier {
                        post(w, x, z, h + 1, h + 5, TRIM)
                    }
                    if f + 1 < floors {
                        w.set(x, h + 5, z, PANEL)
                    } else if pier {
                        post(w, x, z, h + 6, h + 7, "iron_bars")
                    } else if x > -1342 && z >= -14 {
                        w.set(x, h + 5, z, "oak_planks");
                        if x % 4 == 0 && z % 3 == 0 {
                            post(w, x, z, h + 1, h + 4, "iron_bars")
                        }
                    }
                }
                if (-1336..=-1328).contains(&x) && (-24..=-16).contains(&z) {
                    post(
                        w,
                        x,
                        z,
                        69,
                        88,
                        if x == -1336 || x == -1328 || z == -24 || z == -16 {
                            PANEL
                        } else {
                            AIR
                        },
                    );
                }
            } else {
                w.set(
                    x,
                    y,
                    z,
                    if (x + z) % 5 == 0 {
                        "coarse_dirt"
                    } else {
                        "gravel"
                    },
                );
            }
        }
    }
    crane(w);
}

pub fn detail(w: &mut World) {
    let input = BufReader::new(std::fs::File::open("data/ways.jsonl").unwrap());
    for line in input.lines() {
        let line = line.unwrap();
        if !line.contains("\"Engineering Hall\"") {
            continue;
        }
        let f: serde_json::Value = serde_json::from_str(&line).unwrap();
        if f["tags"]["name"] == "Engineering Hall" && f["tags"]["building"] == "university" {
            let outline: Vec<[f64; 2]> = serde_json::from_value(f["points"].clone()).unwrap();
            hall(w, &outline);
            entry(w);
            site(w);
            break;
        }
    }
}
