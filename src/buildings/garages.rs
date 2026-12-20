//! Public parking decks. Surveyed OSM envelopes and driveway endpoints,
//! street and roof samples. Interior circulation and occupancy are
//! illustrative. City gates checked against cityofmadison.com/parking/
//! garages-lots/{state-street-capitol,capitol-square-north,overture-center}-garage.
use crate::{World, buildings::raster};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{BufRead, BufReader},
};

type Point = (i32, i32);
// Outward normal in the local street grid. Downtown +u runs southeast,
// +v southwest. The two campus sites are near cardinal.
struct Gate(Point, Point, i32);
struct Site {
    name: &'static str,
    title: &'static str,
    origin: Point,
    base: i32,
    rises: i32,
    pier: &'static str,
    belt: &'static str,
    // Inboard corner (u,v) and crown of the taller roof housings.
    head: Option<(i32, i32, i32)>,
    gates: &'static [Gate],
}
const SITES: &[Site] = &[
    Site {
        name: "State Street Capitol Ramp",
        title: "STATE STREET CAPITOL",
        origin: (437, -290),
        base: 70,
        rises: 4,
        pier: "bricks",
        belt: "smooth_sandstone",
        head: Some((33, -18, 97)),
        gates: &[
            Gate((453, -318), (0, -1), 70),
            Gate((467, -302), (0, -1), 71),
            Gate((392, -305), (-1, 0), 68),
            Gate((446, -244), (1, 0), 70),
        ],
    },
    Site {
        name: "Overture Center Ramp",
        title: "OVERTURE CENTER",
        origin: (331, -59),
        base: 63,
        rises: 5,
        pier: "polished_granite",
        belt: "smooth_stone",
        head: Some((31, -12, 91)),
        gates: &[Gate((302, -87), (-1, 0), 63), Gate((358, -30), (1, 0), 63)],
    },
    Site {
        name: "Capitol Square North Garage",
        title: "CAPITOL SQUARE NORTH",
        origin: (843, -519),
        base: 64,
        rises: 3,
        pier: "smooth_sandstone",
        belt: "polished_andesite",
        head: None,
        gates: &[
            Gate((829, -483), (0, 1), 72),
            Gate((872, -540), (0, -1), 67),
            Gate((797, -518), (0, 1), 69),
            Gate((889, -510), (1, 0), 71),
        ],
    },
    Site {
        name: "Southeast Campus Ramp",
        title: "46   SOUTHEAST CAMPUS",
        origin: (-269, 38),
        base: 62,
        rises: 4,
        pier: "bricks",
        belt: "smooth_stone",
        head: Some((45, 9, 85)),
        gates: &[Gate((-321, 29), (-1, 0), 63), Gate((-218, 32), (1, 0), 61)],
    },
    Site {
        name: "University Avenue Ramp",
        title: "20   UNIVERSITY AVE",
        origin: (-1251, -191),
        base: 67,
        rises: 5,
        pier: "red_terracotta",
        belt: "smooth_sandstone",
        head: None,
        gates: &[Gate((-1236, -172), (0, 1), 67)],
    },
];

const LIGHT: &str = "sea_lantern";
const ROAD: &str = "light_gray_concrete";
const GLASS: &str = "light_blue_stained_glass";
const AIR: &str = "air";
const WHITE: &str = "white_concrete";
const GOLD: &str = "yellow_concrete";

impl Site {
    fn axis(&self) -> (f64, f64) {
        if self.origin.0 > 0 {
            (0.677, 0.736)
        } else {
            (1., 0.)
        }
    }
    fn local(&self, x: i32, z: i32) -> Point {
        let (c, s) = self.axis();
        let (a, b) = ((x - self.origin.0) as f64, (z - self.origin.1) as f64);
        (
            (a * c + b * s).round() as i32,
            (b * c - a * s).round() as i32,
        )
    }
    fn top(&self) -> i32 {
        self.base + 4 * self.rises
    }
    fn fascia(&self) -> &'static str {
        if self.origin.0 > 0 {
            "blue_concrete"
        } else {
            "red_concrete"
        }
    }

    fn build(&self, w: &mut World, mut ring: Vec<[f64; 2]>) {
        if ring.first() != ring.last() {
            ring.push(ring[0]);
        }
        let mut cells = BTreeSet::new();
        let mut cuts = Vec::new();
        for z in self.origin.1 - 65..=self.origin.1 + 65 {
            raster(std::slice::from_ref(&ring), z, &mut cuts);
            for pair in cuts.chunks_exact(2) {
                cells.extend((pair[0]..pair[1]).map(|x| (x, z)));
            }
        }
        let edge = |x, z| {
            [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)]
                .into_iter()
                .any(|p| !cells.contains(&p))
        };
        let top = self.top();
        let mut bays = BTreeMap::new();
        let wide = self.gates.len() == 4;
        let limit = if self.name == "Southeast Campus Ramp" {
            36
        } else {
            28
        };
        let first = self.base;
        for &(x, z) in &cells {
            let (u, v) = self.local(x, z);
            let g = w.ground(x, z);
            for h in g.min(self.base)..=top + 12 {
                w.set(x, h, z, if h < self.base { "stone_bricks" } else { AIR });
            }
            let rim = edge(x, z);

            // The east elevator housings rise above the open deck. A
            // glazed vertical reveal faces the street between brick piers.
            if let Some((start, end, cap)) = self.head {
                let south = end > 0;
                if u >= start && (if south { v >= end } else { v <= end }) {
                    for h in first..=cap {
                        let jamb = u == start || v == end;
                        let block = if h == cap {
                            "smooth_stone_slab"
                        } else if h == cap - 1 || h <= top && (h - first) % 4 == 0 {
                            self.belt
                        } else if jamb || h >= cap - 3 {
                            self.pier
                        } else if rim && matches!(u - start, 2..=4) {
                            GLASS
                        } else if !rim && (h - first) % 4 == 3 {
                            LIGHT
                        } else if rim {
                            self.pier
                        } else {
                            AIR
                        };
                        w.set(x, h, z, block);
                    }
                    continue;
                }
            }
            // A stacked 28 m run. Eight half steps gain one deck. Solid
            // cheek walls retain each opening including the open roof.
            if u.abs() <= 14 && v.abs() <= 4 {
                if v.abs() == 4 {
                    for h in first..=top + 1 {
                        w.set(
                            x,
                            h,
                            z,
                            if h == top + 1 {
                                "polished_andesite_slab"
                            } else if (h - first) % 4 == 2 && u % 7 == 0 {
                                LIGHT
                            } else if (h - first) % 4 == 1 {
                                GOLD
                            } else {
                                "polished_andesite"
                            },
                        );
                    }
                } else {
                    let rise = ((u + 14) * 8 + 14) / 28;
                    for i in 0..self.rises {
                        let y = first + 4 * i + rise / 2;
                        w.set(x, y, z, if v.abs() == 3 { GOLD } else { "andesite" });
                        if rise % 2 == 1 {
                            w.set(x, y + 1, z, "andesite_slab");
                        }
                    }
                    for h in first..first + rise / 2 {
                        w.set(x, h, z, "stone");
                    }
                }
                continue;
            }

            let long_side = if wide { 28 } else { 15 };
            let along = if v.abs() >= long_side { u } else { v };
            let bay = along.rem_euclid(8);
            let post = rim && bay <= 1;
            let column = u.rem_euclid(8) == 0 && matches!(v.abs(), 14 | 25);
            let screen = rim && along.rem_euclid(32) >= 28;
            let row = v.abs();
            let stall =
                u.abs() <= limit && ((11..=15).contains(&row) || wide && (21..=25).contains(&row));
            if stall && matches!(u.rem_euclid(4), 1 | 2) && row % 10 <= 4 {
                bays.entry((u.div_euclid(4), v.signum(), row / 10))
                    .or_insert_with(Vec::new)
                    .push((x, z, row % 10));
            }
            for i in 0..=self.rises {
                let y = first + 4 * i;
                let palette = [
                    "cyan_terracotta",
                    "blue_terracotta",
                    "orange_terracotta",
                    "green_terracotta",
                    "red_terracotta",
                    "yellow_terracotta",
                ];
                let stripe = stall && u.rem_euclid(4) == 0;
                let ceiling = i > 0 && u.rem_euclid(8) <= 1 && row % 9 == 7;
                w.set(
                    x,
                    y,
                    z,
                    if rim {
                        self.belt
                    } else if stripe {
                        WHITE
                    } else if ceiling {
                        LIGHT
                    } else if v == 0 && u.abs() <= 22 && u.rem_euclid(5) < 3 {
                        GOLD
                    } else {
                        ROAD
                    },
                );
                if rim {
                    // Recessed open slots, alternating glazed screens and
                    // deep masonry fins. Solid retaining wall on uphill side.
                    for h in y + 1..=if y == top { y + 1 } else { y + 3 } {
                        let block = if post {
                            self.pier
                        } else if h <= g || h == y + 1 {
                            self.belt
                        } else if screen {
                            if bay == 7 { "gray_concrete" } else { GLASS }
                        } else {
                            AIR
                        };
                        w.set(x, h, z, block);
                    }
                } else if column && y < top {
                    for h in 1..=3 {
                        w.set(
                            x,
                            y + h,
                            z,
                            if h == 2 {
                                palette[i as usize]
                            } else {
                                "smooth_stone"
                            },
                        );
                    }
                }
            }
            if u == -15 && v.abs() <= 4 {
                w.set(x, top + 1, z, "polished_andesite");
            }
        }
        for gate in self.gates {
            self.entry(w, &cells, gate);
        }
        self.stair(w, &cells);
        // Leave the full stall empty if a gate, the stair core or an inset
        // wall intersects any part of a car. Keep lights off the drive aisles.
        for ((n, side, row), spots) in bays {
            if !(6..=10).contains(&spots.len()) {
                continue;
            }
            for i in 0..=self.rises {
                let y = first + 4 * i;
                let seed = (n * 53 + side * 17 + i * 71 + first + row * 13).rem_euclid(97);
                if seed >= if y == top { 29 } else { 54 } {
                    continue;
                }
                if spots.iter().all(|&(x, z, _)| {
                    w.get(x, y, z) == ROAD && (1..=3).all(|h| w.get(x, y + h, z) == AIR)
                }) {
                    for &(x, z, end) in &spots {
                        car(w, x, y, z, end, seed);
                    }
                }
            }
        }
        let (c, s) = self.axis();
        for u in [-24., -8., 8., 24.] {
            for v in [-14., 14.] {
                let x = self.origin.0 + (u * c - v * s).round() as i32;
                let z = self.origin.1 + (u * s + v * c).round() as i32;
                if cells.contains(&(x, z))
                    && w.get(x, top, z) == WHITE
                    && (1..=6).all(|h| w.get(x, top + h, z) == AIR)
                {
                    for h in 1..=4 {
                        w.set(x, top + h, z, "nether_brick_fence")
                    }
                    w.set(x, top + 5, z, LIGHT);
                    w.set(x, top + 6, z, "polished_blackstone_slab");
                }
            }
        }
    }
    // Up to two metres separate the driveway apron and deck on the hill.
    // Match the street before changing grade inside the building line.
    fn entry(&self, w: &mut World, cells: &BTreeSet<Point>, &Gate((x, z), (a, b), street): &Gate) {
        let (p, q) = self.local(x, z);
        let y = self.base + 4 * ((street - self.base + 2) / 4);
        for &(xx, zz) in cells {
            let (u, v) = self.local(xx, zz);
            let d = (p - u) * a + (q - v) * b;
            let side = (q - v) * a - (p - u) * b;
            if !(-1..=10).contains(&d) || side.abs() > 5 {
                continue;
            }
            let halves = (2 * (street - y) * (9 - d).clamp(0, 8)).div_euclid(8);
            let floor = y + halves.div_euclid(2);
            let odd = halves.rem_euclid(2) == 1;
            for h in y.min(floor)..=y + 3 {
                let block = if h < floor {
                    "stone"
                } else if h == floor {
                    if side.abs() == 4 {
                        GOLD
                    } else {
                        "gray_concrete"
                    }
                } else if h == floor + 1 && odd {
                    "polished_deepslate_slab"
                } else if side.abs() == 5 && d <= 2 {
                    self.pier
                } else if d == 2 && side == 0 && h <= floor + 2 {
                    if h == floor + 2 {
                        "black_concrete"
                    } else {
                        GOLD
                    }
                } else {
                    AIR
                };
                w.set(xx, h, zz, block);
            }
            if d <= 2 {
                w.set(
                    xx,
                    y + 4,
                    zz,
                    if d == 2 && side.abs() == 2 {
                        LIGHT
                    } else {
                        self.fascia()
                    },
                );
            }
        }
        let (c, s) = self.axis();
        let (nx, nz) = (c * a as f64 - s * b as f64, s * a as f64 + c * b as f64);
        w.inscription(
            [
                x as f64 + 0.5 + nx * 1.55,
                y as f64 + 4.12,
                z as f64 + 0.5 + nz * 1.55,
            ],
            [(-nx).atan2(nz).to_degrees() as f32, 0.],
            [2.15, 3.1],
            &format!("P   {}", self.title),
            "#FFFFFF",
            false,
        );
    }

    // Straight flights with a return passage alongside. Doors at both
    // landings keep the stairs useful even with cars in the next row.
    fn stair(&self, w: &mut World, cells: &BTreeSet<Point>) {
        let (c, s) = self.axis();
        let x = self.origin.0 + (-24. * c + 10. * s).round() as i32;
        let z = self.origin.1 + (-24. * s - 10. * c).round() as i32;
        let top = self.top();
        for i in -3..=3i32 {
            for j in -4..=4i32 {
                let (a, b) = (x + i, z + j);
                if !cells.contains(&(a, b)) {
                    continue;
                }
                for y in self.base..=top + 4 {
                    let h = (y - self.base) % 4;
                    let block = if y == top + 4 {
                        if i == 1 && j == 0 { LIGHT } else { self.belt }
                    } else if i.abs() == 3 || j.abs() == 4 {
                        if h == 0 {
                            self.belt
                        } else if i.abs() == 3 && (2..=3).contains(&j) {
                            AIR
                        } else if i.abs() == 3 && j.abs() >= 3 {
                            self.pier
                        } else {
                            GLASS
                        }
                    } else if (-2..=1).contains(&j) && i < 0 {
                        if (y < top && h == j + 3) || (h == 0 && j == 1 && y > self.base) {
                            "polished_andesite_stairs[facing=south]"
                        } else if y == self.base {
                            "smooth_stone"
                        } else {
                            AIR
                        }
                    } else if h == 0 {
                        if i == 1 && j == 0 {
                            LIGHT
                        } else {
                            "smooth_stone"
                        }
                    } else if i == 0 && (-2..=1).contains(&j) {
                        GLASS
                    } else {
                        AIR
                    };
                    w.set(a, y, b, block);
                }
            }
        }
        for level in 0..=self.rises {
            let y = self.base + 4 * level;
            let caption = if y == top {
                "ROOF"
            } else if self.gates.iter().any(|g| (g.2 - y).abs() < 2) {
                "STREET"
            } else {
                ""
            };
            w.sign(
                x + 1,
                y + 2,
                z - 3,
                "south",
                ["PARKING", &format!("Level {}", level + 1), caption, ""],
                "warped",
                "white",
            );
        }
    }
}

fn car(w: &mut World, x: i32, y: i32, z: i32, i: i32, seed: i32) {
    let (paint, roof) = [
        ("smooth_quartz_slab", "white_carpet"),
        ("polished_blackstone_slab", "black_carpet"),
        ("deepslate_tile_slab", "blue_carpet"),
        ("smooth_stone_slab", "light_gray_carpet"),
        ("nether_brick_slab", "red_carpet"),
        ("polished_andesite_slab", "gray_carpet"),
    ][seed as usize % 6];
    if i == 1 || i == 4 {
        w.set(x, y + 1, z, "blackstone");
        w.set(x, y + 2, z, paint);
    } else {
        w.set(x, y + 1, z, &format!("{paint}[type=top]"));
        w.set(x, y + 2, z, "gray_stained_glass");
        w.set(x, y + 3, z, roof);
    }
}

pub fn detail(w: &mut World) {
    let mut count = 0;
    for line in BufReader::new(File::open("data/ways.jsonl").unwrap()).lines() {
        let line = line.unwrap();
        if !line.contains("\"multi-storey\"") {
            continue;
        }
        let way: Value = serde_json::from_str(&line).unwrap();
        if let Some(site) = SITES.iter().find(|s| way["tags"]["name"] == s.name) {
            site.build(w, serde_json::from_value(way["points"].clone()).unwrap());
            count += 1;
        }
    }
    eprintln!("Parking: {count} public garages");
}
