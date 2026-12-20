// Run after streetlife. Only decorate exposed surfaces, including where
// municipal polygons overlap OSM crossings, paths or parked vehicles.
use crate::{World, inside};
use serde_json::Value;
use std::{collections::BTreeSet, fs};

type Cell = (i32, i32);
type Point = [f64; 2];
const DIR: [(i32, i32, &str); 4] = [
    (1, 0, "east"),
    (-1, 0, "west"),
    (0, 1, "south"),
    (0, -1, "north"),
];

fn local([e, n]: Point) -> Point {
    [e - 305148.088, 4771671.624 - n]
}
fn pixel([x, z]: Point) -> Cell {
    (x.round() as i32, z.round() as i32)
}
fn surface(w: &World, (x, z): Cell) -> &str {
    w.get(x, w.ground(x, z), z)
}
fn clear(w: &World, (x, z): Cell) -> bool {
    let y = w.ground(x, z);
    inside(x, z) && y > 0 && (1..=4).all(|h| w.get(x, y + h, z) == "air")
}

use crate::world::gis::features as civic;

// Even-odd across all rings so cutouts and disjoint islands survive.
fn raster(rings: &[Vec<Point>]) -> BTreeSet<Cell> {
    let mut cells = BTreeSet::new();
    let mut rows = std::collections::BTreeMap::<i32, Vec<f64>>::new();
    for edge in rings.iter().flat_map(|r| r.windows(2)) {
        let [x, z] = edge[0];
        let [a, b] = edge[1];
        for row in z.min(b).ceil() as i32..z.max(b).ceil() as i32 {
            rows.entry(row)
                .or_default()
                .push(x + (a - x) * (row as f64 - z) / (b - z));
        }
    }
    for (z, mut xs) in rows {
        xs.sort_by(f64::total_cmp);
        for pair in xs.chunks_exact(2) {
            for x in pair[0].ceil() as i32..pair[1].ceil() as i32 {
                if inside(x, z) {
                    cells.insert((x, z));
                }
            }
        }
    }
    cells
}

fn green(w: &World, (x, z): Cell) -> bool {
    let [r, g, b] = w.color(x, z).map(i32::from);
    g > r + 4 && g > b + 7
}

fn islands(w: &mut World) -> usize {
    let mut count = 0;
    for mut f in civic("medians") {
        let t = &f["attributes"];
        if matches!(
            t["median_type"].as_str(),
            Some("SPEED BUMP" | "RAISED INTERSECTION")
        ) || t["structures"] == "RR CROSSING"
        {
            continue;
        }
        let refuge = t["median_type"] == "PED REFUGE ISLAND";
        let mut rings: Vec<Vec<Point>> =
            serde_json::from_value(f["geometry"]["rings"].take()).unwrap();
        for p in rings.iter_mut().flatten() {
            *p = local(*p)
        }
        let cells = raster(&rings);
        let planted = !refuge && cells.iter().filter(|&&p| green(w, p)).count() * 4 > cells.len();
        for &(x, z) in &cells {
            let p = (x, z);
            if !clear(w, p) {
                continue;
            }
            let floor = surface(w, p);
            let soil = matches!(floor, "grass_block" | "moss_block");
            if !soil && !matches!(floor, "gray_concrete" | "stone") {
                continue;
            }
            let y = w.ground(x, z);
            let rim = DIR
                .iter()
                .any(|&(u, v, _)| !cells.contains(&(x + u, z + v)));
            if rim || !planted {
                w.set(
                    x,
                    y,
                    z,
                    if rim {
                        "polished_andesite"
                    } else {
                        "stone_bricks"
                    },
                );
            } else {
                w.set(
                    x,
                    y,
                    z,
                    if green(w, p) {
                        "moss_block"
                    } else {
                        "grass_block"
                    },
                );
                // Paint through road overlap, but never raise obstacles on it.
                if soil && green(w, p) {
                    let patch = (x.div_euclid(5) + z.div_euclid(4)).rem_euclid(3);
                    let flower = ["oxeye_daisy", "cornflower", "dandelion"][patch as usize];
                    match (x * 17 + z * 31 + x * z).rem_euclid(13) {
                        0 | 1 => w.set(x, y + 1, z, flower),
                        2..=4 => w.set(x, y + 1, z, "short_grass"),
                        _ => {}
                    }
                }
            }
            count += 1;
        }
    }
    count
}

// Snap to the road-facing curb only where two clear sidewalk blocks remain
// behind the post. Prioritize pay stations over individual meters.
fn meter(w: &mut World, (a, b): Cell, kiosk: bool, placed: &mut Vec<Cell>) -> bool {
    let mut best: Option<(i32, i32, i32, &str)> = None;
    for x in a - 3..=a + 3 {
        for z in b - 3..=b + 3 {
            let d = (x - a).pow(2) + (z - b).pow(2);
            if d > 9
                || !matches!(
                    surface(w, (x, z)),
                    "polished_andesite" | "grass_block" | "stone" | "smooth_stone"
                )
                || !clear(w, (x, z))
            {
                continue;
            }
            let y = w.ground(x, z);
            for (u, v, face) in DIR {
                let lot_edge = kiosk
                    && matches!(surface(w, (x, z)), "grass_block" | "stone")
                    && surface(w, (x + u, z + v)) == "light_gray_concrete"
                    && clear(w, (x + u, z + v));
                let curb = surface(w, (x - u, z - v)) == "gray_concrete"
                    && (1..=2).all(|i| {
                        let p = (x + i * u, z + i * v);
                        matches!(surface(w, p), "smooth_stone" | "stone_bricks")
                            && w.ground(p.0, p.1) == y
                            && clear(w, p)
                    });
                if !curb && !lot_edge {
                    continue;
                }
                if best.is_none_or(|(score, ..)| d < score) {
                    best = Some((d, x, z, face))
                }
            }
        }
    }
    let Some((_, x, z, face)) = best else {
        return false;
    };
    if placed
        .iter()
        .any(|&(i, j)| (x - i).pow(2) + (z - j).pow(2) < 25)
    {
        return false;
    }
    let y = w.ground(x, z);
    if kiosk {
        w.set(x, y + 1, z, "blue_concrete");
        w.set(x, y + 2, z, &format!("observer[facing={face}]"));
        w.set(x, y + 3, z, "polished_blackstone_slab");
    } else {
        w.set(x, y + 1, z, "iron_bars");
        w.set(
            x,
            y + 2,
            z,
            &format!("grindstone[face=floor,facing={face}]"),
        );
    }
    placed.push((x, z));
    true
}

fn detail_ways(w: &mut World, stations: &mut Vec<Cell>) -> (usize, usize, usize) {
    let mut lots = vec![];
    let mut aisles = vec![];
    let mut paint = 0;
    for line in fs::read_to_string("data/ways.jsonl")
        .unwrap()
        .lines()
        .filter(|l| l.contains("parking") || l.contains("cycleway"))
    {
        let mut f: Value = serde_json::from_str(line).unwrap();
        let t = f["tags"].take();
        if t["access"] == "no"
            || t["indoor"] == "yes"
            || t["bridge"] == "yes"
            || t["tunnel"] == "yes"
            || t["covered"] == "yes"
        {
            continue;
        }
        let p: Vec<Point> = serde_json::from_value(f["points"].take()).unwrap();
        if t["vending"] == "parking_tickets" && p.len() == 1 && t["fixme"].is_null() {
            stations.push(pixel(p[0]));
        } else if t["amenity"] == "parking"
            && t["parking"] == "surface"
            && p.len() > 3
            && p.first() == p.last()
        {
            lots.push((
                raster(&[p]),
                t["capacity:disabled"]
                    .as_str()
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(0),
            ));
        } else if t["service"] == "parking_aisle" {
            aisles.push(p)
        } else if t["highway"] == "cycleway"
            && !matches!(t["oneway"].as_str(), Some("yes" | "1" | "-1"))
        {
            // Short yellow skips on two-way trails, brighter conflict panels
            // only on the green gaps left between crossing bars.
            let crossing = t["cycleway"] == "crossing";
            let mut s = 4.;
            for e in p.windows(2) {
                let [x, z] = e[0];
                let dx = e[1][0] - x;
                let dz = e[1][1] - z;
                let len = dx.hypot(dz);
                if len < 0.01 {
                    continue;
                }
                let at = |d: f64, r: f64| {
                    pixel([x + (dx * d - dz * r) / len, z + (dz * d + dx * r) / len])
                };
                if crossing {
                    for i in 0..(len * 2.).ceil() as i32 {
                        for j in -2..=2 {
                            let (a, b) = at(i as f64 / 2., j as f64 / 2.);
                            if surface(w, (a, b)) == "green_terracotta" && clear(w, (a, b)) {
                                w.set(a, w.ground(a, b), b, "green_concrete");
                                paint += 1;
                            }
                        }
                    }
                } else {
                    while s < len {
                        let (a, b) = at(s, 0.);
                        if [-1., 0., 1.]
                            .iter()
                            .all(|&r| surface(w, at(s, r)) == "andesite")
                            && clear(w, (a, b))
                        {
                            w.set(a, w.ground(a, b), b, "yellow_terracotta");
                            paint += 1;
                        }
                        s += 7.;
                    }
                    s -= len;
                }
            }
        }
    }
    let mut stops = 0;
    let mut blue = 0;
    let mut pots = Vec::<Cell>::new();
    for path in aisles {
        let mut s = 1.45;
        for e in path.windows(2) {
            let [x, z] = e[0];
            let dx = e[1][0] - x;
            let dz = e[1][1] - z;
            let len = dx.hypot(dz);
            if len < 0.01 {
                continue;
            }
            while s < len {
                for side in [-1., 1.] {
                    let at = |offset: f64, depth: f64| {
                        pixel([
                            x + ((s + offset) * dx - side * depth * dz) / len,
                            z + ((s + offset) * dz + side * depth * dx) / len,
                        ])
                    };
                    let (a, b) = at(0., 7.);
                    if surface(w, (a, b)) != "light_gray_concrete"
                        || !clear(w, (a, b))
                        || ![-1.45, 1.45]
                            .iter()
                            .all(|&r| surface(w, at(r, 5.)) == "white_concrete")
                    {
                        continue;
                    }
                    let Some((lot, n)) = lots.iter_mut().find(|(lot, _)| lot.contains(&(a, b)))
                    else {
                        continue;
                    };
                    // Only perimeter stalls backed by a verge, never a through aisle.
                    let back = at(0., 8.5);
                    if lot.contains(&back)
                        || !matches!(
                            surface(w, back),
                            "grass_block" | "moss_block" | "smooth_stone" | "stone"
                        )
                    {
                        continue;
                    }
                    let bay = [3., 4., 5., 6.].map(|d| at(0., d));
                    if !bay
                        .iter()
                        .all(|&p| surface(w, p) == "light_gray_concrete" && clear(w, p))
                    {
                        continue;
                    }
                    if *n > 0 {
                        for (i, j) in bay {
                            w.set(i, w.ground(i, j), j, "blue_concrete");
                        }
                        *n -= 1;
                        blue += 1;
                    }
                    w.set(a, w.ground(a, b) + 1, b, "smooth_stone_slab");
                    stops += 1;
                    // Keep planters behind the wheel stops, off the paving.
                    let (i, j) = back;
                    if matches!(surface(w, back), "grass_block" | "moss_block")
                        && green(w, back)
                        && clear(w, back)
                        && pots
                            .iter()
                            .all(|&(u, v)| (i - u).pow(2) + (j - v).pow(2) >= 144)
                    {
                        let y = w.ground(i, j);
                        w.set(i, y + 1, j, "bricks");
                        w.set(
                            i,
                            y + 2,
                            j,
                            if (i + j) % 2 == 0 {
                                "potted_azure_bluet"
                            } else {
                                "potted_red_tulip"
                            },
                        );
                        pots.push(back);
                    }
                }
                s += 2.9;
            }
            s -= len;
        }
    }
    (stops, blue, paint)
}

pub fn detail(w: &mut World) {
    let cells = islands(w);
    let mut stations = vec![];
    let (stops, blue, paint) = detail_ways(w, &mut stations);
    let mut singles = vec![];
    for f in civic("parking") {
        if f["attributes"]["Status"] != "In service" {
            continue;
        }
        let g = &f["geometry"];
        let p = pixel(local([g["x"].as_f64().unwrap(), g["y"].as_f64().unwrap()]));
        if f["attributes"]["Meter_Type"] == "Multi-Space" {
            stations.push(p)
        } else {
            singles.push(p)
        }
    }
    let mut placed = vec![];
    let kiosks = stations
        .into_iter()
        .filter(|&p| meter(w, p, true, &mut placed))
        .count();
    let meters = singles
        .into_iter()
        .filter(|&p| meter(w, p, false, &mut placed))
        .count();
    eprintln!(
        "Median cells {cells}, meters {meters}, pay stations {kiosks}, wheel stops {stops}, blue bays {blue}, bike markings {paint}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn city_grid_faces_south() {
        assert_eq!(pixel(local([305980.83, 4771971.78])), (833, -300));
    }

    #[test]
    fn island_cutout_survives_reversed_ring() {
        let outer = vec![[-2., -2.], [2., -2.], [2., 2.], [-2., 2.], [-2., -2.]];
        let hole = vec![[-1., -1.], [-1., 1.], [1., 1.], [1., -1.], [-1., -1.]];
        let mask = raster(&[outer, hole]);
        assert_eq!(mask.len(), 12);
        assert!(!mask.contains(&(0, 0)));
        assert!(mask.contains(&(-2, 0)));
    }
}
