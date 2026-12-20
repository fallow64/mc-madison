// Rasterize in metres. Resolve intersections before painting so a sidewalk
// cannot cut a concrete trench across a road, or a solid stripe cross a junction.
mod profile;
use crate::World;
use serde_json::Value;
use std::io::{BufRead, BufReader};
type P = [f64; 2];
const R: i32 = crate::R;
const W: i32 = R * 2;
fn ix(x: i32, z: i32) -> usize {
    ((z + R) * W + x + R) as usize
}
fn inside(x: i32, z: i32) -> bool {
    x.abs() < R && z.abs() < R
}
fn dist(a: P, b: P) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}
fn mix(a: P, b: P, t: f64) -> P {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}
fn pos(a: P) -> (i32, i32) {
    (a[0].round() as i32, a[1].round() as i32)
}
#[derive(Default, Copy, Clone)]
struct Cell {
    rank: u8,
    angle: u8,
    junction: bool,
    route: bool,
    flow: [i8; 2], // signed one-way heading, zero for two-way streets
    block: u8,
}
#[derive(Clone, Copy)]
struct Deck {
    y: i32,
    block: u8,
    barrier: bool,
    pile: bool,
    offset: f64,
}

fn stripe_sample(error: f64, pitch: f64) -> bool {
    error >= -pitch / 2. && error < pitch / 2.
}
// A bar and its gap each span one voxel projected onto the walking
// direction (1 m on axis, two diagonal rows at 45 degrees). Thinner
// diagonal bars alias into longitudinal chains of alternating pixels.
fn crossing_bar(distance: f64, dx: f64, dz: f64) -> bool {
    let width = dx.abs() + dz.abs();
    // Keep grid-aligned samples away from floating-point boundaries.
    (distance + 0.25 * width).rem_euclid(2. * width) < width
}
const MATERIAL: [&str; 28] = [
    "air",
    "smooth_stone",
    "stone_bricks",
    "gray_concrete",
    "polished_andesite",
    "white_concrete",
    "yellow_concrete",
    "gravel",
    "spruce_planks",
    "iron_block",
    "bricks",
    "andesite",
    "light_gray_concrete",
    "green_terracotta",
    "dirt_path",
    "cut_sandstone",
    "oak_planks",
    "gray_terracotta",
    "cobblestone",
    "polished_andesite", // stair landings
    "packed_mud",
    "red_concrete",
    "orange_concrete",
    "yellow_concrete",
    "lime_concrete",
    "blue_concrete",
    "purple_concrete",
    "smooth_sandstone",
];
struct Way {
    t: Value,
    p: Vec<P>,
}
impl Way {
    fn tag(&self, key: &str) -> &str {
        self.t[key].as_str().unwrap_or("")
    }
    fn number(&self, key: &str) -> Option<f64> {
        let raw = self.tag(key).trim();
        if let Some(ft) = raw.strip_suffix("ft") {
            return ft.trim().parse::<f64>().ok().map(|n| n * 0.3048);
        }
        if let Some((ft, inches)) = raw.split_once('\'') {
            let inches = inches.trim_end_matches('"').trim();
            let inches = if inches.is_empty() {
                0.
            } else {
                inches.parse::<f64>().ok()?
            };
            return Some((ft.parse::<f64>().ok()? + inches / 12.) * 0.3048);
        }
        raw.trim_end_matches('m')
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite() && *n > 0.0)
    }
}
// Even-odd scanline fill handles islands in concave parking lots.
fn fill(p: &[P], mut draw: impl FnMut(i32, i32)) {
    let mut hits = Vec::new();
    let lo = p
        .iter()
        .map(|v| v[1].floor() as i32)
        .min()
        .unwrap()
        .max(1 - R);
    let hi = p
        .iter()
        .map(|v| v[1].ceil() as i32)
        .max()
        .unwrap()
        .min(R - 1);
    for z in lo..=hi {
        hits.clear();
        for e in p.windows(2) {
            let [a, b] = [e[0], e[1]];
            if (a[1] > z as f64) != (b[1] > z as f64) {
                hits.push(mix(a, b, (z as f64 - a[1]) / (b[1] - a[1]))[0].ceil() as i32);
            }
        }
        hits.sort_unstable();
        for h in hits.chunks_exact(2) {
            for x in h[0].max(1 - R)..h[1].min(R) {
                draw(x, z)
            }
        }
    }
}

pub fn pave(w: &mut World) {
    let mut map = vec![Cell::default(); (W * W) as usize];
    let mut ways = Vec::new();
    let mut signals = Vec::new();
    for l in BufReader::new(std::fs::File::open("data/ways.jsonl").unwrap()).lines() {
        let mut v: Value = serde_json::from_str(&l.unwrap()).unwrap();
        let s = Way {
            p: serde_json::from_value(v["points"].take()).unwrap(),
            t: v["tags"].take(),
        };
        if s.p.len() == 1 {
            match s.tag("highway") {
                "traffic_signals" | "traffic_signals;crossing" => signals.push(pos(s.p[0])),
                _ => (),
            }
        }
        if s.p.len() >= 2 {
            ways.push(s)
        }
    }
    let elevated = |s: &Way| !matches!(s.tag("bridge"), "" | "no") || s.tag("man_made") == "pier";
    ways.sort_by_key(|s| {
        (
            elevated(s),
            s.tag("amenity") != "parking",
            s.tag("footway") == "crossing"
                || s.tag("cycleway") == "crossing"
                || s.tag("crossing:markings") == "rainbow",
        )
    });
    // Resolve duplicate span samples and adjacent carriageways before
    // attaching guardrails. In particular John Nolen has overlapping ways.
    let mut decks = std::collections::BTreeMap::new();
    for s in &ways {
        let p = &s.p;
        let h = s.tag("highway");
        let pier = s.tag("man_made") == "pier";
        let rail = matches!(s.tag("railway"), "rail" | "light_rail" | "tram");
        let bridge = elevated(s);
        let lot = s.tag("amenity") == "parking"
            && matches!(s.tag("parking"), "" | "surface" | "lane")
            && s.tag("building").is_empty();
        if matches!(s.tag("tunnel"), "yes" | "building_passage")
            || s.tag("indoor") == "yes"
            || s.tag("access") == "no"
        {
            continue;
        }
        let one =
            matches!(s.tag("oneway"), "yes" | "1" | "-1") || s.tag("junction") == "roundabout";
        let main = matches!(
            h,
            "primary" | "secondary" | "tertiary" | "trunk" | "motorway"
        );
        let cycle = h == "cycleway" || s.tag("bicycle") == "designated" && h == "path";
        let crossing = s.tag("footway") == "crossing"
            || s.tag("cycleway") == "crossing"
            || s.tag("crossing:markings") == "rainbow";
        let mall = s.tag("name") == "State Street";
        let lanes = s
            .number("lanes")
            .unwrap_or(if one { 1. } else { 2. })
            .clamp(1., 7.);
        let road = main
            || (mall && h == "pedestrian")
            || matches!(
                h,
                "residential"
                    | "unclassified"
                    | "living_street"
                    | "primary_link"
                    | "secondary_link"
                    | "tertiary_link"
                    | "trunk_link"
                    | "motorway_link"
                    | "busway"
                    | "service"
                    | "road"
            );
        let alley = h == "service";
        let aisle = alley && s.tag("service") == "parking_aisle";
        // OSM left and right are relative to the direction of the way.
        let bike_width = |key: &str| {
            let lane = match s.tag(key) {
                "" => s.tag("cycleway:both") == "lane" || s.tag("cycleway") == "lane",
                value => value == "lane",
            };
            if lane { 1.65 } else { 0. }
        };
        let left = bike_width("cycleway:left");
        let right = bike_width("cycleway:right");
        let opposing = s.number("lanes:backward").unwrap_or((lanes / 2.).floor());
        let markings = s.tag("crossing:markings");
        let width = if rail {
            3.6
        } else if pier {
            2.4
        } else if cycle || crossing {
            3.2
        } else if road {
            if aisle {
                5.0
            } else if alley {
                3.8
            } else if mall {
                7.0
            } else if main {
                lanes * 3.25 + left + right + if bridge { 0.4 } else { 0.9 }
            } else if lanes > 2. {
                lanes * 3.1 + left + right
            } else if one {
                5.6 + left + right
            } else {
                7.2
            }
        } else if matches!(
            h,
            "footway" | "steps" | "path" | "track" | "bridleway" | "pedestrian"
        ) {
            if h == "pedestrian" { 5.0 } else { 1.9 }
        } else if lot {
            1.
        } else {
            continue;
        };
        let r = s.number("width").unwrap_or(width).clamp(1., 30.) / 2.;
        let paving = match s.tag("surface") {
            "paving_stones" if mall => 10,
            "paving_stones" | "sett" => 2,
            "stone" => 4,
            "woodchips" => 20,
            "sand" => 27,
            "concrete:plates" => 1,
            "brick" | "bricks" => 10,
            "gravel" | "fine_gravel" | "compacted" => 7,
            "dirt" | "earth" | "ground" | "unpaved" => 14,
            "asphalt" => 11,
            "wood" => 16,
            "cobblestone" => 18,
            _ if cycle => 11,
            _ if pier => 16,
            _ => 1,
        };
        if p.first() == p.last() && (lot || s.tag("area") == "yes" || pier) {
            fill(p, |x, z| {
                let c = &mut map[ix(x, z)];
                let rank = if lot { 1 } else { 2 };
                if pier {
                    decks.insert(
                        (x, z),
                        Deck {
                            y: w.ground(x, z) + 1,
                            block: 16,
                            barrier: false,
                            pile: x.rem_euclid(5) == 0 && z.rem_euclid(5) == 0,
                            offset: 0.,
                        },
                    );
                } else if c.rank <= rank {
                    c.rank = rank;
                    c.block = if lot { 12 } else { paving }
                }
            });
            continue;
        }
        if lot {
            continue;
        }
        let sidewalk = road
            && !alley
            && !matches!(h, "motorway" | "trunk" | "motorway_link" | "trunk_link")
            && (mall || !matches!(s.tag("sidewalk"), "no" | "separate" | "none"));
        let extra = if bridge && !pier && !road && !rail {
            1.2
        } else if aisle {
            5.0
        } else if sidewalk {
            if mall { 5.2 } else { 2.5 }
        } else if road && !alley {
            0.6
        } else {
            0.
        };
        let len: f64 = p.windows(2).map(|e| dist(e[0], e[1])).sum();
        let heights = [p[0], *p.last().unwrap()].map(|q| {
            let (x, z) = pos(q);
            w.ground(x, z)
        });
        // Bridge approaches may fall just inside the mapped shoreline.
        let heights = if bridge && !pier {
            [0, 1].map(|end| {
                let k = if end == 0 { 0 } else { p.len() - 1 };
                let q = p[k];
                let other = p[if end == 0 { 1 } else { k - 1 }];
                let mut y = heights[end];
                for i in 0..=6 {
                    let (x, z) = pos(mix(q, other, -(i as f64) / dist(q, other).max(0.1)));
                    let g = w.ground(x, z);
                    if w.get(x, g, z) != "water" {
                        y = g;
                        break;
                    }
                    y = g + 2;
                }
                y
            })
        } else {
            heights
        };
        let mut start = 0.;
        for e in p.windows(2) {
            let (a, b) = (e[0], e[1]);
            let d = dist(a, b);
            if d < 0.01 {
                continue;
            }
            let dx = (b[0] - a[0]) / d;
            let dz = (b[1] - a[1]) / d;
            let angle = ((dz.atan2(dx).to_degrees() + 180.).round() as i32 % 180) as u8;
            let flow = if one && road {
                let sign = if s.tag("oneway") == "-1" { -1. } else { 1. };
                [dx, dz].map(|v| (v * sign).round() as i8)
            } else {
                [0, 0]
            };
            // The signed-distance interval is exactly one pixel in the
            // minor axis. A fixed metre-wide threshold doubles 45° lines.
            let pitch = dx.abs().max(dz.abs());
            let on_line = |error: f64| stripe_sample(error, pitch);
            let pad = r + extra + 1.;
            let bounds = |i: usize| {
                ((a[i].min(b[i]) - pad) as i32).max(1 - R)
                    ..=((a[i].max(b[i]) + pad) as i32).min(R - 1)
            };
            for z in bounds(1) {
                for x in bounds(0) {
                    let u = x as f64 - a[0];
                    let v = z as f64 - a[1];
                    let projected = u * dx + v * dz;
                    let t = projected.clamp(0., d);
                    let off = (u - dx * t).hypot(v - dz * t);
                    if off > r + extra {
                        continue;
                    }
                    let along = start + t;
                    let c = &mut map[ix(x, z)];
                    // Preserve mapped paths and crossing landings even when
                    // a higher-ranked curb wins the surface material.
                    if !bridge && !rail && !road && off <= r {
                        c.route = true;
                    }
                    let side = u * dz - v * dx;
                    let interior = projected >= -0.5 && projected < d + 0.5;
                    if aisle && off > r {
                        // Use aisle bearings for the stalls; clip to surveyed lots.
                        if c.rank == 1
                            && t > 0.
                            && t < d
                            && on_line(along - (along / 2.9).round() * 2.9)
                        {
                            c.block = 5;
                        }
                        continue;
                    }
                    let (rank, mut block) = if off > r {
                        if !bridge && !mall && w.get(x, w.ground(x, z), z) == "gray_concrete" {
                            // Leave curbside parking and turn pockets on the
                            // surveyed municipal pavement.
                            continue;
                        }
                        if off < r + 0.75 {
                            (4, 4)
                        } else if mall {
                            (
                                2,
                                if off < r + 2. || off > r + 4.2 || along.rem_euclid(9.) < 1. {
                                    10
                                } else {
                                    1
                                },
                            )
                        } else {
                            (2, 1)
                        }
                    } else if rail {
                        let track = interior && (on_line(side - 0.94) || on_line(side + 0.94));
                        (
                            7,
                            if track {
                                9
                            } else if matches!(c.rank, 5 | 6) {
                                3
                            } else if (along / pitch).round() as i32 % 2 == 0 {
                                8
                            } else {
                                7
                            },
                        )
                    } else if road {
                        let mut stripe = if mall {
                            if off > r - 0.85 {
                                10
                            } else if along % 6. < 0.85 {
                                4
                            } else {
                                12
                            }
                        } else {
                            3
                        };
                        if !mall && !alley && interior && (main || lanes > 2. || left + right > 0.)
                        {
                            let lane_width = (2. * r - left - right) / lanes;
                            let across = r - left - side;
                            let divider = (across / lane_width).round();
                            if left > 0. && on_line(across)
                                || right > 0. && on_line(side + r - right)
                            {
                                stripe = 5;
                            } else if across < 0. || side < -r + right {
                                stripe = 13;
                            } else if lane_width > 1.8
                                && divider > 0.
                                && divider < lanes
                                && on_line(across - divider * lane_width)
                            {
                                if !one && divider == opposing {
                                    stripe = 6;
                                } else if along % 9. < 3. {
                                    stripe = 5;
                                }
                            }
                        }
                        (if alley { 5 } else { 6 }, stripe)
                    } else if markings == "rainbow" {
                        (8, 21 + ((z + 215).rem_euclid(6) as u8))
                    } else if crossing
                        && (matches!(c.rank, 5 | 6)
                            || c.rank < 5 && w.get(x, w.ground(x, z), z) == "gray_concrete")
                    {
                        // "uncontrolled" describes the signals, not the paint.
                        if s.tag("crossing") == "unmarked" || markings == "no" || !interior {
                            continue;
                        }
                        let edges =
                            on_line(side - r + pitch * 0.55) || on_line(side + r - pitch * 0.55);
                        let bars = crossing_bar(start + projected, dx, dz);
                        let white = match markings {
                            "lines" => edges,
                            "dots" | "dashes" => edges && bars,
                            "surface" => false,
                            "ladder" | "ladder:skewed" => edges || bars,
                            _ => bars,
                        };
                        (
                            8,
                            if white {
                                5
                            } else if markings == "surface" {
                                10
                            } else if c.block == 13 || cycle {
                                13
                            } else {
                                3
                            },
                        )
                    } else {
                        (3, if h == "steps" { 19 } else { paving })
                    };
                    if bridge {
                        if !interior
                            && !pier
                            && (start == 0. && projected < 0. || start + d >= len && projected > d)
                        {
                            continue;
                        }
                        let f = along / len;
                        let mut y =
                            (heights[0] as f64 * (1. - f) + heights[1] as f64 * f).round() as i32;
                        if pier {
                            y = w.ground(x, z) + 1;
                        } else if len > 24. && !rail {
                            y += (4. * f * (1. - f) * (len / 40.).min(1.5)).round() as i32;
                        }
                        // Use the lidar deck at the centreline, never
                        // individual high returns from the parapets.
                        let (cx, cz) = pos(mix(a, b, t / d));
                        let measured = w.roof(cx, cz);
                        if !pier && w.class(cx, cz) == 17 && (measured - y).abs() <= 2 {
                            y = measured;
                        }
                        if w.get(x, w.ground(x, z), z) == "water" {
                            y = y.max(w.ground(x, z) + 1);
                        }
                        let edge = off > r + extra - (dx.abs() + dz.abs());
                        let barrier = edge && !pier && !rail && along > 1. && along < len - 1.;
                        let support = (edge || pier && off < 0.75) && along % 14. < 1.2;
                        let sample = Deck {
                            y,
                            block,
                            barrier,
                            pile: support,
                            offset: off,
                        };
                        decks
                            .entry((x, z))
                            .and_modify(|old| {
                                if off < old.offset || off == old.offset && block == 9 {
                                    *old = sample;
                                }
                            })
                            .or_insert(sample);
                        continue;
                    }
                    if rank == 7 && c.rank == 7 && c.block == 9 {
                        continue;
                    }
                    if rank < c.rank {
                        continue;
                    }
                    if rank == 6 && c.rank == 6 {
                        let a = c.angle.abs_diff(angle);
                        if a > 28 && a < 152 {
                            c.junction = true
                        }
                        if c.junction {
                            block = 3
                        } else if c.block != 3 && block == 3 {
                            continue;
                        }
                    }
                    *c = Cell {
                        rank,
                        angle,
                        junction: c.junction,
                        route: c.route,
                        flow: if rank == 8 { c.flow } else { flow },
                        block,
                    };
                }
            }
            start += d;
        }
    }
    profile::crown(w, &map);
    for z in 1 - R..R {
        for x in 1 - R..R {
            let c = map[ix(x, z)];
            if c.rank == 0 {
                continue;
            }
            let y = w.ground(x, z);
            if w.get(x, y, z) != "water" {
                w.set(x, y, z, MATERIAL[c.block as usize]);
                if c.block == 19 {
                    let mut directions = [
                        (1, 0, "east"),
                        (-1, 0, "west"),
                        (0, 1, "south"),
                        (0, -1, "north"),
                    ];
                    if (45..135).contains(&c.angle) {
                        directions.rotate_left(2);
                    }
                    for (dx, dz, facing) in directions {
                        let (a, b) = (x + dx, z + dz);
                        if inside(a, b) && map[ix(a, b)].rank == 3 && w.ground(a, b) == y + 1 {
                            w.set(
                                x,
                                y + 1,
                                z,
                                &format!("polished_andesite_stairs[facing={facing}]"),
                            );
                            break;
                        }
                    }
                }
            }
        }
    }
    for (
        &(x, z),
        &Deck {
            y,
            block: b,
            barrier,
            pile,
            ..
        },
    ) in &decks
    {
        let ground = w.ground(x, z);
        if pile {
            // Continue the piers down to solid lake bed.
            let mut bed = ground;
            while bed > 1 && w.get(x, bed, z) == "water" {
                bed -= 1;
            }
            for i in bed..y {
                w.set(x, i, z, "stone_bricks")
            }
        }
        if y > ground + 1 {
            w.set(x, y - 1, z, "polished_andesite")
        }
        for i in y + 1..=ground.min(y + 5) {
            w.set(x, i, z, "air")
        }
        w.set(x, y, z, MATERIAL[b as usize]);
        if barrier {
            let joins = |a, b| {
                decks
                    .get(&(a, b))
                    .is_some_and(|c| c.barrier && (c.y - y).abs() <= 1)
            };
            let rail = format!(
                "iron_bars[north={},south={},east={},west={}]",
                joins(x, z - 1),
                joins(x, z + 1),
                joins(x + 1, z),
                joins(x - 1, z)
            );
            w.set(x, y + 1, z, &rail);
            if pile {
                w.set(x, y, z, "chiseled_stone_bricks");
            }
        }
    }
    let mut used = Vec::new();
    for (x, z) in signals {
        if !crate::inside(x, z) {
            continue;
        }
        let mut sites = Vec::new();
        for dz in -15..=15 {
            for dx in -15..=15 {
                let (a, b) = (x + dx, z + dz);
                if !crate::inside(a, b) || decks.contains_key(&(a, b)) {
                    continue;
                }
                let curb = map[ix(a, b)];
                if !(2..=4).contains(&curb.rank) || curb.route {
                    continue;
                }
                let g = w.ground(a, b);
                if matches!(w.get(a, g, b), "water" | "air" | "gray_concrete")
                    || (1..=8).any(|i| w.get(a, g + i, b) != "air")
                {
                    continue;
                }
                let cost = dx * dx + dz * dz + if curb.rank == 4 { 0 } else { 4 };
                sites.push((cost, a, b));
            }
        }
        sites.sort_unstable_by_key(|site| site.0);
        // A clear curb may still have no usable mast direction.
        let selected = sites.into_iter().find_map(|(_, a, b)| {
            if used
                .iter()
                .any(|&(u, v): &(i32, i32)| (u - a).pow(2) + (v - b).pow(2) < 25)
            {
                return None;
            }
            // Extend across a travel lane, preferring a perpendicular mast.
            // A crosswalk's angle describes the pedestrian route instead.
            let g = w.ground(a, b);
            let mut best = None;
            let mut best_score = i32::MIN;
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                for reach in 1..=6 {
                    let (u, v) = (a + dx * reach, b + dz * reach);
                    if !crate::inside(u, v)
                        || decks.contains_key(&(u, v))
                        || (5..=7).any(|h| w.get(u, g + h, v) != "air")
                    {
                        break;
                    }
                    let lane = map[ix(u, v)];
                    if reach < 4 || !matches!(lane.rank, 6 | 8) || lane.block == 13 {
                        continue;
                    }
                    let along_x = !(45..135).contains(&lane.angle);
                    let across = (dx == 0) == (along_x != (lane.rank == 8));
                    let (fx, fz) = facing(lane.flow, dx, dz);
                    if [(u, v), (u + fx, v + fz)].into_iter().any(|(p, q)| {
                        !crate::inside(p, q)
                            || w.ground(p, q) > g
                            || (5..=7).any(|h| w.get(p, g + h, q) != "air")
                    }) {
                        continue;
                    }
                    let score =
                        dx * (x - a) + dz * (z - b) + 6 * i32::from(across) - (reach - 5).abs();
                    if score > best_score {
                        best_score = score;
                        best = Some((dx, dz, reach, fx, fz));
                    }
                }
            }
            best.map(|arm| (a, b, g, arm))
        });
        let Some((a, b, g, (dx, dz, reach, fx, fz))) = selected else {
            continue;
        };
        used.push((a, b));
        let slab = "polished_blackstone_slab";
        for h in 1..=7 {
            w.set(
                a,
                g + h,
                b,
                match h {
                    1 => "polished_blackstone_wall[up=true]",
                    4 => "yellow_terracotta", // collar recognized by lighting::crowded
                    6 | 7 => "polished_blackstone",
                    _ => "nether_brick_fence",
                },
            );
        }
        w.set(
            a + dx,
            g + 6,
            b + dz,
            &format!(
                "polished_blackstone_stairs[facing={},half=top]",
                dir(-dx, -dz)
            ),
        );
        for n in 1..=reach {
            w.set(a + dx * n, g + 7, b + dz * n, slab);
        }
        let (u, v) = (a + dx * reach, b + dz * reach);
        for h in 5..=6 {
            w.set(u, g + h, v, "black_concrete");
        }
        // A two-metre signal face under a projecting visor. Mask the bands
        // to leave three inset lenses, with one bright aspect per axis.
        w.set(u + fx, g + 7, v + fz, slab);
        let (red, green) = if fx == 0 {
            ("gray", "lime")
        } else {
            ("red", "gray")
        };
        w.banner(
            u + fx,
            g + 6,
            v + fz,
            dir(fx, fz),
            "black",
            &[
                ("stripe_top", red),
                ("stripe_bottom", green),
                ("circle", "brown"),
                ("stripe_left", "black"),
                ("stripe_right", "black"),
                ("border", "black"),
            ],
        );
    }
    eprintln!(
        "Streets: {} ways processed, {} signals",
        ways.len(),
        used.len()
    );
}

// With right-hand traffic the post is on the driver's right. On one-way
// streets a mast from either side must face approaching vehicles.
fn facing([x, z]: [i8; 2], dx: i32, dz: i32) -> (i32, i32) {
    if i32::from(x) * dz - i32::from(z) * dx > 0 {
        (-dz, dx)
    } else {
        (dz, -dx)
    }
}

fn dir(dx: i32, dz: i32) -> &'static str {
    match (dx, dz) {
        (0, -1) => "north",
        (0, 1) => "south",
        (1, 0) => "east",
        (-1, 0) => "west",
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signals_face_approaching_traffic() {
        for (dx, dz) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
            assert_eq!(facing([0, 0], dx, dz), (dz, -dx));
            let flow = [dz as i8, -dx as i8];
            for side in [-1, 1] {
                assert_eq!(facing(flow, dx * side, dz * side), (-dz, dx));
            }
        }
    }

    #[test]
    fn diagonal_paint_has_one_pixel_per_major_axis_step() {
        for degrees in 0..=45 {
            let angle = (degrees as f64).to_radians();
            let pitch = angle.cos();
            for x in -30..=30 {
                for offset in [0., 0.5, 1.625, -3.25] {
                    let nearest = (x as f64 * angle.sin() + offset) / pitch;
                    let n = (nearest.floor() as i32 - 1..=nearest.ceil() as i32 + 1)
                        .filter(|&z| {
                            stripe_sample(z as f64 * pitch - x as f64 * angle.sin() - offset, pitch)
                        })
                        .count();
                    assert_eq!(n, 1);
                }
            }
        }
    }
    #[test]
    fn crossing_bars_span_the_route_with_equal_gaps() {
        let d = std::f64::consts::FRAC_1_SQRT_2;
        for row in 0..24 {
            assert_eq!(crossing_bar(row as f64, 1., 0.), row % 2 == 0);
            for x in -3..=3 {
                let z = row + x;
                let along = -(x as f64) * d + z as f64 * d;
                assert_eq!(crossing_bar(along, -d, d), row % 4 < 2);
            }
        }
    }

    #[test]
    fn osm_width_in_metres() {
        for (width, expected) in [("6 m", 6.), ("12 ft", 3.6576), ("5'6\"", 1.6764)] {
            let s = Way {
                p: vec![],
                t: serde_json::json!({"width":width}),
            };
            assert!((s.number("width").unwrap() - expected).abs() < 1e-8);
        }
    }
}
