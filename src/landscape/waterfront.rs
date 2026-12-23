//! Summer piers. roads.rs rasterizes OSM lines and polygons together with
//! bridges, so use those exact boards, including intersections and gangways.
mod brittingham;
use crate::World;
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};

type Point = (i32, i32);
type Mask = BTreeSet<Point>;
const SIDES: [(i32, i32, &str); 4] = [
    (1, 0, "east"),
    (-1, 0, "west"),
    (0, 1, "south"),
    (0, -1, "north"),
];

// All Mendota docks in this extract are north of the campus shoreline.
fn level(z: i32) -> i32 {
    if z < -400 { 61 } else { 59 }
}
fn union(x: i32, z: i32) -> bool {
    (-626..=-450).contains(&x) && z < -470
}

fn decks(w: &mut World) -> Mask {
    let mut deck = Mask::new();
    for line in BufReader::new(std::fs::File::open("data/ways.jsonl").unwrap()).lines() {
        let line = line.unwrap();
        if !line.contains("\"pier\"") {
            continue;
        }
        let d: serde_json::Value = serde_json::from_str(&line).unwrap();
        if d["tags"]["man_made"] != "pier" {
            continue;
        }
        let p: Vec<[f64; 2]> = serde_json::from_value(d["points"].clone()).unwrap();
        let mut min = [i32::MAX; 2];
        let mut max = [i32::MIN; 2];
        for pt in &p {
            for i in 0..2 {
                min[i] = min[i].min(pt[i].round() as i32 - 2);
                max[i] = max[i].max(pt[i].round() as i32 + 2);
            }
        }
        for z in min[1]..=max[1] {
            for x in min[0]..=max[0] {
                let g = w.ground(x, z);
                if w.get(x, g + 1, z) == "oak_planks" && w.get(x, g + 2, z) == "air" {
                    deck.insert((x, z));
                }
            }
        }
    }
    // Only the rasterized end cap of an out-of-radius jetty touches
    // the map at this cell. Avoid a single free-floating plank.
    if deck.remove(&(1585, -278)) {
        w.set(1585, 59, -278, "air");
    }
    // The Edgewater and Law Park gangways end just offshore in the
    // city water polygons. Connect them without covering any trail cells.
    for (x, z) in [
        (241, -731),
        (242, -732),
        (242, -733),
        (1235, 25),
        (1236, 25),
        (1236, 26),
        (1237, 26),
        (1237, 27),
        (1238, 26),
    ] {
        let h = level(z);
        if w.get(x, h - 1, z) == "water" && w.get(x, h, z) == "air" {
            deck.insert((x, z));
        }
    }
    // Some mapped finger piers are less than a metre wide. Fill one
    // corner between diagonally touching planks to avoid a gap underfoot.
    let mut corners = Vec::new();
    for &(x, z) in &deck {
        for dz in [-1, 1] {
            if deck.contains(&(x + 1, z + dz))
                && !deck.contains(&(x, z + dz))
                && !deck.contains(&(x + 1, z))
                && w.get(x + 1, level(z) - 1, z) == "water"
                && w.get(x + 1, level(z), z) == "air"
            {
                corners.push((x + 1, z));
            }
        }
    }
    deck.extend(corners);
    for &(x, z) in &deck {
        let h = level(z);
        let old = w.ground(x, z) + 1;
        if old != h {
            w.set(x, old, z, "air");
            for y in old..h {
                w.set(x, y, z, "stripped_spruce_log");
            }
        }
        let edge = SIDES
            .iter()
            .any(|&(a, b, _)| !deck.contains(&(x + a, z + b)));
        let board = if union(x, z) {
            "oak_planks"
        } else if (-641..=-626).contains(&x) && z < -520 {
            "smooth_stone"
        } else if edge {
            "spruce_planks"
        } else if (210..=282).contains(&x) && z < -730 {
            "birch_planks"
        } else {
            "oak_planks"
        };
        w.set(x, h, z, board);
    }
    deck
}

fn pile(w: &mut World, x: i32, z: i32, h: i32) {
    let mut y = h - 1;
    while y > 1 && w.get(x, y, z) == "water" {
        w.set(x, y, z, "stripped_spruce_log");
        y -= 1;
    }
    w.set(x, h, z, "stripped_spruce_log");
}

// Put all bollards outboard. Even the one-block slips remain passable.
fn fittings(w: &mut World, deck: &Mask) {
    let mut placed = Mask::new();
    for &(x, z) in deck {
        if union(x, z) {
            continue;
        }
        let h = level(z);
        let goodspeed = (-387..=-312).contains(&x) && z < -483;
        let hotel = (210..=282).contains(&x) && z < -730;
        // On the approach to Goodspeed use the straight west edge for
        // a continuous railing. Keep the finger piers open for boarding.
        if goodspeed
            && (-515..=-487).contains(&z)
            && !deck.contains(&(x - 1, z))
            && deck.contains(&(x + 1, z))
            && x < -379
        {
            let joins = |b| deck.contains(&(x, z + b)) && !deck.contains(&(x - 1, z + b));
            let rail = format!("dark_oak_fence[north={},south={}]", joins(-1), joins(1));
            w.set(x, h + 1, z, &rail);
            if z % 7 == 0 {
                w.set(x, h + 2, z, "lantern");
            }
        }
        for (dx, dz, _) in SIDES {
            let (a, b) = (x + dx, z + dz);
            if deck.contains(&(a, b))
                || w.get(a, h - 1, b) != "water"
                || w.get(a, h, b) != "air"
                || !(-4..=4).all(|u| (-4..=4).all(|v| !placed.contains(&(a + u, b + v))))
            {
                continue;
            }
            // Don't fill a narrow slip from both sides or block the end
            // of another jetty at a different angle.
            if deck.contains(&(a + dx, b + dz)) || deck.contains(&(a + 2 * dx, b + 2 * dz)) {
                continue;
            }
            placed.insert((a, b));
            pile(w, a, b, h);
            let lit = (goodspeed || hotel || x >= 1200 || z > 890 && x > 0)
                && (a + 3 * b).rem_euclid(5) < 2;
            if lit {
                w.set(a, h + 1, b, "dark_oak_fence");
                w.set(a, h + 2, b, "lantern");
            } else if (a + b) % 3 == 0 {
                w.set(a, h + 1, b, "polished_blackstone_wall");
            } else {
                w.set(a, h + 1, b, "dark_oak_slab");
            }
            break;
        }
    }
}

// Waterward signs and life rings have independent posts, leaving the
// approaches clear. Layer the white quarter marks under a red roundel.
fn marker(w: &mut World, deck: &Mask, x: i32, z: i32, name: [&str; 2]) {
    let h = level(z);
    for r in 0..=9 {
        for i in -r..=r {
            for j in -r..=r {
                let (a, b) = (x + i, z + j);
                if !deck.contains(&(a, b)) || w.get(a, h + 1, b) != "air" {
                    continue;
                }
                for (dx, dz, face) in SIDES {
                    let (u, v) = (a - dx, b - dz);
                    if w.get(u, h - 1, v) != "water"
                        || w.get(u, h, v) != "air"
                        || w.get(a, h + 2, b) != "air"
                    {
                        continue;
                    }
                    pile(w, u, v, h);
                    for dy in 1..=3 {
                        w.set(u, h + dy, v, "stripped_dark_oak_log");
                    }
                    w.set(u, h + 4, v, "lantern");
                    w.sign(
                        a,
                        h + 3,
                        b,
                        face,
                        ["", name[0], name[1], ""],
                        "dark_oak",
                        "white",
                    );
                    w.banner(
                        a,
                        h + 2,
                        b,
                        face,
                        "red",
                        &[
                            ("straight_cross", "white"),
                            ("circle", "red"),
                            ("border", "orange"),
                        ],
                    );
                    return;
                }
            }
        }
    }
}

// A small runabout, or a low two-seat rental kayak. The three-block
// clearance test keeps the boat entirely off the mapped dock and shore.
fn boat(w: &mut World, x: i32, z: i32, along_x: bool, color: &str, kayak: bool) -> bool {
    let h = level(z);
    let pos = |i, j| {
        if along_x {
            (x + i, z + j)
        } else {
            (x + j, z + i)
        }
    };
    let beam = if kayak { 0 } else { 1 };
    if !(-2..=2).all(|i| {
        (-beam..=beam).all(|j| {
            let (a, b) = pos(i, j);
            w.get(a, h - 1, b) == "water" && w.get(a, h, b) == "air" && w.get(a, h + 1, b) == "air"
        })
    }) {
        return false;
    }
    if kayak {
        let hull = match color {
            "orange" => "orange_concrete",
            "yellow" => "yellow_concrete",
            "red" => "red_concrete",
            "lime" => "lime_concrete",
            _ => "cyan_concrete",
        };
        let mut m = w.model(
            x,
            h,
            z,
            if along_x {
                0.
            } else {
                std::f32::consts::FRAC_PI_2
            },
            1.5,
        );
        m.put(hull, [0., -0.07, 0.], [3.24, 0.29, 0.84]);
        for side in [-1., 1.] {
            m.put(hull, [0., 0.12, side * 0.37], [3.22, 0.14, 0.10]);
            m.put(hull, [side * 1.49, 0.12, 0.], [0.33, 0.14, 0.65]);
            m.angled(
                hull,
                [side * 1.86, 0.04, 0.],
                [0.68, 0.31, 0.61],
                0.,
                side * 0.14,
            );
            m.put(hull, [side * 2.27, 0.11, 0.], [0.28, 0.27, 0.32]);
            m.put(
                "gray_concrete",
                [side * 0.72, 0.105, 0.],
                [0.57, 0.07, 0.56],
            );
            m.put(
                "black_concrete",
                [side * 0.72 - 0.24, 0.22, 0.],
                [0.09, 0.26, 0.52],
            );
        }
        return true;
    }
    let paint = format!("{color}_concrete");
    for i in -2i32..=2 {
        let (a, b) = pos(i, 0);
        w.set(a, h - 1, b, &paint);
        w.set(
            a,
            h,
            b,
            match i {
                -2 => "polished_blackstone_slab",
                -1 => "spruce_slab",
                0 => "smooth_quartz_slab",
                1 => "light_blue_stained_glass",
                _ => "smooth_quartz_slab[type=top]",
            },
        );
        if i == 1 {
            w.set(
                a,
                h + 1,
                b,
                if along_x {
                    "light_blue_stained_glass_pane[north=true,south=true]"
                } else {
                    "light_blue_stained_glass_pane[east=true,west=true]"
                },
            );
        }
        if i < 2 {
            for side in [-1, 1] {
                let (a, b) = pos(i, side);
                let face = match (along_x, side) {
                    (true, 1) => "south",
                    (true, _) => "north",
                    (false, 1) => "east",
                    _ => "west",
                };
                w.set(a, h - 1, b, &paint);
                w.set(a, h, b, &format!("smooth_quartz_stairs[facing={face}]"));
                if i == 1 {
                    let inward = match face {
                        "south" => "north",
                        "north" => "south",
                        "east" => "west",
                        _ => "east",
                    };
                    w.set(
                        a,
                        h + 1,
                        b,
                        &format!("light_blue_stained_glass_pane[{inward}=true]"),
                    );
                }
            }
        }
    }
    true
}

fn fleet(w: &mut World) {
    for (x, z, across, color) in [
        (-368, -517, false, "red"),
        (-358, -517, false, "blue"),
        (-329, -515, false, "cyan"),
        (-320, -514, false, "gray"),
        (-207, -519, false, "white"),
        (-109, -543, true, "blue"),
        (75, -646, true, "red"),
        (195, -714, true, "gray"),
        (229, -762, false, "cyan"),
        (245, -778, false, "blue"),
        (258, -791, false, "yellow"),
        (262, -769, false, "red"),
        (274, -777, false, "light_gray"),
        (492, -857, false, "red"),
        (1401, -166, true, "blue"),
        (1330, -54, false, "white"),
        (1238, 34, true, "lime"),
        (646, 670, true, "light_blue"),
        (349, 922, false, "gray"),
    ] {
        // Allow the mooring to shift slightly around a piling.
        for (dx, dz) in [
            (0, 0),
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (2, 0),
            (-2, 0),
            (0, 2),
            (0, -2),
        ] {
            if boat(w, x + dx, z + dz, across, color, false) {
                break;
            }
        }
    }
    for (i, (x, z)) in [
        (120, 1075),
        (123, 1075),
        (126, 1074),
        (130, 1073),
        (174, 1051),
        (177, 1053),
        (180, 1055),
        (184, 1055),
        (192, 1045),
        (195, 1043),
        (198, 1041),
        (339, 930),
        (337, 934),
        (342, 926),
    ]
    .into_iter()
    .enumerate()
    {
        boat(
            w,
            x,
            z,
            false,
            ["orange", "yellow", "red", "lime", "cyan"][i % 5],
            true,
        );
    }
}

pub fn detail(w: &mut World) {
    let deck = decks(w);
    fittings(w, &deck);
    for (x, z, name) in [
        (-382, -493, ["GOODSPEED", "FAMILY PIER"]),
        (236, -745, ["THE EDGEWATER", "Boat Pier"]),
        (485, -849, ["UW LIFESAVING", "STATION"]),
        (1398, -169, ["LAW PARK", "Boat Launch"]),
        (345, 919, ["BRITTINGHAM", "BOATHOUSE"]),
        (187, 1040, ["BRITTINGHAM", "BOATS"]),
    ] {
        marker(w, &deck, x, z, name);
    }
    fleet(w);
    boathouses(w);
}

// Coordinates in the two buildings' own frames, fitted to their OSM
// corners. The wings and the boat doors do not follow the street grid.
fn boathouses(w: &mut World) {
    // Ferry & Clas boathouse on Monona Bay. Repeated white paired doors,
    // pale siding, a recessed three-bay porch and a low hipped roof.
    for x in 304..=343 {
        for z in 874..=945 {
            let (dx, dz) = (x as f64 - 323.8, z as f64 - 909.3);
            let u = 0.919 * dx + 0.394 * dz;
            let v = 0.919 * dz - 0.394 * dx;
            let t = v.abs();
            let width = if t < 9. { 5.05 } else { 4.4 };
            let d = (width - u.abs()).min(34.3 - t);
            if d < -1.25 {
                continue;
            }
            let roof = 63. + (d + 0.6).max(0.) * 0.5;
            let top = roof.floor() as i32;
            for y in 60..=74 {
                w.set(x, y, z, "air");
            }
            if d >= 0. {
                for y in w.ground(x, z).min(59)..=59 {
                    w.set(x, y, z, "polished_andesite");
                }
                let bay = (t + 0.3).rem_euclid(4.2);
                let porch = t < 6.6 && u > 2.2;
                let door = u > 2.2 && t >= 6.6 && bay > 0.85 && t < 33.7;
                let window = (u < -2.5 && bay > 1.3) || (t > 32.6 && u.abs() < 1.8);
                for y in 60..top {
                    let block = match y {
                        60..=62
                            if porch && u > 3.9 && (t - 2.1).abs().min((t - 6.25).abs()) < 0.52 =>
                        {
                            "smooth_quartz"
                        }
                        62 if porch && u > 3.9 && (t - 2.1).abs().min((t - 6.25).abs()) < 1.28 => {
                            "smooth_quartz_stairs[facing=west,half=top]"
                        }
                        60..=62 if porch => "air",
                        61 if door || window => "light_blue_stained_glass",
                        _ if door || t > 33.4 && u.abs() > 3.5 => "smooth_quartz",
                        _ if d > 1.0 && u < 1.5 && u > -1.5 => "spruce_planks",
                        _ => "green_terracotta",
                    };
                    w.set(x, y, z, block);
                }
            }
            w.set(x, top, z, "polished_deepslate");
            if roof.fract() > 0.47 {
                w.set(x, top + 1, z, "polished_deepslate_slab");
            }
        }
    }
    // Bernard-Hoover, James Madison Park. Two tall boat openings under
    // three sash windows and a small gable light. The southwest slope
    // carries three skylights (National Register nomination 81000036).
    for x in 937..=967 {
        for z in -1041..=-1011 {
            let (dx, dz) = (x as f64 - 951.8, z as f64 + 1026.3);
            let u = 0.75 * dx - 0.66 * dz;
            let v = 0.66 * dx + 0.75 * dz;
            let a = u.abs();
            let main = a <= 4.25;
            let front = if main { -10.4 } else { -9.2 };
            let edge = (8.55 - a).min(9.4 - v).min(v - front);
            if edge < -1.05 {
                continue;
            }
            let height = if main {
                70.0 - a * 0.65
            } else {
                67.1 - (a - 4.25) * 0.36
            };
            let top = height.floor() as i32;
            for y in 62..=78 {
                w.set(x, y, z, "air");
            }
            if edge >= 0. {
                for y in w.ground(x, z).min(61)..=61 {
                    w.set(x, y, z, "stone_bricks");
                }
                let post = (a - 4.25).abs() < 0.48 || a > 7.8;
                let window = if v.abs() > 7.6 {
                    (a - 2.9).abs() < 0.73 || a < 0.75 || (a - 6.1).abs() < 0.7
                } else {
                    a > 7.1 && (v + 10.).rem_euclid(4.3) < 1.6
                };
                for y in 62..top {
                    let mat = match y {
                        62..=64 if main && v < -8.6 && a > 0.47 && a < 3.8 => {
                            if y == 64 {
                                "gray_stained_glass"
                            } else {
                                "birch_planks"
                            }
                        }
                        65 => "smooth_quartz",
                        66..=67 if window => "light_blue_stained_glass",
                        63..=64 if !main && window => "gray_stained_glass",
                        68 if a < 0.75 && v < -8.6 => "gray_stained_glass",
                        _ if post => "white_concrete",
                        _ => "stripped_spruce_log",
                    };
                    w.set(x, y, z, mat);
                }
            }
            if (-3.8..-1.25).contains(&u) && v.abs() < 7.1 && (v + 6.8).rem_euclid(5.7) < 1.75 {
                w.set(x, top, z, "light_gray_stained_glass");
            } else {
                w.set(x, top, z, "deepslate_tiles");
                if height.fract() >= 0.5 {
                    w.set(x, top + 1, z, "deepslate_tile_slab");
                }
            }
        }
    }
    for x in [942, 945, 948] {
        if let Some(z) = (-1040..=-1027).find(|&z| w.get(x, 65, z) == "smooth_quartz") {
            if x == 945 {
                w.sign(
                    x,
                    65,
                    z - 1,
                    "north",
                    ["", "BERNARD-HOOVER", "BOATHOUSE", ""],
                    "dark_oak",
                    "white",
                );
            } else {
                w.set(x, 65, z - 1, "dark_oak_slab");
                w.set(x, 64, z - 1, "lantern[hanging=true]");
            }
        }
    }
    // A pair of rental racks just past the south wall of Brittingham Boats.
    for x in [151, 158] {
        let z = 1025;
        let h = w.ground(x, z) + 1;
        if !(-2..=2).all(|i| {
            w.ground(x + i, z) + 1 == h
                && matches!(
                    w.get(x + i, h - 1, z),
                    "grass_block" | "moss_block" | "sand" | "stone"
                )
                && w.get(x + i, h, z) == "air"
        }) {
            continue;
        }
        for i in -2i32..=2 {
            w.set(
                x + i,
                h,
                z,
                if i.abs() == 2 {
                    "spruce_fence"
                } else {
                    "spruce_slab[type=top]"
                },
            );
            w.set(
                x + i,
                h + 1,
                z,
                if i.abs() == 2 {
                    "spruce_trapdoor"
                } else if x == 151 {
                    "yellow_concrete"
                } else {
                    "orange_concrete"
                },
            );
        }
    }
    brittingham::evening(w);
}
