//! Park Street and Langdon Street Romanesque landmarks. Rounded OSM corners,
//! with absolute ridge and shoulder heights from 304772.grid. Run after campus
//! so its stone flights, entrance lights and three wall signs stay in place.
use crate::World;
const RED: &str = "red_terracotta";
const B: &str = "bricks";
const DARK: &str = "brown_terracotta";
const GLASS: &str = "gray_stained_glass";
const SLATE: &str = "deepslate_tiles";
const CAP: &str = "deepslate_tile_slab";
const SILL: &str = "polished_granite_slab[type=top]";
fn col(w: &mut World, x: i32, z: i32, a: i32, b: i32, m: &str) {
    for y in a..=b {
        w.set(x, y, z, m)
    }
}

// The two south drums are broader than the lakeside pair. A dentil ring
// supports the projecting parapet, with narrow slots under a continuous lip.
fn drum(w: &mut World, x: i32, z: i32, r: i32, top: i32, base: i32) {
    for i in -r - 1..=r + 1 {
        for j in -r - 1..=r + 1 {
            let d = i * i + j * j;
            if d > (r + 1).pow(2) {
                continue;
            }
            let (a, b) = (x + i, z + j);
            if d <= r * r + r / 2 {
                col(w, a, b, base, top, RED);
                if r >= 3 {
                    for y in [64, 69, top - 3] {
                        w.set(a, y, b, B)
                    }
                    if i.abs().min(j.abs()) == 0 && d == r * r {
                        for y in [65, 71, 76] {
                            w.set(a, y - 1, b, "polished_granite");
                            col(w, a, b, y, y + 2, GLASS);
                            w.set(a, y + 3, b, "brick_slab[type=top]");
                        }
                    }
                }
            } else {
                w.set(
                    a,
                    top - 2,
                    b,
                    if (i + j) % 2 == 0 {
                        "brick_wall"
                    } else {
                        "air"
                    },
                );
                col(w, a, b, top - 1, top, B);
            }
            w.set(a, top + 1, b, if d >= r * r { "brick_slab" } else { CAP });
        }
    }
}

fn armory(w: &mut World) {
    // Shallow lean-tos flank a raised, continuously glazed monitor.
    for z in -438..=-387 {
        let c = if z < -414 { -402 } else { -403 };
        for u in -15i32..=15 {
            let x = c + u;
            let d = u.abs();
            let y = if d <= 10 {
                90 - (d + 1) / 2
            } else {
                80 - (d - 11) / 2
            };
            col(w, x, z, y + 1, 94, "air");
            col(w, x, z, 76, y, RED);
            w.set(x, y, z, SLATE);
            if d % 2 == 1 {
                w.set(x, y + 1, z, CAP)
            }
            if d == 10 {
                col(
                    w,
                    x,
                    z,
                    81,
                    84,
                    if z.rem_euclid(3) == 0 { DARK } else { GLASS },
                );
                w.set(x, 80, z, B);
            }
            if d == 11 {
                w.set(x, 85, z, CAP)
            }
            if d == 15 {
                let bay = (z + 436).rem_euclid(7);
                col(w, x, z, 63, 77, RED);
                for y in [64, 69, 76] {
                    w.set(x, y, z, B)
                }
                if (2..=4).contains(&bay) {
                    col(w, x, z, 65, 67, GLASS);
                    col(w, x, z, 70, 74 + i32::from(bay == 3), GLASS);
                    if bay == 3 {
                        for y in [67, 73] {
                            w.set(x, y, z, DARK)
                        }
                    }
                } else if bay == 0 {
                    col(w, x + u.signum(), z, 64, 77, B);
                    w.set(x + u.signum(), 78, z, "brick_slab");
                }
            }
            if d == 4 && matches!(z,-426..=-424|-401..=-399) {
                w.set(x, y, z, "light_gray_stained_glass")
            }
        }
    }
    // Offset west carriage arch beneath the projecting side pavilion.
    for z in -423..=-409 {
        let d = (z + 416i32).abs();
        let h = match d {
            0..=1 => 69,
            2 => 68,
            3 => 67,
            4 => 66,
            _ => 62,
        };
        for x in -424..=-417 {
            col(w, x, z, 63, h, if x == -417 { GLASS } else { "air" });
            col(w, x, z, h + 1, 75, RED);
            w.set(x, 76, z, "brick_slab");
            if x == -424 {
                w.set(x, h + 1, z, B);
                if d % 2 == 0 {
                    col(w, x, z, 72, 73, GLASS)
                }
            }
        }
    }
    for z in [-422, -410] {
        drum(w, -424, z, 2, 76, 63)
    }
    // Stair-step gables and three suspended bartizans on each end.
    for (cx, z, s) in [(-404, -387, 1), (-401, -439, -1)] {
        for u in -10i32..=10 {
            let x = cx + u;
            let d = u.abs();
            let h = 91 - d / 2;
            col(w, x, z, 75, h, RED);
            col(w, x, z, h + 1, 94, "air");
            w.set(x, h + 1, z, "brick_slab");
            for y in [76, 83] {
                w.set(x, y, z + s, "brick_slab[type=top]")
            }
            if d <= 6 && d % 3 == 0 {
                col(w, x, z, 78, 80, GLASS);
                w.set(x, 77, z + s, SILL)
            }
            if matches!(d, 3 | 5) {
                col(w, x, z, 84, 86, GLASS)
            }
            if s < 0 {
                col(w, x, z, 63, 74, RED);
                if d % 3 != 1 {
                    for y in [65, 71] {
                        col(w, x, z, y, y + 2, GLASS)
                    }
                }
            }
        }
        for u in [-9i32, 0, 9] {
            let top = if u == 0 { 93 } else { 89 };
            drum(w, cx + u, z, 1, top, top - 8);
            w.set(cx + u, top - 9, z + s, "brick_wall");
        }
    }
    // Deep south portal and the small arcade along the flat forebuilding.
    for u in -12i32..=12 {
        let x = -404 + u;
        let d = (u + 5).abs();
        let h = match d {
            0..=1 => 69,
            2 => 68,
            3 => 67,
            4 => 66,
            _ => 62,
        };
        for z in -386..=-380 {
            col(w, x, z, 63, h, if z <= -385 { GLASS } else { "air" });
            col(w, x, z, h + 1, 74, RED);
            w.set(x, 75, z, if z == -380 { "brick_slab" } else { CAP });
        }
        if d <= 4 {
            w.set(x, h + 1, -380, B);
            w.set(x, h + 2, -380, DARK);
            if d <= 2 {
                col(
                    w,
                    x,
                    -385,
                    63,
                    65,
                    if u % 2 == 0 { "dark_oak_planks" } else { GLASS },
                )
            }
        } else if d == 5 {
            col(w, x, -380, 63, 67, B)
        }
        if (2..=9).contains(&u) && u % 4 != 2 {
            for y in [64, 68] {
                col(w, x, -380, y, y + 1 + i32::from(u % 4 == 0), GLASS)
            }
        }
        if u % 2 == 0 {
            col(w, x, -380, 72, 73, GLASS)
        }
        w.set(x, 71, -380, B);
    }
    for (x, z, r) in [
        (-416, -385, 4),
        (-391, -384, 4),
        (-415, -438, 3),
        (-387, -436, 3),
    ] {
        drum(w, x, z, r, 82, 63)
    }
}

// White sash pairs, dark recessed glass, and a pale stone sill. The upper
// panes stop short on either side of each round masonry head.
fn sash(w: &mut World, x: i32, z: i32, y: i32, h: i32, arched: bool) {
    for j in -1i32..=1 {
        let head = y + h - 1 - i32::from(arched && j != 0);
        col(w, x - 1, z + j, y, head, DARK);
        col(
            w,
            x,
            z + j,
            y,
            head,
            if j == 0 {
                "iron_bars[north=true,south=true]"
            } else {
                GLASS
            },
        );
        w.set(x + 1, y - 1, z + j, "polished_diorite_slab[type=top]");
        // Leave the campus nameplate between the window and attic intact.
        if (x, head, z + j) == (-606, 88, -366) {
            continue;
        }
        w.set(
            x + 1,
            head + 1,
            z + j,
            if !arched || j == 0 {
                "brick_slab"
            } else if j < 0 {
                "brick_stairs[facing=south]"
            } else {
                "brick_stairs[facing=north]"
            },
        );
    }
}

fn science(w: &mut World) {
    // Long east-west ranges, hipped at the courtyard ends. The two cross
    // ridges over the Park Street pavilions rise above the common roof.
    for (front, center) in [(-604, -390), (-606, -343)] {
        for x in front - 39..=front {
            for j in -7i32..=7 {
                let z = center + j;
                let edge = (7 - j.abs()).min(x - front + 39).min(front - x);
                let cross = 8 - (x - front + 7).abs().max(j.abs());
                let h = (90 + edge.min(6)).max(90 + cross);
                col(w, x, z, 89, h - 1, RED);
                col(w, x, z, h + 1, 101, "air");
                w.set(x, h, z, SLATE);
                if edge == 0 {
                    w.set(x, 89, z, B)
                }
                if j.abs() == 7 && x < front - 14 {
                    let base = w.ground(x, z).max(70);
                    col(w, x, z, base, 89, RED);
                    if (x - front).rem_euclid(5) < 3 {
                        for y in [75, 80, 85] {
                            col(w, x, z, y.max(base), y + 2, GLASS);
                            w.set(x, y + 3, z, B)
                        }
                    }
                }
            }
        }
        for j in -7i32..=7 {
            let z = center + j;
            col(w, front + 1, z, 74, 97, "air");
            col(w, front, z, 74, 89, RED);
            for y in [73, 78, 89] {
                w.set(front + 1, y, z, if y == 89 { B } else { SILL })
            }
            if j.abs() <= 4 {
                for x in front - 4..=front {
                    let h = 94 - j.abs();
                    col(w, x, z, 90, h, RED);
                    w.set(x, h + 1, z, SLATE);
                }
            }
            if j % 5 == 0 {
                for (y, h) in [(70, 3), (75, 3), (80, 4), (85, 4)] {
                    sash(w, front, z, y, h, y == 75 || y == 85)
                }
            }
        }
        sash(w, front, center, 90, 4, true);
        for x in [front - 27, front - 15] {
            for j in [-5, 5] {
                for a in [x, x + 1] {
                    col(w, a, center + j, 92, 95, B);
                    w.set(a, 96, center + j, "polished_granite");
                }
            }
        }
    }
    // Recessed galleries joining the three projecting masses.
    for (front, mid) in [(-610, -378), (-611, -354)] {
        for z in mid - 4..=mid + 4 {
            for x in front - 11..=front {
                let h = 96 - (x - front + 6i32).abs();
                col(w, x, z, 89, h - 1, RED);
                w.set(x, h, z, SLATE);
                col(w, x, z, h + 1, 100, "air");
            }
            col(w, front, z, 71, 89, RED);
            for y in [73, 78, 89] {
                w.set(front + 1, y, z, B)
            }
        }
        for z in [mid - 2, mid + 2] {
            for y in [74, 80, 85] {
                sash(w, front, z, y, 4, y == 74)
            }
        }
    }
    // Stair tower, with a steep pyramid, front gable, two miniature hips,
    // six narrow attic lights and the paired windows below the apex.
    for j in -8i32..=8 {
        let z = -366 + j;
        let d = j.abs();
        for i in -8i32..=8 {
            let x = -614 + i;
            let h = 101 + (8 - d.max(i.abs())) * 5 / 4;
            col(w, x, z, 90, 100, RED);
            col(w, x, z, 101, h, SLATE);
            col(w, x, z, h + 1, 113, "air");
            if i.abs() == 8 || d == 8 {
                for y in [94, 99, 100] {
                    w.set(x, y, z, B)
                }
            }
            if i >= 3 && d <= 5 {
                col(w, x, z, 99, 105 - d, RED);
                w.set(x, 106 - d, z, SLATE);
            }
        }
        col(w, -605, z, 74, 88, "air");
        col(w, -605, z, if d == 0 { 90 } else { 89 }, 105, "air");
        col(w, -606, z, 74, 99, RED);
        for y in [80, 88, 94, 99] {
            w.set(-605, y, z, if y == 99 { B } else { SILL })
        }
        if d >= 6 {
            for x in -608..=-606 {
                let r = (x + 607i32).abs().max((d - 7).abs());
                col(w, x, z, 95, 101, if (x + z) % 2 == 0 { B } else { RED });
                col(w, x, z, 102, 104 - r * 2, SLATE);
            }
        }
        if d == 1 {
            col(w, -606, z, 101, 102, GLASS)
        }
        if matches!(d, 1 | 2 | 4 | 5) {
            col(w, -606, z, 91, 93, GLASS)
        }
        if d <= 4 {
            let h = match d {
                0 | 1 => 79,
                2 => 78,
                3 => 77,
                _ => 73,
            };
            for x in -608..=-605 {
                col(
                    w,
                    x,
                    z,
                    74,
                    h,
                    if x == -608 {
                        if d == 3 || j == 0 {
                            "dark_oak_planks"
                        } else {
                            GLASS
                        }
                    } else {
                        "air"
                    },
                );
                w.set(x, 73, z, "polished_andesite");
            }
            col(
                w,
                -605,
                z,
                h + 1,
                if d == 4 { 77 } else { h + 1 },
                "polished_tuff",
            );
            if d == 4 {
                w.set(-605, 77, z, "chiseled_tuff_bricks")
            }
            if d <= 3 {
                w.set(-608, 76, z, "dark_oak_planks")
            }
        }
    }
    for j in [-4, 0, 4] {
        for (y, h, arch) in [(81, 3, false), (85, 4, true), (95, 4, true)] {
            sash(w, -606, -366 + j, y, h, arch)
        }
    }
    // Keep the existing nameplate and finial anchored.
    w.set(-606, 89, -366, B);
    w.set(-614, 112, -366, "lightning_rod");
}

pub fn detail(w: &mut World) {
    armory(w);
    science(w);
}
