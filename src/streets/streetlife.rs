//! Stationary vehicles illustrate occupancy. Street furniture follows mapped points.
use crate::World;
use serde_json::Value;

const FACE: [&str; 4] = ["north", "east", "south", "west"];
const DIR: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

#[derive(Clone, Copy)]
struct Site {
    x: i32,
    z: i32,
    dir: usize,
}

impl Site {
    // Along a frontage to the right, then forward toward the street.
    fn offset(self, right: i32, forward: i32) -> Self {
        let (dx, dz) = DIR[self.dir];
        Self {
            x: self.x - dz * right + dx * forward,
            z: self.z + dx * right + dz * forward,
            ..self
        }
    }
    fn ground(self, w: &World) -> i32 {
        w.ground(self.x, self.z)
    }
    fn floor(self, w: &World) -> &str {
        w.get(self.x, self.ground(w), self.z)
    }
    fn put(self, w: &mut World, h: i32, b: &str) {
        w.set(self.x, self.ground(w) + h, self.z, b)
    }
    fn open(self, w: &World, y: i32) -> bool {
        let (x, z) = (self.x, self.z);
        crate::inside(x, z)
            && x * x + z * z > 48 * 48
            && (x - 754).abs() + (z + 196).abs() > 158
            && !((-555..=-440).contains(&x) && (-505..=-425).contains(&z))
            && self.ground(w) == y
            && (1..=5).all(|h| w.get(x, y + h, z) == "air")
    }
    fn usable(self, w: &World, y: i32) -> bool {
        self.open(w, y)
            && matches!(
                self.floor(w),
                "grass_block"
                    | "moss_block"
                    | "stone"
                    | "smooth_stone"
                    | "stone_bricks"
                    | "bricks"
                    | "polished_andesite"
                    | "gravel"
            )
    }
}

fn road_distance(w: &World, p: Site) -> i32 {
    (1..=10)
        .find(|d| {
            matches!(
                p.offset(0, *d).floor(w),
                "gray_concrete" | "green_terracotta"
            )
        })
        .unwrap_or(12)
}

fn seat(w: &mut World, p: Site, wood: &str) {
    p.put(
        w,
        1,
        &format!("{wood}_stairs[facing={}]", FACE[(p.dir + 2) % 4]),
    );
}

// Snapshot of route=bus relations in data/wi.pbf, network=Madison Metro Transit.
// Join stop/platform node IDs to their exact ref (including leading zeros),
// using the full tagged name only for unnumbered points. Never infer service
// from a nearby road, the opposite platform or the stop number itself.
fn metro_routes(number: &str, name: &str) -> &'static str {
    match number {
        "0200" | "0941" | "0201" => "28 38 65 C1 C2 D1 D2 R1 R2",
        "0251" | "0840" => "75 B",
        "0398" | "0406" | "0208" | "0726" | "0548" | "271" | "962" => "E",
        "0422" | "0571" | "0794" => "O",
        "0432" => "28 38 65 C1 C2 D1 D2 J O R1 R2",
        "0470" => "38 65 C1 C2",
        "0488" | "532" => "28 38 65 80 84",
        "0542" | "56" | "454" => "82",
        "0561" | "546" | "388" | "217" | "0182" => "B",
        "0610" | "0241" => "D1 D2",
        "0626" => "28 38 65 81 C1 C2 D1 D2 R1 R2",
        "0743" => "28 38 65 C1 C2 D1 D2 O R1 R2",
        "0791" | "1563" | "1498" | "1230" | "1150" | "1837" => "38 C1 C2",
        "0839" => "28 A1 A2 B D1 D2 F R1 R2",
        "0887" | "0716" => "C1 C2 D1 D2 J O R1 R2",
        "10" | "39" | "49" | "52" | "60" | "765" | "0075" => "80 82",
        "1100" | "1101" => "75 E R1 R2",
        "1138" | "480" | "1227" | "0752" | "0914" => "28 81 D1 D2",
        "115" => "82 B",
        "1163" | "274" | "0512" | "473" | "418" | "0263" | "768" | "0790" => "75 E",
        "133" => "C1 C2",
        "1664" | "1397" | "1831" | "0537" | "0145" => "28 D1 D2",
        "184" | "573" | "706" | "438" => "28 38 65 80",
        "245" => "D1 O",
        "336" => "80 D1 O",
        "490" | "757" => "28 38 65",
        "5" | "61" => "80",
        "520" | "710" | "0593" | "0087" | "0961" | "0161" => "38 65 81 C1 C2",
        "533" | "327" | "0977" => "82 E",
        "795" | "25" | "89" | "45" | "96" | "99" | "68" | "558" | "853" => "81",
        "809" => "A1 A2 C1 C2 F J R1 R2",
        "967" => "75 81 E",

        "" => match name {
            "North Brooks & West Johnson (Northbound)" => "J O",
            "N Blair & E Johnson (NB)" => "81",
            "Erin at S Park"
            | "N Randall & Regent (NB)"
            | "S Randall & Mound (SB)"
            | "S Randall & Mound (NB)"
            | "Drake & S Mills (WB)" => "O",
            "S Park & Meriter Hospital (NB)" | "S Park & Meriter Hospital (SB)" => "B",
            "S Park & Erin (SB)" => "75 B O",
            "Regent & S Orchard (EB)" => "82 E",
            "W Washington & S Broom (EB)" => "75 E",
            "W Doty & S Henry (WB)" | "E Wilson & S Butler (EB)" => "38 C1 C2",

            _ => "",
        },
        _ => "",
    }
}

fn stop_lines(t: &Value) -> [String; 4] {
    let number = t["ref"].as_str().unwrap_or("");
    let name = t["name"].as_str().unwrap_or("");
    let title = if number.is_empty() {
        "METRO".to_owned()
    } else {
        format!("METRO #{number}")
    };
    let direction = match name.rsplit_once(" (").map(|(_, suffix)| suffix) {
        Some("NB)" | "Northbound)") => "Northbound",
        Some("SB)") => "Southbound",
        Some("EB)") => "Eastbound",
        Some("WB)") => "Westbound",
        _ => "",
    };
    // Four short route IDs per line leaves room for the busiest platforms.
    let ids: Vec<_> = metro_routes(number, name).split_whitespace().collect();
    let mut lines = [
        title,
        "Bus Stop".to_owned(),
        direction.to_owned(),
        String::new(),
    ];
    let rows = ids.len().div_ceil(4);
    let start = 4usize.saturating_sub(rows).max(1);
    if rows == 2 {
        lines[1] = if direction.is_empty() {
            "Bus Stop"
        } else {
            direction
        }
        .to_owned();
    }
    for (line, chunk) in lines[start..].iter_mut().zip(ids.chunks(4)) {
        *line = chunk.join(" ");
    }
    lines
}

// Use a street-facing route plate and, at shelters, a cross-street
// insert inside the waiting bay. Both are ordinary Minecraft signs.
fn stop_sign(w: &mut World, p: Site, t: &Value, shelter: Option<i32>) {
    let lines = stop_lines(t);
    let street = p.offset(0, 1);
    p.put(w, 1, "polished_blackstone_wall");
    p.put(w, 2, "nether_brick_fence");
    p.put(w, 3, "blue_concrete");
    w.sign(
        street.x,
        p.ground(w) + 3,
        street.z,
        FACE[p.dir],
        lines.each_ref().map(String::as_str),
        "dark_oak",
        "white",
    );
    let name = t["name"].as_str().unwrap_or_default();
    if let Some(width) = shelter {
        let end = p.offset(width - 1, 0);
        let label = name.split(" (").next().unwrap_or_default();
        if let Some((street, cross)) = label.split_once(" & ").or_else(|| label.split_once(" at "))
        {
            w.sign(
                end.x,
                p.ground(w) + 2,
                end.z,
                FACE[p.dir],
                ["", street, cross, ""],
                "dark_oak",
                "white",
            );
        }
    }
    if std::env::var_os("MADISON_PROBES").is_some() {
        eprintln!(
            "METRO_STOP {} {} {} {} width={} {}",
            p.x,
            p.ground(w) + 1,
            p.z,
            FACE[p.dir],
            shelter.unwrap_or(0),
            name
        );
    }
}

fn street_item(w: &mut World, origin: Site, kind: &str, t: &Value) -> bool {
    let stop = kind == "bus_stop";
    let rack = kind == "bicycle_parking";
    let dir = t["direction"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .map(|a| ((a / 90.).round() as i32).rem_euclid(4) as usize);
    let mut directions = [0, 1, 2, 3];
    directions.sort_by_key(|&d| {
        (
            dir.is_some_and(|v| d != v),
            road_distance(w, Site { dir: d, ..origin }),
        )
    });
    // Reserve a clear strip parallel to each installation. Search for a
    // nearby verge first, then consider the outer edge of broad paving.
    let shelter = stop && t["shelter"] == "yes";
    let bench = stop && t["bench"] == "yes";
    // Keep a standing bay beside the seat under the full canopy. On
    // constrained sites try one seat, then an open bench, then just the pole.
    let canopies = [(true, 4), (true, 3)].into_iter().filter(|_| shelter);
    let seats = [(false, 3), (false, 2)].into_iter().filter(|_| bench);
    let width = if stop || kind == "waste_basket" { 1 } else { 2 };
    for (covered, width) in canopies.chain(seats).chain([(false, width)]) {
        let mut best = None;
        for &d in &directions {
            let base = Site { dir: d, ..origin };
            for a in -3..=3 {
                for b in -3..=3 {
                    let p = base.offset(a, b);
                    let y = p.ground(w);
                    let dist = (2 * a + width - 1).pow(2) + (2 * b).pow(2);
                    if dist > if stop { 49 } else { 21 } {
                        continue;
                    }
                    if !(0..width)
                        .all(|i| (-i32::from(covered)..=1).all(|j| p.offset(i, j).usable(w, y)))
                    {
                        continue;
                    }
                    // Keep a waiting passenger's space clear of the bus.
                    if stop {
                        let rear = p.offset(0, -1);
                        if !p.offset(0, 2).open(w, y)
                            || (1..=3).any(|h| w.get(rear.x, y + h, rear.z).contains("_wall_sign["))
                        {
                            continue;
                        }
                    }
                    let verge = matches!(
                        p.floor(w),
                        "grass_block" | "moss_block" | "stone" | "gravel"
                    );
                    if !verge && !(0..width).all(|i| p.offset(i, 2).usable(w, y)) {
                        continue;
                    }
                    let score = dist
                        + if verge { 0 } else { 10 }
                        + road_distance(w, p) * if stop { 4 } else { 1 };
                    if best.is_none_or(|(s, _)| s > score) {
                        best = Some((score, p))
                    }
                }
            }
        }
        let Some((_, p)) = best else { continue };
        if stop {
            if covered {
                for i in 0..width {
                    // Grade a continuous pad under the seat and standing bay.
                    for j in -1..=1 {
                        let q = p.offset(i, j);
                        if matches!(
                            q.floor(w),
                            "grass_block" | "moss_block" | "stone" | "gravel"
                        ) {
                            q.put(w, 0, "smooth_stone");
                        }
                    }
                    let back = p.offset(i, -1);
                    for h in 1..=3 {
                        back.put(
                            w,
                            h,
                            if i == 0 || i == width - 1 {
                                if t["lit"] == "yes" && i == width - 1 && h == 3 {
                                    "pearlescent_froglight"
                                } else {
                                    "polished_deepslate"
                                }
                            } else {
                                "light_blue_stained_glass"
                            },
                        );
                    }
                    for j in -1..=1 {
                        p.offset(i, j).put(
                            w,
                            4,
                            if j == 1 {
                                "waxed_oxidized_cut_copper_slab"
                            } else {
                                "smooth_stone_slab"
                            },
                        );
                    }
                    if bench && i > 0 && i < width - 1 {
                        seat(w, p.offset(i, 0), "spruce")
                    }
                }
            }
            if !covered {
                for i in 1..width {
                    seat(w, p.offset(i, 0), "spruce");
                }
            }
            stop_sign(w, p, t, covered.then_some(width));
        } else if rack {
            // A pair of linked steel hoops.
            for i in 0..2 {
                p.offset(i, 0).put(
                    w,
                    1,
                    &format!("iron_bars[{}=true]", FACE[(p.dir + 1 + 2 * i as usize) % 4]),
                );
            }
        } else if kind == "bench" {
            for i in 0..2 {
                let q = p.offset(i, 0);
                if t["backrest"] == "no" {
                    q.put(w, 1, "spruce_slab")
                } else {
                    seat(
                        w,
                        q,
                        if t["material"] == "metal" {
                            "polished_blackstone"
                        } else {
                            "spruce"
                        },
                    )
                }
            }
            // Thin armrests where a grass verge leaves room on both sides.
            if t["armrest"] != "no"
                && [-1, 2].into_iter().all(|i| {
                    let end = p.offset(i, 0);
                    matches!(end.floor(w), "grass_block" | "moss_block")
                        && end.open(w, p.ground(w))
                        && p.offset(i, 1).usable(w, p.ground(w))
                })
            {
                for (i, side) in [(-1, 3), (2, 1)] {
                    p.offset(i, 0).put(
                        w,
                        1,
                        &format!(
                            "dark_oak_trapdoor[facing={},open=true]",
                            FACE[(p.dir + side) % 4]
                        ),
                    );
                }
            }
        } else {
            p.put(w, 1, "cauldron");
        }
        return true;
    }
    false
}

fn hash(x: i32, z: i32) -> u32 {
    let n = (x as u32).wrapping_mul(2246822519) ^ (z as u32).wrapping_mul(3266489917);
    n ^ (n >> 16)
}

fn parking(w: &mut World, points: &[[f64; 2]]) -> usize {
    let mut start = 0.;
    let mut count = 0;
    // Match roads.rs's 2.9 m spacing. Reject footprints crossing stripes,
    // service roads or paths, especially on the diagonal downtown grid.
    for edge in points.windows(2) {
        let [x, z] = edge[0];
        let dx = edge[1][0] - x;
        let dz = edge[1][1] - z;
        let len = dx.hypot(dz);
        if len < 0.01 {
            continue;
        }
        let mut s = 1.45 - (start % 2.9);
        if s < 0. {
            s += 2.9
        }
        while s < len {
            for side in [-1., 1.] {
                let cx = x + (s * dx - 5. * side * dz) / len;
                let cz = z + (s * dz + 5. * side * dx) / len;
                let seed = hash(cx.round() as i32, cz.round() as i32);
                if seed % 10 > 4 {
                    continue;
                }
                let dir =
                    if dx.abs() > dz.abs() { 0 } else { 1 } + if seed & 16 == 0 { 0 } else { 2 };
                let (u, v) = DIR[dir];
                let p = Site {
                    x: (cx + 0.5 * (u + v) as f64).round() as i32,
                    z: (cz + 0.5 * (v - u) as f64).round() as i32,
                    dir,
                };
                let y = p.ground(w);
                if !(0..2).all(|i| {
                    (-2..=1).all(|j| {
                        let q = p.offset(i, j);
                        q.open(w, y) && q.floor(w) == "light_gray_concrete"
                    })
                }) {
                    continue;
                }
                car(w, p, seed, false);
                count += 1;
            }
            s += 2.9;
        }
        start += len;
    }
    count
}

pub fn detail(w: &mut World) {
    let mut items = Vec::new();
    let mut stops = Vec::new();
    let mut coach = None;
    let mut cars = 0;
    let ways = std::fs::read_to_string("data/ways.jsonl").unwrap();
    for line in ways.lines().filter(|l| {
        l.contains("\"amenity\"") || l.contains("\"bus_stop\"") || l.contains("\"parking_aisle\"")
    }) {
        let mut v: Value = serde_json::from_str(line).unwrap();
        let t = v["tags"].take();
        if t["indoor"] == "yes"
            || t["access"] == "no"
            || t["covered"] == "yes" && t["amenity"] == "bicycle_parking"
        {
            continue;
        }
        let points: Vec<[f64; 2]> = serde_json::from_value(v["points"].take()).unwrap();
        if t["service"] == "parking_aisle" {
            cars += parking(w, &points);
            continue;
        }
        if points.len() != 1 {
            continue;
        }
        let [x, z] = points[0].map(|a| a.round() as i32);
        if !crate::inside(x, z) {
            continue;
        }
        let p = Site { x, z, dir: 0 };
        if t["highway"] == "bus_stop" && t["network"] == "Madison Metro Transit" {
            stops.push((p, t))
        } else if t["amenity"] == "bus_station"
            && t["coach"] == "yes"
            && t["name"] == "UW-Madison Intercity Bus"
        {
            coach = Some(Site { dir: 2, ..p });
        } else if matches!(
            t["amenity"].as_str(),
            Some("bench" | "bicycle_parking" | "waste_basket")
        ) {
            items.push((p, t))
        }
    }
    // Try one stop per corridor first, then use alternate corridors if
    // terrain or other structures leave too little level asphalt.
    let coaches = usize::from(coach.is_some_and(|p| {
        intercity(w, p);
        bus(w, p.offset(0, 5), "CHICAGO", true)
    }));
    let mut buses = 0;
    for (street, dir, display) in [
        ("University", 3, "UNIVERSITY"),
        ("W Johnson", 1, "W JOHNSON"),
        ("S Park", 0, "S PARK"),
        ("Regent", 3, "REGENT"),
        ("N Lake", 0, "N LAKE"),
        ("W Dayton", 1, "W DAYTON"),
        ("Linden", 1, "LINDEN"),
        ("N Randall", 2, "N RANDALL"),
        ("N Park", 2, "N PARK"),
        ("Drake", 3, "DRAKE"),
        ("N Charter", 0, "N CHARTER"),
        ("Langdon", 1, "LANGDON"),
        ("Regent", 1, "REGENT"),
        ("S Park", 2, "S PARK"),
        ("Observatory", 3, "OBSERVATORY"),
        ("N Park", 0, "N PARK"),
        ("Breese", 2, "BREESE"),
        ("N Randall", 0, "N RANDALL"),
        ("Linden", 3, "LINDEN"),
    ] {
        let suffix = ["(NB)", "(EB)", "(SB)", "(WB)"][dir];
        if stops.iter().any(|(p, t)| {
            let name = t["name"].as_str().unwrap_or("");
            name.starts_with(street)
                && name.ends_with(suffix)
                && bus(w, Site { dir, ..*p }, display, false)
        }) {
            buses += 1;
            if buses == 11 {
                break;
            }
        }
    }
    let arterial = traffic(w);
    let signs = stops
        .iter()
        .filter(|(p, t)| street_item(w, *p, "bus_stop", t))
        .count();
    let placed = items
        .iter()
        .filter(|(p, t)| street_item(w, *p, t["amenity"].as_str().unwrap(), t))
        .count();
    eprintln!(
        "Street details: {signs} stops, {buses} corridor buses, {coaches} coaches, {cars} parked cars, {arterial} arterial cars, {placed} street furnishings"
    );
}

// Straight cars occupy the same 2 x 4 stall as before. On the diagonal
// grid, slice a rotated body by its longitudinal and transverse coordinates.
fn footprint(p: Site, diagonal: bool, mut visit: impl FnMut(Site, i32, bool)) {
    if diagonal {
        for f in -3..=1 {
            for r in -1..=1 {
                if (f + r) % 2 == 0 {
                    visit(p.offset((f + r) / 2, (f - r) / 2), f + 1, f == -3 || f == 1);
                }
            }
        }
    } else {
        for r in 0..2 {
            for f in -2..=1 {
                visit(
                    p.offset(r, f),
                    if f == 1 { 2 } else { f },
                    f == -2 || f == 1,
                );
            }
        }
    }
}

pub(crate) fn parked(w: &mut World, x: i32, z: i32, dir: usize, seed: u32) {
    car(w, Site { x, z, dir }, seed, false);
}

fn car(w: &mut World, p: Site, seed: u32, diagonal: bool) {
    let mut cells = Vec::with_capacity(8);
    footprint(p, diagonal, |q, _, _| cells.push((q.x, q.z)));
    let heading = 2 * p.dir + usize::from(diagonal);
    w.park_car(
        cells,
        p.ground(w) + 1,
        heading as f32 * std::f32::consts::FRAC_PI_4,
        seed,
    );
}

// Midpoints of long, uninterrupted one-way edges in ways.jsonl. Measured
// from the left, use the first of two lanes or second of three/four,
// allowing for cycle lanes as in roads.rs. Headings in eighth turns from N.
const TRAFFIC: &[(i32, i32, usize)] = &[
    (-1297, -108, 6),
    (-800, -87, 6), // University WB
    (-943, 35, 2),
    (-555, 56, 2),
    (-272, 70, 2),
    (87, -42, 1), // W Johnson
    (-636, 955, 4),
    (-636, 1357, 0), // Park
    (-318, 766, 5),
    (-454, 903, 1), // W Washington
    (-3, 766, 7),
    (91, 886, 3), // Proudfit
    (249, 338, 3),
    (321, 123, 7),
    (478, 299, 7), // Bassett and Broom
    (592, -631, 5),
    (971, -975, 5), // Gorham
    (565, -475, 1),
    (881, -761, 1),
    (1056, -918, 1), // E Johnson
    (1099, -522, 5),
    (1393, -766, 1), // E Washington
    (1334, -268, 1), // E Wilson
    (1189, -20, 5),  // John Nolen
];

fn traffic(w: &mut World) -> usize {
    let mut count = 0;
    for &(x, z, heading) in TRAFFIC {
        let p = Site {
            x,
            z,
            dir: heading / 2,
        };
        let diagonal = heading % 2 == 1;
        let y = p.ground(w);
        let mut clear = true;
        // Extend the asphalt check beyond both bumpers, including lamps.
        footprint(p, diagonal, |q, _, _| {
            clear &= (-2..=2).all(|d| {
                let s = q.offset(if diagonal { d } else { 0 }, d);
                s.open(w, y) && s.floor(w) == "gray_concrete"
            });
        });
        if clear {
            car(w, p, hash(x, z), diagonal);
            count += 1;
        }
    }
    count
}

// Two waiting bays on N Lake, split around the existing shade tree.
// The two easternmost rows of pavement remain clear all the way to the curb.
fn intercity(w: &mut World, p: Site) {
    let y = p.ground(w);
    for (start, title) in [(-8, "INTERCITY BUS"), (2, "250 N LAKE ST")] {
        for j in 0..8 {
            let z = p.z + start + j;
            for dx in -1..=1 {
                let x = p.x + dx;
                w.set(x, y, z, "smooth_stone");
                for h in 1..=4 {
                    w.set(x, y + h, z, "air");
                }
                let roof = match (dx, j) {
                    (1, 1..=6) => "black_concrete",
                    (0, 2 | 5) => "ochre_froglight",
                    (0, 1..=6) => "stripped_oak_log[axis=z]",
                    _ => "polished_blackstone_slab",
                };
                w.set(x, y + 4, z, roof);
                if dx == -1 || (dx == 0 && matches!(j, 0 | 7)) {
                    for h in 1..=3 {
                        w.set(
                            x,
                            y + h,
                            z,
                            if dx == -1 && matches!(j, 0 | 4 | 7) {
                                "polished_blackstone"
                            } else {
                                "light_gray_stained_glass"
                            },
                        );
                    }
                } else if dx == 0 && (1..=3).contains(&j) {
                    w.set(x, y + 1, z, "spruce_stairs[facing=west]");
                }
            }
        }
        w.inscription(
            [
                p.x as f64 + 2.025,
                y as f64 + 4.48,
                (p.z + start + 4) as f64,
            ],
            [-90., 0.],
            [2.0, 2.0],
            title,
            "#FFF6DE",
            false,
        );
        w.sign(
            p.x,
            y + 2,
            p.z + start + 4,
            "east",
            ["Madison", "Campus", "Intercity", "Boarding"],
            "birch",
            "black",
        );
    }
}

// Metro's standard fleet, white with a diagonal blue band or blue brow.
// https://www.cityofmadison.com/sites/default/files/metro/images/banners/contact-banner.jpg
fn bus(w: &mut World, origin: Site, display: &str, coach: bool) -> bool {
    for across in 1..=7 {
        for along in [0, -1, 1, -2, 2, -3, 3, -4, 4, -5, 5] {
            let p = origin.offset(-across, along);
            if !bus_cells(p, false)
                .all(|(q, _)| q.open(w, p.ground(w)) && q.floor(w) == "gray_concrete")
            {
                continue;
            }
            let y = p.ground(w);
            draw_bus(w, p, y, false, display, coach);
            // Flush landing pads only on the existing verge at each door.
            for j in [-4, 1] {
                for d in 0..2 {
                    let q = origin.offset(0, along + j + d);
                    if q.usable(w, y)
                        && matches!(
                            q.floor(w),
                            "grass_block" | "stone" | "gravel" | "smooth_stone"
                        )
                    {
                        q.put(w, 0, "smooth_stone");
                    }
                }
            }
            return true;
        }
    }
    false
}

// Like the parked cars, rotate the collision cells with the rendered
// model. Diagonal f and r units are 1/√2 blocks along and across the bus.
// The last row is reserved as clearance in front of the bumper.
fn bus_cells(p: Site, diagonal: bool) -> impl Iterator<Item = (Site, bool)> {
    let (rear, front, left) = if diagonal { (-13, 4, -2) } else { (-9, 3, -1) };
    (rear..=front).flat_map(move |f| {
        (left..=0).filter_map(move |r| {
            let q = if diagonal {
                if (f + r) % 2 != 0 {
                    return None;
                }
                p.offset((f + r) / 2, (f - r) / 2)
            } else {
                p.offset(r, f)
            };
            Some((q, f == front))
        })
    })
}

// These four stops sit on roads that receive their final grade and paint
// after street furniture. Check the finished road beneath the whole body,
// using the front axle position and eighth turns clockwise from north.
pub(crate) fn landmark_buses(w: &mut World) {
    for (x, y, z, heading, display) in [
        (-545, 64, -368, 6, "80 LANGDON"), // #10, Memorial Union
        (-537, 65, -82, 6, "UNIVERSITY"),  // #0200, East Campus Mall
        (315, 66, -243, 1, "28 STATE"),    // #0145, Johnson at State
        (691, 76, -311, 5, "CAPITOL SQ"),  // #10081, Capitol Square
    ] {
        let p = Site {
            x,
            z,
            dir: heading / 2,
        };
        let diagonal = heading % 2 == 1;
        if bus_cells(p, diagonal).all(|(q, _)| {
            w.get(q.x, y, q.z) == "gray_concrete"
                && (1..=5).all(|h| w.get(q.x, y + h, q.z) == "air")
        }) {
            draw_bus(w, p, y, diagonal, display, false);
        } else {
            eprintln!("Bus stop blocked at {x}, {z} ({display})");
        }
    }
}

fn draw_bus(w: &mut World, p: Site, y: i32, diagonal: bool, display: &str, coach: bool) {
    for (q, clearance) in bus_cells(p, diagonal) {
        if !clearance {
            for h in 1..=3 {
                w.set(q.x, y + h, q.z, "barrier");
            }
        }
    }
    let band = p.dir == 3;
    let heading = 2 * p.dir + usize::from(diagonal);
    let yaw = (heading as f32 - 2.) * std::f32::consts::FRAC_PI_4;
    let white = if coach {
        "light_gray_concrete"
    } else {
        "white_concrete"
    };
    let blue = if coach {
        "black_concrete"
    } else {
        "blue_concrete"
    };
    let dark = "black_concrete";
    let mut m = w.model(p.x, y + 1, p.z, yaw, 1.75);
    m.put(white, [-3.5, 0.82, -0.5], [11.94, 1.02, 2.16]);
    m.put("gray_concrete", [-3.5, 1.98, -0.5], [11.87, 1.3, 2.13]);
    m.put(blue, [-3.5, 1.26, -0.5], [11.96, 0.19, 2.18]);
    m.put(
        if band { white } else { blue },
        [-3.5, 2.81, -0.5],
        [11.95, 0.36, 2.16],
    );
    let roof = 2.81 + 0.36 / 2.;
    m.put("smooth_stone", [-5., roof + 0.15, -0.5], [4.8, 0.3, 1.67]);
    m.put(dark, [2.49, 2.75, -0.5], [0.06, 0.46, 2.14]);
    for side in [-1., 1.] {
        let edge = -0.5 + side * 1.07;
        for j in [-7., 0.] {
            m.put(dark, [j, 0.5, edge], [1., 1., 0.22]);
            m.put(
                "polished_andesite",
                [j, 0.5, edge + side * 0.12],
                [0.51, 0.51, 0.06],
            );
        }
        for j in [-9.35, -7.45, -5.55, -3.5, -1.6, 0.3, 2.3] {
            m.put(dark, [j, 1.99, edge], [0.12, 1.27, 0.045]);
        }
        if coach {
            m.put(
                "yellow_terracotta",
                [-3.5, 1.12, edge + side * 0.025],
                [11.87, 0.09, 0.04],
            );
            for j in [-6.1, -4.35, -2.6, -0.85] {
                m.put(
                    "gray_concrete",
                    [j, 0.68, edge + side * 0.025],
                    [0.06, 0.72, 0.04],
                );
            }
        }
        if band {
            m.angled(
                blue,
                [-5.7, 0.79, edge + side * 0.02],
                [1.3, 0.90, 0.04],
                0.,
                -0.35,
            );
        }
        m.put(
            "smooth_quartz",
            [2.49, 0.86, -0.5 + side * 0.75],
            [0.07, 0.23, 0.43],
        );
        m.put(
            "red_concrete",
            [-9.49, 0.86, -0.5 + side * 0.75],
            [0.07, 0.28, 0.26],
        );
    }
    for door in [-4.1, 1.24] {
        if coach && door < 0. {
            continue;
        }
        m.put(dark, [door, 1.42, 0.61], [1.16, 2.32, 0.09]);
        for i in [-0.26, 0.26] {
            m.put("gray_concrete", [door + i, 1.63, 0.67], [0.42, 1.66, 0.04]);
        }
    }
    let (dz, dx) = f64::from(yaw).sin_cos();
    w.inscription(
        [
            p.x as f64 + 0.5 + 2.54 * dx + 0.5 * dz,
            y as f64 + 3.59,
            p.z as f64 + 0.5 + 2.54 * dz - 0.5 * dx,
        ],
        [yaw.to_degrees() - 90., 0.],
        [1.12, 1.12],
        display,
        "#FFB332",
        false,
    );
    eprintln!(
        "Metro bus front at {}, {} ({display})",
        p.x + (2. * dx).round() as i32,
        p.z + (2. * dz).round() as i32,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metro_signs_preserve_stop_and_route_ids() {
        let busy = serde_json::json!({"ref":"0432","name":"University & N Mills (WB)"});
        assert_eq!(
            stop_lines(&busy),
            ["METRO #0432", "28 38 65 C1", "C2 D1 D2 J", "O R1 R2"]
        );
        let unnamed = serde_json::json!({"name":"S Park & Erin (SB)"});
        assert_eq!(
            stop_lines(&unnamed),
            ["METRO", "Bus Stop", "Southbound", "75 B O"]
        );
        let unknown = serde_json::json!({"ref":"0564"});
        assert_eq!(stop_lines(&unknown), ["METRO #0564", "Bus Stop", "", ""]);
    }

    #[test]
    fn bus_barriers_follow_the_rotated_body() {
        for heading in 0..8 {
            let p = Site {
                x: 0,
                z: 0,
                dir: heading / 2,
            };
            let (sin, cos) = ((heading as f64 - 2.) * std::f64::consts::FRAC_PI_4).sin_cos();
            let mut body = std::collections::HashSet::new();
            let mut clearance = 0;
            for (q, ahead) in bus_cells(p, heading % 2 == 1) {
                if ahead {
                    assert!(q.x as f64 * cos + q.z as f64 * sin > 2.5);
                    clearance += 1;
                } else {
                    assert!(body.insert((q.x, q.z)));
                }
            }
            assert_eq!(clearance, 2);
            // Test cell centres against the model's 11.94 by 2.16 body.
            for x in -10..=10 {
                for z in -10..=10 {
                    let u = x as f64 * cos + z as f64 * sin;
                    let v = z as f64 * cos - x as f64 * sin;
                    assert_eq!(
                        body.contains(&(x, z)),
                        (u + 3.5).abs() < 5.97 && (v + 0.5).abs() < 1.08
                    );
                }
            }
        }
    }

    #[test]
    fn rotated_cars() {
        for heading in 0..8 {
            let p = Site {
                x: 0,
                z: 0,
                dir: heading / 2,
            };
            let mut cells = std::collections::HashSet::new();
            let mut tires = 0;
            footprint(p, heading % 2 == 1, |q, f, wheel| {
                assert!(cells.insert((q.x, q.z)));
                if wheel {
                    assert_eq!(f.abs(), 2);
                    tires += 1;
                }
            });
            assert_eq!(tires, 4);
            assert_eq!(cells.len(), 8);
        }
    }

    #[test]
    #[ignore = "requires data/ways.jsonl from scripts/fetch.sh"]
    fn arterial_sites_follow_multilane_oneways() {
        let ways = std::fs::read_to_string("data/ways.jsonl").unwrap();
        let mut matched = std::collections::HashSet::new();
        for line in ways.lines().filter(|l| l.contains("\"oneway\":\"yes\"")) {
            let v: Value = serde_json::from_str(line).unwrap();
            let t = &v["tags"];
            if !matches!(
                t["highway"].as_str(),
                Some("primary" | "secondary" | "tertiary" | "trunk")
            ) || !matches!(t["lanes"].as_str(), Some("2" | "3" | "4"))
            {
                continue;
            }
            let points: Vec<[f64; 2]> = serde_json::from_value(v["points"].clone()).unwrap();
            for edge in points.windows(2) {
                let [x, z] = edge[0];
                let dx = edge[1][0] - x;
                let dz = edge[1][1] - z;
                if dx.hypot(dz) < 47. {
                    continue;
                }
                let heading = (dx.atan2(-dz).to_degrees() / 45.).round() as i32;
                for &(a, b, h) in TRAFFIC {
                    if (a as f64 - x - dx / 2.).hypot(b as f64 - z - dz / 2.) < 3.5
                        && heading.rem_euclid(8) == h as i32
                    {
                        matched.insert((a, b));
                    }
                }
            }
        }
        for &(x, z, _) in TRAFFIC {
            assert!(matched.contains(&(x, z)), "{x} {z}");
        }
    }
}
