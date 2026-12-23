//! Ground returns ahead of the stage are near 61.5, then 62.2 behind
//! the garden and 63.4 at the Rathskeller. Keep each dining area level
//! and take up the rise in the cross aisles, clear of chair backs.
use super::{World, column};
use crate::ix;

fn pave(w: &mut World, x: i32, z: i32, y: i32, finish: &str) {
    let old = w.ground(x, z);
    column(w, x, z, old.min(y), y, "stone_bricks");
    column(w, x, z, y + 1, old, "air");
    w.set(x, y, z, finish);
    w.ground[ix(x, z)] = y as u8;
}

pub(super) fn levels(w: &mut World) {
    // The west return leads to the theatre, the east to the arcade.
    for x in -528..=-503 {
        for z in -450..=-435 {
            let finish = if z == -450 && ((-518..=-513).contains(&x) || x <= -524) {
                "polished_andesite_stairs[facing=south]"
            } else if x == -503 && z > -450 {
                "polished_andesite_stairs[facing=west]"
            } else if z == -450 || x == -503 {
                "stone_bricks"
            } else if x == -518 || x == -513 || z == -436 {
                "polished_andesite"
            } else {
                "smooth_stone"
            };
            pave(w, x, z, 64, finish);
        }
    }
    for x in -518..=-474 {
        // Keep the long eastern perimeter garden at the foot of the rise.
        let front = if x < -515 {
            -459
        } else if x < -487 {
            -465
        } else {
            -460
        };
        for z in front..=-451 {
            let finish = if z == front {
                if (-504..=-498).contains(&x) || x <= -512 || (-481..=-477).contains(&x) {
                    "polished_andesite_stairs[facing=south]"
                } else {
                    "stone_bricks"
                }
            } else if x == -515 && z < -459 {
                "polished_andesite_stairs[facing=east]"
            } else if x == -487 && z == -461 || x == -474 && z < -455 {
                "polished_andesite_stairs[facing=west]"
            } else if z == -451 || matches!(x, -504 | -498) {
                "polished_andesite"
            } else {
                "smooth_stone"
            };
            pave(w, x, z, 63, finish);
        }
    }
    // The sloping narrow bed south of the stand closes against the
    // theatre walk. Retain a gap for access on all four sides.
    for x in -526..=-521 {
        for z in -459..=-453 {
            let edge = x == -526 || x == -521 || z == -459 || z == -453;
            pave(
                w,
                x,
                z,
                63,
                if edge {
                    "polished_andesite"
                } else {
                    "grass_block"
                },
            );
            if !edge && (x + z) % 2 == 0 {
                w.set(
                    x,
                    64,
                    z,
                    if z == -458 || z == -454 {
                        "azalea"
                    } else {
                        "fern"
                    },
                );
            }
        }
    }
    shade(w, -524, -456);
    // Match the paving at the foot of the stairs to the ends of the stage.
    for x in -515..=-476 {
        for z in -474..=-466 {
            if matches!(x, -507 | -495) || z == -466 {
                w.set(x, 62, z, "polished_andesite");
            }
        }
    }
    for (lo, hi, z, y) in [
        (-511, -505, -465, 63),
        (-497, -488, -465, 63),
        (-523, -519, -450, 64),
        (-512, -505, -450, 64),
    ] {
        for x in lo..=hi {
            if x == lo || x == hi {
                w.set(x, y + 1, z, "smooth_sandstone_slab");
            } else {
                w.set(x, y, z, "grass_block");
                w.set(
                    x,
                    y + 1,
                    z,
                    match (x - lo) % 5 {
                        1 | 4 => "azalea",
                        2 => "oxeye_daisy",
                        _ => "poppy",
                    },
                );
            }
        }
    }
}

// Fork high enough to see the stage from the theatre steps.
fn shade(w: &mut World, x: i32, z: i32) {
    column(w, x, z, 64, 70, "oak_log");
    for (dx, dz, h) in [(-2, 0, 70), (2, 1, 71), (0, -2, 71), (0, 1, 73)] {
        for i in 1..=2 {
            w.set(x + dx * i / 2, h - 3 + i, z + dz * i / 2, "oak_log");
        }
        for a in -3i32..=3 {
            for b in -3i32..=3 {
                for c in -1i32..=2 {
                    let (u, y, v) = (x + dx + a, h + c, z + dz + b);
                    if a * a + b * b + c * c * 2 <= 9 + (u + 2 * v + y).rem_euclid(3)
                        && w.get(u, y, v) == "air"
                    {
                        w.set(u, y, v, "oak_leaves[persistent=true]");
                    }
                }
            }
        }
    }
}

// OSM Brat Stand outline. The west counter meets the high walk, two
// metres above the audience side. Flat silver canopy, gold fascia, taps
// and menu screens after Jonathan Mintz's June 2026 Daily Cardinal photo.
pub(super) fn brats(w: &mut World) {
    // Clear the old generated shell, then connect the landings on both
    // sides. Keep the row of lights and the north lakeshore path clear.
    for x in -532..=-518 {
        for z in -476..=-462 {
            let (y, finish) = match x {
                -532..=-528 => (64, "smooth_stone"),
                -527 if !(-472..=-464).contains(&z) => {
                    (64, "polished_andesite_stairs[facing=west]")
                }
                -527 => (64, "polished_andesite"),
                -526..=-525 => (63, "polished_andesite"),
                -524 => (63, "polished_andesite_stairs[facing=west]"),
                _ => (62, "smooth_stone"),
            };
            column(w, x, z, 62, y, "stone_bricks");
            column(w, x, z, y + 1, 77, "air");
            pave(w, x, z, y, finish);
            if x == -532 && z <= -465 {
                w.set(x, 65, z, "polished_andesite_stairs[facing=west]");
            }
        }
    }
    for x in -527..=-519 {
        for z in -473..=-463 {
            let edge = x == -527 || x == -519 || z == -473 || z == -463;
            w.set(
                x,
                68,
                z,
                if edge {
                    "smooth_quartz_slab"
                } else if z == -468 && x % 2 == 0 {
                    "sea_lantern"
                } else {
                    "smooth_quartz"
                },
            );
            if edge {
                continue;
            }
            let end = z == -472 || z == -464;
            let west = x < -523;
            let y = if west { 64 } else { 62 };
            pave(w, x, z, y, "polished_andesite");
            if end || x == -523 {
                column(
                    w,
                    x,
                    z,
                    y + 1,
                    67,
                    if x == -526 || x == -520 {
                        "iron_block"
                    } else {
                        "light_gray_concrete"
                    },
                );
            } else if x == -526 || x == -520 {
                w.set(x, y + 1, z, "stripped_dark_oak_wood");
                w.set(
                    x,
                    67,
                    z,
                    if (z + 468).abs() <= 2 {
                        "yellow_terracotta"
                    } else {
                        "iron_block"
                    },
                );
                if !west {
                    w.set(x, 66, z, "smooth_quartz");
                }
            }
        }
    }
    for (x, y, face, yaw, u) in [
        (-520, 62, "east", -90., -518.98),
        (-526, 64, "west", 90., -526.02),
    ] {
        let side = if x == -520 { 1 } else { -1 };
        for z in -471..=-465 {
            w.set(x + side, y + 1, z, "polished_granite_slab[type=top]");
        }
        for z in [-470, -466] {
            w.set(x, y + 2, z, "brewing_stand");
            w.set(x - side * 2, y + 1, z, &format!("smoker[facing={face}]"));
        }
        w.set(x - side * 2, y + 1, -468, &format!("barrel[facing={face}]"));
        w.inscription(
            [u, 67.15, -467.5],
            [yaw, 0.],
            [2.45, 2.6],
            "BRAT  ☀  STAND",
            "#281E1C",
            false,
        );
    }
    for (z, menu) in [(-470, "BRATS"), (-468, "DRAFT"), (-466, "SODA")] {
        w.set(-520, 65, z, "black_concrete");
        w.inscription(
            [-518.98, 65.34, z as f64 + 0.5],
            [-90., 0.],
            [1.18, 1.25],
            menu,
            "#FFE2A7",
            false,
        );
    }
}
