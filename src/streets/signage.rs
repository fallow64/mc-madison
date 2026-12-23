//! Madison Traffic Engineering sign inventory (UTM 16N) and OSM street names.
use crate::{World, inside};
use serde_json::Value;
use std::collections::HashSet;
use std::io::{BufRead, BufReader};

const FACES: [(i32, i32, &str); 4] = [
    (0, -1, "north"),
    (1, 0, "east"),
    (0, 1, "south"),
    (-1, 0, "west"),
];

pub(crate) struct Segment {
    pub name: String,
    pub start: [f64; 2],
    pub unit: [f64; 2],
    pub length: f64,
}

pub(crate) fn streets() -> Vec<Segment> {
    read_streets(None, false)
}

pub(crate) fn search_streets() -> Vec<Segment> {
    read_streets(None, true)
}

// Include the rounded ends of the pedestrian route. The painted bars in
// roads.rs stop at the roadway, leaving the landing on the sidewalk unmarked.
fn reserve_crossing(clear: &mut HashSet<(i32, i32)>, points: &[[f64; 2]], radius: f64) {
    for pair in points.windows(2) {
        let [[x, z], [a, b]] = [pair[0], pair[1]];
        let (u, v) = (a - x, b - z);
        let len2 = (u * u + v * v).max(f64::EPSILON);
        for i in (x.min(a) - radius).ceil() as i32..=(x.max(a) + radius).floor() as i32 {
            for j in (z.min(b) - radius).ceil() as i32..=(z.max(b) + radius).floor() as i32 {
                let (dx, dz) = (i as f64 - x, j as f64 - z);
                let t = ((dx * u + dz * v) / len2).clamp(0., 1.);
                if (dx - t * u).hypot(dz - t * v) <= radius {
                    clear.insert((i, j));
                }
            }
        }
    }
}

fn read_streets(
    mut crossings: Option<&mut HashSet<(i32, i32)>>,
    include_mall: bool,
) -> Vec<Segment> {
    let mut roads = Vec::new();
    let file = std::fs::File::open("data/ways.jsonl").unwrap();
    for line in BufReader::new(file).lines() {
        let way: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let tags = &way["tags"];
        if let Some(clear) = crossings.as_deref_mut()
            && (tags["footway"] == "crossing"
                || tags["cycleway"] == "crossing"
                || tags["crossing:markings"] == "rainbow")
        {
            let points: Vec<[f64; 2]> = serde_json::from_value(way["points"].clone()).unwrap();
            let width = tags["width"]
                .as_str()
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(3.2);
            // Allow at least the standard crossing width plus half a post.
            reserve_crossing(clear, &points, width.clamp(3.2, 30.) / 2. + 0.5);
        }
        let Some(name) = tags["name"].as_str() else {
            continue;
        };
        let Some(highway) = tags["highway"].as_str() else {
            continue;
        };
        let street = matches!(
            highway,
            "primary"
                | "secondary"
                | "tertiary"
                | "residential"
                | "living_street"
                | "unclassified"
                | "pedestrian"
                | "trunk"
        );
        let path = matches!(
            name,
            "East Campus Mall"
                | "Southwest Path"
                | "Capital City State Trail"
                | "Howard Temin Lakeshore Path"
                | "Brittingham Park Path"
                | "Campus Drive Pedestrian & Bicycle Path"
        );
        // The last blocks of State are mapped as a cycleway. Keep them
        // in the address index without placing road signs there.
        let mall = include_mall && name == "State Street" && highway == "cycleway";
        if !street && !path && !mall {
            continue;
        }
        let points: Vec<[f64; 2]> = serde_json::from_value(way["points"].clone()).unwrap();
        for pair in points.windows(2) {
            let [dx, dz] = [pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]];
            let length = dx.hypot(dz);
            if length > 0.1 {
                roads.push(Segment {
                    name: name.into(),
                    start: pair[0],
                    unit: [dx / length, dz / length],
                    length,
                });
            }
        }
    }
    roads
}

// Keep each line within the vanilla 90-pixel sign width.
pub(crate) fn blade(name: &str) -> [String; 4] {
    let mut rows = [String::new(), String::new(), String::new(), String::new()];
    let mut line = 0;
    for word in name.split_whitespace() {
        let word = match word {
            "North" => "N",
            "South" => "S",
            "East" => "E",
            "West" => "W",
            "Street" => "St",
            "Avenue" => "Ave",
            "Boulevard" => "Blvd",
            "Drive" => "Dr",
            "Place" => "Pl",
            "Court" => "Ct",
            "Junior" => "Jr",
            other => other,
        };
        if rows[line].len() + 1 + word.len() > 14 && !rows[line].is_empty() {
            line += 1
        }
        if line >= 4 {
            break;
        }
        if !rows[line].is_empty() {
            rows[line].push(' ')
        }
        rows[line].push_str(word);
    }
    if line < 2 {
        rows.rotate_right(1)
    }
    rows
}

// Most SNS records give only a pole. Project onto finite centerline segments,
// favoring names supplied by the city at skewed or multi-leg junctions.
fn crossing(roads: &[Segment], x: i32, z: i32, hint: &str) -> Vec<Panel> {
    let hint = hint.to_lowercase();
    let mut nearby = Vec::new();
    for road in roads {
        let [u, v] = road.unit;
        let dx = x as f64 - road.start[0];
        let dz = z as f64 - road.start[1];
        let t = (dx * u + dz * v).clamp(0., road.length);
        let dist = (dx - t * u).hypot(dz - t * v);
        if dist > 24. {
            continue;
        }
        let matched = road.name.split_whitespace().any(|s| {
            s.len() >= 4
                && !matches!(
                    s,
                    "North"
                        | "South"
                        | "East"
                        | "West"
                        | "Street"
                        | "Avenue"
                        | "Drive"
                        | "Place"
                        | "Court"
                        | "Boulevard"
                )
                && hint.contains(&s.to_lowercase())
        });
        nearby.push((dist - if matched { 10. } else { 0. }, road));
    }
    nearby.sort_by(|a, b| a.0.total_cmp(&b.0));
    let Some(&(_, first)) = nearby.first() else {
        return vec![];
    };
    let [u, v] = first.unit;
    // Wall signs can only face cardinal directions. Keep the two blades
    // perpendicular even when both roads round to the same axis downtown.
    let face = usize::from(v.abs() > u.abs());
    let mut panels = vec![Panel::Street(face, blade(&first.name))];
    if let Some((_, second)) = nearby.iter().find(|(d, r)| {
        *d < 20. && r.name != first.name && (u * r.unit[1] - v * r.unit[0]).abs() > 0.57
    }) {
        panels.push(Panel::Street(1 - face, blade(&second.name)));
    }
    panels
}

enum Panel {
    Street(usize, [String; 4]),
    Rule(usize, &'static str, &'static str, &'static str, [String; 4]),
}
impl Panel {
    fn faces(&self) -> impl Iterator<Item = (i32, i32, &'static str)> {
        let (face, sides) = match self {
            Self::Street(f, _) => (*f, 2),
            Self::Rule(f, ..) => (*f, 1),
        };
        (0..sides).map(move |i| FACES[face + 2 * i])
    }

    fn visible(&self, mut open: impl FnMut(i32, i32) -> bool) -> bool {
        // The sign occupies the first cell. Leave two more for a reader.
        self.faces()
            .all(|(dx, dz, _)| (2..=3).all(|d| open(dx * d, dz * d)))
    }

    fn place(&self, w: &mut World, x: i32, y: i32, z: i32) {
        let (block, wood, color, lines) = match self {
            Self::Street(_, l) => ("green_concrete", "warped", "white", l),
            Self::Rule(_, b, s, c, l) => (*b, *s, *c, l),
        };
        w.set(x, y, z, block);
        for (dx, dz, facing) in self.faces() {
            w.sign(
                x + dx,
                y,
                z + dz,
                facing,
                lines.each_ref().map(String::as_str),
                wood,
                color,
            );
        }
    }
}

fn rule(code: &str, arrow: &str, face: usize) -> Option<Panel> {
    let (base, wood, color, lines) = match code {
        "A" => ("red_concrete", "crimson", "white", ["", "S T O P", "", ""]),
        "OW" if matches!(arrow, "Left" | "Right") => (
            "black_concrete",
            "pale_oak",
            "black",
            [
                "",
                "ONE WAY",
                if arrow == "Left" {
                    "<======"
                } else {
                    "======>"
                },
                "",
            ],
        ),
        "SL 20" | "SL 25" | "SL 30" | "SL 35" => (
            "white_concrete",
            "birch",
            "black",
            ["", "SPEED LIMIT", &code[3..], ""],
        ),
        "BL" | "BR" => (
            "green_concrete",
            "warped",
            "white",
            ["", "BIKE", if code == "BL" { "LANE" } else { "ROUTE" }, ""],
        ),
        _ => return None,
    };
    Some(Panel::Rule(
        face,
        base,
        wood,
        color,
        lines.map(str::to_owned),
    ))
}

fn site(w: &World, x: i32, z: i32, stop: Option<&Panel>, panels: &[Panel]) -> Option<i32> {
    let height = 2 + panels.len() as i32 + i32::from(stop.is_some());
    let y = w.ground(x, z);
    if y == 0 || y + height >= 192 {
        return None;
    }
    // A level lobby can look exactly like a sidewalk. Two overhead
    // storeys distinguish indoor sites from trees or a single canopy.
    let floor = |h| {
        matches!(
            w.get(x, y + h, z),
            "smooth_stone" | "smooth_quartz" | "birch_planks" | "white_concrete"
        )
    };
    if (4..=6).any(floor) && (8..=12).any(floor) {
        return None;
    }
    let cost = match w.get(x, y, z) {
        "grass_block" | "moss_block" | "dirt" | "gravel" => 0,
        "smooth_stone"
        | "stone_bricks"
        | "polished_andesite"
        | "bricks"
        | "light_gray_concrete" => 5,
        _ => return None,
    };
    // Leave a full ring free at walking height, including door approaches.
    for dx in -1..=1 {
        for dz in -1..=1 {
            let (a, b) = (x + dx, z + dz);
            let ground = w.ground(a, b);
            if !inside(a, b) || (ground - y).abs() > 1 {
                return None;
            }
            // Keep a step off actual paint even where the rasterized stripe
            // extends beyond the mapped crossing.
            if w.get(a, ground, b) == "white_concrete" {
                return None;
            }
            for h in 1..=height {
                if w.get(a, y + h, b) != "air" {
                    return None;
                }
            }
        }
    }
    for (i, panel) in stop.into_iter().chain(panels).enumerate() {
        if !panel.visible(|dx, dz| {
            let (a, b) = (x + dx, z + dz);
            inside(a, b) && (2..=3 + i as i32).all(|h| w.get(a, y + h, b) == "air")
        }) {
            return None;
        }
    }
    Some(cost)
}

pub fn detail(w: &mut World) {
    let mut crossings = HashSet::new();
    let roads = read_streets(Some(&mut crossings), false);
    let mut records = Vec::new();
    for layer in ["signs", "signsW"] {
        for item in crate::world::gis::features(layer) {
            let a = &item["attributes"];
            let g = &item["geometry"];
            let (Some(e), Some(n)) = (g["x"].as_f64(), g["y"].as_f64()) else {
                continue;
            };
            let (x, z) = (
                (e - 305148.088).round() as i32,
                (4771671.624 - n).round() as i32,
            );
            if !inside(x, z) {
                continue;
            }
            let code = a["Text"].as_str().unwrap_or("").trim();
            let arrow = a["Arrow"].as_str().unwrap_or("").trim();
            let hint = a["TextLong"].as_str().unwrap_or("").trim();
            let (priority, panels) = if arrow == "SNS" || code == "SNS-O" {
                (0, crossing(&roads, x, z, hint))
            } else {
                let Some(angle) = a["Angle"].as_f64() else {
                    continue;
                };
                // City bearings point toward approaching traffic, clockwise from north.
                let face = ((angle / 90.).round() as i32).rem_euclid(4) as usize;
                let Some(panel) = rule(code, arrow, face) else {
                    continue;
                };
                (
                    match code {
                        "A" => 1,
                        "OW" => 2,
                        "BL" | "BR" => 4,
                        _ => 3,
                    },
                    vec![panel],
                )
            };
            if !panels.is_empty() {
                records.push((priority, x, z, panels))
            }
        }
    }
    records.sort_by_key(|(p, _, _, panels)| (*p, std::cmp::Reverse(panels.len())));
    let mut posts: Vec<(i32, i32, usize)> = Vec::new();
    let mut counts = [0; 5];
    // A stop and the two street names often share one surveyed pole.
    // Keep the standalone stop as a fallback if the taller post won't fit.
    let stops: std::collections::BTreeMap<_, _> = records
        .iter()
        .filter(|r| r.0 == 1)
        .map(|(_, x, z, panels)| ((*x, *z), &panels[0]))
        .collect();
    for &(p, x, z, ref panels) in &records {
        let stop = if p == 0 {
            stops.get(&(x, z)).copied()
        } else {
            None
        };
        let gap = [30, 9, 24, 55, 60][p];
        if posts
            .iter()
            .any(|&(a, b, q)| p == q && (x - a).pow(2) + (z - b).pow(2) < gap * gap)
        {
            continue;
        }
        let mut best = None;
        // Search two extra blocks only as a fallback for constrained corners.
        for dx in -6..=6 {
            for dz in -6..=6 {
                let (a, b) = (x + dx, z + dz);
                let distance = dx * dx + dz * dz;
                let d = distance + if distance > 16 { 5 } else { 0 };
                if distance > 36 || best.is_some_and(|(score, _, _)| score <= d) {
                    continue;
                }
                if crossings.contains(&(a, b)) {
                    continue;
                }
                let Some(cost) = site(w, a, b, stop, panels) else {
                    continue;
                };
                if posts
                    .iter()
                    .any(|&(u, v, _)| (u - a).pow(2) + (v - b).pow(2) < 25)
                {
                    continue;
                }
                if best.is_none_or(|(score, _, _)| score > d + cost) {
                    best = Some((d + cost, a, b))
                }
            }
        }
        let Some((_, a, b)) = best else { continue };
        let y = w.ground(a, b);
        for h in 1..=2 {
            w.set(a, y + h, b, "iron_bars")
        }
        for (i, panel) in stop.into_iter().chain(panels).enumerate() {
            panel.place(w, a, y + 3 + i as i32, b)
        }
        if stop.is_some() {
            posts.push((a, b, 1));
            counts[1] += 1;
        }
        posts.push((a, b, p));
        counts[p] += 1;
    }
    eprintln!(
        "Street signs: {} nameposts, {} stops, {} one-way, {} speed, {} bike",
        counts[0], counts[1], counts[2], counts[3], counts[4]
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_keep_bearing_and_blades_need_both_sides() {
        for (face, &(dx, dz, _)) in FACES.iter().enumerate() {
            let stop = rule("A", "", face).unwrap();
            let street = Panel::Street(face % 2, blade("State Street"));
            for d in [2, 3] {
                let wall = (dx * d, dz * d);
                assert!(!stop.visible(|x, z| (x, z) != wall));
                assert!(stop.visible(|x, z| (-x, -z) != wall));
                assert!(!street.visible(|x, z| (x, z) != wall));
            }
        }
    }

    #[test]
    fn zebra_landing_includes_unpainted_pavement() {
        let mut clear = HashSet::new();
        reserve_crossing(
            &mut clear,
            &[
                [-1388.37, -127.95],
                [-1391.45, -128.33],
                [-1395.06, -128.76],
            ],
            2.1,
        );
        assert!(clear.contains(&(-1395, -129)));
        assert!(clear.contains(&(-1396, -129)));
        assert!(clear.contains(&(-1392, -128)));
        assert!(!clear.contains(&(-1398, -129)));
    }
}
