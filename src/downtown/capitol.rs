// The mapped porticoes sit about 67 m from the dome, 2–3 m clockwise
// from the grid axes. Work in quarter turns so stairs keep true facings.
use crate::World;

const AIR: &str = "air";
const WHITE: &str = "smooth_quartz";
const TRIM: &str = "quartz_bricks";
const BAND: &str = "chiseled_quartz_block";
const FLUTE: &str = "quartz_pillar";
const SLAB: &str = "smooth_quartz_slab";
const TOP: &str = "smooth_quartz_slab[type=top]";
const LIGHT: &str = "sea_lantern";
const GOLD: &str = "gold_block";
const WOOD: &str = "dark_oak_planks";
const DARK: &str = "polished_blackstone";
const RED: &str = "polished_granite";
const GLASS: &str = "gray_stained_glass";
const STONE: &str = "polished_andesite";
const TILE: &str = "polished_diorite";
const RAIL: &str = "dark_oak_fence";

fn xy(turn: usize, d: i32, s: i32) -> (i32, i32) {
    let (x, z) = [(d, s), (-s, d), (-d, -s), (s, -d)][turn];
    (754 + x, -196 + z)
}

fn paving(d: i32, s: i32, r: f64) -> &'static str {
    if r < 12. {
        // Eight-point compass rose in a ring of contrasting marble.
        let a = (s as f64).atan2(d as f64);
        let ray = (a * 8.).cos();
        return match r as i32 {
            0 => GOLD,
            1 | 9 => DARK,
            8 => RED,
            10 if ray > 0.6 => LIGHT,
            _ if r < 5. + ray * 2.8 => {
                if s % 2 == 0 {
                    RED
                } else {
                    "terracotta"
                }
            }
            _ if r < 8. => "bone_block",
            _ => TILE,
        };
    }
    match s.abs() {
        4 | 13 => DARK,
        3 | 14 => RED,
        0..=2 if d % 6 == 0 => WHITE,
        _ if (d + s) % 2 == 0 => TILE,
        _ => "calcite",
    }
}

// Floor, two ring galleries, four broad arches and the coffered inner
// dome. This also opens up the solid discs inside the generated drum.
fn rotunda(w: &mut World, base: i32) {
    for x in -23i32..=23 {
        for z in -23i32..=23 {
            let r = (x as f64).hypot(z as f64);
            if r > 23. {
                continue;
            }
            let d = x.abs().max(z.abs());
            let s = x.abs().min(z.abs());
            let a = (z as f64).atan2(x as f64) / std::f64::consts::TAU;
            let gap = |n: f64| ((a * n).round() - a * n).abs();
            let mut put = |h, m: &str| w.set(754 + x, base + h, -196 + z, m);
            for h in -1..=27 {
                let m = match h {
                    -1..=4 => TRIM,
                    5 => paving(d, s, r),
                    11 | 17 if r >= 11. => {
                        if r < 12. {
                            RED
                        } else {
                            TILE
                        }
                    }
                    12 | 18 if (11.0..12.3).contains(&r) => RAIL,
                    10 | 16 if (11.0..13.).contains(&r) => {
                        if gap(16.) < 0.12 {
                            LIGHT
                        } else {
                            BAND
                        }
                    }
                    6..=20 if (12.8..15.3).contains(&r) && s >= 6 && d >= 10 => match h {
                        10 | 16 | 20 if s == 6 => LIGHT,
                        10 | 16 | 20 if s == 7 => GOLD,
                        6 | 10 | 12 | 16 | 18 | 20 => BAND,
                        _ if s <= 7 || d == 10 => DARK,
                        _ => RED,
                    },
                    21..=27 if (19.0..=21.0).contains(&r) => {
                        if gap(24.) > 0.22 && (22..=26).contains(&h) {
                            GLASS
                        } else {
                            WHITE
                        }
                    }
                    21..=22 if r > 14. => TRIM,
                    21..=27 if (12.5..14.5).contains(&r) => {
                        let arch = 21 + (36 - s * s).max(0).isqrt();
                        if s <= 6 && h < arch {
                            AIR
                        } else if h == arch || h == 27 {
                            GOLD
                        } else if s <= 6 || d - s > 4 {
                            RED
                        } else if d == s && h == 24 {
                            LIGHT
                        } else if (s + h) % 3 == 0 {
                            "cyan_glazed_terracotta"
                        } else {
                            "blue_terracotta"
                        }
                    }
                    _ => AIR,
                };
                put(h, m);
            }
            if r > 21. && d >= 18 && s <= 13 {
                // Close the seam between each wing roof and the drum.
                for h in 20..=26 {
                    put(h, if h == 26 && s > 2 { "stone" } else { WHITE });
                }
            }
            if r <= 13. {
                let cap = 34 + (10. * (1. - (r / 13.).powi(2)).sqrt()).round() as i32;
                for h in 28..=cap {
                    let mat = if h == cap {
                        match r as i32 {
                            0..=2 => {
                                if d == s {
                                    LIGHT
                                } else {
                                    "light_blue_stained_glass"
                                }
                            }
                            3 | 7 | 11 => GOLD,
                            _ if gap(16.) < 0.14 => WHITE,
                            _ => "yellow_terracotta",
                        }
                    } else if r > 11.8 && h <= 33 {
                        match h {
                            28 | 32 => RED,
                            29 if gap(16.) < 0.15 => LIGHT,
                            30..=31 if gap(16.) > 0.2 => WOOD,
                            _ => BAND,
                        }
                    } else {
                        AIR
                    };
                    put(h, mat);
                }
                // Continuous backing at the spring of the dome, where
                // neighboring ceiling courses rise by several blocks.
                for h in cap + 1..=45 {
                    put(h, WHITE);
                }
                if r < 3. {
                    put(cap + 1, LIGHT);
                }
            }
            // Illuminated colonnade and a balustrade around the observation deck.
            if (15.4..16.5).contains(&r) && gap(24.) < 0.16 {
                put(32, LIGHT);
                put(45, LIGHT);
            }
            if (19.3..=20.).contains(&r) {
                put(33, SLAB);
            }
            if (20.5..=22.).contains(&r) {
                put(31, SLAB);
            }
            if (17.1..=18.).contains(&r) {
                put(53, SLAB);
            }
            if (19.2..=20.).contains(&r) {
                put(49, SLAB);
            }
            // Round off the stepped upper dome with half courses.
            if r < 17. && r > 5. {
                let height = 21. * (1. - (r / 16.5).powi(2)).max(0.).sqrt();
                if height.fract() >= 0.42 && gap(16.) >= 0.09 {
                    put(53 + height as i32, SLAB);
                }
            }
            if r < 2.5 {
                put(76, LIGHT);
            }
        }
    }
}

fn wing(w: &mut World, base: i32, turn: usize) {
    let inward = ["west", "north", "east", "south"][turn];

    let lip = format!("smooth_quartz_stairs[facing={inward},half=top]");

    for d in 16i32..=84 {
        for s in -d..d {
            let (x, z) = xy(turn, d, s);
            let r = (d as f64).hypot(s as f64);
            if r <= 23. {
                continue;
            }
            let u = s - if d < 36 {
                1
            } else if d < 58 {
                2
            } else {
                3
            };
            let b = u.abs();
            let ground = w.ground(x, z) - base;
            let mut put = |h, m: &str| w.set(x, base + h, z, m);
            if d > 68 {
                if b > 12 || (d > 79 && b > 6) {
                    continue;
                }
                // Shallow half risers separated by a broad landing.
                let top = if d <= 78 { (79 - d) / 2 } else { ground };
                for h in ground.min(-1)..=6 {
                    put(
                        h,
                        if h > top {
                            AIR
                        } else if h < top {
                            TRIM
                        } else if b == 6 && d >= 79 {
                            STONE
                        } else if b <= 10 && d <= 78 {
                            WHITE
                        } else {
                            TILE
                        },
                    );
                }
                if d <= 78 {
                    if b == 11 {
                        put(top + 1, TRIM);
                        put(top + 2, SLAB);
                    } else if b <= 10 && d % 2 == 0 {
                        put(top + 1, SLAB);
                    }
                    if b == 11 && (d == 69 || d == 77) {
                        put(top + 2, BAND);
                        put(top + 3, DARK);
                        put(top + 4, LIGHT);
                        put(top + 5, "polished_blackstone_slab");
                    }
                }
                if b == 12 && (70..=76).contains(&d) {
                    put(top, "grass_block");
                    put(
                        top + 1,
                        if d % 2 == 0 {
                            "flowering_azalea"
                        } else {
                            "azalea"
                        },
                    );
                }
                continue;
            }
            // Clear protruding trim from the generated footprint. The
            // quarter-circle corner pavilions are fitted separately.
            if b > 22 && d > 32 {
                continue;
            }
            for h in (ground + 1).min(1)..=34 {
                put(h, AIR);
            }
            if b > 19 || (d > 63 && b > 12) {
                put(ground, if d >= 62 { TILE } else { "smooth_stone" });
                continue;
            }
            let side = b == 19;
            let end = d == 63;
            let porch = d > 63;
            let bay = (d - 32).rem_euclid(5);
            let pier = if end { b % 5 == 3 } else { bay == 0 };
            for h in ground.min(-1)..=5 {
                put(
                    h,
                    match h {
                        5 if porch || side || end => WHITE,
                        5 => paving(d, u, r),
                        2..=3 if side && (2..=3).contains(&bay) => GLASS,
                        _ => TRIM,
                    },
                );
            }
            if porch {
                // Six columns, stepped plinths and overhanging capitals.
                let c = (b - 2).abs().min((b - 6).abs()).min((b - 10).abs());
                if c <= 1 && d >= 66 {
                    put(6, if c == 0 && d < 68 { BAND } else { SLAB });
                    put(17, TOP);
                    put(18, BAND);
                    if c == 0 && d < 68 {
                        for h in 7..=16 {
                            put(h, FLUTE);
                        }
                        put(17, BAND);
                    }
                }
                if d == 65 && b % 4 == 0 {
                    put(18, LIGHT);
                }
                for h in 19..=21 {
                    put(h, if h == 20 { WHITE } else { TRIM });
                }
                if d == 68 && b % 2 == 0 {
                    put(18, &lip);
                }
                let peak = 21 + (12 - b) / 3;
                for h in 22..=peak {
                    put(
                        h,
                        if h == peak {
                            WHITE
                        } else if d == 68 && b % 3 != 0 {
                            AIR
                        } else if d == 67 {
                            BAND
                        } else {
                            TILE
                        },
                    );
                }
                if (12 - b) % 3 == 2 {
                    put(peak + 1, SLAB);
                }
                continue;
            }
            // The granite wings have low side terraces flanking a
            // taller copper roof. Heights follow the lidar cross section.
            for h in 6..=19 {
                let mat = match h {
                    6..=10 if end && (b <= 1 || (4..=5).contains(&b)) => AIR,
                    6..=11 if end && b <= 6 => {
                        if h == 11 && b % 4 == 0 {
                            LIGHT
                        } else {
                            WOOD
                        }
                    }
                    19 if side || end || b < 7 && d > 24 => TRIM,
                    10 | 16 if b == 15 && bay == 2 => LIGHT,
                    _ if side || end => {
                        let window = if end {
                            b % 5 == 0 || b % 5 == 1
                        } else {
                            bay == 2 || bay == 3
                        };
                        if !pier && window && matches!(h,7..=9 | 12..=15 | 17..=18) {
                            GLASS
                        } else if pier && (7..=17).contains(&h) {
                            FLUTE
                        } else if h == 6 || h == 18 {
                            BAND
                        } else {
                            WHITE
                        }
                    }
                    11 | 17 if b >= 7 || d <= 24 => TILE,
                    6..=18 if b == 7 && bay == 0 => {
                        if h % 6 == 0 || h % 6 == 4 {
                            BAND
                        } else {
                            RED
                        }
                    }
                    10 | 16 if b == 7 => {
                        if bay == 2 {
                            LIGHT
                        } else {
                            TRIM
                        }
                    }
                    12 | 18 if b == 7 => RAIL,
                    12 | 18 if d == 24 && b < 7 => RAIL,
                    18 if b < 7 && (bay == 0 || b == 6) => {
                        if b == 4 {
                            LIGHT
                        } else {
                            TOP
                        }
                    }
                    _ => AIR,
                };
                put(h, mat);
            }
            if b >= 13 {
                put(
                    20,
                    if side || end {
                        WHITE
                    } else if b == 15 && bay == 2 {
                        LIGHT
                    } else {
                        "stone"
                    },
                );
                if side || end {
                    put(21, SLAB);
                }
            } else {
                let ridge = 24 + (11 - b).max(0) / 5;
                for h in 20..=ridge {
                    put(
                        h,
                        if h == ridge {
                            if b == 0 { "smooth_stone" } else { "stone" }
                        } else if b == 12 || end {
                            if h == 22 && bay != 0 && !end {
                                GLASS
                            } else {
                                WHITE
                            }
                        } else if h == 20 {
                            TRIM
                        } else {
                            AIR
                        },
                    );
                }
                if (11 - b).rem_euclid(5) >= 3 || b == 12 {
                    put(ridge + 1, "stone_slab");
                }
                if b == 2 && (30..=55).contains(&d) && bay != 0 {
                    // Continue the light well through both ceiling courses.
                    put(19, AIR);
                    put(20, AIR);
                    put(ridge, "light_gray_stained_glass");
                    put(ridge + 1, AIR);
                }
            }
        }
    }
}

// Projecting pilasters, window sills, cornice returns and the bronze-toned
// chandeliers are placed after the adjacent air has been carved.
fn trim(w: &mut World, base: i32, turn: usize) {
    let dirs = ["east", "south", "west", "north"];
    for side in [-1, 1] {
        let facing = dirs[if side > 0 {
            (turn + 3) % 4
        } else {
            (turn + 1) % 4
        }];
        let cornice = format!("smooth_quartz_stairs[facing={facing},half=top]");
        let sill = format!("smooth_quartz_stairs[facing={facing}]");
        for d in 31i32..=63 {
            let offset = if d < 36 {
                1
            } else if d < 58 {
                2
            } else {
                3
            };
            let (x, z) = xy(turn, d, offset + side * 20);
            let mut put = |h, m: &str| w.set(x, base + h, z, m);
            let bay = (d - 32).rem_euclid(5);
            put(5, TRIM);
            put(19, WHITE);
            put(20, SLAB);
            put(18, if d % 2 == 0 { &cornice } else { TOP });
            if bay == 0 {
                put(6, BAND);
                for h in 7..=16 {
                    put(h, FLUTE);
                }
                put(17, BAND);
                put(4, &cornice);
            } else if bay == 2 || bay == 3 {
                put(6, &sill);
                put(11, &sill);
                put(16, SLAB);
            }
        }
        for d in [44, 49, 54, 59] {
            let offset = if d < 58 { 2 } else { 3 };
            let bench = format!(
                "dark_oak_stairs[facing={}]",
                dirs[if side > 0 {
                    (turn + 1) % 4
                } else {
                    (turn + 3) % 4
                }]
            );
            for step in -1..=1 {
                let (x, z) = xy(turn, d + step, offset + side * 16);
                for h in [6, 12] {
                    w.set(x, base + h, z, &bench);
                }
            }
        }
        let (x, z) = xy(turn, 64, 3 + side * 3);
        let wing = ["East Wing", "South Wing", "West Wing", "North Wing"][turn];
        w.sign(
            x,
            base + 7,
            z,
            dirs[turn],
            ["Wisconsin", "State Capitol", "", wing],
            "dark_oak",
            "white",
        );
    }
    for d in [42, 52, 61] {
        if matches!(turn, 1 | 2) && d < 61 {
            continue;
        }
        let (x, z) = xy(turn, d, if d < 58 { 2 } else { 3 });
        for h in 15..=18 {
            w.set(x, base + h, z, "dark_oak_fence");
        }
        w.set(x, base + 14, z, GOLD);
        w.set(x, base + 13, z, "lantern[hanging=true]");
        for (i, j) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
            w.set(x + i, base + 14, z + j, "dark_oak_slab[type=top]");
            w.set(x + i, base + 15, z + j, "lantern");
        }
    }
    for side in [-1, 1] {
        let (x, z) = xy(turn, 64, 3 + side * 8);
        for h in 6..=17 {
            w.set(x, base + h, z, FLUTE);
        }
        w.set(x, base + 18, z, BAND);
    }
    // Flags blow east. A small canton and pale stripe read at street scale.
    let (x, z) = xy(turn, 62, 3);
    w.set(x, base + 27, z, BAND);
    for h in 28..=35 {
        w.set(x, base + h, z, "iron_bars");
    }
    w.set(x, base + 36, z, GOLD);
    for i in 1..=5 {
        for h in 32..=34 {
            let color = if turn.is_multiple_of(2) {
                if i <= 2 && h > 32 {
                    "blue_wool"
                } else if h == 33 {
                    "white_wool"
                } else {
                    "red_wool"
                }
            } else if i == 3 && h == 33 {
                "yellow_wool"
            } else {
                "blue_wool"
            };
            w.set(x + i, base + h - i / 5, z, color);
        }
    }
}

fn pavilion(w: &mut World, base: i32, turn: usize) {
    // The circular bays are offset toward the next wing by about a metre.
    for d in 10i32..=36 {
        for s in 12i32..=38 {
            let (x, z) = xy(turn, d, s);
            let radial = (d as f64).hypot(s as f64);
            let radius = ((d - 18) as f64).hypot((s - 20) as f64);
            let across = (d - s + 2).abs();
            let sum = d + s;
            if radial < 22. || radius > 11.5 && (across > 9 || !(52..=66).contains(&sum)) {
                continue;
            }
            let ground = w.ground(x, z) - base;
            let mut put = |h, m: &str| w.set(x, base + h, z, m);
            if radius > 10. && sum >= 51 && across <= 9 {
                let level = (65 - sum).clamp(0, 10);
                for h in ground.min(-1)..=8 {
                    put(
                        h,
                        if h > level / 2 {
                            AIR
                        } else if h == level / 2 {
                            TILE
                        } else {
                            TRIM
                        },
                    );
                }
                if level % 2 == 1 {
                    put(level / 2 + 1, SLAB);
                }
                if across >= 8 {
                    put(level / 2 + 1, TRIM);
                    put(
                        level / 2 + 2,
                        if sum == 57 || sum == 64 { LIGHT } else { SLAB },
                    );
                }
                continue;
            }
            if radius > 10. {
                if d > 18 && s > 20 && sum > 47 {
                    put(19, TOP);
                    put(20, WHITE);
                    put(21, SLAB);
                }
                continue;
            }
            let outside = d >= 16 && s >= 18 && sum >= 41;
            for h in ground.min(-1)..=24 {
                let mat = match h {
                    -10..=4 => TRIM,
                    5 => {
                        if across == 5 {
                            RED
                        } else {
                            TILE
                        }
                    }
                    6..=10 if sum >= 45 && across <= 2 => AIR,
                    6..=10 if sum >= 49 && across <= 4 => WOOD,
                    11 if sum >= 50 && across <= 3 => LIGHT,
                    11 | 17 => TILE,
                    19 if outside && radius > 8.4 => TRIM,
                    20 => TRIM,
                    21 if radius > 9.0 => SLAB,
                    21 => WHITE,
                    22 if radius <= 8.0 => STONE,
                    23 if radius <= 7.0 => "stone_slab",
                    22..=24 => AIR,
                    _ if outside && radius > 8.4 => {
                        if matches!(across, 5 | 6 | 11 | 12) {
                            if h % 6 == 0 { BAND } else { FLUTE }
                        } else if matches!(h,7..=9 | 12..=15 | 18) {
                            GLASS
                        } else {
                            WHITE
                        }
                    }
                    10 | 16 if radius <= 6. && across <= 1 => LIGHT,
                    _ => AIR,
                };
                put(h, mat);
            }
        }
    }
}

// Place both flights after all four pavilions, which overlap the first
// steps. The upper flight starts beyond the one-block shift in the wing.
fn stairs(w: &mut World, base: i32, turn: usize) {
    let outward = ["east", "south", "west", "north"][turn];
    let rise = format!("polished_diorite_stairs[facing={outward}]");
    for (start, offset, lo) in [(26, 1, 5), (36, 2, 11)] {
        // Guard the drop above the foot of each flight.
        for side in [-1, 1] {
            for b in 8..=12 {
                let (x, z) = xy(turn, start - 1, offset + side * b);
                w.set(x, base + lo + 7, z, RAIL);
            }
        }
        for d in start..start + 6 {
            for side in [-1, 1] {
                for b in 8..=13 {
                    let (x, z) = xy(turn, d, offset + side * b);
                    let mut put = |h, m: &str| w.set(x, base + h, z, m);
                    if b == 13 {
                        put(lo + 7, RAIL);
                        continue;
                    }
                    let h = lo + 1 + d - start;
                    for y in lo + 1..=lo + 8 {
                        put(
                            y,
                            if y < h {
                                TRIM
                            } else if y == h {
                                &rise
                            } else {
                                AIR
                            },
                        );
                    }
                    if b == 8 || b == 12 {
                        put(h, RED);
                        put(h + 1, RAIL);
                    }
                }
            }
        }
    }
}

// Second-floor chambers below the existing skylights. The galleries on
// both sides overlook the desks and connect across the rear entrance.
fn chamber(w: &mut World, base: i32, turn: usize) {
    let senate = turn == 1;
    let chair = format!(
        "dark_oak_stairs[facing={}]",
        if senate { "north" } else { "east" }
    );
    for d in 42..=57 {
        for u in -7i32..=7 {
            let (x, z) = xy(turn, d, u + 2);
            if d == 42 && u.abs() < 7 {
                let (rx, rz) = xy(turn, 41, u + 2);
                // The railing sits on the projecting gallery lip.
                for (h, m) in [(17, TILE), (18, RAIL)] {
                    w.set(rx, base + h, rz, m);
                }
            }
            let mut put = |h, m: &str| w.set(x, base + h, z, m);
            let b = u.abs();
            let gallery = b == 7 || d <= 43 || d == 57;
            if d == 42 {
                // Clear the low ceiling and guard the edge facing the rotunda.
                put(19, AIR);
            }
            put(10, if d % 4 == 0 && b == 3 { LIGHT } else { TOP });
            put(
                11,
                if b == 7 {
                    RED
                } else if b <= 1 {
                    "red_wool"
                } else {
                    WOOD
                },
            );
            for h in 12..=18 {
                let m = match h {
                    18 if d == 42 => AIR,
                    18 if b == 7 || d == 43 || d == 57 => RAIL,
                    18 if b == 6 && d % 3 == 0 => LIGHT,
                    18 if b == 6 || d % 5 == 2 => TOP,
                    18 => AIR,
                    17 if gallery => TILE,
                    17 if b == 6 => BAND,
                    17 => AIR,
                    // Paneled entrance with an open central aisle.
                    12..=14 if d == 42 && b <= 1 => AIR,
                    15 if d == 42 && b == 0 => LIGHT,
                    _ if d == 42 => WOOD,
                    // Framed mural over the rostrum, split into three
                    // panels by marble columns in the Senate.
                    _ if d == 57 => match h {
                        12..=13 => WOOD,
                        16 if b % 3 == 0 => LIGHT,
                        16 => GOLD,
                        _ if b >= 6 || senate && b == 2 => FLUTE,
                        _ if (u + h) % 4 == 0 => "yellow_terracotta",
                        15 => "cyan_glazed_terracotta",
                        _ => "brown_terracotta",
                    },
                    16 if b == 7 => {
                        if d % 4 == 0 {
                            LIGHT
                        } else {
                            BAND
                        }
                    }
                    _ if b == 7 && d % 4 == 0 => RED,
                    12 if b == 7 && d != 43 && d != 54 => WOOD,
                    12 if d >= 55 && b <= 4 => WOOD,
                    13 if d == 55 && b <= 3 => {
                        if b == 0 {
                            BAND
                        } else {
                            WOOD
                        }
                    }
                    12 if (2..=5).contains(&b) && d < 54 => {
                        let row = d - 45 + i32::from(senate && b >= 4);
                        match row % if senate { 4 } else { 3 } {
                            0 => &chair,
                            1 => "dark_oak_slab[type=top]",
                            _ => AIR,
                        }
                    }
                    _ => AIR,
                };
                put(h, m);
            }
        }
    }
}

// The northwest walk rises through two small lawns on the way to the
// portico. Frame the view from the crossing without narrowing the walk.
pub(crate) fn approach(w: &mut World) {
    for (x, z) in [(685, -259), (699, -272), (692, -251), (709, -262)] {
        let g = w.ground(x, z);
        if w.get(x, g, z) != "grass_block" || !(1..=6).all(|h| w.get(x, g + h, z) == AIR) {
            continue;
        }
        // Cast-iron standards with a stepped foot and milk-glass globe.
        w.set(x, g + 1, z, "polished_blackstone_wall[up=true]");
        for h in 2..=4 {
            w.set(x, g + h, z, "nether_brick_fence");
        }
        w.set(x, g + 5, z, "light[level=15]");
        let mut post = w.model(x, g + 1, z, 0., 1.65);
        for (height, size) in [
            (0.12, 0.78),
            (0.96, 0.59),
            (3.8, 0.43),
            (4.03, 0.65),
            (4.78, 0.53),
        ] {
            post.put(DARK, [0., height, 0.], [size, 0.13, size]);
        }
        post.put("ochre_froglight", [0., 4.42, 0.], [0.63, 0.67, 0.63]);
        post.put("waxed_exposed_copper", [0., 4.92, 0.], [0.16, 0.23, 0.16]);
        // Low red and white flower borders with taller foliage behind.
        for dx in -3..=3 {
            for dz in -3..=3 {
                let (a, b) = (x + dx, z + dz);
                let r = dx * dx + dz * dz;
                let y = w.ground(a, b);
                if r > 10
                    || w.get(a, y, b) != "grass_block"
                    || !matches!(w.get(a, y + 1, b), AIR | "short_grass")
                {
                    continue;
                }
                let plant = match r {
                    1..=2 => "azalea_leaves[persistent=true]",
                    4..=5 => "red_tulip",
                    8 => "flowering_azalea",
                    _ => "white_tulip",
                };
                w.set(a, y + 1, b, plant);
            }
        }
    }

    // Flush brass-edged markers in the paving on either side of the
    // dark central band. The inset lenses illuminate the half steps.
    for (x, z) in [
        (691, -272),
        (686, -266),
        (697, -266),
        (691, -260),
        (703, -260),
        (697, -254),
    ] {
        let g = w.ground(x, z);
        if w.get(x, g, z) == "light_gray_concrete" && w.get(x, g + 1, z) == AIR {
            w.set(x, g, z, "sea_lantern");
            let mut rim = w.model(x, g + 1, z, 0., 1.);
            for sign in [-1., 1.] {
                rim.put(
                    "light_gray_concrete",
                    [0.32 * sign, 0., 0.],
                    [0.36, 0.022, 1.],
                );
                rim.put(
                    "light_gray_concrete",
                    [0., 0., 0.32 * sign],
                    [0.28, 0.022, 0.36],
                );
                rim.put(
                    "waxed_exposed_copper",
                    [0.16 * sign, 0.012, 0.],
                    [0.04, 0.012, 0.36],
                );
                rim.put(
                    "waxed_exposed_copper",
                    [0., 0.012, 0.16 * sign],
                    [0.28, 0.012, 0.04],
                );
            }
        }
    }
}

/// Wisconsin Avenue approach, on the walk between the two wings.
pub(crate) fn arrival(w: &World) -> [i32; 3] {
    let [x, y, z] = [689, 79, -274];
    assert_eq!(w.get(x, y - 1, z), "light_gray_concrete");
    assert!(
        (y..192).all(|h| w.get(x, h, z) == AIR),
        "Obstructed Capitol spawn"
    );
    [x, y, z]
}

// Light the outer faces, keeping recesses between the pilasters in shadow.
// These are vanilla light blocks, clear of the stone and the observation deck.
fn floodlights(w: &mut World, base: i32) {
    let mut wash = |(x, z), h, block| {
        if w.get(x, base + h, z) == AIR {
            w.set(x, base + h, z, block);
        }
    };
    // Follow the sixteen ribs up the elliptical roof. Tighten the spacing
    // vertically near the crown, where each course steps further inward.
    for (h, radius, count) in [
        (38, 20., 24),
        (44, 20., 24),
        (54, 18., 16),
        (60, 17., 16),
        (66, 14., 16),
        (70, 11., 16),
        (73, 7., 8),
        (77, 5., 8),
        (82, 3., 4),
        (86, 1., 4),
    ] {
        for i in 0..count {
            let angle = std::f64::consts::TAU * i as f64 / count as f64;
            let (sin, cos) = angle.sin_cos();
            let pos = (
                754 + (radius * cos).round() as i32,
                -196 + (radius * sin).round() as i32,
            );
            wash(pos, h, "light[level=15]");
        }
    }
    for turn in 0..4 {
        for side in [-1, 1] {
            for d in (32..=62).step_by(5) {
                let offset = if d < 36 {
                    1
                } else if d < 58 {
                    2
                } else {
                    3
                };
                let foot = xy(turn, d, offset + side * 21);
                wash(foot, 7, "light[level=14]");
                wash(foot, 16, "light[level=13]");
            }
            for b in [2, 6, 10] {
                wash(xy(turn, 68, 3 + side * b), 8, "light[level=15]");
                wash(xy(turn, 69, 3 + side * b), 20, "light[level=14]");
            }
        }
    }
}

pub fn detail(w: &mut World) {
    let base = w.ground(754, -196);
    rotunda(w, base);
    for turn in 0..4 {
        wing(w, base, turn);
    }
    for turn in 0..4 {
        trim(w, base, turn);
        pavilion(w, base, turn);
    }
    for turn in 0..4 {
        stairs(w, base, turn);
        if matches!(turn, 1 | 2) {
            chamber(w, base, turn);
        }
    }
    floodlights(w, base);
}
