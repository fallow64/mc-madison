//! Pelli's Icon at State and Henry. OSM 201 State gives the two street
//! lines. Dane 2024 orthophoto and 305771 lidar place the terrace four
//! metres below the white roof. Stair turns and planting beds follow
//! MMoCA's Weddings at MMoCA (June 2025), cover and plans pp. 10–11.
use crate::World;

const WHITE: &str = "smooth_quartz";
const TREAD: &str = "light_blue_stained_glass";
const RAIL: &str = "glass_pane[east=true,west=true]";
const LIGHT: &str = "sea_lantern";

pub fn detail(w: &mut World) {
    let y = w.ground(322, -210);
    // Stay behind the signed double doors at z=-210. The double skin
    // at the recessed entry otherwise leaves a wall across the stair.
    for z in -209..=-199 {
        let west = (305.901 + (z as f64 + 209.745) * 0.90516).ceil() as i32;
        for x in west..=327 {
            let state = z == -209 && x <= 321;
            let henry = x == west;
            let skylight = (-208..=-207).contains(&z) && matches!(x,322..=324|326..=327);
            w.set(x, y, z, "smooth_stone");
            for h in 1..=18 {
                let block = if h == 18 {
                    if skylight { "glass" } else { WHITE }
                } else if x == 327 || z == -199 {
                    if h == 16 && x % 5 == 0 { LIGHT } else { WHITE }
                } else if state || henry {
                    if h == 17 || x == 307 || (state && x == 321) {
                        WHITE
                    } else if matches!(h, 6 | 13) {
                        "light_gray_stained_glass"
                    } else {
                        "glass"
                    }
                } else if matches!((x, z), (312, -208) | (318, -200)) {
                    "iron_block"
                } else if h == 17 && z == -205 && x % 4 == 0 {
                    LIGHT
                } else {
                    "air"
                };
                w.set(x, y + h, z, block);
            }
            if skylight {
                w.set(x, y + 19, z, "air");
            }
        }
    }
    for base in [y, y + 7] {
        flight(w, base);
    }
    // Upper foyer through the east wall of the Icon to the open roof.
    for x in 327..=341 {
        for z in -206..=-200 {
            w.set(x, y + 14, z, WHITE);
            for h in 15..=17 {
                let b = if z == -200 || z == -206 {
                    if h == 17 { WHITE } else { "glass" }
                } else if x == 341 && !(-204..=-203).contains(&z) {
                    "glass"
                } else if h == 17 && z == -202 && x % 4 == 0 {
                    LIGHT
                } else {
                    "air"
                };
                w.set(x, y + h, z, b);
            }
        }
    }
    for z in -208..=-206 {
        w.set(321, y + 15, z, "glass_pane[north=true,south=true]");
    }
    garden(w, y + 14);
}

fn flight(w: &mut World, base: i32) {
    // Two clear lanes, with a translucent stringer along the open side.
    for x in 316..=320 {
        let h = base + 321 - x;
        for z in -208..=-207 {
            w.set(x, h, z, "smooth_quartz_stairs[facing=west]");
        }
        w.set(x, h, -206, TREAD);
        w.set(x, h + 1, -206, RAIL);
    }
    for x in 313..=315 {
        for z in -208..=-206 {
            w.set(x, base + 5, z, TREAD);
        }
    }
    for z in -205..=-204 {
        let h = base + 211 + z;
        for x in 314..=315 {
            w.set(x, h, z, "smooth_quartz_stairs[facing=south]");
        }
        w.set(316, h, z, TREAD);
        w.set(316, h + 1, z, "glass_pane[north=true,south=true]");
    }
    let top = base + 7;
    for x in 314..=326 {
        for z in -208..=-200 {
            if (x < 321 && z < -203) || x <= z + 515 {
                continue;
            }
            let edge =
                (z == -203 && (317..=320).contains(&x)) || (x == 321 && matches!(z, -205 | -204));
            w.set(
                x,
                top,
                z,
                if x <= 317 {
                    TREAD
                } else if x == 325 && z == -202 {
                    LIGHT
                } else {
                    WHITE
                },
            );
            if edge {
                w.set(
                    x,
                    top + 1,
                    z,
                    if x == 321 {
                        "glass_pane[north=true,south=true]"
                    } else {
                        RAIL
                    },
                );
            }
        }
    }
}

fn garden(w: &mut World, y: i32) {
    for x in 342i32..=369 {
        for z in -206..=-188 {
            let u = x - 356;
            let v = z + 201;
            let across = 3 * u + v;
            let along = 3 * v - u;
            let bed = ((-18..=-6).contains(&across) && (-12..=0).contains(&along))
                || ((2..=18).contains(&across) && (-15..=3).contains(&along));
            let border = z == -206 || x == 369 || z == -188 || (x == 342 && z >= -193);
            let floor = if bed {
                "grass_block"
            } else if border || across.rem_euclid(22) < 3 || along.rem_euclid(26) < 3 {
                "smooth_stone"
            } else {
                "smooth_sandstone"
            };
            w.set(x, y, z, floor);
            if border {
                w.set(
                    x,
                    y + 1,
                    z,
                    if x % 6 == 0 || z == -188 {
                        WHITE
                    } else {
                        "glass"
                    },
                );
            } else if bed {
                let plant = match (x * 7 + z * 3).rem_euclid(11) {
                    0 | 1 => "flowering_azalea",
                    2..=4 => "azalea",
                    5 => "allium",
                    _ => "short_grass",
                };
                w.set(x, y + 1, z, plant);
            } else if z == -189 && (347..=362).contains(&x) {
                w.set(x, y + 1, z, "smooth_quartz_slab");
            }
        }
    }
    // Bronze figure on the western pad (Joel Shapiro, Untitled, 1982–85).
    for x in 345..=347 {
        for z in -202..=-200 {
            w.set(x, y, z, WHITE);
        }
    }
    for (x, h, z) in [
        (346, 1, -201),
        (346, 2, -201),
        (347, 2, -201),
        (347, 2, -200),
        (346, 3, -201),
        (345, 3, -201),
        (346, 3, -202),
        (345, 4, -201),
    ] {
        w.set(x, y + h, z, "polished_blackstone");
    }
}
