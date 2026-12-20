//! Monroe Street side of the stadium complex. All heights are absolute.
//! The stadium pass owns everything north of the shared wall at z=375.
use crate::World;

const X: i32 = -1588;
const RED: &str = "red_concrete";
const WHITE: &str = "white_concrete";
const TRIM: &str = "smooth_quartz";
const STONE: &str = "cut_sandstone";
const GLASS: &str = "gray_stained_glass";
const LIGHT: &str = "sea_lantern";
const RAIL: &str = "iron_bars[east=true,west=true]";
const DARK: &str = "polished_blackstone";

fn ridge(u: i32) -> i32 {
    // The lidar cross-section is two long tile slopes with a shallow
    // kick at the eaves, rather than a semicircular barrel vault.
    97 - (u.abs() * 5 / 12).min(12)
}

fn shell(w: &mut World) {
    for z in 375i32..=445 {
        for u in -31i32..=31 {
            let x = X + u;
            let a = u.abs();
            let top = ridge(u);
            let rib = (z - 378) % 8 == 0;
            let end = z == 375 || z == 445;
            let side = a >= 30;
            for y in 63..=102 {
                let b = if y < 66 {
                    "stone"
                } else if y == 66 {
                    "smooth_stone"
                } else if y > top {
                    "air"
                } else if end {
                    if y >= top - 1 || y == 85 || y == 69 {
                        TRIM
                    } else if a % 10 == 5 || a >= 29 {
                        STONE
                    } else {
                        "sandstone"
                    }
                } else if y == top {
                    if a >= 29 {
                        "smooth_stone"
                    } else if a == 0 {
                        "bricks"
                    } else {
                        "terracotta"
                    }
                } else if y == top - 1 {
                    "birch_planks"
                } else if side {
                    if y == 83 || y == 69 {
                        TRIM
                    } else if rib || a == 31 && z >= 434 {
                        STONE
                    } else if a == 31 {
                        "air"
                    } else if (75..=81).contains(&y)
                        && (z - 378).rem_euclid(8) >= 2
                        && (z - 378).rem_euclid(8) <= 6
                    {
                        if y == 78 || (z - 378) % 8 == 4 {
                            "white_stained_glass"
                        } else {
                            GLASS
                        }
                    } else {
                        "sandstone"
                    }
                } else if rib
                    && (y == top - 2
                        || y == top - 5
                        || y > top - 5 && a % 4 == 0
                        || a == 28 && y >= 76)
                {
                    "dark_oak_planks"
                } else if rib && y == top - 6 && a % 8 == 4 {
                    LIGHT
                } else {
                    "air"
                };
                w.set(x, y, z, b);
            }
            if !end && a < 29 && a * 5 % 12 >= 6 {
                w.set(x, top, z, "brick_slab");
            }
        }
    }
}

// Five round-headed lights, two limestone entrance surrounds and balconies.
fn facade(w: &mut World) {
    for u in -30i32..=30 {
        let x = X + u;
        let a = u.abs();
        let d = ((a + 5) % 10 - 5).abs();
        let portal = (a - 20).abs();
        for y in 67..=102 {
            w.set(x, y, 446, "air");
        }
        for y in 67..=ridge(u) {
            let arch = d * d + (y - 80).max(0).pow(2);
            if a <= 23 && y >= 74 && arch <= 10 {
                w.set(
                    x,
                    y,
                    445,
                    if d == 2 || y == 77 || y == 80 {
                        "light_gray_stained_glass"
                    } else {
                        GLASS
                    },
                );
                if d == 0 || y == 80 {
                    w.set(
                        x,
                        y,
                        446,
                        "white_stained_glass_pane[north=true,east=true,west=true]",
                    );
                }
            } else if y == 85
                || y >= ridge(u) - 1
                || y == 69
                || a % 10 == 5 && y < 85
                || a <= 24 && y == 73 && d <= 4
            {
                w.set(
                    x,
                    y,
                    446,
                    if a % 10 == 5 && y < 85 && y != 69 {
                        STONE
                    } else {
                        TRIM
                    },
                );
            } else if a < 15 && d == 1 && (71..=72).contains(&y) {
                w.set(x, y, 445, GLASS);
            }
            if portal <= 3 && y <= 72 {
                let r = portal * portal + (y - 69).max(0).pow(2);
                if r <= 5 {
                    w.set(x, y, 446, "air");
                    w.set(
                        x,
                        y,
                        445,
                        if y > 69 {
                            GLASS
                        } else if portal == 0 {
                            TRIM
                        } else if portal == 2 {
                            "dark_oak_planks"
                        } else {
                            "air"
                        },
                    );
                } else if r <= 10 {
                    w.set(x, y, 446, TRIM);
                }
            }
        }
        if portal <= 3 {
            w.set(x, 73, 447, TRIM);
            w.set(x, 74, 447, if portal == 3 { TRIM } else { RAIL });
            if portal == 3 {
                w.set(x, 72, 447, "quartz_stairs[facing=north,half=top]");
            }
        }
        if a % 10 == 5 && a <= 25 {
            w.set(x, 72, 447, DARK);
            w.set(x, 73, 447, "lantern");
        }
        // Paved apron connects directly to the existing east-west sidewalk.
        for z in 447..=448 {
            w.set(
                x,
                66,
                z,
                if a % 10 == 5 {
                    "polished_andesite"
                } else {
                    "smooth_stone"
                },
            );
            for y in 67..=69 {
                w.set(x, y, z, "air");
            }
        }
    }
    for s in [-1, 1] {
        let x = X + 20 * s;
        w.sign(
            x,
            69,
            446,
            "south",
            ["WISCONSIN", "FIELD HOUSE", "1450 Monroe St", "Volleyball"],
            "dark_oak",
            "white",
        );
        w.set(x, 70, 444, LIGHT);
    }
    // Shield on the pediment, viewed looking north from Monroe.
    for (row, mask) in [
        ".......", ".#...#.", ".#...#.", ".#.#.#.", ".#.#.#.", "..#.#..", ".......",
    ]
    .iter()
    .enumerate()
    {
        for (col, c) in mask.bytes().enumerate() {
            let u = col as i32 - 3;
            if row >= 5 && u.abs() > 7 - row as i32 {
                continue;
            }
            w.set(
                X + u,
                94 - row as i32,
                446,
                if c == b'#' { WHITE } else { RED },
            );
            if u.abs() == (7 - row as i32).min(3) || row == 0 || row == 6 {
                w.set(X + u, 94 - row as i32, 446, TRIM);
            }
        }
    }
}

fn arena(w: &mut World) {
    for u in -28i32..=28 {
        for v in -32i32..=32 {
            let (x, z) = (X + u, 410 + v);
            let (a, b) = (u.abs(), v.abs());
            let step = (a - 11).max(b - 16).max((a + b - 31) / 2);
            if step <= 0 {
                let surface = if a <= 5 && b <= 9 {
                    if a == 5 || b == 9 || b == 3 {
                        "white_concrete"
                    } else if b <= 2
                        && (a == 3 && v <= 1
                            || a == 2 && v >= 1
                            || a == 1 && v >= 0
                            || a == 0 && v == -1)
                    {
                        RED
                    } else {
                        "birch_planks"
                    }
                } else if a <= 9 && b <= 14 {
                    RED
                } else {
                    "oak_planks"
                };
                if surface == RED && (a == 8 && b % 5 == 0 || b == 12 && a % 4 == 0) {
                    w.set(x, 66, z, LIGHT);
                    w.set(x, 67, z, "red_carpet");
                } else {
                    w.set(x, 66, z, surface);
                }
                continue;
            }
            // Open radial aisles and four entry tunnels below the upper rows.
            let side = a - 11 > b - 16;
            let aisle = if side { b % 11 == 0 } else { a % 9 == 0 };
            let entry = (a - 20).abs() <= 1 && b >= 8 || a <= 20 && (b - 8).abs() <= 1;
            let height = 66
                + (step + 1) / 2
                + if step >= 11 {
                    2
                } else if step == 10 {
                    1
                } else {
                    0
                };
            let seat = if side {
                if u > 0 {
                    "red_nether_brick_stairs[facing=east]"
                } else {
                    "red_nether_brick_stairs[facing=west]"
                }
            } else if v > 0 {
                "red_nether_brick_stairs[facing=south]"
            } else {
                "red_nether_brick_stairs[facing=north]"
            };
            if entry && height <= 70 {
                continue;
            }
            for y in if entry { 70 } else { 67 }..=height {
                w.set(
                    x,
                    y,
                    z,
                    if entry && y == 70 && b % 5 == 0 {
                        LIGHT
                    } else if y == height && step == 10 {
                        RED
                    } else {
                        "smooth_stone"
                    },
                );
            }
            if !aisle && step % 2 == 1 {
                w.set(x, height + 1, z, seat);
            }
        }
    }
    // Maple court, padded standards, mesh, referee platform and scorer's table.
    for u in -6i32..=6 {
        for y in 67..=69 {
            if u.abs() == 6 {
                w.set(X + u, y, 410, RED);
            } else if y > 67 {
                w.set(
                    X + u,
                    y,
                    410,
                    if y == 69 {
                        "white_stained_glass_pane[east=true,west=true]"
                    } else {
                        RAIL
                    },
                );
            }
        }
    }
    w.set(X + 7, 67, 410, "polished_andesite");
    w.set(X + 8, 67, 410, "polished_andesite_slab");
    for v in -11i32..=11 {
        let z = 410 + v;
        if v.abs() < 4 {
            w.set(X - 9, 67, z, if v % 3 == 0 { LIGHT } else { DARK });
            w.set(X - 9, 68, z, "red_carpet");
        } else if v.abs() > 5 {
            w.set(X - 9, 67, z, "blackstone_stairs[facing=west]");
        }
    }
    // Four-sided suspended video cube and fascia.
    for u in -3i32..=3 {
        for v in -3i32..=3 {
            let (x, z) = (X + u, 410 + v);
            if u.abs() == 2 && v.abs() == 2 {
                for y in 85..ridge(u) {
                    w.set(x, y, z, "iron_chain");
                }
            }
            for y in 79..=84 {
                let b = if y == 79 || y == 84 {
                    RED
                } else if u.abs() + v.abs() == 6 {
                    DARK
                } else if u.abs().max(v.abs()) == 3 {
                    "light_blue_stained_glass"
                } else {
                    LIGHT
                };
                w.set(x, y, z, b);
            }
        }
    }
    for (u, v, face) in [
        (0, 4, "south"),
        (0, -4, "north"),
        (4, 0, "east"),
        (-4, 0, "west"),
    ] {
        w.sign(
            X + u,
            81,
            410 + v,
            face,
            ["WISCONSIN", "24     22", "SET  3", "BADGERS"],
            "dark_oak",
            "white",
        );
    }
    for s in [-1, 1] {
        for v in (-24..=24).step_by(8) {
            let x = X + s * 24;
            let z = 410 + v;
            for y in 82..ridge(24) {
                w.set(x, y, z, "dark_oak_planks");
            }
            w.banner(
                x - s,
                82,
                z,
                if s == 1 { "west" } else { "east" },
                "red",
                &[("border", "white"), ("triangle_bottom", "white")],
            );
        }
    }
}

// OSM south arc, sampled on the same half-open scan lines as buildings.rs.
// The projecting entrance at 1440 Monroe returns at only Y69 in the lidar.
fn kellner(w: &mut World) {
    let east = [
        -1524, -1525, -1526, -1528, -1529, -1531, -1533, -1535, -1537, -1540, -1543, -1546, -1549,
    ];
    for (i, &edge) in east.iter().enumerate() {
        let z = 375 + i as i32;
        for x in -1556..edge {
            let front = east.get(i + 1).is_none_or(|&next| x >= next);
            let pier = (x + 1555) % 5 == 0 || x == edge - 1 && i == 0;
            let roof = if x < -1535 - 3 * (z - 375) { 93 } else { 87 };
            let arch = (x + 1543i32).rem_euclid(6) - 3;
            for y in 64i32..=96 {
                let b = if y <= 64 {
                    "smooth_stone"
                } else if y > roof {
                    "air"
                } else if y == roof || y == 87 {
                    "gray_concrete"
                } else if y >= 88 {
                    if front { STONE } else { "light_gray_concrete" }
                } else if y == 86 || y == 70 {
                    TRIM
                } else if front || x == -1556 {
                    if y < 70 && arch * arch + (y - 67).max(0).pow(2) <= 5 {
                        "air"
                    } else if y >= 71 && !pier && (y - 71) % 4 < 2 {
                        GLASS
                    } else if pier {
                        STONE
                    } else {
                        "smooth_sandstone"
                    }
                } else if y >= 70 && (y - 70) % 4 == 0 {
                    "smooth_stone"
                } else if y >= 70 && (y - 70) % 4 == 3 && x % 5 == 0 && z % 4 == 0 {
                    LIGHT
                } else {
                    "air"
                };
                w.set(x, y, z, b);
            }
        }
    }
    for (i, (west, east)) in [
        (-1540, -1536),
        (-1543, -1536),
        (-1546, -1535),
        (-1548, -1535),
        (-1548, -1535),
        (-1548, -1534),
        (-1547, -1534),
        (-1547, -1533),
        (-1547, -1533),
        (-1547, -1532),
        (-1546, -1532),
        (-1546, -1532),
        (-1546, -1531),
        (-1545, -1534),
        (-1545, -1536),
        (-1545, -1539),
        (-1545, -1542),
    ]
    .into_iter()
    .enumerate()
    {
        let z = 384 + i as i32;
        for x in west..east {
            let lip = z >= 396 - (x + 1532) * 2 / 5;
            let post = (x == west || x == east - 1) && matches!(z, 388 | 393 | 396);
            for y in 64..=95 {
                let b = match y {
                    64 => "smooth_stone",
                    69 => {
                        if lip {
                            TRIM
                        } else {
                            "polished_deepslate"
                        }
                    }
                    68 if lip => RED,
                    68 if x % 4 == 0 && z % 4 == 0 => LIGHT,
                    65..=68 if post => STONE,
                    _ => "air",
                };
                w.set(x, y, z, b);
            }
        }
    }
    for (x, z) in [(-1544, 401), (-1538, 399), (-1533, 397)] {
        w.sign(
            x,
            68,
            z,
            "south",
            ["KELLNER HALL", "1440 Monroe St", "Wisconsin", "Athletics"],
            "dark_oak",
            "white",
        );
    }
}

pub fn detail(w: &mut World) {
    // Clear the one-column sliver of the rotated automatic east wall.
    for z in 388..=393 {
        for y in 67..=102 {
            w.set(-1556, y, z, "air");
        }
    }
    shell(w);
    facade(w);
    arena(w);
    kellner(w);
}
