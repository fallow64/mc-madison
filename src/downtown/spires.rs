//! Sanctuary roofs and towers. Run after the ordinary building pass.
//! Dimensions are metres above local grade, fitted to aerial.jpg and the
//! lidar ridges. The outer mask follows the same scan lines as buildings.rs.
use crate::World;
use std::{
    collections::BTreeSet,
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Clone, Copy, PartialEq)]
enum Church {
    Grace,
    Bethel,
    Redeemer,
    Luther,
}
use Church::*;

const SITES: [(Church, &str); 4] = [
    (Grace, "Grace Episcopal Church"),
    (Bethel, "Bethel Lutheran Church"),
    (Redeemer, "Holy Redeemer Catholic Church"),
    (Luther, "Luther Memorial Church"),
];
const TRIM: &str = "smooth_sandstone";
const SLATE: &str = "deepslate_bricks";
const LIGHT: &str = "quartz_bricks";
type Point = (i32, i32);

impl Church {
    // Origin at the nave gable. Longitudinal distance increases toward
    // the chancel, except at Bethel where the street end is at the far end.
    fn origin(self) -> Point {
        match self {
            Grace => (623, -111),
            Bethel => (469, -445),
            Redeemer => (347, -296),
            Luther => (-821, -71),
        }
    }
    fn local(self, (x, z): Point, (a, b): Point) -> (f64, f64) {
        let (x, z) = ((x - a) as f64, (z - b) as f64);
        if self == Luther {
            (x * 0.999 + z * 0.04, z * 0.999 - x * 0.04)
        } else {
            (x * 0.74 - z * 0.673, -x * 0.673 - z * 0.74)
        }
    }
    // Centre, half-width and height of parapet/cornice.
    fn tower(self) -> (Point, f64, i32) {
        match self {
            Grace => ((629, -117), 3.85, 25),
            Bethel => ((464, -463), 3.2, 22),
            Redeemer => ((346, -297), 3.35, 26),
            Luther => ((-835, -28), 3.95, 36),
        }
    }
    fn stone(self) -> &'static str {
        match self {
            Grace => "sandstone",
            Redeemer => "cut_sandstone",
            Bethel => "stone_bricks",
            Luther => "tuff_bricks",
        }
    }
    fn roof(self) -> &'static str {
        match self {
            Bethel => "bricks",
            Redeemer => "polished_andesite",
            _ => SLATE,
        }
    }

    // Intersect pitched planes at the crossing. Leave education wings,
    // parish houses and the contemporary Bethel addition to the city pass.
    fn height(self, u: f64, v: f64) -> Option<i32> {
        let d = u.abs();
        let h = match self {
            Grace if d < 7.35 && v < 34.5 => (22. - d * 1.25).max(19. - (v - 27.).abs()),
            Bethel if v >= 0. && d < 13.4 => (17. - d * 1.06)
                .max(15. - (v - 14.).abs())
                .max(12. - (v - 35.).abs())
                .max(7.),
            Redeemer => (14. - d * 0.77)
                .max(13. - (v - 28.).abs() * 0.86)
                .max(8.)
                .min(14. - (v - 38.).max(0.)),
            Luther if d < 10.7 || (d < 16.5 && (v - 35.).abs() < 6.5) => {
                (25. - d * 1.13).max(23. - (v - 35.).abs() * 1.28).max(12.)
            }
            _ => return None,
        };
        Some(h.round() as i32)
    }
}

// A stone arch encloses alternating lights and mullions. At the head the
// mullions branch inward and a small amber light occupies the apex.
fn window(x: i32, y: i32, width: i32, peak: i32) -> Option<&'static str> {
    let x = x.abs();
    let arch = peak - x;
    if x > width + 1 || y < 0 || y > arch + 1 {
        return None;
    }
    Some(if y == 0 || y > arch || x > width {
        TRIM
    } else if y == peak {
        "yellow_stained_glass"
    } else if width >= 2 && (x + width) % 2 == 1 && y < arch - 1 {
        LIGHT
    } else if y == arch - 1 && x > 0 && width >= 2 {
        TRIM
    } else if (y + x) % 5 == 0 {
        "purple_stained_glass"
    } else if y == 1 || y == arch {
        "cyan_stained_glass"
    } else {
        "blue_stained_glass"
    })
}

fn portal(c: Church, x: i32, h: i32) -> Option<&'static str> {
    let d = x.abs();
    if d > 3 || h > 6 - d {
        return None;
    }
    Some(if h == 6 - d || d == 3 {
        LIGHT
    } else if h > 3 {
        "brown_stained_glass"
    } else if d < 2 {
        "air"
    } else if c == Grace {
        "mangrove_planks"
    } else {
        "dark_oak_log"
    })
}

fn facade(c: Church, u: f64, v: f64, h: i32) -> &'static str {
    let x = u.round() as i32;
    let front = match c {
        Grace => v < 1.,
        Luther => v < 3.,
        Bethel => v > 43.,
        Redeemer => v < 1.5,
    };
    let mut block = None;
    if c == Bethel
        && v < 1.
        && let Some(glass) = window(x, h - 3, 3, 9)
    {
        return glass;
    }
    if front && c != Redeemer {
        let (width, peak) = match c {
            Luther => (4, 13),
            Grace => (3, 10),
            _ => (3, 7),
        };
        block = portal(c, x, h).or_else(|| window(x, h - 7, width, peak));
        if x.abs() == 4 && h == 3 {
            return "ochre_froglight";
        }
    } else if c == Redeemer && (v - 28.).abs() < 3. && h >= 7 {
        let r = (v - 28.).round() as i32;
        block = match r * r + (h - 9).pow(2) {
            0 => Some("yellow_stained_glass"),
            1..=2 => Some("blue_stained_glass"),
            4..=5 => Some(LIGHT),
            _ => None,
        };
    } else {
        let (pitch, peak) = match c {
            Grace => (5.5, 8),
            Luther => (5.6, 10),
            Bethel => (5., 5),
            Redeemer => (4.6, 5),
        };
        let bay = (v.rem_euclid(pitch) - pitch / 2.).round() as i32;
        if c == Redeemer {
            // Round Romanesque heads and a lower register of small lights.
            if bay.abs() <= 1 && (4..=9).contains(&h) {
                block = Some(if h == 9 && bay != 0 {
                    TRIM
                } else if h == 8 && bay == 0 {
                    "orange_stained_glass"
                } else {
                    "cyan_stained_glass"
                });
            } else if bay == 0 && h == 2 {
                block = Some("gray_stained_glass")
            }
        } else {
            block = window(bay, h - 3, 1, peak)
        }
    }
    block.unwrap_or(if h == 2 { TRIM } else { c.stone() })
}

fn cross(w: &mut World, (x, z): Point, y: i32) {
    for i in 0..=3 {
        w.set(x, y + i, z, "iron_bars")
    }
    w.set(x, y + 2, z, "iron_bars[east=true,west=true]");
    w.set(x - 1, y + 2, z, "iron_bars[east=true]");
    w.set(x + 1, y + 2, z, "iron_bars[west=true]");
}

fn belfry(w: &mut World, c: Church, p: Point, base: i32) {
    let (center, r, top) = c.tower();
    let (u, v) = c.local(p, center);
    let (d, t) = (u.abs().max(v.abs()), u.abs().min(v.abs()));
    let (x, z) = p;
    let corner = t > r - 1.25;
    let open = c == Luther || c == Bethel;
    let pinnacle = if corner && open {
        if c == Luther { 3 } else { 1 }
    } else {
        0
    };
    for h in (w.ground(x, z) - base + 1).min(0)..=52 {
        let mut b = "air";
        if h <= top {
            let wood = c == Redeemer && h >= 17;
            b = if wood { LIGHT } else { c.stone() };
            if c == Luther && d < 1.6 && h > top - 9 && h < top - 1 {
                b = match (h - top, d < 0.6) {
                    (-2..=-1, true) => "dark_oak_log",
                    (-5..=-3, true) | (-5, false) => "waxed_copper_block",
                    (-6, true) => "iron_bars",
                    _ => "air",
                }
            } else if d < r - 1.15 && h > top - 9 && h < top - 1 {
                b = "air"
            } else if corner || [2, top - 10, top - 8, top - 1].contains(&h) {
                b = TRIM
            } else if h == top && open && (1.0..2.1).contains(&t) {
                b = "air"
            } else if h > top - 8 && h < top - 1 && t < 2.4 && h <= top - 2 - t.round() as i32 {
                b = if t < 0.52 {
                    TRIM
                } else if c == Luther {
                    "air"
                } else if h % 2 == 0 {
                    "dark_oak_planks"
                } else {
                    "black_terracotta"
                };
            } else if d >= r - 1.15 {
                let a = t.round() as i32;
                if ((v < 0. && -v >= u.abs() && (c == Grace || c == Redeemer))
                    || (c == Bethel && u >= v.abs()))
                    && (1..=6).contains(&h)
                {
                    b = portal(c, a, h).unwrap_or(b);
                } else if c == Redeemer && (a * a + (h - 12).pow(2)) <= 4 {
                    b = if a * a + (h - 12).pow(2) < 3 {
                        "cyan_stained_glass"
                    } else {
                        LIGHT
                    };
                } else if a == 1 && (top - 16..=top - 12).contains(&h) {
                    b = "gray_stained_glass"
                }
            }
        } else if h <= top + pinnacle {
            b = if h == top + pinnacle {
                "sandstone_wall"
            } else {
                TRIM
            }
        } else if !open {
            let tip = if c == Grace { 45 } else { 40 };
            // Intersection of an axis-aligned square and a rotated square.
            let radius = r * (tip - h) as f64 / (tip - top) as f64;
            if d <= radius && d + t <= radius * std::f64::consts::SQRT_2 {
                b = if c == Grace {
                    "brown_terracotta"
                } else {
                    SLATE
                };
            }
            if c == Redeemer && h <= top + 3 && t < 1.5 && d > r - 1.2 {
                b = if h == top + 2 && t < 0.7 {
                    "chiseled_quartz_block"
                } else {
                    LIGHT
                }
            }
        }
        if h == 0 && passage(c, u, v) {
            b = TRIM;
        } else if (1..=3).contains(&h) && passage(c, u, v) {
            b = "air";
        }
        w.set(x, base + h, z, b);
    }
}

// The tower footprints were filled all the way up to the bell stage.
// Keep the masonry above a short passage. Grace turns into the
// nave, Redeemer runs straight through, Bethel opens into the side aisle.
fn passage(c: Church, a: f64, b: f64) -> bool {
    match c {
        Grace => (a.abs() < 1.55 && b < 1.55) || (a < 0. && b.abs() < 1.55),
        Redeemer => a.abs() < 1.55,
        Bethel => b.abs() < 1.55,
        Luther => false,
    }
}

// Distances measured from the entrance, including the reversed nave at Bethel.
// The bay spacing and furniture are approximations at metre resolution.
fn sanctuary(c: Church, u: f64, v: f64, h: i32, top: i32) -> &'static str {
    let d = u.abs();
    let s = if c == Bethel { 46. - v } else { v };
    let (pier, end, table, spring) = match c {
        Grace => (5., 23., 28., 9),
        Bethel => (6., 23., 38., 4),
        Redeemer => (5.5, 23., 32., 5),
        Luther => (7., 29., 39., 10),
    };
    if h == 0 {
        return if d < 1.55 && s < table - 2. {
            if c == Luther {
                "red_terracotta"
            } else {
                "polished_diorite"
            }
        } else if s >= table - 2. && d < pier {
            "smooth_sandstone"
        } else if d < pier {
            "spruce_planks"
        } else {
            "stone_bricks"
        };
    }
    if h == 1 && (s - table).abs() < 0.7 && d < 1.8 {
        return if c == Redeemer {
            LIGHT
        } else {
            "dark_oak_planks"
        };
    }
    // A pale half dome behind the crossing, tucked under the existing pitch.
    if c == Redeemer && s >= 31. {
        let radius = d.hypot(s - 31.);
        if (6.25..7.45).contains(&radius) {
            return if h == 5 { TRIM } else { "smooth_quartz" };
        }
        if radius <= 6.5 && h >= 5 + (42.25 - radius * radius).sqrt().round() as i32 {
            return "smooth_quartz";
        }
    }
    // Paired pipe cases framing the chancel.
    if matches!(c, Grace | Luther) && (s - table - 3.).abs() < 0.8 && (2.0..5.1).contains(&d) {
        if h <= 2 {
            return "dark_oak_planks";
        }
        if h <= 4 + d.round() as i32 {
            return "polished_basalt[axis=y]";
        }
    }
    // Longitudinal arcades, with rounder heads and pale shafts at Redeemer.
    let bay = (s - 5.).rem_euclid(6.);
    let offset = (bay - 3.).abs();
    let rib = offset > 2.35;
    let shaft = if c == Redeemer {
        "quartz_pillar"
    } else {
        c.stone()
    };
    if (4.35..=end + 0.65).contains(&s) && (d - pier).abs() < 0.66 {
        let rise = if c == Redeemer {
            (6.25 - offset * offset).max(0.).sqrt()
        } else {
            3. - offset
        };
        let arch = spring + rise.round() as i32;
        if h <= spring && rib {
            return if h == 1 || h == spring { TRIM } else { shaft };
        }
        if h > spring && h >= arch && (h <= spring + 3 || rib) {
            return if h == arch.max(spring + 1) {
                TRIM
            } else {
                shaft
            };
        }
    }
    if rib && s >= 4.35 && s <= end + 0.65 && d <= pier + 0.65 && h >= top - 4 {
        return if c == Redeemer {
            LIGHT
        } else {
            "dark_oak_planks"
        };
    }
    if h == 1
        && (6.0..end).contains(&s)
        && d >= 1.8
        && d < pier - 0.85
        && (bay - 1.).rem_euclid(2.) < 1.0
    {
        return match c {
            Luther => "dark_oak_stairs[facing=north]",
            Bethel if u > 0. => "spruce_stairs[facing=west]",
            Bethel => "spruce_stairs[facing=north]",
            _ if u > 0. => "dark_oak_stairs[facing=south]",
            _ => "dark_oak_stairs[facing=east]",
        };
    }
    "air"
}

fn pendants(w: &mut World, c: Church, cells: &BTreeSet<Point>, base: i32) {
    let (x, z) = c.origin();
    for s in [8, 20, 32] {
        if s == 32 && c != Luther {
            continue;
        }
        for u in [-3, 3] {
            let v = if c == Bethel { 46 - s } else { s };
            let (dx, dz) = if c == Luther {
                (u - (v as f64 * 0.04).round() as i32, v)
            } else {
                let (a, b) = c.local((u, v), (0, 0));
                (a.round() as i32, b.round() as i32)
            };
            let p = (x + dx, z + dz);
            if !cells.contains(&p) {
                continue;
            }
            let (a, b) = c.local(p, c.origin());
            let Some(top) = c.height(a, b) else { continue };
            let lamp = match c {
                Grace => 8,
                Luther => 10,
                _ => 5,
            };
            for h in lamp..=top - 3 {
                w.set(
                    p.0,
                    base + h,
                    p.1,
                    if h == lamp {
                        "lantern[hanging=true]"
                    } else {
                        "iron_chain[axis=y]"
                    },
                );
            }
        }
    }
}

fn build(w: &mut World, c: Church, ring: &[[f64; 2]]) {
    let mut cells = BTreeSet::new();
    let origin = c.origin();
    let rows = ring.iter().map(|p| p[1].ceil() as i32);
    let Some(first) = rows.clone().min() else {
        return;
    };
    for z in first..rows.max().unwrap() {
        let mut cuts = vec![];
        for line in ring.windows(2) {
            let [[x1, z1], [x2, z2]] = [line[0], line[1]];
            let row = z as f64;
            if (z1 > row) != (z2 > row) {
                cuts.push((x1 + (row - z1) * (x2 - x1) / (z2 - z1)).ceil() as i32);
            }
        }
        cuts.sort_unstable();
        for pair in cuts.chunks_exact(2) {
            for x in pair[0]..pair[1] {
                cells.insert((x, z));
            }
        }
    }
    let (center, r, _) = c.tower();
    let base = w.ground(origin.0, origin.1);
    let mut gable = None;
    for &(x, z) in &cells {
        let (a, b) = c.local((x, z), center);
        if a.abs().max(b.abs()) <= r {
            belfry(w, c, (x, z), base);
            continue;
        }
        let (u, v) = c.local((x, z), origin);
        let Some(top) = c.height(u, v) else { continue };
        let edge = [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)]
            .iter()
            .any(|&p| {
                let (a, b) = c.local(p, origin);
                !cells.contains(&p) || c.height(a, b).is_none()
            });
        let parapet = edge
            && match c {
                Luther => v < 3.,
                Grace => v < 1.,
                Bethel => v > 43.,
                Redeemer => false,
            };
        if parapet && u.abs() < 0.6 && c == Luther {
            gable = Some((x, z, top))
        }
        for h in (w.ground(x, z) - base + 1).min(0)..=52 {
            let block = if h > top {
                "air"
            } else if h < 0 {
                "stone_bricks"
            } else if edge && h == 0 {
                TRIM
            } else if c == Bethel && b.abs() < 1.55 && a > r && a < 5.6 && (1..=3).contains(&h) {
                "air"
            } else if parapet && h == top {
                LIGHT
            } else if h == top || (!edge && h >= top - 2) {
                c.roof()
            } else if edge
                && !parapet
                && u.abs() > 6.
                && (v.rem_euclid(5.5) - 2.75).abs() > 2.15
                && h < top - 1
            {
                if h == top - 2 || h == 3 {
                    TRIM
                } else {
                    c.stone()
                }
            } else if edge {
                facade(c, u, v, h)
            } else {
                sanctuary(c, u, v, h, top)
            };
            w.set(x, base + h, z, block);
        }
    }
    pendants(w, c, &cells, base);
    if let Some((x, z, h)) = gable {
        cross(w, (x, z), base + h + 1)
    }
    match c {
        Grace => cross(w, center, base + 46),
        Redeemer => {
            cross(w, center, base + 41);
            // Small lantern over the transept crossing.
            for &(x, z) in &cells {
                let (u, v) = c.local((x, z), origin);
                let d = u.abs().max((v - 28.).abs());
                if d <= 1.75 {
                    for h in 13..=17 {
                        let b = if h == 15 {
                            "gray_stained_glass"
                        } else if h <= 14 {
                            LIGHT
                        } else {
                            SLATE
                        };
                        if h < 17 || d < 1. {
                            w.set(x, base + h, z, b)
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

pub fn detail(w: &mut World) {
    for line in BufReader::new(File::open("data/ways.jsonl").unwrap()).lines() {
        let line = line.unwrap();
        if !SITES.iter().any(|(_, name)| line.contains(name)) {
            continue;
        }
        let way: serde_json::Value = serde_json::from_str(&line).unwrap();
        for (church, name) in SITES {
            if way["tags"]["name"] == name && way["tags"]["building"].is_string() {
                let ring: Vec<[f64; 2]> = serde_json::from_value(way["points"].clone()).unwrap();
                build(w, church, &ring);
            }
        }
    }
}
