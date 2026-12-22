//! Morgridge Hall, 1205 University Ave. Local metres east and south from
//! the Orchard/University corner. The 2023 UW inventory outline predates
//! completion. Use the local OSM envelope and step the occupied floors
//! inside it following Thornton Tomasetti's section and UW's solar aerial.
use crate::{World, buildings::raster};
use std::collections::BTreeSet;

type Plan = BTreeSet<(i32, i32)>;
const LEVEL: [i32; 8] = [67, 74, 81, 85, 89, 93, 97, 102];
const STONE: &str = "smooth_sandstone";
const FRAME: &str = "light_gray_concrete";
const GLASS: &str = "light_blue_stained_glass";
const LAMP: &str = "ochre_froglight";
const DIR: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn envelope() -> Plan {
    // Same scan conversion as the generic shell, including its south toe.
    let ring = vec![
        [-1124.95805, -83.50966],
        [-1061.83809, -81.62002],
        [-1057.49135, -77.20496],
        [-1046.46869, -77.13315],
        [-1036.19980, -61.29999],
        [-1060.69008, -45.53069],
        [-1083.31348, -29.79680],
        [-1084.46896, 11.02802],
        [-1128.07862, 9.57611],
        [-1126.68201, -31.97537],
        [-1124.95805, -83.50966],
    ];
    let mut plan = Plan::new();
    let mut cuts = Vec::new();
    for z in -83..=11 {
        raster(std::slice::from_ref(&ring), z, &mut cuts);
        for p in cuts.chunks_exact(2) {
            for x in p[0]..p[1] {
                plan.insert((x + 1126, z + 83));
            }
        }
    }
    plan
}

fn occupied(f: usize, u: i32, v: i32) -> bool {
    match f {
        // Recessed glass under the two-storey wings and corner pilotis.
        0 => u >= 4 && (5..=85).contains(&v) && u <= 72 && u + v >= 21 && (v <= 51 || u <= 36),
        1 => u + v >= 19 && u <= 77,
        2..=5 => {
            u + v >= 19 && u <= 7 + v * 3 && v <= 81 && (v <= 48 || u <= 34) && 5 * u + 2 * v >= 105
        }
        // The prairie terrace faces south. Leave the east seminar wing.
        6 => occupied(5, u, v) && v <= 55 && (10..=69).contains(&u),
        _ => false,
    }
}

fn edge(p: &Plan, u: i32, v: i32) -> bool {
    DIR.iter().any(|&(a, b)| !p.contains(&(u + a, v + b)))
}

fn well(u: i32, v: i32) -> bool {
    (16..=37).contains(&u)
        && (20..=43).contains(&v)
        && (2 * u - 53).abs() + (2 * v - 63).abs() <= 36
}

fn put(w: &mut World, u: i32, y: i32, v: i32, b: &str) {
    if !w.signs.contains_key(&(u - 1126, y, v - 83)) {
        w.set(u - 1126, y, v - 83, b);
    }
}

// Alternating strips of buff precast and blue vision glass with gray
// insulated spandrels. Carry the bays around the oblique Charter front.
fn facade(f: usize, u: i32, v: i32, h: i32) -> &'static str {
    let along = if u > 42 && v > 8 && 2 * u + 3 * v > 222 {
        (5 * u - 3 * v) / 5
    } else if u <= 5 || (v > 51 && v < 80 && u >= 33) || (u < 21 && v > 10 && v < 50) {
        v
    } else {
        u
    };
    // UW's completed building photos (cai.wisc.edu/morgridge-hall/):
    // a continuous shopfront below the first projecting row of fins.
    if f == 0 {
        return if along.rem_euclid(8) == 0 {
            "polished_deepslate"
        } else if h == 4 {
            "gray_stained_glass"
        } else {
            "glass"
        };
    }
    // Full-height blue reveals at the folds in the upper wings.
    if f >= 2
        && ((u <= 10 && (33..39).contains(&v))
            || (u >= 34 && (44..50).contains(&v))
            || (v < 16 && (37..42).contains(&u)))
    {
        return if h == 0 { "gray_stained_glass" } else { GLASS };
    }
    // Run limestone through the slab edge. Only the recessed window bays
    // show a spandrel, with a taller panel above the double-height lobby.
    if along.rem_euclid(4) < 2 {
        STONE
    } else if h == 0 || (f == 1 && matches!(h, 1 | 5 | 6)) {
        FRAME
    } else if h == 1 {
        "gray_stained_glass"
    } else {
        GLASS
    }
}

fn roof(w: &mut World, u: i32, v: i32, y: i32, rim: bool) {
    let terrace = y == 81 || y == 97;
    let garden = terrace
        && !rim
        && (v > 55 || u > 50 || v < 10)
        && (u + 2 * v).rem_euclid(17) < 6
        && u % 11 != 0
        && v % 9 != 0;
    put(
        w,
        u,
        y,
        v,
        if garden { "moss_block" } else { "smooth_stone" },
    );
    if rim {
        put(
            w,
            u,
            y + 1,
            v,
            if terrace {
                "glass"
            } else {
                "smooth_stone_slab"
            },
        );
    } else if garden {
        match (u * 7 + v * 11).rem_euclid(13) {
            0 => put(w, u, y + 1, v, "dandelion"),
            1..=4 => put(w, u, y + 1, v, "short_grass"),
            5 => put(w, u, y + 1, v, "azalea"),
            _ => (),
        }
    } else if y == 102 && v >= 20 && u >= 16 && v <= 43 && u <= 37 {
        // Triangulated skylight, raised towards the ridge.
        let rise = (u - 16).min(37 - u).min(v - 20).min(43 - v) / 4;
        for k in 0..=rise {
            put(
                w,
                u,
                y + k,
                v,
                if k < rise {
                    "air"
                } else if (u + v) % 6 == 0 || (u - v) % 6 == 0 {
                    "white_stained_glass"
                } else {
                    GLASS
                },
            );
        }
    } else if ((y == 102 && ((v < 18 && u >= 24) || (u >= 42 && v <= 34) || (v >= 46 && u >= 14)))
        || (y == 97 && (v >= 60 && u <= 12 || u >= 72)))
        && v % 4 != 0
        && u % 12 != 0
    {
        put(w, u, y + 1, v, "daylight_detector");
    }
}

fn lobby(w: &mut World) {
    // Ground Truth's timber ceiling, espresso counter, tables and banquettes.
    for u in 8..=20 {
        for v in 50..=70 {
            put(
                w,
                u,
                73,
                v,
                if u % 4 == 0 && v % 5 == 0 {
                    LAMP
                } else if u % 2 == 0 {
                    "stripped_oak_wood"
                } else {
                    "oak_slab[type=top]"
                },
            );
        }
    }
    for v in 52..=66 {
        put(w, 18, 68, v, "stripped_spruce_wood");
        put(
            w,
            18,
            69,
            v,
            if v % 5 == 0 {
                "smoker[facing=west]"
            } else {
                "smooth_quartz_slab"
            },
        );
        for y in 68..=70 {
            put(
                w,
                21,
                y,
                v,
                if y == 69 { "bookshelf" } else { "oak_planks" },
            );
        }
    }
    for (u, v) in [
        (10, 53),
        (10, 59),
        (10, 65),
        (14, 56),
        (14, 62),
        (26, 26),
        (28, 32),
        (26, 38),
    ] {
        if u >= 25 {
            // Small round tables between the flights, clear of both landings.
            put(w, u, 68, v, "stripped_oak_log");
            put(w, u, 69, v, "white_carpet");
            for (du, dv, seat) in [
                (-1, 0, "oak_stairs[facing=west]"),
                (1, 0, "oak_stairs[facing=east]"),
                (0, -1, "oak_stairs[facing=north]"),
                (0, 1, "oak_stairs[facing=south]"),
            ] {
                put(w, u + du, 68, v + dv, seat);
            }
            continue;
        }
        put(w, u, 68, v, "oak_fence");
        put(w, u, 69, v, "white_carpet");
        put(w, u, 68, v - 1, "cherry_stairs[facing=north]");
        put(w, u, 68, v + 1, "cherry_stairs[facing=south]");
    }
    // Warm oak edge and a pair of inset lights above the café counter.
    for v in 52..=66 {
        put(
            w,
            18,
            73,
            v,
            if matches!(v, 55 | 63) {
                LAMP
            } else {
                "stripped_oak_wood"
            },
        );
    }
    w.sign(
        -1106,
        70,
        -24,
        "west",
        ["", "Ground Truth", "Coffee", ""],
        "oak",
        "black",
    );
    // Wide, alternating flights around the open center. Each starts and
    // ends on the gallery itself; bridge the remaining span at the top.
    for f in 0..6 {
        let (lo, hi) = (LEVEL[f], LEVEL[f + 1]);
        let (a, d) = if f % 2 == 0 { (19, 1) } else { (44, -1) };
        let stair = if d == 1 {
            "smooth_quartz_stairs[facing=south]"
        } else {
            "smooth_quartz_stairs[facing=north]"
        };
        let left = if d == 1 { 20 } else { 30 };
        for i in 1..=24 {
            let v = a + d * i;
            let y = hi.min(lo + i);
            for u in left..=left + 4 {
                if !well(u, v) {
                    continue;
                }
                put(w, u, y, v, if y == hi { "smooth_quartz" } else { stair });
                if u == left || u == left + 4 {
                    put(w, u, y + 1, v, "bamboo_mosaic");
                }
            }
        }
        for u in left + 1..=left + 3 {
            put(w, u, lo + 1, a, "air");
            put(w, u, hi + 1, a + 25 * d, "air");
        }
    }
}

pub fn detail(w: &mut World) {
    let site = envelope();
    let floors: [Plan; 8] = std::array::from_fn(|f| {
        site.iter()
            .copied()
            .filter(|&(u, v)| occupied(f, u, v))
            .collect()
    });
    for &(u, v) in &site {
        let (x, z) = (u - 1126, v - 83);
        let ground = w.ground(x, z);
        let inside = floors[0].contains(&(u, v));
        // Retain sign columns, including the block supporting each sign.
        if (ground..=110).any(|y| w.signs.contains_key(&(x, y, z))) {
            continue;
        }
        let base = if inside { ground.min(67) } else { ground };
        for y in base + 1..=115 {
            if y > ground + 3
                || inside
                || !matches!(w.get(x, y, z), "iron_bars" | "chain" | "stone_button")
            {
                put(w, u, y, v, "air");
            }
        }
        if inside {
            for y in base..=67 {
                put(
                    w,
                    u,
                    y,
                    v,
                    if (u + v) % 12 == 0 {
                        "polished_diorite"
                    } else {
                        "smooth_stone"
                    },
                );
            }
        }
        for f in 0..7 {
            let p = &floors[f];
            if !p.contains(&(u, v)) {
                continue;
            }
            let (lo, hi) = (LEVEL[f], LEVEL[f + 1]);
            let rim = edge(p, u, v);
            if f > 0 && !well(u, v) {
                put(
                    w,
                    u,
                    lo,
                    v,
                    if rim {
                        facade(f, u, v, 0)
                    } else if f == 1 && !inside {
                        "stripped_oak_wood"
                    } else {
                        "smooth_quartz"
                    },
                );
                if DIR.iter().any(|&(a, b)| well(u + a, v + b)) {
                    put(w, u, lo + 1, v, "bamboo_mosaic");
                }
            }
            let door = (f == 0
                && ((v == 5 && (26..=31).contains(&u))
                    || (u == 4 && (28..=33).contains(&v))
                    || (v == 85 && (17..=20).contains(&u))))
                || (f == 2 && v == 81 && (16..=19).contains(&u))
                || (f == 6 && v == 55 && (19..=22).contains(&u));
            for y in lo + 1..hi {
                if rim {
                    let b = if door && y - lo <= 3 {
                        if y - lo == 3 || u == 28 && v == 5 || v == 30 && u == 4 {
                            "polished_deepslate"
                        } else {
                            "air"
                        }
                    } else {
                        facade(f, u, v, y - lo)
                    };
                    put(w, u, y, v, b);
                } else if !well(u, v) && u % 10 == 3 && v % 10 == 6 {
                    put(w, u, y, v, "quartz_pillar");
                } else if !well(u, v) && y == hi - 1 && u % 8 == 0 && v % 8 == 0 {
                    put(w, u, y, v, LAMP);
                }
            }
            if !floors[f + 1].contains(&(u, v)) {
                roof(w, u, v, hi, rim);
            }
        }
    }
    // Dark entrance brows with recessed downlights in the timber soffit.
    for i in 0..10 {
        for depth in 1..=3 {
            let b = if depth == 3 || i == 0 || i == 9 {
                "polished_deepslate_slab[type=top]"
            } else if depth == 1 && (i == 2 || i == 7) {
                LAMP
            } else {
                "oak_slab[type=top]"
            };
            for (u, v) in [
                (24 + i, 5 - depth),
                (4 - depth, 26 + i),
                (14 + i, 85 + depth),
            ] {
                if site.contains(&(u, v)) {
                    put(w, u, 71, v, b);
                }
            }
        }
    }
    // Small white lettering on the dark lintel above Orchard Street.
    w.sign(
        -1123,
        70,
        -53,
        "west",
        ["", "MORGRIDGE", "HALL", ""],
        "dark_oak",
        "white",
    );
    // Exposed supports at the ends of both cantilevers.
    for (u, v) in [(8, 89), (33, 89), (75, 17), (20, 3), (55, 4)] {
        for y in w.ground(u - 1126, v - 83) + 1..74 {
            put(w, u, y, v, "quartz_pillar");
        }
    }
    // Louvered mechanical screen and the six high exhaust stacks.
    for u in 17..=38 {
        for v in 9..=16 {
            if !floors[6].contains(&(u, v)) {
                continue;
            }
            for y in 103..=107 {
                put(
                    w,
                    u,
                    y,
                    v,
                    if y == 107 {
                        "smooth_stone"
                    } else if v == 9 || v == 16 || u == 17 || u == 38 {
                        "polished_basalt[axis=x]"
                    } else {
                        "air"
                    },
                );
            }
        }
    }
    for u in (21..=36).step_by(3) {
        for y in 108..=110 {
            put(
                w,
                u,
                y,
                12,
                if y == 110 {
                    "iron_trapdoor"
                } else {
                    "iron_block"
                },
            );
        }
    }
    lobby(w);
}
