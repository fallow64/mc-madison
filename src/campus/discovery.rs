//! The two wedges across Johnson Street. Trace the OSM outlines on the
//! same integer samples as buildings.rs. Levels and setbacks below are in
//! metres, from data/303771.grid and the city's vertical orthophoto.
use crate::{World, buildings::raster};
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};

type Plan = BTreeSet<(i32, i32)>;
const CREAM: &str = "smooth_sandstone";
const ASHLAR: &str = "cut_sandstone";
const CONCRETE: &str = "smooth_stone";
const FRAME: &str = "polished_deepslate";
const SHADE: &str = "polished_andesite_slab[type=top]";
const METAL: &str = "polished_andesite";
const SKY: &str = "light_blue_stained_glass";
const LAKE: &str = "cyan_stained_glass";
const DARK: &str = "gray_stained_glass";
const BRONZE: &str = "brown_terracotta";
const WOOD: &str = "stripped_spruce_wood";
const LAMP: &str = "ochre_froglight";
const AIR: &str = "air";
const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn outlines() -> (Plan, Plan) {
    let mut discovery = Plan::new();
    let mut union = Plan::new();
    for line in BufReader::new(std::fs::File::open("data/ways.jsonl").unwrap()).lines() {
        let line = line.unwrap();
        if !line.contains("\"Wisconsin Institute for Discovery\"")
            && !line.contains("\"Union South\"")
        {
            continue;
        }
        let f: serde_json::Value = serde_json::from_str(&line).unwrap();
        if f["tags"]["building"] != "university" {
            continue;
        }
        let plan = if f["tags"]["name"] == "Union South" {
            &mut union
        } else {
            &mut discovery
        };
        let rings = [serde_json::from_value::<Vec<[f64; 2]>>(f["points"].clone()).unwrap()];
        let mut cuts = Vec::new();
        for z in -92..=128 {
            raster(&rings, z, &mut cuts);
            for pair in cuts.chunks_exact(2) {
                for x in pair[0]..pair[1] {
                    plan.insert((x, z));
                }
            }
        }
    }
    (discovery, union)
}

fn rim(m: &Plan, x: i32, z: i32) -> bool {
    SIDES.iter().any(|&(a, b)| !m.contains(&(x + a, z + b)))
}

fn column(w: &mut World, x: i32, z: i32, lo: i32, hi: i32, b: &str) {
    for y in lo..=hi {
        w.set(x, y, z, b);
    }
}

fn prepare(w: &mut World, plan: &Plan, y: i32) {
    for &(x, z) in plan {
        // transit.rs has already seated the BCycle rack under the Union's
        // deep north eave. Keep its sign, saddles and frame blocks.
        let rack = y == 66 && (-1202..=-1198).contains(&x) && (32..=40).contains(&z);
        if !rack {
            w.set(x, y, z, CONCRETE);
        }
        column(w, x, z, y + if rack { 3 } else { 1 }, 100, AIR);
        // Remove the generic projecting slab cornices only where they
        // protrude beyond the old perimeter. Leave the street untouched.
        for (a, b) in SIDES {
            if !plan.contains(&(x + a, z + b)) {
                for h in y + 4..=98 {
                    if matches!(
                        w.get(x + a, h, z + b),
                        "polished_deepslate_slab" | "smooth_stone_slab"
                    ) {
                        w.set(x + a, h, z + b, AIR);
                    }
                }
            }
        }
    }
}

// Five oblique strips of glass over the Town Center, parallel to Johnson.
// Each laboratory floor stops at the edge of this light well.
fn atrium(x: i32, z: i32) -> bool {
    let d = 2 * (z + 36) - (x + 1232);
    let u = 2 * (x + 1232) + (z + 36);
    (-34..=-6).contains(&d) && (1..=102).contains(&u)
}

fn town_center(w: &mut World) {
    for (i, (x, z)) in [(-1226, -43), (-1214, -37), (-1202, -31), (-1190, -25)]
        .into_iter()
        .enumerate()
    {
        // Inlaid timber pads, evergreen crowns, groups of red lounge chairs.
        for a in -4i32..=4 {
            for b in -4i32..=4 {
                let r = a * a + b * b;
                if r <= 16 {
                    w.set(
                        x + a,
                        67,
                        z + b,
                        if r < 3 { "moss_block" } else { "oak_planks" },
                    );
                }
                for h in -2i32..=2 {
                    if r + 2 * h * h <= 10 && (a * 3 - b + 2 * h).rem_euclid(13) != 4 {
                        w.set(
                            x + a,
                            74 + h,
                            z + b,
                            if i % 2 == 0 {
                                "oak_leaves[persistent=true]"
                            } else {
                                "azalea_leaves[persistent=true]"
                            },
                        );
                    }
                }
            }
        }
        column(w, x, z, 68, 74, "oak_wood");
        let u = x - 1;
        let v = z - 6;
        w.set(u, 68, v, "smooth_quartz_slab");
        for (dx, dz, seat) in [
            (-2, 0, "crimson_stairs[facing=west]"),
            (2, 0, "crimson_stairs[facing=east]"),
            (0, 2, "crimson_stairs[facing=south]"),
        ] {
            w.set(u + dx, 68, v + dz, seat);
        }
    }
}

// The three taller mechanical enclosures are arranged along the building
// diagonal. Give the central one the same rotation as the skylight.
fn penthouses(w: &mut World) {
    for (x, z, r, s, turn) in [
        (-1240, -68, 11, 12, false),
        (-1204, -60, 11, 11, true),
        (-1170, -35, 10, 11, false),
    ] {
        let mut box_plan = Plan::new();
        for a in -17i32..=17 {
            for b in -17i32..=17 {
                let (u, v) = if turn {
                    ((2 * a + b) * 10, (2 * b - a) * 10)
                } else {
                    (22 * a, 22 * b)
                };
                if u.abs() <= 22 * r && v.abs() <= 22 * s && !atrium(x + a, z + b) {
                    box_plan.insert((x + a, z + b));
                }
            }
        }
        for &(a, b) in &box_plan {
            if rim(&box_plan, a, b) {
                for y in 88..=95 {
                    let screen = y > 89 && y < 94 && (a + b).rem_euclid(16) < 9;
                    w.set(a, y, b, if screen { METAL } else { "light_gray_concrete" });
                }
            }
            w.set(a, 95, b, "smooth_quartz");
            if (a - x).abs() < 7 && (b - z).abs() < 7 && (a - x).rem_euclid(4) < 2 {
                w.set(a, 96, b, "iron_trapdoor[half=bottom]");
            }
        }
    }
}

fn discovery(w: &mut World, plan: &Plan) {
    prepare(w, plan, 67);
    // The tagged outer polygon includes the east and west canopy roofs.
    // Inset the glass enclosure to the line of the mapped building part.
    let interior: Plan = plan
        .iter()
        .copied()
        .filter(|&(x, z)| {
            let east = match z {
                ..=-71 => -1158,
                ..=-56 => -1157,
                ..=-48 => -1160,
                ..=-24 => -1156,
                _ => -1160,
            };
            (-1253..=east).contains(&x) && z >= -88
        })
        .collect();
    for &(x, z) in plan {
        let floor = interior.contains(&(x, z));
        if !floor {
            w.set(
                x,
                72,
                z,
                if rim(plan, x, z) {
                    FRAME
                } else if (x + z) % 9 == 0 {
                    LAMP
                } else {
                    "smooth_stone_slab[type=top]"
                },
            );
            if (x == -1155 && matches!(z, -80 | -67 | -56 | -44 | -29 | -17 | -6)
                || x == -1255 && matches!(z, -72 | -64 | -56))
                && z < -3
            {
                column(w, x, z, 68, 71, METAL);
            }
            continue;
        }
        let edge = rim(&interior, x, z);
        let side = x <= -1252 || x >= -1160 && z > -85;
        let along = if side { z + 88 } else { x + 1253 };
        let well = atrium(x, z);
        if !edge && !well && (x + 1240) % 12 == 0 && (z + 78) % 12 == 0 {
            column(w, x, z, 68, 86, "white_concrete");
        }
        if edge {
            let screen = (x >= -1160 && (-69..=-56).contains(&z))
                || (x <= -1252 && (-74..=-58).contains(&z))
                || (z <= -86 && (-1223..=-1190).contains(&x));
            let vertical = if side {
                (-85..=-74).contains(&z) || (-46..=-25).contains(&z)
            } else {
                z < -85 && (x < -1223 || x > -1190)
            };
            let pier = along.rem_euclid(6) == 0;
            for h in 1..=20 {
                let b = if h <= 4 {
                    if pier { METAL } else { DARK }
                } else if h == 5 || h == 20 {
                    CREAM
                } else if screen {
                    if h % 5 == 0 { FRAME } else { LAKE }
                } else if vertical {
                    if h % 5 < 2 || along.rem_euclid(3) != 1 {
                        if h % 5 == 1 { ASHLAR } else { CREAM }
                    } else {
                        DARK
                    }
                } else if pier {
                    CREAM
                } else if h % 5 == 0 {
                    METAL
                } else {
                    SKY
                };
                w.set(x, 67 + h, z, b);
            }
            // Projecting horizontal brise-soleil on the long glass boxes.
            if screen {
                let (dx, dz) = if z <= -86 {
                    (0, -1)
                } else if x < -1200 {
                    (-1, 0)
                } else {
                    (1, 0)
                };
                for h in 6..=19 {
                    if along % 10 == 0 || h % 2 == 0 {
                        w.set(
                            x + dx,
                            67 + h,
                            z + dz,
                            if along % 10 == 0 { METAL } else { SHADE },
                        );
                    }
                }
            }
            w.set(x, 88, z, "smooth_sandstone_slab");
        } else if !well {
            let lip = SIDES.iter().any(|&(a, b)| atrium(x + a, z + b));
            for h in [72, 77, 82] {
                let b = if lip {
                    WOOD
                } else if (x + 2) % 7 == 0 && z % 7 == 0 {
                    LAMP
                } else {
                    CONCRETE
                };
                w.set(x, h, z, b);
                if lip {
                    w.set(x, h + 1, z, "glass");
                }
            }
        }
        let rib = (2 * x + z).rem_euclid(20) < 3;
        w.set(
            x,
            87,
            z,
            if edge {
                CREAM
            } else if well && !rib {
                SKY
            } else {
                "smooth_quartz"
            },
        );
        if well && rib {
            w.set(x, 86, z, METAL);
        }
        if !edge && (-85..=-81).contains(&z) && (-1235..=-1180).contains(&x) && x % 4 != 0 {
            w.set(x, 88, z, "polished_andesite_slab");
        }
    }
    // The mapped entries cut through the recessed end walls and the
    // faceted Johnson frontage, including the two corner approaches.
    for &(x, z) in &interior {
        if !rim(&interior, x, z) {
            continue;
        }
        let entry = x == -1253 && matches!(z,-85..=-83|-54..=-52)
            || x >= -1160 && (-51..=-49).contains(&z)
            || z <= -86 && matches!(x,-1247..=-1245|-1175..=-1173)
            || z > -46 && matches!(x,-1232..=-1229|-1194..=-1191|-1170..=-1168);
        if entry {
            column(w, x, z, 68, 70, AIR);
            w.set(x, 71, z, FRAME);
        }
    }
    penthouses(w);
    town_center(w);
}

// Two straight wings meeting in a quarter circle around the public plaza.
// The concentric fronts move back at the terrace, ballroom and hotel.
fn radius(x: i32, z: i32) -> f64 {
    f64::from((x + 1240).max(0)).hypot(f64::from((118 - z).max(0)))
}

fn tables(w: &mut World, x: i32, y: i32, z: i32, n: usize) {
    if !(-1..=1).all(|a| {
        (-1..=1).all(|b| {
            matches!(
                w.get(x + a, y, z + b),
                "smooth_stone"
                    | "polished_andesite"
                    | "white_terracotta"
                    | "stone_bricks"
                    | "andesite"
            ) && (1..=2).all(|h| w.get(x + a, y + h, z + b) == AIR)
        })
    }) {
        return;
    }
    let wood = [
        "bamboo_stairs",
        "acacia_stairs",
        "waxed_weathered_cut_copper_stairs",
    ];
    let cloth = ["yellow_carpet", "orange_carpet", "lime_carpet"];
    w.set(x, y + 1, z, "iron_bars");
    w.set(x, y + 2, z, cloth[n % 3]);
    for (k, (a, b, face)) in [
        (0, 1, "south"),
        (0, -1, "north"),
        (-1, 0, "west"),
        (1, 0, "east"),
    ]
    .into_iter()
    .enumerate()
    {
        if k != n % 5 {
            w.set(
                x + a,
                y + 1,
                z + b,
                &format!("{}[facing={face}]", wood[(n + k / 2) % 3]),
            );
        }
    }
}

fn union_terrace(w: &mut World, plan: &Plan) {
    let mut rail = Plan::new();
    for &(x, z) in plan {
        if radius(x, z) < 61.0 && rim(plan, x, z) && !((-1213..=-1211).contains(&x) && z < 80) {
            rail.insert((x, z));
        }
    }
    // Join the diagonal segments at their inside corners.
    for (x, z) in rail.clone() {
        if rail.contains(&(x + 1, z + 1)) && plan.contains(&(x + 1, z)) {
            rail.insert((x + 1, z));
        }
    }
    for &(x, z) in &rail {
        let part = |a, b| rail.contains(&(x + a, z + b));
        let state = format!(
            "iron_bars[east={},west={},south={},north={}]",
            part(1, 0),
            part(-1, 0),
            part(0, 1),
            part(0, -1)
        );
        w.set(x, 72, z, &state);
    }

    // Connect the upper terrace to the plaza without a jump, including
    // the final short landing across the stepped edge of the footprint.
    for x in -1214..=-1210 {
        for z in 72..=80 {
            let step = (80 - z).min(5);
            if step == 0 {
                continue;
            }
            let y = 66 + step;
            let side = x == -1214 || x == -1210;
            if side {
                column(w, x, z, 67, y, METAL);
                w.set(x, y + 1, z, "iron_bars[north=true,south=true]");
            } else {
                w.set(x, y - 1, z, METAL);
                w.set(
                    x,
                    y,
                    z,
                    if z >= 75 {
                        "polished_andesite_stairs[facing=north]"
                    } else {
                        CONCRETE
                    },
                );
                column(w, x, z, y + 1, y + 3, AIR);
            }
        }
    }
    // Tables stay on hard surfaces, clear of the mapped plaza entrances.
    for (i, (x, z)) in [
        (-1234, 62),
        (-1228, 64),
        (-1223, 64),
        (-1218, 65),
        (-1206, 72),
        (-1201, 76),
        (-1196, 81),
        (-1192, 87),
        (-1187, 96),
        (-1185, 102),
        (-1183, 111),
        (-1183, 118),
    ]
    .into_iter()
    .enumerate()
    {
        tables(w, x, 71, z, i);
    }
    for (i, (x, z)) in [
        (-1226, 76),
        (-1221, 78),
        (-1217, 81),
        (-1207, 81),
        (-1203, 84),
        (-1208, 87),
        (-1200, 89),
        (-1196, 94),
        (-1202, 96),
        (-1195, 100),
        (-1192, 105),
        (-1192, 111),
    ]
    .into_iter()
    .enumerate()
    {
        tables(w, x, 66, z, i);
    }
}

// Brick sign pier, shaded glass and balcony at the Orchard corner.
// Krukowski Stone's Union South series shows the sunburst over the name.
fn orchard_entry(w: &mut World) {
    for x in -1176..=-1159 {
        for z in 44..=50 {
            w.set(
                x,
                75,
                z,
                if z == 44 || x == -1159 {
                    FRAME
                } else if x % 5 == 0 && z == 47 {
                    LAMP
                } else {
                    WOOD
                },
            );
        }
    }
    for x in -1176..=-1172 {
        column(w, x, 49, 67, 74, "bricks");
        for z in 41..=48 {
            column(w, x, z, 67, 74, AIR);
        }
    }
    for x in -1171..=-1160 {
        for z in 45..49 {
            column(w, x, z, 67, 74, AIR);
        }
        let post = matches!(x, -1171 | -1166 | -1160);
        if post {
            column(w, x, 45, 67, 74, FRAME);
        }
        let entry = matches!(x, -1169 | -1168 | -1164 | -1163);
        column(
            w,
            x,
            49,
            67,
            70,
            if entry {
                AIR
            } else if post {
                METAL
            } else {
                DARK
            },
        );
        w.set(x, 71, 49, BRONZE);
        column(w, x, 49, 72, 74, if post { METAL } else { DARK });
        w.set(x, 71, 48, WOOD);
        w.set(x, 72, 48, "iron_bars[east=true,west=true]");
    }
    w.set(-1174, 72, 48, "chiseled_sandstone");
    for a in -1..=1 {
        for b in -1..=1 {
            if (a, b) != (0, 0) {
                w.set(
                    -1174 + a,
                    72 + b,
                    48,
                    "birch_button[face=wall,facing=north]",
                );
            }
        }
    }
    w.inscription(
        [-1173.5, 69.1, 48.96],
        [180., 0.],
        [2.3, 2.5],
        "UNION SOUTH",
        "#FFF0CC",
        true,
    );
}

fn union(w: &mut World, plan: &Plan) {
    prepare(w, plan, 66);
    // Depth from the diagonal West Johnson frontage and its column line.
    let depth = |x: i32, z: i32| z - 5 - (x + 1249) * 37 / 76;
    let rack = |x, z| (-1202..=-1198).contains(&x) && (32..=40).contains(&z);
    let arcade = |x, z| depth(x, z) < 12 && x >= -1249 || (x >= -1159 && z < 115) || rack(x, z);
    for &(x, z) in plan {
        let d = depth(x, z);
        let r = radius(x, z);
        let edge = rim(plan, x, z);
        let glass_line =
            !arcade(x, z) && (edge || SIDES.iter().any(|&(a, b)| arcade(x + a, z + b)));
        let u = if z >= 83 || x < -1248 { z } else { x + 1260 };
        let pier = u % 6 == 0;
        let opening = (z >= 65
            && (matches!(x, -1200..=-1198) || (x >= -1189 && matches!(z,94..=96|106..=108))))
            || d <= 13 && matches!(x,-1249..=-1246|-1170..=-1163|-1197..=-1195)
            || x >= -1160 && matches!(z,56..=59|68..=71)
            || z >= 125 && (-1174..=-1171).contains(&x);
        if glass_line {
            if !opening {
                column(
                    w,
                    x,
                    z,
                    67,
                    70,
                    if pier {
                        if r < 63. { "bricks" } else { ASHLAR }
                    } else {
                        DARK
                    },
                );
            } else {
                w.set(x, 70, z, FRAME);
            }
        } else if arcade(x, z) {
            if !rack(x, z) && ((d == 2 && (x + 1247) % 7 == 0) || (x == -1156 && z % 8 == 3)) {
                column(w, x, z, 67, 70, ASHLAR);
            }
        } else if (x + 1200) % 11 == 0 && (z - 60) % 11 == 0 {
            column(w, x, z, 67, 70, WOOD);
        }
        let lamp = x % 7 == 0 && z % 7 == 0;
        let deck = if r < 61. {
            if edge { "bricks" } else { "white_terracotta" }
        } else if edge {
            BRONZE
        } else if lamp {
            LAMP
        } else if arcade(x, z) {
            WOOD
        } else {
            CONCRETE
        };
        w.set(x, 71, z, deck);
    }

    // Distinct LiDAR plateaux at Y75, 80, 86 and 92. Successively smaller
    // plans keep the ribbon glazing curved, with the high service wing
    // stepping up behind the guest rooms rather than at the street.
    for (lo, hi) in [(71, 75), (75, 80), (80, 86), (86, 92)] {
        let level: Plan = plan
            .iter()
            .copied()
            .filter(|&(x, z)| {
                let r = radius(x, z);
                let d = depth(x, z);
                match hi {
                    75 => r >= 61.,
                    80 => r >= 63. && (27..124).contains(&z) && d >= 7 && x <= -1159,
                    86 => {
                        (64.0..=86.0).contains(&r)
                            && (-1238..=-1162).contains(&x)
                            && z < 110
                            && d >= 12
                    }
                    _ => {
                        (-1182..=-1164).contains(&x)
                            && (75..=101).contains(&z)
                            && (65.0..=86.0).contains(&r)
                    }
                }
            })
            .collect();
        for &(x, z) in &level {
            let r = radius(x, z);
            let d = depth(x, z);
            let edge = rim(&level, x, z);
            let court = r <= 66.;
            if edge {
                // True arc-length bays for the cream uprights, straight bays
                // along Orchard and the Johnson Street arcade.
                let bay = if court && x > -1240 && z < 118 {
                    (r * f64::from(x + 1240).atan2(f64::from(118 - z))).round() as i32
                } else if x >= -1163 && z > 50 || x < -1249 {
                    z
                } else {
                    x + 1250
                };
                let pier = bay.rem_euclid(5) == 0;
                for y in lo + 1..hi {
                    let b = if hi == 92 {
                        if y == 90 && bay % 3 != 0 {
                            DARK
                        } else {
                            "light_gray_concrete"
                        }
                    } else if court {
                        if pier {
                            if hi == 75 { "bricks" } else { CREAM }
                        } else if hi == 75 && y == 74 {
                            "bricks"
                        } else if y == lo + 1 && hi == 86 {
                            METAL
                        } else {
                            DARK
                        }
                    } else if d < 7 || x >= -1159 {
                        if pier {
                            ASHLAR
                        } else if y == 74 {
                            BRONZE
                        } else {
                            DARK
                        }
                    } else if hi == 86 {
                        if y == 82 || y == 83 {
                            if bay % 3 == 0 { METAL } else { DARK }
                        } else {
                            "light_gray_concrete"
                        }
                    } else if bay.rem_euclid(5) < 2 && y < hi - 1 {
                        DARK
                    } else {
                        CREAM
                    };
                    w.set(x, y, z, b);
                }
                if hi == 75
                    && court
                    && (matches!(x,-1226..=-1224|-1199..=-1197) || matches!(z,94..=96|106..=108))
                {
                    column(w, x, z, 72, 74, AIR);
                }
            } else if x % 12 == 0 && z % 12 == 0 {
                column(w, x, z, lo + 1, hi - 1, CREAM);
            }
            let top = if edge {
                if hi == 75 || court { BRONZE } else { CREAM }
            } else if x % 8 == 0 && z % 7 == 0 {
                LAMP
            } else {
                CONCRETE
            };
            w.set(x, hi, z, top);
            if edge && hi < 92 {
                // Prairie School overhangs with a dark fascia and wood soffit.
                for (a, b) in SIDES {
                    let (u, v) = (x + a, z + b);
                    if !level.contains(&(u, v)) && w.get(u, hi, v) == AIR {
                        w.set(u, hi, v, "dark_oak_slab[type=top]");
                    }
                }
            }
        }
    }

    // Open lobby seating between the two entrances.
    for (i, (x, z)) in [
        (-1228, 43),
        (-1220, 47),
        (-1212, 51),
        (-1204, 55),
        (-1196, 59),
        (-1188, 63),
        (-1176, 76),
        (-1172, 83),
    ]
    .into_iter()
    .enumerate()
    {
        tables(w, x, 66, z, i);
    }
    orchard_entry(w);
    union_terrace(w, plan);
}

pub fn detail(w: &mut World) {
    let (wid, south) = outlines();
    discovery(w, &wid);
    union(w, &south);
}
