// West Washington. Metres west along the preserved siding, and north into
// the depot. Inverse sampling keeps the diagonal roofs and glazing continuous.
use crate::World;

const SLATE: &str = "deepslate_tiles";
const EAVE: &str = "deepslate_tile_slab";
const TRIM: &str = "polished_blackstone";
const GLASS: &str = "gray_stained_glass";
const GOLD: &str = "yellow_concrete";

fn site(u: i32, v: i32) -> (i32, i32) {
    (
        (-84.64 - 0.9095 * u as f64 + 0.4157 * v as f64).round() as i32,
        (533.59 - 0.4157 * u as f64 - 0.9095 * v as f64).round() as i32,
    )
}

// The waiting room, lower service wing and detached baggage building.
fn hall(u: i32, v: i32, put: &mut impl FnMut(i32, &str)) {
    let (a, b, c, d, h) = match (u, v) {
        (14..=47, 6..=22) => (15, 46, 7, 21, 9),
        (48..=60, 6..=21) => (47, 59, 7, 20, 6),
        (69..=91, 7..=18) => (70, 90, 8, 17, 6),
        _ => return,
    };
    let edge = (u - a).min(b - u).min(v - c).min(d - v);
    if edge < 0 {
        put(h + 1, EAVE);
        if (u + v) % 2 == 0 {
            put(h, "dark_oak_slab[type=top]");
        }
        return;
    }
    put(0, "polished_granite");
    if edge == 0 {
        let long = v == c || v == d;
        let bay = if long {
            (u - a).rem_euclid(6)
        } else {
            (v - c).rem_euclid(6)
        };
        let entry = long && (matches!(u,29..=31|53..=55|78..=80));
        for y in 1..=h {
            if entry && y <= 3 {
                continue;
            }
            let pane = long
                && u > a + 1
                && u < b - 1
                && (2..=4).contains(&bay)
                && (2..=h - 2).contains(&y)
                && (y < h - 2 || bay == 3);
            put(
                y,
                if pane {
                    GLASS
                } else if y == 1 {
                    "polished_granite"
                } else if y == h {
                    TRIM
                } else if y == h - 1 || y == 4 || bay == 0 {
                    "bricks"
                } else {
                    "granite"
                },
            );
        }
    }
    // A timber ceiling below the hipped slate roof.
    put(h + 1, "dark_oak_planks");
    for y in h + 1..=h + 1 + edge / 2 {
        put(y, SLATE)
    }
    if edge % 2 == 1 {
        put(h + 2 + edge / 2, EAVE)
    }
    if v == 14 && matches!(u, 24 | 36) {
        put(10, "sea_lantern");
        for y in 7..=9 {
            put(y, "iron_chain[axis=y]")
        }
        put(6, "lantern[hanging=true]");
        put(15, "andesite_wall");
        put(16, "stone_slab");
    }
    if (49..=50).contains(&u) && (15..=16).contains(&v) {
        for y in 1..=12 {
            put(y, "bricks")
        }
        put(13, "polished_blackstone_slab");
    }
}

fn platform(u: i32, v: i32, put: &mut impl FnMut(i32, &str)) {
    let back = match u {
        -2..=14 => 14,
        15..=59 => 6,
        60..=90 => 7,
        91..=110 => 9,
        111..=137 => 5,
        _ => return,
    };
    if !(2..=back).contains(&v) {
        return;
    }
    put(0, if v == 2 { "bricks" } else { "smooth_stone" });
    if v == 2 && (u - 2).rem_euclid(6) == 0 {
        for y in 1..=3 {
            put(y, "dark_oak_fence")
        }
        put(4, "dark_oak_planks");
    }
    if u < 14 && (v == 14 || v == 3 || u == 0) && !(u == 0 && (7..=9).contains(&v)) {
        for y in 1..=3 {
            put(y, if (u + v) % 4 == 0 { TRIM } else { GLASS })
        }
    }
    put(
        4,
        if v == 2 {
            EAVE
        } else if v == 5 && u % 9 == 0 {
            "sea_lantern"
        } else {
            SLATE
        },
    );
    if v > 5 {
        put(5, EAVE)
    }
    if (-2..=-1).contains(&u) {
        if matches!(v,2..=3|13..=14) {
            for y in 1..=6 {
                put(
                    y,
                    if y == 1 || y == 4 {
                        "polished_andesite"
                    } else {
                        "bricks"
                    },
                )
            }
            put(7, "stone_brick_slab");
        } else {
            if matches!(v, 6 | 10) {
                for y in 1..=3 {
                    put(y, "quartz_pillar")
                }
            }
            put(4, "smooth_quartz");
            put(5, "black_concrete");
            put(6, "polished_blackstone_slab");
        }
    }
}

// E8A 35A, then five coach-length bays ending in the observation deck.
fn stock(u: i32, v: i32, put: &mut impl FnMut(i32, &str)) {
    let side = v != 0;
    let (car, k, len) = match u {
        20..=41 => (0, u - 20, 22),
        42..=166 => (1 + (u - 42) / 25, (u - 42) % 25, 25),
        _ => return,
    };
    let end = k.min(len - 1 - k);
    if k == len - 1 && car != 5 {
        if !side {
            put(1, "anvil");
            put(2, TRIM)
        }
        return;
    }
    if matches!(end, 2 | 4 | 6) {
        put(1, "polished_blackstone")
    } else if !side || (2..=6).contains(&end) {
        put(1, "polished_deepslate_slab[type=top]")
    }
    if car == 0 && k == 0 && side {
        return;
    }
    put(
        2,
        if car == 5 && k >= 22 {
            "smooth_stone"
        } else {
            "red_terracotta"
        },
    );
    if car == 5 && k >= 22 {
        if side || k == 24 {
            put(3, "iron_bars[east=true,west=true]")
        }
        if k < 24 {
            put(5, "smooth_stone_slab")
        }
        return;
    }
    if car == 0 {
        put(3, if k == 0 { "sea_lantern" } else { GOLD });
        if k == 0 {
            put(4, "cut_sandstone_slab");
            return;
        }
        put(
            4,
            match k {
                1..=3 => "black_stained_glass",
                5..=19 if side => "polished_blackstone_bricks",
                _ => GOLD,
            },
        );
        put(
            5,
            if k < 4 {
                "cut_sandstone_slab"
            } else {
                "polished_andesite_slab"
            },
        );
        if !side && matches!(k, 7 | 9 | 15 | 17) {
            put(5, "heavy_core")
        }
    } else {
        let silver = matches!(car, 2 | 3);
        let body = if silver { "light_gray_concrete" } else { GOLD };
        if side || k == 0 || k == if car == 5 { 21 } else { 23 } {
            put(3, body);
            put(
                4,
                if side && end > 1 && k % 3 != 0 {
                    GLASS
                } else {
                    body
                },
            );
        }
        put(
            5,
            if !side && k % 6 == 2 {
                "sea_lantern"
            } else if side {
                "smooth_stone_slab"
            } else {
                "smooth_stone"
            },
        );
    }
}

fn depot(w: &mut World) {
    let base = w.ground(-85, 534);
    for x in -243..=-71 {
        for z in 439..=538 {
            let (dx, dz) = (x as f64 + 84.64, z as f64 - 533.59);
            let u = (-0.9095 * dx - 0.4157 * dz).round() as i32;
            let v = (0.4157 * dx - 0.9095 * dz).round() as i32;
            let track = (0..=168).contains(&u) && v.abs() <= 1;
            let limit = match u {
                -3..=13 => 15,
                14..=60 => 22,
                61..=68 => 10,
                69..=91 => 18,
                92..=111 => 10,
                112..=138 => 6,
                _ => 0,
            };
            if !track && !(2..=limit).contains(&v) {
                continue;
            }
            let g = w.ground(x, z);
            for y in g.min(base) + 1..=base + 18 {
                w.set(x, y, z, "air")
            }
            for y in g..base {
                w.set(x, y, z, "stone")
            }
            let mut put = |h, b: &str| w.set(x, base + h, z, b);
            if track {
                put(
                    0,
                    if v != 0 {
                        "iron_block"
                    } else if u % 2 == 0 {
                        "spruce_planks"
                    } else {
                        "gravel"
                    },
                );
                stock(u, v, &mut put);
            } else {
                put(0, "smooth_stone");
                platform(u, v, &mut put);
                hall(u, v, &mut put);
            }
        }
    }
    for (u, v, h, lines) in [
        (-2, 8, 5, ["Madison", "TRAIN DEPOT", "640 W.", "Washington"]),
        (15, 14, 7, ["", "C.M. & St. P.", "R.R.", ""]),
        (21, -1, 3, ["", "35A", "Milwaukee Road", ""]),
    ] {
        let (x, z) = site(u, v);
        if let Some(a) = (x - 2..=x + 2)
            .rev()
            .find(|&a| w.get(a, base + h, z) != "air" && w.get(a + 1, base + h, z) == "air")
        {
            w.sign(a + 1, base + h, z, "east", lines, "dark_oak", "yellow");
        }
    }
}

// Flank the two Washington carriageways and West Main. Raised gate arms
// stay vertical so the adjacent footways and Southwest Path remain open.
fn crossing(w: &mut World, x: i32, z: i32, face: &str, dx: i32, dz: i32) {
    let y = w.ground(x, z);
    if (1..=8).any(|h| w.get(x, y + h, z) != "air") {
        return;
    }
    for h in 1..=8 {
        w.set(
            x,
            y + h,
            z,
            match h {
                1 => "polished_andesite",
                2 => "iron_block",
                3 => "andesite_wall",
                4 => TRIM,
                5 => "white_concrete",
                6 | 8 => "red_concrete",
                _ => "white_concrete",
            },
        );
    }
    for s in [-1, 1] {
        let (a, b) = (x + s * dz, z - s * dx);
        w.set(a, y + 4, b, "black_concrete");
        w.set(
            a + dx,
            y + 4,
            b + dz,
            &format!("redstone_wall_torch[facing={face},lit=false]"),
        );
    }
    w.sign(
        x + dx,
        y + 5,
        z + dz,
        face,
        ["RAILROAD", "╲  ╱", "╱  ╲", "CROSSING"],
        "birch",
        "black",
    );
}

pub fn detail(w: &mut World) {
    depot(w);
    for (x, z, face, dx, dz) in [
        (-83, 542, "north", 0, -1),
        (-75, 554, "south", 0, 1),
        (-68, 549, "north", 0, -1),
        (-60, 562, "south", 0, 1),
        (42, 620, "north", 0, -1),
        (44, 634, "south", 0, 1),
    ] {
        crossing(w, x, z, face, dx, dz);
    }
    // Switch target and relay cabinet by the turnout west of the depot.
    let y = w.ground(-187, 501);
    w.set(-187, y + 1, 501, "andesite_wall");
    w.set(-187, y + 2, 501, "red_concrete");
    for x in -194..=-193 {
        let y = w.ground(x, 497);
        w.set(x, y + 1, 497, "smooth_stone");
        w.set(x, y + 2, 497, "iron_block");
        w.set(x, y + 3, 497, "smooth_stone_slab");
    }
}
