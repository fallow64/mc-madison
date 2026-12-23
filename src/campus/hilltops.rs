//! Observatory Hill. Coordinates use the same metre grid as the lidar.
//! The small rotations of the masonry are snapped to keep the windows regular.
use crate::World;

const BUFF: &str = "smooth_sandstone";
const TRIM: &str = "cut_sandstone";
const GLASS: &str = "gray_stained_glass";
const SILL: &str = "polished_andesite";
const LIGHT: &str = "sea_lantern";
const AIR: &str = "air";
const RAIL: &str = "iron_bars[north=true,south=true,east=true,west=true]";
const DIR: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

pub fn detail(w: &mut World) {
    carillon(w);
    washburn(w);
    van_hise(w);
}

// Include the old generator's stepped edges and projecting cornices. Preserve
// the paving on the margin, even where it climbs above the entrance level.
fn prepare(
    w: &mut World,
    xs: std::ops::RangeInclusive<i32>,
    zs: std::ops::RangeInclusive<i32>,
    base: i32,
    footprint: impl Fn(i32, i32) -> bool,
) {
    for x in xs {
        for z in zs.clone() {
            let g = w.ground(x, z);
            if footprint(x, z) {
                for y in g.min(base)..=base {
                    w.set(x, y, z, SILL);
                }
                for y in base + 1..192 {
                    w.set(x, y, z, AIR);
                }
            } else if (-2..=2).any(|a| (-2..=2).any(|b| footprint(x + a, z + b))) {
                for y in g + 1..192 {
                    w.set(x, y, z, AIR);
                }
            }
        }
    }
}

fn entry(w: &mut World, x: i32, y: i32, z: i32, name: &str) {
    for h in 1..=3 {
        w.set(x, y + h, z, if h == 3 { GLASS } else { AIR });
    }
    w.set(x, y, z, SILL);
    w.sign(
        x + 1,
        y + 2,
        z + 1,
        "south",
        ["", "UW–Madison", name, ""],
        "dark_oak",
        "white",
    );
}

fn carillon(w: &mut World) {
    let (cx, cz) = (-942, -403);
    let base = w.ground(cx, cz + 4);
    prepare(w, -947..=-936, -408..=-397, base, |x, z| {
        (x - cx).abs() <= 3 && (z - cz).abs() <= 3
    });
    for a in -4i32..=4 {
        for b in -4i32..=4 {
            let (x, z) = (cx + a, cz + b);
            let r = a.abs().max(b.abs());
            let t = a.abs().min(b.abs());
            for h in 1..=26 {
                let mat = match (r, h) {
                    (4, 15 | 23) if t <= 3 => "smooth_sandstone_slab[type=top]",
                    (3, 26) if t == 3 => "sandstone_wall[up=true]",
                    (3, 24..=25) if t < 2 => RAIL,
                    (3, 16) if t < 2 => RAIL,
                    (3, 17..=21) if t == 1 => AIR,
                    (3, 17..=21) if t == 0 => "sandstone_wall[up=true]",
                    (3, 11..=12) if t == 0 && b.abs() == 3 => GLASS,
                    (3, 11) if t == 0 => "black_stained_glass",
                    (3, 5..=6) if t == 0 => GLASS,
                    (3, 1 | 14 | 15 | 22 | 23 | 25) => TRIM,
                    (3, _) => BUFF,
                    (_, 5 | 10 | 15 | 23) if r < 3 => {
                        if t == 2 {
                            LIGHT
                        } else {
                            "spruce_planks"
                        }
                    }
                    _ => continue,
                };
                w.set(x, base + h, z, mat);
            }
        }
    }
    // Suspended bells on staggered oak frames, with a playable console below.
    for (b, h) in [(-2, 21), (0, 19), (2, 22)] {
        for a in -2..=2 {
            w.set(cx + a, base + h, cz + b, "dark_oak_log[axis=x]");
            if a % 2 == 0 {
                w.set(
                    cx + a,
                    base + h - 1,
                    cz + b,
                    "bell[attachment=ceiling,facing=south]",
                );
            }
        }
    }
    for a in -1..=1 {
        w.set(cx + a, base + 11, cz - 1, "note_block");
    }
    for h in 1..=15 {
        w.set(cx - 2, base + h, cz - 1, "ladder[facing=east]");
    }
    entry(w, cx, base, cz + 3, "Carillon");
}

fn washburn(w: &mut World) {
    let (cx, cz) = (-1266, -420);
    let base = w.ground(cx, -410);
    let plan = |x: i32, z: i32| {
        let r = (x - cx).pow(2) + (z - cz).pow(2);
        r <= 32
            || ((-1280..=-1254).contains(&x) && (-420..=-412).contains(&z))
            || ((-1253..=-1248).contains(&x) && (-419..=-415).contains(&z))
            || ((-1248..=-1238).contains(&x) && (-429..=-414).contains(&z))
            || (x + 1243).pow(2) + (z + 414).pow(2) <= 6
    };
    prepare(w, -1282..=-1236, -431..=-409, base, plan);
    for x in -1281..=-1237 {
        for z in -430..=-410 {
            if !plan(x, z) {
                continue;
            }
            let edge = DIR.iter().any(|&(a, b)| !plan(x + a, z + b));
            let r = (x - cx).pow(2) + (z - cz).pow(2);
            let window = if !plan(x, z - 1) || !plan(x, z + 1) {
                x.rem_euclid(3) == 0
            } else {
                z.rem_euclid(3) == 0
            };
            w.set(x, base, z, "birch_planks");
            for h in 1..=7 {
                let mat = match h {
                    7 if r <= 32 => continue,
                    7 if edge => "smooth_stone_slab",
                    7 => "light_gray_concrete",
                    6 if r <= 32 => continue,
                    6 if edge => TRIM,
                    6 if x % 5 == 0 && z % 4 == 0 => LIGHT,
                    6 => "spruce_planks",
                    _ if !edge => continue,
                    1 => SILL,
                    2..=4 if window && r > 32 => GLASS,
                    5 => TRIM,
                    _ => BUFF,
                };
                w.set(x, base + h, z, mat);
            }
        }
    }
    // Rotating drum, projecting catwalk and ribbed patinated dome.
    for a in -6i32..=6 {
        for b in -6i32..=6 {
            let (x, z) = (cx + a, cz + b);
            let r = a * a + b * b;
            if (26..=42).contains(&r) {
                w.set(x, base + 5, z, "polished_blackstone_slab[type=top]");
                if r > 31 {
                    w.set(x, base + 6, z, RAIL);
                }
            }
            if (21..=32).contains(&r) {
                for h in 6..=8 {
                    w.set(
                        x,
                        base + h,
                        z,
                        if h == 8 {
                            SILL
                        } else if a == 0 || b == 0 {
                            GLASS
                        } else {
                            TRIM
                        },
                    );
                }
            }
            if r > 32 {
                continue;
            }
            let top = 8 + ((32 - r) as f64).sqrt().round() as i32;
            let inner = 8
                + ((32 - (a.abs() + 1).pow(2) - b * b)
                    .min(32 - (b.abs() + 1).pow(2) - a * a)
                    .max(0) as f64)
                    .sqrt()
                    .round() as i32;
            for h in inner.max(8)..=top {
                let mat = if a == 0 && b <= 0 {
                    "black_stained_glass"
                } else if a.abs() == 1 && b <= 0 || b == 0 || a.abs() == b.abs() {
                    "deepslate_tiles"
                } else if (a + 2 * b) % 3 == 0 {
                    "weathered_cut_copper"
                } else {
                    "cyan_terracotta"
                };
                w.set(x, base + h, z, mat);
            }
        }
    }
    for h in 1..=4 {
        w.set(cx, base + h, cz, "polished_blackstone");
    }
    for i in -3..=3 {
        let y = base + 5 - i;
        w.set(
            cx,
            y,
            cz + i,
            if i == -3 {
                "sea_lantern"
            } else {
                "gray_concrete"
            },
        );
        if i < 3 {
            w.set(cx, y, cz + i + 1, "cut_copper");
        }
    }
    for x in [-1278, -1257, -1246, -1240] {
        for z in -418..=-416 {
            w.set(x, base + 1, z, "bookshelf");
        }
    }
    entry(w, cx, base, -412, "Washburn");
}

fn van_hise(w: &mut World) {
    const PANEL: &str = "white_terracotta";
    const PIER: &str = "smooth_stone";
    // Linden Drive datum 74, hill entrance 86, west wing 93, main roof 148.
    let tower = |x: i32, z: i32| {
        let (a, b) = ((x + 1077).abs(), (z + 359).abs());
        (a <= 9 && b <= 19) || (a <= 6 && b <= 21)
    };
    let wing = |x: i32, z: i32| (-1133..=-1085).contains(&x) && (-366..=-344).contains(&z);
    let podium = |x: i32, z: i32| {
        (-1092..=-1054).contains(&x) && (-342..=-316).contains(&z)
            || (-1068..=-1054).contains(&x) && (-359..=-342).contains(&z)
            || (-1092..=-1084).contains(&x) && (-345..=-333).contains(&z)
            || (-1091..=-1082).contains(&x) && (-316..=-315).contains(&z)
    };
    let plan = |x, z| tower(x, z) || wing(x, z) || podium(x, z);
    prepare(w, -1135..=-1052, -382..=-313, 74, plan);
    for x in -1133..=-1054 {
        for z in -380..=-315 {
            if !plan(x, z) {
                continue;
            }
            let (a, b) = ((x + 1077).abs(), (z + 359).abs());
            let high = tower(x, z);
            let west = wing(x, z);
            let roof = if high {
                146
            } else if west {
                94
            } else {
                86
            };
            let bottom = if west {
                82
            } else if high && z < -366 {
                86
            } else {
                74
            };
            let edge = DIR.iter().any(|&(dx, dz)| !plan(x + dx, z + dz));
            let exposed = DIR.iter().any(|&(dx, dz)| !tower(x + dx, z + dz));
            for y in 74..=roof {
                let level = (y - 74) % 4;
                let mat = if y < bottom {
                    SILL
                } else if y == roof {
                    if high {
                        "smooth_stone"
                    } else if west {
                        "gray_concrete"
                    } else {
                        "white_terracotta"
                    }
                } else if high && y >= 90 && exposed {
                    // Twelve bays along each long face, four paired lights
                    // across the projecting ends. Solid buff corner piers.
                    let window = if b == 21 {
                        a <= 5 && a != 0 && a != 3
                    } else {
                        a == 9 && b <= 17 && b % 3 != 0
                    };
                    if !window {
                        if a == 6 || b == 19 { PIER } else { PANEL }
                    } else if level == 0 {
                        SILL
                    } else if level == 3 {
                        "gray_terracotta"
                    } else {
                        GLASS
                    }
                } else if edge || high && y >= 86 && exposed && !west {
                    let bay = if !plan(x - 1, z) || !plan(x + 1, z) {
                        z
                    } else {
                        x
                    };
                    if !high && y >= roof - 2 {
                        "smooth_stone"
                    } else if high && (a == 6 || b == 19) || !high && bay.rem_euclid(5) < 3 {
                        PANEL
                    } else if level == 0 {
                        SILL
                    } else {
                        GLASS
                    }
                } else if level == 0 {
                    if x % 6 == 0 && z % 6 == 0 && y > bottom {
                        LIGHT
                    } else {
                        "smooth_stone"
                    }
                } else if level == 1 && high && a == 5 && b % 6 == 2 {
                    "bookshelf"
                } else {
                    continue;
                };
                w.set(x, y, z, mat);
            }
            if high {
                w.set(
                    x,
                    147,
                    z,
                    if exposed {
                        "black_stained_glass"
                    } else {
                        "gray_concrete"
                    },
                );
                w.set(x, 148, z, "smooth_stone");
                if exposed {
                    w.set(x, 149, z, "smooth_stone_slab");
                }
                if a <= 5 && b <= 8 {
                    w.set(
                        x,
                        149,
                        z,
                        if a == 5 || b == 8 {
                            SILL
                        } else {
                            "gray_concrete"
                        },
                    );
                    if a <= 3 && (2..=5).contains(&b) {
                        w.set(
                            x,
                            150,
                            z,
                            if a == 3 || b == 2 || b == 5 {
                                "iron_block"
                            } else {
                                "polished_blackstone"
                            },
                        );
                        if a < 3 && b != 2 && b != 5 {
                            w.set(x, 151, z, "iron_trapdoor");
                        }
                    }
                }
            }
        }
    }
    // Vertical concrete fins give the long curtain walls real shadow lines.
    for side in [-1, 1] {
        for bay in -6..=6 {
            for y in (if side == -1 && (-2..=5).contains(&bay) {
                95
            } else {
                90
            })..=145
            {
                w.set(-1077 + 10 * side, y, -359 + 3 * bay, PIER);
            }
        }
        for d in -19i32..=19 {
            w.set(-1077 + 10 * side, 148, -359 + d, "smooth_stone");
        }
        for d in -7..=7 {
            w.set(-1077 + d, 148, -359 + 22 * side, "smooth_stone");
        }
    }
    // Service core and ladder landings connect the two entrances.
    for y in 75..=146 {
        w.set(-1078, y, -357, SILL);
        w.set(-1077, y, -357, "ladder[facing=east]");
    }
    for x in -1079..=-1075 {
        for h in 1..=3 {
            w.set(x, 86 + h, -380, AIR);
        }
        w.set(x, 86, -380, SILL);
        for z in -382..=-381 {
            w.set(x, 90, z, "smooth_stone_slab");
            w.set(x, 86, z, "smooth_stone");
        }
    }
    entry(w, -1077, 74, -316, "Van Hise Hall");
    for x in -1081..=-1073 {
        for z in -318..=-314 {
            w.set(x, 78, z, "smooth_stone");
        }
        for z in -315..=-314 {
            w.set(x, 74, z, SILL);
        }
    }
}
