//! Summer 2026. Temporary works and the extents of individual pours are inferred.
use crate::World;

const CAST: &str = "smooth_stone";
const STEEL: &str = "polished_deepslate";
const AMBER: &str = "yellow_concrete";
const ORANGE: &str = "orange_concrete";
const RAIL: &str = "iron_bars[east=true,west=true]";
const SCREEN: &str = "orange_stained_glass_pane[east=true,west=true]";

fn post(w: &mut World, x: i32, z: i32, bottom: i32, top: i32, mat: &str) {
    for y in bottom..=top {
        w.set(x, y, z, mat);
    }
}

// 118 W Wilson, Dane County Jail South Tower. City file LNDUSE-2022-00110,
// https://danesheriff.com/Jail/Jail-Consolidation (completion late 2026).
// Wilson elevation: https://finance-commerce.com/files/2024/09/Jail-875x463.jpg
fn wilson(w: &mut World) {
    // From the east corner of the PSB, u runs toward the courthouse and
    // v out to Wilson. Stop short of the lower service alley on the west.
    for x in 779..=837 {
        for z in 134..=191 {
            let dx = x - 808;
            let dz = z - 134;
            let u = (673 * dz - 740 * dx + 500_i32).div_euclid(1000);
            let v = (673 * dx + 740 * dz + 500_i32).div_euclid(1000);
            if !(2..=37).contains(&u) || !(1..=40).contains(&v) {
                continue;
            }
            if v >= 35 {
                apron(w, x, z, u, v);
                continue;
            }
            // Recess the two overhead doors behind the five-storey screen.
            let side = u <= 3 || u >= 36;
            let inside = !side && v > 1;
            let base = if v >= 32 && !side {
                match (u, v) {
                    (5 | 21 | 35, 33..=34) => CAST,
                    (6..=19 | 23..=33, 32) => "gray_concrete",
                    (_, 32) => STEEL,
                    _ => "air",
                }
            } else if inside {
                "air"
            } else {
                "polished_andesite"
            };
            post(w, x, z, 63, 69, CAST);
            post(w, x, z, 70, 73, base);
            if v == 32 && matches!(u, 7 | 10 | 13 | 16 | 18 | 24 | 27 | 30 | 32) {
                w.set(x, 72, z, "light_blue_stained_glass");
            }
            if v == 33 && matches!(u, 4 | 20 | 34) {
                w.set(x, 73, z, "sea_lantern");
            }
            w.set(x, 74, z, if inside && v < 32 { CAST } else { STEEL });
            if inside && v < 32 {
                frame(w, x, z, u, v, 70);
            }
            // The central glazed strip lines up through all five rows.
            // Narrower piers and spandrels shift between floors.
            let bay = if side { v } else { u };
            for floor in 0..5 {
                let y = 75 + 5 * floor;
                let center = !side && (18..=20).contains(&u);
                let slot = match floor {
                    0 => matches!(bay, 5 | 7 | 10 | 13 | 14 | 16 | 23 | 25 | 26 | 28 | 30 | 33),
                    1 => matches!(bay, 5 | 8 | 10 | 13 | 16 | 22 | 24 | 27 | 29 | 30 | 33),
                    2 => matches!(bay, 6 | 8 | 9 | 11 | 14 | 16 | 22 | 24 | 26 | 27 | 30 | 32),
                    3 => matches!(bay, 5 | 7 | 9 | 12 | 13 | 16 | 23 | 25 | 27 | 29 | 32 | 33),
                    _ => matches!(bay, 6 | 9 | 10 | 12 | 14 | 16 | 22 | 24 | 27 | 28 | 30 | 33),
                };
                let outer = v == 34 || matches!(u, 2 | 37);
                let facade = side || v >= 33;
                let pane = facade && (center || slot && (!side || v < 32));
                let mat = if v == 1 {
                    "gray_concrete"
                } else if !facade || pane && !outer {
                    "air"
                } else if pane {
                    "light_blue_stained_glass"
                } else if bay % 4 == 0 {
                    "polished_granite"
                } else {
                    "terracotta"
                };
                post(w, x, z, y, y + 3, mat);
                if pane && outer && (center && floor != 2 || !center && (floor + bay) % 3 == 0) {
                    post(w, x, z, y + 2, y + 3, STEEL);
                }
                w.set(x, y + 4, z, if outer { STEEL } else { CAST });
                if inside && v < 33 {
                    frame(w, x, z, u, v, y);
                }
            }
            if side || v >= 33 || v == 1 {
                w.set(x, 100, z, "polished_andesite_slab");
            } else if (10..=29).contains(&u) && (6..=16).contains(&v) {
                post(
                    w,
                    x,
                    z,
                    100,
                    103,
                    if v == 16 && u % 6 < 4 {
                        STEEL
                    } else {
                        "light_gray_concrete"
                    },
                );
                w.set(x, 104, z, "smooth_stone_slab");
            } else if (9..=31).contains(&u) && u % 8 < 5 && (21..=25).contains(&v) {
                w.set(x, 100, z, "polished_andesite");
                w.set(
                    x,
                    101,
                    z,
                    if v == 23 && u % 8 == 2 {
                        "chiseled_stone_bricks"
                    } else {
                        "iron_block"
                    },
                );
            }
        }
    }
}

// Open structural bays rather than a conjectural floor plan. These grid
// intersections all resolve to single blocks on the rotated Wilson parcel.
fn frame(w: &mut World, x: i32, z: i32, u: i32, v: i32, y: i32) {
    if matches!(v, 7 | 13 | 19 | 25) {
        if u % 8 == 0 {
            post(w, x, z, y, y + 2, CAST);
        }
        w.set(x, y + 3, z, "light_gray_concrete");
    } else if matches!(u, 12 | 20 | 28) && matches!(v, 10 | 22 | 29) {
        w.set(x, y + 3, z, "sea_lantern");
    }
    // A few short runs of unfinished blockwork behind the glass and
    // banded packs of panels waiting to go up beside the window line.
    if v == 28 && matches!(u, 5..=11 | 24..=30) && y != 70 {
        post(w, x, z, y, y + 2, "stone_bricks");
    } else if matches!(
        (y, u, v),
        (70, 10..=14, 20..=21) | (75 | 90, 17..=21, 30..=31) | (85 | 95, 5..=9, 15..=16)
    ) {
        w.set(x, y, z, "spruce_planks");
        w.set(
            x,
            y + 1,
            z,
            if matches!(u, 6 | 8 | 11 | 13 | 18 | 20) {
                STEEL
            } else {
                "white_concrete"
            },
        );
    }
}

// Wilson work zone, a mast climber and a break in the barriers for deliveries.
fn apron(w: &mut World, x: i32, z: i32, u: i32, v: i32) {
    post(
        w,
        x,
        z,
        65,
        69,
        if v == 40 { "andesite" } else { "smooth_stone" },
    );
    post(w, x, z, 70, 72, "air");
    if v == 40 && !(8..=16).contains(&u) {
        w.set(
            x,
            70,
            z,
            if u % 6 < 2 {
                ORANGE
            } else {
                "light_gray_concrete"
            },
        );
        if u % 6 == 1 {
            w.set(x, 71, z, "end_rod");
        }
    } else if (23..=35).contains(&u) && (35..=37).contains(&v) {
        if matches!(u, 26 | 33) && v == 36 {
            post(w, x, z, 70, 94, AMBER);
            for y in (70..=94).step_by(4) {
                w.set(x, y, z, STEEL);
            }
        } else if v == 37 {
            w.set(x, 84, z, ORANGE);
            w.set(
                x,
                85,
                z,
                "iron_bars[east=true,west=true,north=true,south=true]",
            );
        } else {
            w.set(x, 84, z, "spruce_planks");
        }
    } else if (3..=6).contains(&u) && (36..=37).contains(&v) {
        w.set(x, 70, z, "spruce_planks");
        w.set(x, 71, z, if u == 5 { STEEL } else { "bricks" });
    }
}

// Phillip A. Levy Engineering Center, former 1410 Engineering Drive.
// UW CBE spring 2026 newsletter, p. 2. Keep the stepped pours, core,
// crane and fence set out by campus/engineering.rs.
fn levy(w: &mut World) {
    for x in -1414..=-1310 {
        let start = -81 + (x + 1422) * 48 / 100;
        for z in start..=-6 {
            let grid = (x + 1414) % 8;
            let cross = (-6 - z) % 8;
            let top = if x < -1374 {
                68
            } else if x < -1342 {
                73
            } else {
                78
            };
            let core = (-1336..=-1328).contains(&x) && (-24..=-16).contains(&z);
            if core {
                if z == -16 && (-1333..=-1331).contains(&x) {
                    for y in [69, 74, 79, 84] {
                        post(w, x, z, y, y + 2, "air");
                        w.set(x, y, z, RAIL);
                    }
                }
                continue;
            }
            // Cap the perimeter and step-downs. Leave a truck-width
            // opening where the gate lines up with the deck.
            let gate = (-1389..=-1380).contains(&x);
            if (z == -6 && !gate
                || x == -1414
                || x == -1310
                || z == start
                || matches!(x, -1374 | -1342))
                && (grid != 0 || cross != 0)
            {
                w.set(
                    x,
                    top + 1,
                    z,
                    if x == -1414 || x == -1310 || matches!(x, -1374 | -1342) {
                        "orange_stained_glass_pane[north=true,south=true]"
                    } else {
                        SCREEN
                    },
                );
            }
            // Shoring tables under plywood. Leave the crane mast and
            // the clear run up the middle of the loading area untouched.
            let table = x <= -1398 && (-54..=-30).contains(&z)
                || (-1398..=-1375).contains(&x) && (-54..=-46).contains(&z)
                || (-1358..=-1343).contains(&x) && (-38..=-22).contains(&z);
            if table && (grid != 0 || cross != 0) {
                if grid % 4 == 2 && cross % 4 == 2 {
                    post(w, x, z, top + 1, top + 3, "iron_bars");
                }
                if grid % 4 == 2 {
                    w.set(x, top + 4, z, "yellow_terracotta");
                }
                w.set(
                    x,
                    top + 5,
                    z,
                    if matches!(z, -30 | -46 | -22) || x == -1343 || x == -1375 {
                        "orange_concrete"
                    } else {
                        "birch_planks"
                    },
                );
                if z == -30 || x == -1343 || x == -1375 || z == -22 || z == -46 && x > -1398 {
                    w.set(x, top + 6, z, SCREEN);
                }
            }
            // The original eastern form deck has a plywood apron.
            if x > -1342 && z == -6 && grid != 0 {
                w.set(x, 84, z, SCREEN);
            }
            if grid == 0 && cross == 0 && (x + z) % 3 == 0 {
                w.set(x, top + 7, z, ORANGE);
            }
            if x > -1374 && grid == 4 && cross == 4 {
                w.set(x, 72, z, "sea_lantern");
            }
        }
    }
    // Four-bolt foundation for the tower crane in the middle pour.
    for x in -1364..=-1360 {
        for z in -21..=-17 {
            let bolt = matches!(x, -1363 | -1361) && matches!(z, -20 | -18);
            w.set(x, 69, z, if bolt { STEEL } else { CAST });
            if bolt {
                w.set(x, 70, z, AMBER);
            }
        }
    }

    // Dunnage, banded joist packs and laid-out lengthwise rebar.
    for (x, y, z, wood) in [
        (-1412, 68, -13, true),
        (-1404, 68, -13, false),
        (-1412, 68, -28, false),
        (-1396, 68, -27, true),
        (-1396, 68, -19, true),
        (-1396, 68, -16, false),
        (-1404, 68, -64, true),
        (-1388, 68, -38, false),
        (-1380, 68, -32, true),
        (-1372, 73, -28, true),
        (-1364, 73, -13, false),
        (-1356, 73, -20, true),
        (-1325, 78, -27, true),
        (-1325, 78, -20, false),
        (-1317, 78, -20, true),
        (-1407, 66, -3, false),
        (-1398, 66, -3, true),
        (-1356, 66, -3, true),
    ] {
        for i in 0..6 {
            for j in 0..2 {
                let strap = i == 1 || i == 4;
                w.set(
                    x + i,
                    y + 1,
                    z + j,
                    if strap {
                        "spruce_planks"
                    } else {
                        "spruce_slab"
                    },
                );
                w.set(
                    x + i,
                    y + 2,
                    z + j,
                    if strap {
                        STEEL
                    } else if wood {
                        "stripped_oak_log[axis=x]"
                    } else {
                        "polished_andesite"
                    },
                );
            }
        }
    }
    for z in [-43, -40, -37] {
        for x in -1396..=-1384 {
            w.set(
                x,
                69,
                z,
                if x % 5 == 0 {
                    "polished_deepslate_slab"
                } else {
                    RAIL
                },
            );
        }
    }

    // A parked telehandler under the western hook. Chunky pneumatic
    // tyres, stepped cab, sloped boom and twin tines facing the gate.
    for x in -1404..=-1400 {
        for z in -21..=-16 {
            let wheel = matches!(x, -1404 | -1400) && matches!(z, -21 | -20 | -17 | -16);
            if wheel {
                post(w, x, z, 69, 70, "black_concrete");
            } else if (-1403..=-1401).contains(&x) {
                w.set(x, 69, z, STEEL);
                w.set(x, 70, z, AMBER);
                if x == -1401 && (-20..=-18).contains(&z) {
                    post(w, x, z, 71, 72, "cyan_stained_glass");
                    w.set(x, 73, z, "smooth_stone_slab");
                }
            }
        }
    }
    w.set(-1401, 73, -20, ORANGE);
    for i in 0..7 {
        w.set(
            -1402,
            72 - i / 3,
            -21 + i,
            if i < 4 { AMBER } else { STEEL },
        );
    }
    for x in -1403..=-1401 {
        w.set(x, 70, -15, STEEL);
        if x != -1402 {
            for z in -15..=-14 {
                w.set(x, 69, z, "polished_deepslate_slab");
            }
        }
    }
    // Reusable red steel wall forms standing around the next lift.
    for (x, z, y) in [
        (-1390, -14, 68),
        (-1398, -22, 68),
        (-1398, -14, 68),
        (-1374, -22, 73),
        (-1350, -14, 73),
    ] {
        for (a, b) in [(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)] {
            post(w, a, b, y + 1, y + 4, "red_concrete");
            w.set(a, y + 2, b, STEEL);
            w.set(a, y + 5, b, "oak_slab");
        }
    }
}

pub(crate) fn detail(w: &mut World) {
    wilson(w);
    levy(w);
}
