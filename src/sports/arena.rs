//! Kohl Center. The long span is rotated about two degrees from grid north.
//! The court and its lines stay on the block grid to keep the baskets aligned.
use crate::World;
use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader},
};

const X: i32 = -281;
const Z: i32 = 363;
const RED: &str = "red_concrete";
const WHITE: &str = "white_concrete";
const STEEL: &str = "polished_andesite";
const DARK: &str = "polished_deepslate";
const LAMP: &str = "sea_lantern";
const FLOOR: &str = "smooth_stone";

fn footprint() -> HashSet<(i32, i32)> {
    // Same half-open scan lines as the general building pass. The pavilion
    // shares a stepped party wall along the west side.
    let line = BufReader::new(File::open("data/ways.jsonl").unwrap())
        .lines()
        .map(Result::unwrap)
        .find(|s| s.contains("\"name\":\"Kohl Center\""))
        .expect("missing Kohl Center outline");
    let v: serde_json::Value = serde_json::from_str(&line).unwrap();
    let points: Vec<[f64; 2]> = serde_json::from_value(v["points"].clone()).unwrap();
    let mut cells = HashSet::new();
    for z in 280..440 {
        let mut cuts = vec![];
        for edge in points.windows(2) {
            let [[a, b], [c, d]] = [edge[0], edge[1]];
            let h = z as f64;
            if (b > h) != (d > h) {
                cuts.push((a + (c - a) * (h - b) / (d - b)).ceil() as i32);
            }
        }
        cuts.sort_unstable();
        for pair in cuts.chunks_exact(2) {
            cells.extend((pair[0]..pair[1]).map(|x| (x, z)));
        }
    }
    cells
}

fn shell(w: &mut World, cells: &HashSet<(i32, i32)>, x: i32, z: i32) {
    let (u, v) = (x - X, z - Z);
    let (a, b) = (
        (u as f32 + v as f32 * 0.04).round() as i32,
        (v as f32 - u as f32 * 0.04).round() as i32,
    );
    let outside = |dx, dz| !cells.contains(&(x + dx, z + dz));
    let edge = outside(1, 0) || outside(-1, 0) || outside(0, 1) || outside(0, -1);
    let span = (41 - a.abs()).min(52 - b.abs());
    let top = if span < 0 {
        82
    } else {
        89 - (a * a + 350) / 700
    };
    let front = z <= 308 && (-330..=-242).contains(&x);
    let west = x < -339 && z < 371;
    let bay = if front {
        x + 288
    } else if west {
        z - 366
    } else if b.abs() > 54 {
        a
    } else {
        b
    };
    let post = bay.rem_euclid(5) == 0;
    let glass = front || west || (a > 43 && b.abs() < 40);
    for y in 54..=top {
        let block = if y == top {
            if edge || span == 0 {
                "smooth_stone"
            } else if span < 0 {
                "gray_concrete"
            } else if a % 10 == 0 {
                "gray_wool"
            } else {
                "gray_terracotta"
            }
        } else if span == 0 && y >= 82 {
            if y == 82 || a % 8 == 0 {
                "smooth_stone"
            } else {
                "light_gray_concrete"
            }
        } else if y == 82 && span < 0 || y == 81 && edge {
            STEEL
        } else if edge {
            if y <= 63 {
                "smooth_stone"
            } else if glass {
                if front && bay.abs() <= 16 && y <= 67 {
                    if y == 67 || bay % 4 == 0 {
                        RED
                    } else if bay.abs() < 4 {
                        "air"
                    } else {
                        "glass"
                    }
                } else if post || matches!(y, 68 | 72 | 77 | 80) {
                    STEEL
                } else if front {
                    "light_blue_stained_glass"
                } else {
                    "cyan_stained_glass"
                }
            } else if (65..=77).contains(&y) && bay.rem_euclid(12) < 2 && y % 5 != 3 {
                "gray_stained_glass"
            } else if y % 5 == 3 {
                "smooth_stone"
            } else {
                "smooth_quartz"
            }
        } else if y == 54 || y == 63 {
            FLOOR
        } else if y < 63 {
            "stone"
        } else if span > 0 && y == top - 1 && b % 9 == 0 {
            DARK
        } else if span > 0 && y == 84 && b % 9 == 0 {
            if a.rem_euclid(6) < 2 { LAMP } else { DARK }
        } else if span > 0 && b % 9 == 0 && y > 84 && (a + y).rem_euclid(5) == 0 {
            "iron_bars"
        } else if span < 0 && y == 81 && a % 7 == 0 && b % 7 == 0 {
            LAMP
        } else {
            "air"
        };
        w.set(x, y, z, block);
    }
    for y in top + 1..=105 {
        w.set(x, y, z, "air");
    }
    if edge || span == 0 {
        w.set(x, top + 1, z, "smooth_stone_slab");
    }
    if !edge {
        bowl(w, u, v);
    }
    // The dark exhaust caps are in three short banks on the NAIP image.
    if b.abs() <= 7 && b % 7 == 0 && a.abs() <= 6 && a.rem_euclid(4) < 2 && (b == 0 || a.abs() < 4)
    {
        w.set(x, top + 1, z, STEEL);
        w.set(x, top + 2, z, "polished_blackstone_slab");
    }
}

// Radius measured outwards from a rectangle gives long straight sidelines,
// curved corners and a shorter straight behind each basket.
fn bowl(w: &mut World, u: i32, v: i32) {
    let (x, z) = (X + u, Z + v);
    let (a, b) = ((u.abs() - 6).max(0), (v.abs() - 15).max(0));
    let r = ((a * a + b * b) as f32).sqrt().round() as i32;
    // Wrap the gallery around the arena. The high rows form the ceiling
    // of the inner passage, with a clear outer walk beyond the last row.
    if (36..=44).contains(&r) {
        let pier = r == 43 && if a > b { v % 12 == 0 } else { u % 12 == 0 };
        if pier {
            for y in 64..71 {
                w.set(x, y, z, "quartz_pillar");
            }
        }
        let light = r == 42 && (u + v).rem_euclid(5) == 0;
        w.set(
            x,
            71,
            z,
            if light {
                LAMP
            } else if r == 41 {
                RED
            } else {
                FLOOR
            },
        );
        if r == 44 && !(v < 0 && u.abs() <= 12) {
            w.set(x, 72, z, "glass");
        }
    }
    if matches!(r, 32 | 39) {
        w.set(x, 63, z, if r == 32 { "polished_granite" } else { STEEL });
    }
    // Supplement the ceiling fixtures over the deep concourse and bowl.
    if r > 40 && u % 7 == 0 && v % 7 == 0 {
        w.set(x, 68, z, "light[level=15]");
    }
    if r > 40 {
        return;
    }
    let aisle = u.abs() <= 1
        || v.abs() <= 1
        || (u.abs() - 6).abs() <= 1 && b > 0
        || (v.abs() - 15).abs() <= 1 && a > 0
        || a > 0
            && b > 0
            && ((a - b).abs() <= 1 || (2 * a - 5 * b).abs() <= 4 || (2 * b - 5 * a).abs() <= 4);
    let seat = if a > b {
        if u < 0 {
            "red_nether_brick_stairs[facing=west]"
        } else {
            "red_nether_brick_stairs[facing=east]"
        }
    } else if v < 0 {
        "red_nether_brick_stairs[facing=north]"
    } else {
        "red_nether_brick_stairs[facing=south]"
    };
    let deck = match r {
        0..=5 => 54,
        6..=24 => 54 + (r - 5) / 2,
        25..=27 => 63,
        28..=33 => 66 + (r - 27) * 2 / 3,
        34..=35 => 71,
        _ => 71 + r - 35,
    };
    if r <= 24 {
        for y in deck + 1..=63 {
            w.set(x, y, z, "air");
        }
    }
    if r <= 5 {
        return;
    }
    // Two balconies cantilever over the continuous entry-level concourse.
    let passage = aisle && r >= 36;
    // Flank the level portals with uninterrupted climbs to the back row.
    let climb = r >= 36 && (u.abs() == 2 || v.abs() == 2);
    if r == 30 && aisle {
        w.set(x, 67, z, if u == 0 || v == 0 { RED } else { LAMP });
    }
    if !aisle && matches!(r, 28 | 30) {
        for y in 64..deck {
            let panel = match (r, y) {
                (28, 64) => "gray_stained_glass",
                (30, 66) => RED,
                _ => DARK,
            };
            w.set(x, y, z, panel);
        }
    }
    if passage && deck < 74 {
        return;
    }
    w.set(
        x,
        deck,
        z,
        if aisle || climb || matches!(r,25..=27|34..=35) {
            FLOOR
        } else {
            "red_terracotta"
        },
    );
    if !aisle && !climb && !matches!(r,25..=27|34..=35) {
        w.set(x, deck + 1, z, seat);
    }
    if aisle && r % 4 == 0 {
        w.set(x, deck, z, LAMP);
    }
    if matches!(r, 26 | 34) && !aisle {
        w.set(x, deck + 1, z, "light_gray_stained_glass");
    }
    if u % 6 == 0 && v % 6 == 0 {
        w.set(x, deck + 3, z, "light[level=15]");
        if r >= 33 {
            w.set(x, 66, z, "light[level=15]");
        }
    }
    if !passage && r >= 31 && r % 7 == 3 && (u + v) % 6 == 0 {
        w.set(x, deck - 1, z, LAMP);
    }
}

fn hardwood(w: &mut World) {
    for u in -11i32..=11 {
        for v in -22i32..=22 {
            let (a, b) = (u.abs(), v.abs());
            let arc = a * a + (b - 13).pow(2);
            let block = if a > 9 || b > 16 {
                "black_concrete"
            } else if a > 8 || b > 15 {
                RED
            } else if a == 8
                || b == 15
                || v == 0
                || a == 2 && b >= 9
                || b == 9 && a <= 2
                || (44..=56).contains(&arc) && b <= 13
                || a == 7 && b > 13
            {
                WHITE
            } else if a < 2 && b > 9 || (a - 1).abs() + b <= 2 {
                RED
            } else if arc < 49 {
                "oak_planks"
            } else if (u + v * 2).rem_euclid(9) == 0 {
                "stripped_birch_log[axis=y]"
            } else {
                "birch_planks"
            };
            w.set(X + u, 54, Z + v, block);
            if u % 5 == 0 && v % 5 == 0 {
                w.set(X + u, 56, Z + v, "light[level=15]");
            }
        }
    }
    for side in [-1, 1] {
        let z = Z + side * 14;
        for i in -1..=1 {
            w.set(X + i, 55, Z + side * 18, "black_concrete");
            for y in 57..=58 {
                w.set(X + i, y, z, "glass");
            }
        }
        for y in 56..=58 {
            w.set(X, y, Z + side * 18, DARK);
        }
        for d in 15..=18 {
            w.set(X, 58, Z + side * d, STEEL);
        }
        w.set(X, 57, z - side, "acacia_trapdoor[half=top]");
        w.set(X, 56, z - side, "cobweb");
    }
    for d in -13i32..=13 {
        if d.abs() > 3 {
            w.set(X - 10, 55, Z + d, "blackstone_stairs[facing=west]");
        } else {
            w.set(X - 10, 55, Z + d, RED);
            w.set(X - 10, 56, Z + d, "heavy_weighted_pressure_plate");
        }
    }
}

const GLYPHS: [[u8; 5]; 10] = [
    [5, 5, 6, 5, 5],
    [7, 5, 5, 5, 7],
    [5, 5, 7, 5, 5],
    [4, 4, 4, 4, 7],
    [7, 4, 4, 4, 7],
    [7, 4, 6, 4, 7],
    [5, 7, 7, 7, 5],
    [7, 2, 2, 2, 2],
    [7, 4, 6, 4, 7],
    [6, 5, 6, 5, 5],
];

fn scoreboard(w: &mut World) {
    for u in -6i32..=6 {
        for v in -6i32..=6 {
            let (x, z) = (X + u, Z + v);
            let (a, b) = (u.abs(), v.abs());
            if a + b > 10 {
                continue;
            }
            if a == 4 && b == 4 {
                for y in 76..89 {
                    w.set(x, y, z, "iron_bars");
                }
            }
            for y in 67..=76 {
                let panel = if y == 67 || y == 76 {
                    if a.max(b) == 5 || a + b == 9 {
                        LAMP
                    } else {
                        DARK
                    }
                } else if a.max(b) == 6 || a + b == 10 {
                    if matches!(y, 68 | 74) {
                        RED
                    } else if y == 75 {
                        if (u + v) % 4 == 0 { LAMP } else { WHITE }
                    } else if a + b == 10 {
                        DARK
                    } else {
                        let col = if a == 6 {
                            -v * u.signum()
                        } else {
                            u * v.signum()
                        };
                        let digit = if col < 0 {
                            [7, 4, 7, 5, 7]
                        } else {
                            [7, 1, 7, 4, 7]
                        };
                        if (1..=3).contains(&col.abs())
                            && digit[(73 - y) as usize] & (4 >> (col + 3).rem_euclid(4)) != 0
                        {
                            LAMP
                        } else if col == 0 && matches!(y, 70 | 72) {
                            RED
                        } else {
                            "black_concrete"
                        }
                    }
                } else {
                    "air"
                };
                w.set(x, y, z, panel);
            }
        }
    }
}

// The letters follow the glass arc, with their own stone spandrel behind.
fn entrance(w: &mut World, cells: &HashSet<(i32, i32)>) {
    let front = |x| (289..315).find(|&z| cells.contains(&(x, z))).unwrap();
    for i in -30i32..=30 {
        let x = -288 + i;
        let z = front(x);
        for j in 1..=18 {
            let t = z - j;
            if cells.contains(&(x, t)) {
                continue;
            }
            let old = w.ground(x, t);
            let h = 63 - (j - 8).max(0).min((63 - old).max(0));
            let pavement = if i.abs() == 23 || j == 12 {
                "polished_granite"
            } else if i % 6 == 0 || j % 6 == 0 {
                STEEL
            } else {
                FLOOR
            };
            for y in old.min(h)..h {
                w.set(x, y, t, "stone_bricks");
            }
            w.set(x, h, t, pavement);
            for y in h + 1..=old.max(67) {
                w.set(x, y, t, "air");
            }
            w.ground[crate::ix(x, t)] = h as u8;
            if i.abs() <= 17 && j <= 3 {
                w.set(
                    x,
                    67,
                    t,
                    if j == 2 && i % 4 == 0 {
                        LAMP
                    } else {
                        "smooth_stone_slab[type=top]"
                    },
                );
                if j == 3 && i % 8 == 0 && i != 0 {
                    for y in 64..=66 {
                        w.set(x, y, t, STEEL);
                    }
                }
            }
            if (25..=28).contains(&i.abs()) && (6..=11).contains(&j) {
                w.set(x, h + 1, t, "smooth_stone");
                if (26..=27).contains(&i.abs()) && (7..=10).contains(&j) {
                    w.set(x, h + 1, t, "moss_block");
                    w.set(
                        x,
                        h + 2,
                        t,
                        if j % 2 == 0 {
                            "flowering_azalea"
                        } else {
                            "azalea"
                        },
                    );
                }
            }
            if i % 4 == 0 && (8..=20).contains(&i.abs()) && j == 14 {
                w.set(x, h + 1, t, "polished_blackstone_wall");
            }
        }
        if i.abs() <= 21 {
            for y in 76..=81 {
                w.set(x, y, z, "light_gray_concrete");
            }
            // Across a north-facing facade, the reader’s right is west.
            let c = 20 - i;
            if (0..16).contains(&c) || (18..=40).contains(&c) {
                let k = if c < 16 { c } else { c - 2 };
                for (row, mask) in GLYPHS[(k / 4) as usize].iter().enumerate() {
                    if (mask * 2) & (8 >> (k % 4)) != 0 {
                        w.set(x, 81 - row as i32, z - 1, RED);
                    }
                }
            }
        }
    }
    for dx in [-10, 0, 10] {
        let x = -288 + dx;
        w.sign(
            x,
            68,
            front(x) - 1,
            "north",
            ["KOHL CENTER", "GATE A", "601 W Dayton", "Madison"],
            "crimson",
            "white",
        );
    }
    // Two mirrored stairs and an upper gallery across the north lobby.
    for dx in -26i32..=26 {
        let x = X + dx;
        for z in 301..=315 {
            if !cells.contains(&(x, z - 1)) {
                continue;
            }
            if dx.abs() <= 17 && z <= 308 || dx.abs() <= 12 && z >= 309 {
                w.set(x, 71, z, if z == 302 && dx % 4 == 0 { LAMP } else { FLOOR });
                if z == 301 || dx.abs() == 17 && !(304..=306).contains(&z) {
                    w.set(x, 72, z, "glass");
                }
            }
            if (18..=25).contains(&dx.abs()) && (304..=306).contains(&z) {
                let h = 89 - dx.abs();
                for y in 64..h {
                    w.set(x, y, z, STEEL);
                }
                w.set(
                    x,
                    h,
                    z,
                    if dx < 0 {
                        "smooth_quartz_stairs[facing=east]"
                    } else {
                        "smooth_quartz_stairs[facing=west]"
                    },
                );
            }
        }
    }
    // Carry the north gallery on bannered columns.
    for dx in -14i32..=14 {
        let x = X + dx;
        if dx % 7 == 0 {
            for y in 64..=80 {
                w.set(x, y, 301, if y % 5 == 0 { LAMP } else { "quartz_pillar" });
            }
            w.banner(
                x,
                69,
                300,
                "north",
                "red",
                &[("triangle_bottom", "white"), ("border", "red")],
            );
        }
    }
    // The Mendota Wall follows the inside curve opposite Gate A. Keep
    // the glass above the openings to the lower seating sections.
    for dx in -21i32..=21 {
        let x = X + dx;
        let z = 312 + (dx * dx + 45) / 90;
        let gap = dx.abs() <= 2 || (dx.abs() - 6).abs() <= 1 || (dx.abs() - 18).abs() <= 2;
        for y in 64..=70 {
            if y >= 67 || !gap {
                w.set(
                    x,
                    y,
                    z,
                    if y >= 67 {
                        "smooth_quartz"
                    } else {
                        "polished_granite"
                    },
                );
            }
        }
        let colors = [
            "orange_stained_glass",
            "yellow_stained_glass",
            "red_stained_glass",
            "blue_stained_glass",
            "cyan_stained_glass",
            "lime_stained_glass",
        ];
        let cluster = (dx + 21) / 4;
        let middle = (dx + 21) % 4;
        let h = 68 + cluster % 2;
        let color = (cluster * 3 + middle) as usize;
        w.set(x, h, z - 1, colors[color % colors.len()]);
        if middle == 1 || middle == 2 {
            w.set(x, h, z, LAMP);
            w.set(
                x,
                h + 2 * middle - 3,
                z - 1,
                colors[(color + 1) % colors.len()],
            );
            w.set(x, h, z - 2, colors[(color + 2) % colors.len()]);
        }
    }
}

// Side entrances follow the stepped facade. Grade only the short threshold
// outside each door, leaving the shared wall to the southwest untouched.
fn side_gates(w: &mut World, cells: &HashSet<(i32, i32)>) {
    for (side, center, face, gate) in [(-1, 346, "west", "GATE B"), (1, 407, "east", "GATE C")] {
        for dz in -7i32..=7 {
            let z = center + dz;
            let x = (0..90)
                .map(|i| X + side * i)
                .take_while(|&x| cells.contains(&(x, z)))
                .last()
                .unwrap();
            for y in 64..=72 {
                let block = if y == 67 || y < 67 && dz % 3 == 0 {
                    RED
                } else if y < 67 && dz.abs() < 6 {
                    "air"
                } else if matches!(y, 68 | 72) || dz % 3 == 0 {
                    STEEL
                } else {
                    "light_blue_stained_glass"
                };
                w.set(x, y, z, block);
            }
            for d in 1..=4 {
                let t = x + side * d;
                let old = w.ground(t, z);
                let h = 63 + (old - 63).clamp(1 - d, d - 1);
                for y in old.min(h)..h {
                    w.set(t, y, z, "stone_bricks");
                }
                w.set(t, h, z, FLOOR);
                w.ground[crate::ix(t, z)] = h as u8;
                for y in h + 1..=old.max(67) {
                    w.set(t, y, z, "air");
                }
                if d <= 2 {
                    w.set(
                        t,
                        67,
                        z,
                        if d == 2 && dz % 3 == 0 {
                            LAMP
                        } else {
                            "smooth_stone_slab[type=top]"
                        },
                    );
                }
            }
            if dz % 6 == 0 {
                w.sign(
                    x + side,
                    68,
                    z,
                    face,
                    ["KOHL CENTER", gate, "", ""],
                    "crimson",
                    "white",
                );
            }
        }
    }
}

// Concession windows below the upper side sections.
fn concessions(w: &mut World) {
    for side in [-1, 1] {
        let x = X + side * 44;
        let face = if side > 0 { "west" } else { "east" };
        for dz in -10i32..=10 {
            let z = Z + dz;
            for i in 0..=2 {
                for y in 64..=68 {
                    let panel = if y == 68 {
                        if i == 1 && dz % 3 == 0 { LAMP } else { DARK }
                    } else if dz.abs() == 10 || i == 2 {
                        "smooth_quartz"
                    } else if i == 0 && y == 67 {
                        RED
                    } else if i == 0 && y == 64 {
                        STEEL
                    } else if i == 0 && dz % 5 == 0 {
                        DARK
                    } else {
                        "air"
                    };
                    w.set(x + side * i, y, z, panel);
                }
            }
            if dz.abs() == 6 {
                w.sign(
                    x - side,
                    67,
                    z,
                    face,
                    ["CONCESSIONS", "Soft pretzels", "Cheese curds", "Lemonade"],
                    "dark_oak",
                    "white",
                );
                w.set(x, 65, z, "heavy_weighted_pressure_plate");
            }
        }
    }
}

pub fn detail(w: &mut World) {
    let cells = footprint();
    for &(x, z) in &cells {
        shell(w, &cells, x, z);
    }
    hardwood(w);
    scoreboard(w);
    concessions(w);
    entrance(w, &cells);
    side_gates(w, &cells);
    // Mark the axial portals on the outer faces of the seating decks.
    for (dx, dz, face, lower, upper) in [
        (0, -1, "north", "101", "301"),
        (1, 0, "east", "108", "308"),
        (0, 1, "south", "115", "315"),
        (-1, 0, "west", "122", "322"),
    ] {
        for (r, y, section) in [(31, 67, lower), (39, 74, upper)] {
            w.sign(
                X + dx * (6 + r),
                y,
                Z + dz * (15 + r),
                face,
                ["", "SECTION", section, ""],
                "crimson",
                "white",
            );
        }
    }
}
