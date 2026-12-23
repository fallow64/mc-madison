//! Grainger Hall, 975 University Ave. WROC 2024 aerial, roof returns,
//! UW exterior photographs and N. Elkies' photograph of the mezzanine.
use crate::{World, buildings::raster};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufRead, BufReader},
};

// The Park Street drum has warm buff piers, a pale stone cornice and
// white panels between the two rows of bronze-framed windows.
const BUFF: &str = "white_terracotta";
const TRIM: &str = "quartz_bricks";
const MULLION: &str = "nether_bricks";
const DARK: &str = "brown_terracotta";
const GLASS: &str = "gray_stained_glass";
const LIGHT: &str = "ochre_froglight";
const WHITE: &str = "smooth_quartz";
const DIR: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn post(w: &mut World, x: i32, z: i32, lo: i32, hi: i32, b: &str) {
    for y in lo..=hi {
        w.set(x, y, z, b)
    }
}

// Eaves of the Brooks wing, its lower glazed links, the north pavilion,
// the two Johnson wings and the Park Street drum.
fn eave(x: i32, z: i32) -> i32 {
    if x <= -698 {
        91
    } else if x <= -689 && z < 20 {
        if (-24..=-15).contains(&z) {
            96
        } else if z < -24 {
            76
        } else {
            82
        }
    } else if z < -22 && x <= -645 {
        if z >= -29 { 76 } else { 82 }
    } else if z < -24 && x < -637 {
        76
    } else if x >= -636 || z < -22 {
        87
    } else {
        91
    }
}

pub fn detail(w: &mut World) {
    let mut plan = BTreeMap::new();
    let mut cuts = Vec::new();
    for line in BufReader::new(File::open("data/ways.jsonl").unwrap()).lines() {
        let line = line.unwrap();
        if !line.contains("Grainger Hall") {
            continue;
        }
        let way: serde_json::Value = serde_json::from_str(&line).unwrap();
        if way["tags"]["name"] != "Grainger Hall" {
            continue;
        }
        let ring: Vec<[f64; 2]> = serde_json::from_value(way["points"].clone()).unwrap();
        for z in -69..=41 {
            raster(std::slice::from_ref(&ring), z, &mut cuts);
            for p in cuts.chunks_exact(2) {
                for x in p[0]..p[1] {
                    plan.insert((x, z), eave(x, z));
                }
            }
        }
        break;
    }
    if plan.is_empty() {
        return;
    }
    // Distance to a lower roof or the outside wall gives continuous hips
    // around the two rounded south ends without extending into the court.
    let mut pitch = BTreeMap::new();
    for (&(x, z), &top) in &plan {
        let mut d = 10;
        for a in -9i32..=9 {
            for b in -9i32..=9 {
                let r = a * a + b * b;
                if r < d * d && plan.get(&(x + a, z + b)).copied().unwrap_or(0) < top {
                    d = r.isqrt()
                }
            }
        }
        pitch.insert((x, z), d);
    }
    for (&(x, z), &top) in &plan {
        let dx = x + 627;
        let dz = z + 47;
        let radius = ((dx * dx + dz * dz) as f64).sqrt();
        let drum = radius < 17.6 && x >= -642 && z <= -33;
        let edge = DIR
            .iter()
            .any(|&(a, b)| !plan.contains_key(&(x + a, z + b)));
        let side = DIR[..2]
            .iter()
            .any(|&(a, b)| !plan.contains_key(&(x + a, z + b)));
        let along = if side { z + 70 } else { x + 730 };
        let bay = along % 6;
        let depth = pitch[&(x, z)];
        let roof = if drum {
            87 + ((15. - radius).max(0.) * 0.53).round() as i32
        } else if top == 76 || top == 96 {
            top
        } else {
            top + ((depth - 1) / 2).min(4)
        };
        let arc = ((dz as f64).atan2(dx as f64) * 12. / std::f64::consts::PI).round() as i32;
        let pier = arc.rem_euclid(4) == 3;
        let portico = drum && dx >= 3 && dz <= -3 && x - z >= -565;
        let atrium = radius < 10.5;
        let hall = (x + 693).abs() <= 3
            || (z + 20).abs() <= 3
            || (x + 627).abs() <= 3
            || (x + 653).abs() <= 2;
        let grid = x.rem_euclid(6) == 2 && z.rem_euclid(6) == 3;
        let mut base = 67;
        if portico && x - z >= -560 {
            base = 66
        }
        for y in base..=101 {
            let level = (y - 67) % 4;
            let b = if y == base {
                if base == 66 {
                    "polished_andesite"
                } else if (radius - 8.).abs() < 0.55 || (hall && (x + z).rem_euclid(11) == 0) {
                    "polished_granite"
                } else if hall || atrium {
                    "polished_diorite"
                } else {
                    "smooth_stone"
                }
            } else if y > roof {
                "air"
            } else if y == roof {
                if drum && radius < 3.5 {
                    "glass"
                } else if y == top {
                    TRIM
                } else if !drum && depth >= 9 {
                    "stone_bricks"
                } else {
                    "granite"
                }
            } else if y >= top {
                if y == top && drum && radius < 3.5 {
                    "glass"
                } else if y == top {
                    BUFF
                } else {
                    "air"
                }
            } else if atrium && y >= 79 && radius < 3.5 {
                // Daylight down the drum, with a glazed floor at each crossing.
                if level == 0 { "glass" } else { "air" }
            } else if portico && y == 72 {
                BUFF
            } else if portico && y <= 71 {
                if pier && radius >= 13.5 {
                    if y <= 68 { DARK } else { BUFF }
                } else if x - z == -560 && y == 67 {
                    if x <= -617 {
                        "polished_andesite_stairs[facing=south]"
                    } else {
                        "polished_andesite_stairs[facing=west]"
                    }
                } else {
                    "air"
                }
            } else if drum && (edge || (portico && radius >= 13.0)) {
                if y == 86 || y == 77 || y == 78 || y == 72 {
                    BUFF
                } else if pier {
                    if matches!(y, 73 | 76 | 85) {
                        DARK
                    } else {
                        BUFF
                    }
                } else if y == 81 || y == 82 {
                    "white_concrete"
                } else if y == 73 || y == 79 {
                    DARK
                } else if (x + z).rem_euclid(4) == 0 {
                    MULLION
                } else {
                    GLASS
                }
            } else if edge
                || DIR
                    .iter()
                    .any(|&(a, b)| plan.get(&(x + a, z + b)).is_some_and(|&h| h < y))
            {
                if y == top - 1 || y == 68 {
                    TRIM
                } else if y == 72 || y == top - 2 {
                    DARK
                } else if bay == 0 || bay == 5 || level == 0 {
                    BUFF
                } else if level == 1 {
                    if bay == 2 || bay == 3 { DARK } else { BUFF }
                } else if bay == 3 {
                    MULLION
                } else {
                    GLASS
                }
            } else if atrium && y <= 78 {
                if y == 71 && radius >= 8.5 {
                    if (x + z).rem_euclid(7) == 0 {
                        LIGHT
                    } else {
                        WHITE
                    }
                } else if y == 72 && (8.5..9.5).contains(&radius) {
                    "glass"
                } else {
                    "air"
                }
            } else if level == 0 {
                if grid { LIGHT } else { WHITE }
            } else if grid && !hall && !drum {
                TRIM
            } else {
                "air"
            };
            w.set(x, y, z, b);
        }
    }
    entrances(w, &plan);
    lobby(w);
    court(w);
}

fn entrances(w: &mut World, plan: &BTreeMap<(i32, i32), i32>) {
    // Recessed portals. The wall signs face the approaching pedestrians.
    for (x, z, a, b, face, label) in [
        (-692, -52, 0, 1, "north", "University Ave"),
        (-695, 20, 0, -1, "south", "Johnson Street"),
        (-724, -20, 1, 0, "west", "Brooks Street"),
        (-653, -1, 0, -1, "south", "Courtyard"),
        (-613, -10, -1, 0, "east", "Service"),
    ] {
        for u in -3i32..=3 {
            for d in (if z == -1 { -1 } else { 0 })..=3 {
                let (i, j) = (x + d * a + u * b, z + d * b - u * a);
                // The north wall of the court jogs back one metre on the east.
                if !plan.contains_key(&(i, j)) {
                    continue;
                }
                w.set(i, 67, j, "polished_andesite");
                post(
                    w,
                    i,
                    j,
                    68,
                    70,
                    if u.abs() == 3 {
                        BUFF
                    } else if d == 2 && u.abs() == 2 {
                        "glass"
                    } else {
                        "air"
                    },
                );
                w.set(i, 71, j, if d == 1 && u.abs() == 1 { LIGHT } else { DARK });
            }
        }
        w.set(x + a, 70, z + b, TRIM);
        if w.get(x - a, 70, z - b).ends_with("_slab[type=top]") {
            w.set(x - a, 70, z - b, "air");
        }
        w.sign(
            x,
            70,
            z,
            face,
            ["Wisconsin", "School of", "Business", label],
            "birch",
            "black",
        );
    }
    // Lanterns above the hipped roofs, visible from Park Street.
    for (x, z) in [
        (-710, -37),
        (-710, -49),
        (-711, -6),
        (-711, 5),
        (-679, 1),
        (-679, 12),
        (-663, -11),
        (-654, -11),
        (-624, 1),
        (-624, 11),
        (-624, 22),
    ] {
        let y = plan[&(x, z)] + 4;
        for a in -1..=1 {
            for b in -1..=1 {
                post(w, x + a, z + b, y - 3, y, "granite");
                post(
                    w,
                    x + a,
                    z + b,
                    y + 1,
                    y + 2,
                    if a * b != 0 { TRIM } else { GLASS },
                );
                w.set(x + a, y + 3, z + b, "polished_granite_slab");
            }
        }
        w.set(x, y + 3, z, "polished_granite");
        w.set(x, y + 4, z, "polished_granite_slab");
    }
    // Park & University. Two open bays flank the name pier.
    for z in -54..=-50 {
        post(w, -615, z, 68, 71, "glass");
    }
    for x in -625..=-615 {
        post(
            w,
            x,
            -54,
            68,
            71,
            match x {
                -625 | -620 | -615 => BUFF,
                -624 | -621 | -619 | -616 => "glass",
                _ => "air",
            },
        );
        w.set(x, 71, -55, if x % 3 == 0 { LIGHT } else { BUFF });
    }
    w.sign(
        -620,
        69,
        -55,
        "north",
        ["WISCONSIN", "School of", "Business", "Grainger Hall"],
        "birch",
        "black",
    );
    // A cardinal W in the pale medallion above the main entry.
    for (i, row) in ["#   #", "#   #", "# # #", "# # #", " # # "]
        .iter()
        .enumerate()
    {
        for (j, c) in row.bytes().enumerate() {
            let x = -620 + j as i32 - 2;
            let z = (-64..=-57).find(|&z| plan.contains_key(&(x, z))).unwrap();
            w.set(
                x,
                84 - i as i32,
                z,
                if c == b'#' { "red_concrete" } else { WHITE },
            );
        }
    }
}

fn lobby(w: &mut World) {
    // Cut a stair into the west side of the gallery.
    for x in -638..=-636 {
        for n in 0..=4 {
            let z = -45 - n;
            post(w, x, z, 68, 74, "air");
            if n < 4 {
                post(w, x, z, 68, 67 + n, BUFF);
                w.set(x, 68 + n, z, "quartz_stairs[facing=north]")
            } else {
                w.set(x, 71, z, WHITE)
            }
        }
    }
    for (a, b, len) in [(0, 0, 4), (-3, 0, 3), (3, 0, 5), (0, 3, 4), (0, -3, 5)] {
        let (x, z) = (-627 + a, -47 + b);
        post(w, x, z, 79 - len, 78, "iron_chain");
        post(w, x, z, 77 - len, 78 - len, LIGHT);
    }
    for x in -634..=-631 {
        w.set(x, 68, -43, "stripped_dark_oak_log");
        w.set(x, 69, -43, "smooth_quartz_slab");
    }
    w.set(-633, 69, -42, "black_concrete");
    w.sign(
        -633,
        69,
        -43,
        "north",
        ["WSB", "Information", "Desk", ""],
        "birch",
        "black",
    );
    w.set(-633, 68, -42, "dark_oak_planks");
    for z in [-50, -44] {
        for x in [-632, -630] {
            w.set(x, 68, z, "red_nether_brick_stairs[facing=west]");
        }
        w.set(-631, 68, z, "dark_oak_slab[type=top]");
    }
    for x in -632..=-622 {
        w.set(x, 72, -38, "glass");
        w.set(x, 71, -38, WHITE);
        if x % 3 == 0 {
            w.set(x, 72, -37, "red_nether_brick_stairs[facing=south]");
        }
    }
    // Turn the two sides of the gallery mouth into small study lounges.
    // Leave the seven-wide sightline through the drum open to Johnson.
    for (x, face) in [(-633, "west"), (-621, "east")] {
        for z in -40..=-36 {
            w.set(
                x,
                68,
                z,
                if z == -40 || z == -36 {
                    "stripped_dark_oak_wood"
                } else if face == "west" {
                    "mangrove_stairs[facing=west]"
                } else {
                    "mangrove_stairs[facing=east]"
                },
            );
            if z == -40 || z == -36 {
                w.set(x, 69, z, "potted_fern");
            }
        }
        let table = if face == "west" { x + 2 } else { x - 2 };
        w.set(table, 68, -38, "dark_oak_slab[type=top]");
        w.set(table, 69, -38, "white_carpet");
        for z in -34..=-25 {
            let frame = matches!(z, -34 | -25 | -30);
            post(
                w,
                x,
                z,
                68,
                70,
                if frame {
                    "stripped_dark_oak_wood"
                } else {
                    "light_gray_stained_glass"
                },
            );
            w.set(x, 71, z, if frame { LIGHT } else { "dark_oak_planks" });
        }
    }
    for x in -631..=-623 {
        w.set(x, 71, -38, "red_concrete");
    }
    w.inscription(
        [-626.5, 71.21, -38.03],
        [180., 0.],
        [1.76, 2.25],
        "GRAINGER HALL",
        "#FFF7E5",
        false,
    );
    // Follow the corridors with recessed pools of warm light.
    for (x, z, a, b, n) in [
        (-721, -20, 1, 0, 22),
        (-693, -48, 0, 1, 17),
        (-627, -35, 0, 1, 5),
        (-653, -17, 0, 1, 4),
    ] {
        for k in 0..n {
            w.set(x + a * k * 4, 71, z + b * k * 4, LIGHT)
        }
    }
}

fn court(w: &mut World) {
    // Circular lawn, perimeter paving and conversation tables. Stop short
    // of the Johnson walk and the two planted beds at its mouth.
    for x in -669i32..=-639 {
        for z in 9i32..=23 {
            let r = (x + 654).pow(2) + (z - 16).pow(2);
            if r <= 49 {
                w.set(
                    x,
                    67,
                    z,
                    if r <= 36 {
                        "grass_block"
                    } else {
                        "smooth_stone"
                    },
                );
            }
        }
    }
    for x in [-665, -643] {
        for z in [11, 20] {
            w.set(x, 68, z, "andesite_wall");
            w.set(x, 69, z, "smooth_stone_slab");
            w.set(x, 68, z - 2, "spruce_stairs[facing=north]");
            w.set(x, 68, z + 2, "spruce_stairs[facing=south]");
        }
    }
}
