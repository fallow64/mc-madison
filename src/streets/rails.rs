//! Fit single, running tracks to the final surveyed roadbeds. Do this after
//! grade::finish so that half steps never share a cell with a rail.
use crate::{World, inside};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    io::{BufRead, BufReader},
};
type P = (i32, i32);
type Graph = BTreeMap<P, Vec<P>>;

// Join OSM ways at shared vertices, including the two junctions where the
// through train changes subdivisions. Leave industrial sidings to the depot.
fn survey() -> Graph {
    let mut g = Graph::new();
    for l in BufReader::new(std::fs::File::open("data/ways.jsonl").unwrap()).lines() {
        let l = l.unwrap();
        if !l.contains("\"railway\"") {
            continue;
        }
        let v: serde_json::Value = serde_json::from_str(&l).unwrap();
        if v["tags"]["railway"] != "rail" || v["tags"]["usage"] != "branch" {
            continue;
        }
        let points: Vec<P> = v["points"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                (
                    p[0].as_f64().unwrap().round() as i32,
                    p[1].as_f64().unwrap().round() as i32,
                )
            })
            .collect();
        for a in points.windows(2) {
            g.entry(a[0]).or_default().push(a[1]);
            g.entry(a[1]).or_default().push(a[0]);
        }
    }
    g
}

fn route(g: &Graph, via: &[P]) -> Vec<P> {
    let mut line = vec![via[0]];
    for pair in via.windows(2) {
        let (start, end) = (pair[0], pair[1]);
        let mut queue = VecDeque::from([start]);
        let mut from = BTreeMap::from([(start, start)]);
        while let Some(a) = queue.pop_front() {
            if a == end {
                break;
            }
            for &b in g.get(&a).into_iter().flatten() {
                if let std::collections::btree_map::Entry::Vacant(e) = from.entry(b) {
                    e.insert(a);
                    queue.push_back(b);
                }
            }
        }
        if !from.contains_key(&end) {
            eprintln!("Missing rail survey between {start:?} and {end:?}");
            return vec![];
        }
        let mut back = vec![];
        let mut p = end;
        while p != start {
            back.push(p);
            p = from[&p];
        }
        line.extend(back.into_iter().rev());
    }
    // Cross cell faces in order. A 45° line alternates complementary
    // quarter-circles, never two isolated rails touching at a corner.
    let mut path = vec![line[0]];
    for pair in line.windows(2) {
        let ((mut x, mut z), (a, b)) = (pair[0], pair[1]);
        let (dx, dz) = (a - x, b - z);
        let (mut tx, mut tz) = (1, 1);
        while (x, z) != (a, b) {
            if tx * dz.abs() <= tz * dx.abs() {
                x += dx.signum();
                tx += 2
            } else {
                z += dz.signum();
                tz += 2
            }
            path.push((x, z));
        }
    }
    // Take the northwest side of the ballast around the stop sign at
    // (686, 477). Keep the post and its east-facing panel clear, with
    // a straight rail on each side of the bend for cart overhang.
    let crossing = [(687, 476), (687, 477), (686, 477), (686, 478), (685, 478)];
    if let Some(i) = path.windows(crossing.len()).position(|p| p == crossing) {
        path[i + 1..i + 4].copy_from_slice(&[(686, 476), (685, 476), (685, 477)]);
    }
    path.retain(|&(x, z)| inside(x, z));
    if path.windows(2).any(|p| {
        let (dx, dz) = offset(p[0], p[1]);
        dx.abs() + dz.abs() != 1
    }) || path.windows(3).any(|p| p[0] == p[2])
    {
        eprintln!("Discontinuous rail survey near {via:?}");
        return vec![];
    }
    path
}

fn offset(a: P, b: P) -> P {
    (a.0 - b.0, a.1 - b.1)
}
fn straight(path: &[P], i: usize) -> bool {
    offset(path[i], path[i - 1]) == offset(path[i + 1], path[i])
}

// Place the vertical break on straight track at the low end. Where
// necessary, exchange two successive face crossings just outside a portal.
fn profile(path: &mut [P], base: i32, changes: &[(P, i32)]) -> Vec<i32> {
    let mut y = vec![base; path.len()];
    for &((x, z), dh) in changes {
        let Some(i) = (2..path.len().saturating_sub(2))
            .filter(|&i| {
                straight(path, i)
                    || offset(path[i - 1], path[i - 2]) == offset(path[i + 1], path[i])
            })
            .min_by_key(|&i| {
                (path[i].0 - x).pow(2)
                    + (path[i].1 - z).pow(2)
                    + if straight(path, i) { 0 } else { 12 }
            })
        else {
            break;
        };
        if !straight(path, i) {
            let (dx, dz) = offset(path[i + 1], path[i]);
            let q = (path[i].0 - dx, path[i].1 - dz);
            path[i - 1] = q;
        }
        for h in &mut y[i + usize::from(dh > 0)..] {
            *h += dh;
        }
    }
    y
}

fn shape(a: P, b: P, up: Option<P>) -> &'static str {
    if let Some(d) = up {
        return match d {
            (1, 0) => "ascending_east",
            (-1, 0) => "ascending_west",
            (0, 1) => "ascending_south",
            (0, -1) => "ascending_north",
            _ => unreachable!(),
        };
    }
    match (a.0 + b.0, a.1 + b.1) {
        (1, 1) => "south_east",
        (1, -1) => "north_east",
        (-1, 1) => "south_west",
        (-1, -1) => "north_west",
        (0, 0) if a.0 == 0 => "north_south",
        (0, 0) => "east_west",
        _ => unreachable!(),
    }
}

fn ballast(b: &str) -> bool {
    matches!(b, "iron_block" | "spruce_planks" | "gravel")
}

fn bed(w: &mut World, (x, z): P, y: i32, surface: &str, center: bool) -> bool {
    // A deck and the street beneath it can share a column. Only follow
    // the bed directly around the engineering grade, never the ground.
    let bridge = (-641..=-606).contains(&x) && (290..=310).contains(&z);
    let Some(old) = (y - if bridge { 2 } else { 1 }..=y + 1).rev().find(|&h| {
        let b = w.get(x, h, z);
        ballast(b)
            || (center
                && matches!(
                    b,
                    "andesite"
                        | "gray_concrete"
                        | "tuff"
                        | "stripped_spruce_log[axis=x]"
                        | "stripped_spruce_log[axis=z]"
                ))
            || (bridge && b == "gray_concrete")
    }) else {
        return false;
    };
    let pavement = w.get(x, old, z) == "gray_concrete" && !bridge;
    if pavement && old != y {
        return false;
    }
    let step = w.get(x, old + 1, z).starts_with("andesite_slab")
        || w.get(x, old + 1, z).starts_with("andesite_stairs");
    if !(old + 1..=y.max(old) + 3).all(|h| w.get(x, h, z) == "air" || h == old + 1 && step) {
        return false;
    }
    if !pavement {
        if old > y {
            if !matches!(
                w.get(x, y, z),
                "stone" | "dirt" | "polished_andesite" | "smooth_stone"
            ) {
                return false;
            }
            w.set(x, old, z, "air");
        }
        for h in old..y {
            w.set(x, h, z, "andesite");
        }
        w.set(x, y, z, surface);
    }
    if step && old >= y {
        w.set(x, old + 1, z, "air")
    }
    true
}

fn lay(w: &mut World, used: &mut BTreeSet<P>, path: Vec<P>, base: i32, changes: &[(P, i32)]) {
    // A vanilla turnout would redirect one route on block updates. Leave
    // the through line intact and stop each branch one block short.
    let mut path = path
        .split(|&(x, z)| {
            [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(a, b)| used.contains(&(x + a, z + b)))
        })
        .max_by_key(|p| p.len())
        .unwrap_or_default()
        .to_vec();
    if path.len() < 3 {
        return;
    }
    let y = profile(&mut path, base, changes);
    let last = path.len() - 1;
    let mut near = BTreeMap::new();
    for (i, &(x, z)) in path.iter().enumerate() {
        for dx in -2i32..=2 {
            for dz in -2i32..=2 {
                let d = dx * dx + dz * dz;
                if d > 5 {
                    continue;
                }
                let sample = near.entry((x + dx, z + dz)).or_insert((d, i));
                if d < sample.0 {
                    *sample = (d, i);
                }
            }
        }
    }
    // Project onto the local tangent, sampling across several cells so
    // that each timber runs across the track, even through a long curve.
    let mut ready = vec![false; path.len()];
    for (p, (d, i)) in near {
        let a = path[i.saturating_sub(5)];
        let b = path[(i + 5).min(last)];
        let (dx, dz) = offset(b, a);
        let (u, v) = offset(p, path[i]);
        let reach = dx.abs() + dz.abs();
        let along = i as f64 + ((u * dx + v * dz) * reach) as f64 / (dx * dx + dz * dz) as f64;
        let timber = along.rem_euclid(6.) < 1.6;
        let surface = if timber {
            if dx.abs() > dz.abs() {
                "stripped_spruce_log[axis=z]"
            } else {
                "stripped_spruce_log[axis=x]"
            }
        } else if (p.0 * 7 + p.1 * 11).rem_euclid(13) < 3 {
            "tuff"
        } else {
            "andesite"
        };
        let ok = bed(w, p, y[i], surface, d == 0);
        if d == 0 {
            ready[i] = ok;
        }
    }
    for (i, &(x, z)) in path.iter().enumerate() {
        if !ready[i] {
            continue;
        }
        let before = if i > 0 {
            offset(path[i - 1], (x, z))
        } else {
            offset((x, z), path[1])
        };
        let after = if i < last {
            offset(path[i + 1], (x, z))
        } else {
            offset((x, z), path[i - 1])
        };
        let up = if i > 0 && y[i - 1] > y[i] {
            Some(before)
        } else if i < last && y[i + 1] > y[i] {
            Some(after)
        } else {
            None
        };
        let s = shape(before, after, up);
        w.set(
            x,
            y[i] + 1,
            z,
            &format!("rail[shape={s},waterlogged=false]"),
        );
        used.insert((x, z));
    }
    eprintln!(
        "Rail corridor {:?} to {:?}: {}/{} rails",
        path[0],
        path[last],
        ready.iter().filter(|&&r| r).count(),
        path.len()
    );
}

pub fn detail(w: &mut World) {
    let g = survey();
    let mut used = BTreeSet::new();
    // Smoothed bed elevations from the terrain and bridge survey. Keep
    // Monona Terrace at 59 and carry the western span level at 65.
    lay(
        w,
        &mut used,
        route(
            &g,
            &[
                (2421, -1503),
                (923, 220),
                (244, 695),
                (59, 641),
                (-2575, -162),
            ],
        ),
        60,
        &[
            ((1138, 5), -1),
            ((919, 225), 1),
            ((308, 688), 1),
            ((142, 686), 1),
            ((-348, 423), 1),
            ((-487, 360), 1),
            ((-602, 310), 1),
            ((-670, 277), -1),
            ((-889, 167), 1),
            ((-1000, 113), 1),
            ((-1247, -12), 1),
        ],
    );
    lay(
        w,
        &mut used,
        route(
            &g,
            &[
                (811, 335),
                (501, 894),
                (455, 1174),
                (471, 1267),
                (497, 1320),
                (981, 2109),
            ],
        ),
        60,
        &[((457, 1134), -1)],
    );
    lay(
        w,
        &mut used,
        route(&g, &[(497, 1320), (439, 1228), (289, 984), (59, 641)]),
        59,
        &[((324, 1040), 1), ((209, 851), 1), ((128, 721), 1)],
    );
    lay(
        w,
        &mut used,
        route(&g, &[(439, 1228), (275, 2126)]),
        59,
        &[((398, 1442), 1)],
    );
    lay(
        w,
        &mut used,
        route(&g, &[(458, 1125), (439, 1228)]),
        59,
        &[],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagonal_portals_and_grades() {
        let a = (1145, -2);
        let b = (912, 231);
        let g = Graph::from([(a, vec![b])]);
        let mut path = route(&g, &[a, b]);
        let y = profile(&mut path, 60, &[((1138, 5), -1), ((919, 225), 1)]);
        let mut bends = 0;
        for i in 1..path.len() - 1 {
            let a = offset(path[i - 1], path[i]);
            let b = offset(path[i + 1], path[i]);
            assert_eq!(a.0.abs() + a.1.abs(), 1);
            if y[i] < y[i - 1] || y[i] < y[i + 1] {
                assert!(straight(&path, i));
            }
            let (x, z) = path[i];
            if (703..=1125).contains(&(x - z)) {
                assert_eq!(y[i], 59);
                assert_eq!(
                    shape(a, b, None),
                    if x + z == 1143 {
                        "north_west"
                    } else {
                        "south_east"
                    }
                );
                bends += 1;
            }
        }
        assert_eq!(bends, 423);
    }
}
