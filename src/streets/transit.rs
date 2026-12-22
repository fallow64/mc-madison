//! Metro Rapid A, Madison BCycle and public bike parking. Run after buildings and streetlife.
//! These four OSM platforms are polygons, so streetlife's point-stop pass
//! leaves them alone. Their building tags do generate generic canopy roofs.
use crate::World;

fn paving(b: &str) -> bool {
    matches!(
        b,
        "smooth_stone"
            | "polished_andesite"
            | "stone_bricks"
            | "bricks"
            | "grass_block"
            | "moss_block"
            | "stone"
            | "gravel"
    )
}

// Identify the two-layer roof and optional posts made by buildings::build.
// Do not clear unrelated street furniture even within the shelter bounds.
fn canopy(w: &World, x: i32, z: i32) -> Option<i32> {
    let g = w.ground(x, z);
    (g + 3..=g + 5).find(|&y| {
        matches!(
            w.get(x, y, z),
            "deepslate_tiles" | "polished_tuff" | "deepslate_bricks" | "gray_terracotta"
        ) && matches!(
            w.get(x, y - 1, z),
            "smooth_quartz" | "smooth_sandstone" | "polished_andesite"
        ) && (g + 1..y - 1).all(|h| matches!(w.get(x, h, z), "air" | "polished_andesite"))
    })
}

fn station(w: &mut World, name: &str, start: i32, curb: i32, east: bool, diagonal: bool) -> bool {
    // From west to east, first row is the unobstructed boarding edge.
    let back = if east { 1 } else { -1 };
    let edge = |i: i32| curb + if diagonal { i.div_euclid(4) } else { 0 };
    let face = if east { "north" } else { "south" };
    let seat = if east {
        "oak_stairs[facing=south]"
    } else {
        "oak_stairs[facing=north]"
    };
    let mut floor = 0;
    for i in 0..18 {
        for d in 0..3 {
            let (x, z) = (start + i, edge(i) + d * back);
            let g = w.ground(x, z);
            if !paving(w.get(x, g, z))
                || (canopy(w, x, z).is_none() && (1..=5).any(|h| w.get(x, g + h, z) != "air"))
            {
                return false;
            }
            floor = floor.max(g);
        }
    }
    // The scanned polygon ends can extend a cell beyond the straightened bays.
    for i in -1..=18 {
        for d in -2..=4 {
            let (x, z) = (start + i, edge(i) + d * back);
            if let Some(y) = canopy(w, x, z) {
                for h in w.ground(x, z) + 1..=y {
                    w.set(x, h, z, "air");
                }
            }
        }
    }
    let roof = floor + 4;
    let steel = "polished_blackstone";
    for i in 0..18 {
        let (x, z) = (start + i, edge(i));
        let mullion = matches!(i, 0 | 4 | 8 | 9 | 13 | 17);
        for d in 0..3 {
            let v = z + d * back;
            let g = w.ground(x, v);
            w.set(
                x,
                g,
                v,
                if d == 0 {
                    "yellow_terracotta"
                } else if mullion {
                    "polished_andesite"
                } else {
                    "smooth_stone"
                },
            );
            // Dark perimeter fascia, wood soffit with inset lights and skylights.
            let panel = match (d, i) {
                (1, 2 | 6 | 11 | 15) => "sea_lantern",
                (1, 3 | 5 | 12 | 14) => "light_blue_stained_glass",
                (1, 1..=16) => "stripped_oak_log[axis=x]",
                _ => "polished_blackstone_slab",
            };
            w.set(x, roof, v, panel);
            if d == 2 && !matches!(i, 5 | 6 | 11 | 12) {
                for h in g + 1..roof {
                    w.set(
                        x,
                        h,
                        v,
                        if mullion {
                            steel
                        } else {
                            "light_blue_stained_glass"
                        },
                    );
                }
            }
        }
        let v = z + back;
        let g = w.ground(x, v);
        match i {
            2..=3 | 14..=15 => w.set(x, g + 1, v, seat),
            0 | 17 => {
                for h in g + 1..roof {
                    w.set(x, h, v, "glass");
                }
            }
            8 => {
                w.set(x, g + 1, v, "gray_concrete");
                w.set(x, g + 2, v, "blue_concrete");
                w.sign(
                    x,
                    g + 2,
                    z,
                    face,
                    ["METRO", "Fast Fare", "TICKETS", ""],
                    "warped",
                    "white",
                );
            }
            _ => {}
        }
        if matches!(i, 1 | 8 | 16) {
            let lines = if i == 8 {
                [
                    "RAPID A",
                    if east { "Eastbound" } else { "Westbound" },
                    if east { "Sun Prairie" } else { "Junction" },
                    "",
                ]
            } else {
                ["( m )", name, "Rapid A", ""]
            };
            w.set(x, roof - 1, v, steel);
            w.sign(x, roof - 1, z, face, lines, "dark_oak", "white");
        }
    }
    true
}

const DIR: [(i32, i32, &str); 4] = [
    (0, -1, "north"),
    (1, 0, "east"),
    (0, 1, "south"),
    (-1, 0, "west"),
];

// OSM amenity=bicycle_rental, network=Madison BCycle in ways.jsonl.
// Rounded point or centre of the mapped dock bounds. Central Library and
// Peace Park retain the City OPEN_DATA_TRANS/MapServer/9 existing-site
// coordinates for better clearance. Labels fit one kiosk sign line.
const DOCKS: &[(i32, i32, &str)] = &[
    (-1180, 42, "Union South"),
    (457, -92, "Central Lib"),
    (72, -283, "Peace Park"),
    (864, -90, "MLK & Main"),
    (812, -848, "Madison Park"),
    (813, -489, "Webster St"),
    (484, -635, "Mansion Hill"),
    (340, 859, "Brittingham"),
    (-359, 180, "Dayton/Lake"),
    (-1545, -444, "Babcock Dr"),
    (-867, 99, "Mills/Clymer"),
    (-1037, -406, "Observatory"),
    (-889, 814, "Mills/Mound"),
    (512, 615, "Tennis Cts"),
    (242, 463, "517 W Main"),
    (-576, -496, "Memorial U"),
    (-1056, -130, "Charter St"),
    (664, -316, "Wisconsin"),
    (-1703, 519, "S Breese"),
    (538, -236, "Ian's Pizza"),
    (755, -4, "S Hamilton"),
    (-75, -63, "Bassett St"),
    (944, 63, "Wilson/MLK"),
    (-259, -229, "Hawthorne"),
    (-480, 45, "E Campus"),
    (-320, -35, "Lake St"),
    (-281, -344, "Langdon St"),
    (439, -190, "Fairchild"),
    (-823, -361, "Bascom Hall"),
    (-658, 335, "Park/Spring"),
    (1462, -265, "Law Park"),
    (-490, -255, "Library Mall"),
    (-93, 593, "Regent St"),
    (896, -348, "E Wash"),
];

type Paths = std::collections::HashSet<(i32, i32)>;
type Point = [f64; 2];

// Sidewalks and plazas share materials. Keep the through route open even
// on wide paving, sampling at half-metre intervals on diagonals.
fn reserve(paths: &mut Paths, points: &[Point]) {
    for pair in points.windows(2) {
        let [x, z] = pair[0];
        let (dx, dz) = (pair[1][0] - x, pair[1][1] - z);
        let n = (2. * dx.hypot(dz)).ceil().max(1.) as i32;
        for i in 0..=n {
            let t = i as f64 / n as f64;
            let (u, v) = ((x + t * dx).round() as i32, (z + t * dz).round() as i32);
            for a in -1..=1 {
                for b in -1..=1 {
                    paths.insert((u + a, v + b));
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Row {
    x: i32,
    z: i32,
    dir: usize,
}

impl Row {
    fn at(self, i: i32, j: i32) -> (i32, i32) {
        let (dx, dz, _) = DIR[self.dir];
        (self.x - i * dz + j * dx, self.z + i * dx + j * dz)
    }

    // Two deep, plus a full two-block aisle and a buffer on the other
    // three sides. Match streetlife's spawn, Capitol and Terrace exclusions.
    fn fits(self, w: &World, paths: &Paths, width: i32, beside_rack: bool) -> bool {
        let y = w.ground(self.x, self.z);
        // A bike beside a point rack also needs a parallel passing lane.
        let side = width + i32::from(beside_rack);
        (-1..=side).all(|i| {
            (-1..=3).all(|j| {
                let (x, z) = self.at(i, j);
                crate::inside(x, z)
                    && x * x + z * z > 48 * 48
                    && (x - 754).abs() + (z + 196).abs() > 158
                    && !((-555..=-440).contains(&x) && (-505..=-425).contains(&z))
                    && w.ground(x, z) == y
                    && paving(w.get(x, y, z))
                    && (!(0..width).contains(&i)
                        || !(0..2).contains(&j)
                        || !paths.contains(&(x, z)))
                    && (1..=5).all(|h| {
                        w.get(x, y + h, z) == "air"
                            || (beside_rack && i == -1 && (0..2).contains(&j) && h == 1)
                    })
            })
        })
    }

    fn reserve_aisle(self, paths: &mut Paths, width: i32) {
        for i in 0..width {
            for j in 2..=3 {
                paths.insert(self.at(i, j));
            }
        }
    }

    fn bike(self, w: &mut World, i: i32, paint: &'static str) {
        let (x, z) = self.at(i, 0);
        let (u, v) = self.at(i, 1);
        let y = w.ground(x, z) + 1;
        w.set(x, y, z, "barrier");
        w.set(u, y, v, "barrier");
        let mut m = w.model(
            x,
            y,
            z,
            (self.dir as f32 - 1.) * std::f32::consts::FRAC_PI_2,
            0.85,
        );
        // The record fills 15 by 10 pixels in 26.3. Scale both axes to a 68 cm tire.
        for axle in [-0.07, 1.07] {
            m.put("music_disc_13", [axle, 0.34, 0.], [0.725, 1.088, 1.35]);
        }
        for (a, b) in [
            ([-0.07, 0.34], [0.32, 0.85]),
            ([-0.07, 0.34], [0.46, 0.32]),
            ([0.46, 0.32], [0.30, 0.93]),
            ([0.46, 0.32], [0.91, 0.82]),
            ([0.32, 0.82], [0.91, 0.82]),
            ([1.07, 0.34], [0.85, 1.06]),
        ] {
            m.rod(paint, a, b, 0., 0.07);
        }
        m.put("black_concrete", [0.29, 0.96, 0.], [0.28, 0.085, 0.17]);
        m.put("black_concrete", [0.85, 1.08, 0.], [0.065, 0.065, 0.56]);
        if paint == "white_concrete" {
            m.put("red_concrete", [0.02, 0.79, 0.], [0.45, 0.13, 0.18]);
            m.put("gray_concrete", [1.12, 0.92, 0.], [0.32, 0.24, 0.37]);
        }
    }

    fn pedestal(self, w: &mut World, i: i32) {
        let (x, z) = self.at(i, 0);
        let y = w.ground(x, z) + 1;
        w.set(x, y, z, "barrier");
        let mut m = w.model(
            x,
            y,
            z,
            (self.dir as f32 - 1.) * std::f32::consts::FRAC_PI_2,
            0.85,
        );
        m.put("gray_concrete", [0., 0.05, 0.], [0.55, 0.1, 0.94]);
        m.put("polished_andesite", [0., 0.42, 0.26], [0.26, 0.78, 0.16]);
        m.put("red_concrete", [0., 0.85, 0.26], [0.29, 0.13, 0.19]);
    }
}

fn dock(w: &mut World, paths: &mut Paths, x: i32, z: i32, name: &str) -> bool {
    // Use a shorter bank on tight streets. Never flatten a slope or
    // replace the surveyed ground to get a station to fit.
    for width in [7, 4] {
        let mut best = None;
        for dir in 0..4 {
            for a in -4..=4 {
                for b in -4..=4 {
                    let center = Row {
                        x: x + a,
                        z: z + b,
                        dir,
                    };
                    let (u, v) = center.at(-width / 2, 0);
                    let row = Row { x: u, z: v, dir };
                    let mut score = a * a + b * b;
                    if score > 16 || !row.fits(w, paths, width, false) {
                        continue;
                    }
                    for i in 0..width {
                        let (p, q) = row.at(i, 0);
                        if matches!(w.get(p, w.ground(p, q), q), "grass_block" | "moss_block") {
                            score += 2
                        }
                    }
                    if best.is_none_or(|(cost, _)| score < cost) {
                        best = Some((score, row))
                    }
                }
            }
        }
        let Some((_, row)) = best else { continue };
        row.reserve_aisle(paths, width);
        let y = w.ground(row.x, row.z);
        w.set(row.x, y + 1, row.z, "polished_blackstone");
        w.set(row.x, y + 2, row.z, "red_concrete");
        let (u, v) = row.at(0, 1);
        w.sign(
            u,
            y + 2,
            v,
            DIR[row.dir].2,
            ["MADISON", "BCycle", name, "E-BIKES"],
            "crimson",
            "white",
        );
        for i in 1..width {
            row.pedestal(w, i);
            if i % 2 == 1 {
                row.bike(w, i, "white_concrete");
            }
        }
        return true;
    }
    false
}

fn contains(ring: &[Point], (x, z): (i32, i32)) -> bool {
    let (x, z) = (x as f64, z as f64);
    ring.windows(2)
        .filter(|pair| {
            let [a, b] = pair[0];
            let [c, d] = pair[1];
            (b > z) != (d > z) && x < a + (c - a) * (z - b) / (d - b)
        })
        .count()
        % 2
        == 1
}

// streetlife already places the two connected bars at point features.
// Find that exact pair and park alongside it, leaving the aisle clear.
fn point_bike(w: &mut World, paths: &mut Paths, x: i32, z: i32) -> bool {
    for dir in 0..4 {
        let left = format!("iron_bars[{}=true]", DIR[(dir + 2) % 4].2);
        let right = format!("iron_bars[{}=true]", DIR[dir].2);
        for a in -2..=2 {
            for b in -2..=2 {
                let rack = Row {
                    x: x + a,
                    z: z + b,
                    dir,
                };
                let y = w.ground(rack.x, rack.z);
                let (u, v) = rack.at(0, 1);
                if w.get(rack.x, y + 1, rack.z) != right || w.get(u, y + 1, v) != left {
                    continue;
                }
                let (p, q) = rack.at(1, 0);
                // The existing rack occupies the left buffer.
                let row = Row { x: p, z: q, dir };
                if row.fits(w, paths, 1, true) {
                    row.reserve_aisle(paths, 1);
                    for i in 1..=2 {
                        for j in 0..2 {
                            paths.insert(row.at(i, j));
                        }
                    }
                    row.bike(w, 0, "cyan_concrete");
                    return true;
                }
            }
        }
    }
    false
}

// Repeat pairs along the long axis of a mapped corral. Both ends of
// each hoop and any bike must be in the actual polygon, including at
// concave corners. One pair represents up to four spaces.
fn corral(w: &mut World, paths: &mut Paths, ring: &[Point], capacity: usize) -> (usize, usize) {
    let bounds = |i: usize| {
        let min = ring.iter().map(|p| p[i].ceil() as i32).min().unwrap();
        let max = ring.iter().map(|p| p[i].floor() as i32).max().unwrap();
        (min, max)
    };
    let (x0, x1) = bounds(0);
    let (z0, z1) = bounds(1);
    let (mut racks, mut bikes) = (0, 0);
    let dir = if x1 - x0 > z1 - z0 { 0 } else { 1 };
    for z in z0..=z1 {
        for x in x0..=x1 {
            if racks >= capacity.div_ceil(4) {
                return (racks, bikes);
            }
            let row = Row { x, z, dir };
            if !contains(ring, (x, z)) || !contains(ring, row.at(0, 1)) {
                continue;
            }
            let bike = (x + 3 * z).rem_euclid(4) == 0
                && (0..2).all(|j| contains(ring, row.at(1, j)))
                && row.fits(w, paths, 2, false);
            if !bike && !row.fits(w, paths, 1, false) {
                continue;
            }
            let y = w.ground(x, z);
            for j in 0..2 {
                let (u, v) = row.at(0, j);
                let face = DIR[(dir + 2 * j as usize) % 4].2;
                w.set(u, y + 1, v, &format!("iron_bars[{face}=true]"));
            }
            row.reserve_aisle(paths, 1 + i32::from(bike));
            racks += 1;
            if bike {
                row.bike(
                    w,
                    1,
                    if bikes % 2 == 0 {
                        "orange_concrete"
                    } else {
                        "cyan_concrete"
                    },
                );
                bikes += 1;
            }
        }
    }
    (racks, bikes)
}

fn bicycles(w: &mut World) {
    let mut paths = Paths::new();
    let mut sites = Vec::new();
    let ways = std::fs::read_to_string("data/ways.jsonl").unwrap();
    for line in ways
        .lines()
        .filter(|l| l.contains("\"bicycle_parking\"") || l.contains("\"highway\""))
    {
        let mut v: serde_json::Value = serde_json::from_str(line).unwrap();
        let t = v["tags"].take();
        let path = matches!(
            t["highway"].as_str(),
            Some("footway" | "cycleway" | "pedestrian" | "path" | "steps" | "bridleway")
        );
        if !path
            && (t["amenity"] != "bicycle_parking"
                || t["indoor"] == "yes"
                || matches!(t["access"].as_str(), Some("no" | "private"))
                || matches!(t["covered"].as_str(), Some("yes" | "partially"))
                || matches!(t["bicycle_parking"].as_str(), Some("shed" | "lockers")))
        {
            continue;
        }
        let points: Vec<Point> = serde_json::from_value(v["points"].take()).unwrap();
        if path {
            reserve(&mut paths, &points);
        } else if points
            .iter()
            .any(|p| crate::inside(p[0].round() as i32, p[1].round() as i32))
        {
            let capacity = t["capacity"]
                .as_str()
                .and_then(|s| s.parse().ok())
                .unwrap_or(usize::MAX);
            sites.push((points, capacity));
        }
    }
    let docks = DOCKS
        .iter()
        .filter(|&&(x, z, name)| dock(w, &mut paths, x, z, name))
        .count();
    let (mut racks, mut bikes) = (0, 0);
    for (points, capacity) in sites {
        if let &[p] = points.as_slice() {
            let [x, z] = p.map(|a| a.round() as i32);
            if (x + 2 * z).rem_euclid(3) == 0 && point_bike(w, &mut paths, x, z) {
                bikes += 1
            }
        } else if points.len() >= 4 && points.first() == points.last() {
            let (r, b) = corral(w, &mut paths, &points, capacity);
            racks += r;
            bikes += b;
        }
    }
    eprintln!(
        "Bicycles: {docks}/{} BCycle docks, {racks} additional racks, {bikes} private bikes",
        DOCKS.len()
    );
}

pub fn detail(w: &mut World) {
    // Surveyed OSM shelter footprints on University and W Johnson, checked
    // against Madison OPEN_DATA_TRANS layers 27/28. Avoid median stop lanes.
    let mut stations = 0;
    for (name, x, z, east, diagonal) in [
        ("East Campus", -501, -83, false, false),
        ("East Campus", -448, 70, true, false),
        ("Orchard", -1122, -111, false, false),
        ("Orchard", -1131, 30, true, true),
    ] {
        stations += usize::from(station(w, name, x, z, east, diagonal));
    }
    eprintln!("Transit: {stations} Rapid A platforms");
    bicycles(w);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concave_corral_excludes_cutout() {
        let ring = [
            [0., 0.],
            [8., 0.],
            [8., 2.],
            [2., 2.],
            [2., 6.],
            [0., 6.],
            [0., 0.],
        ];
        assert!(contains(&ring, (1, 4)));
        assert!(contains(&ring, (6, 1)));
        assert!(!contains(&ring, (6, 4)));
    }

    #[test]
    fn diagonal_route_and_rotated_aisles_stay_open() {
        let mut paths = Paths::new();
        reserve(&mut paths, &[[-5., -5.], [5., 5.]]);
        for i in -5..=5 {
            assert!(paths.contains(&(i, i + 1)));
            assert!(paths.contains(&(i, i - 1)));
        }
        for dir in 0..4 {
            let row = Row { x: 50, z: 50, dir };
            paths.clear();
            row.reserve_aisle(&mut paths, 4);
            assert_eq!(paths.len(), 8);
            for i in 0..4 {
                for j in 0..4 {
                    assert_eq!(paths.contains(&row.at(i, j)), j >= 2);
                }
            }
        }
    }
}
