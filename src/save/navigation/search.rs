//! Offline Paper search. Choose walkable destinations from the finished block
//! grid, since OSM points often fall inside buildings or behind their entrances.
use crate::{World, inside, ix, streets::signage};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
    io::{BufRead, BufReader},
    path::Path,
};

fn addresses(number: &str, street: &str) -> Vec<String> {
    let mut addresses = Vec::new();
    if !street.is_empty() {
        // Keep ranges and fractional numbers intact, split explicit lists.
        for n in number
            .split([',', ';'])
            .map(str::trim)
            .filter(|n| !n.is_empty())
        {
            addresses.push(format!("{n} {street}"));
        }
    }
    addresses
}

// Aim for the sidewalk on the site's side of its own street. At a corner
// this can be different from the closest road. For parks and campus sites
// far from a street, search for paving around the feature itself.
fn approach(roads: &[signage::Segment], street: &str, [x, z]: [f64; 2]) -> [f64; 2] {
    let mut best = f64::INFINITY;
    let mut point = [x, z];
    for road in roads {
        let [u, v] = road.unit;
        let dx = x - road.start[0];
        let dz = z - road.start[1];
        let t = (dx * u + dz * v).clamp(0., road.length);
        let (dx, dz) = (dx - t * u, dz - t * v);
        let d = dx.hypot(dz);
        let own = road.name == street;
        if d > if own { 64. } else { 32. } {
            continue;
        }
        let cost = if own { d } else { d + 64. };
        if cost < best {
            best = cost;
            let scale = 1. - 7. / d.max(7.);
            point = [x - dx * scale, z - dz * scale];
        }
    }
    point
}

// Only full blocks at terrain height, with open sky above. Prefer sidewalk
// paving to parking areas and grass even if a few blocks farther away.
fn surface(material: &str, above: &[u16]) -> Option<i32> {
    let penalty = match material {
        "smooth_stone" | "stone_bricks" | "polished_andesite" | "bricks" => 0,
        "light_gray_concrete" | "andesite" | "cobblestone" | "cut_sandstone" => 16,
        "grass_block" => 64,
        _ => return None,
    };
    above.iter().all(|&b| b == 0).then_some(penalty)
}

fn landing(w: &World, point: [f64; 2], site: [f64; 2]) -> Option<[i32; 5]> {
    let [cx, cz] = point.map(|n| n.round() as i32);
    let mut best = i32::MAX;
    let mut result = None;
    for dz in -24..=24 {
        for dx in -24..=24 {
            let d2 = dx * dx + dz * dz;
            let (x, z) = (cx + dx, cz + dz);
            if d2 >= best || d2 > 24 * 24 || !inside(x, z) {
                continue;
            }
            let ground = w.ground(x, z);
            let y = ground + 1;
            let column = &w.blocks[ix(x, z)];
            let Some(penalty) = surface(w.get(x, ground, z), &column[y as usize..]) else {
                continue;
            };
            if d2 + penalty < best {
                best = d2 + penalty;
                let yaw = (x as f64 - site[0]).atan2(site[1] - z as f64).to_degrees();
                result = Some([x, y, z, yaw.round() as i32, 0]);
            }
        }
    }
    result
}

#[derive(Default)]
struct Destination {
    street: String,
    site: [f64; 2],
    priority: (bool, usize),
    names: BTreeSet<String>,
}

impl Destination {
    fn add(&mut self, name: &str, street: &str, site: [f64; 2], priority: (bool, usize)) {
        // All tenants of a street address share one approach. Prefer the
        // building, then the most detailed polygon, then a single POI.
        if priority > self.priority {
            self.priority = priority;
            self.site = site;
            self.street = street.into();
        }
        if !name.is_empty() {
            self.names.insert(name.into());
        }
    }
}

pub(super) fn save(dir: &Path, world: &World) {
    let mut sites = BTreeMap::<String, Destination>::new();
    let mut standalone = Vec::new();
    for line in BufReader::new(fs::File::open("data/ways.jsonl").unwrap()).lines() {
        let mut way: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let tags = way["tags"].take();
        let field = |key: &str| tags[key].as_str().unwrap_or("").trim();
        let street = field("addr:street");
        let addresses = addresses(field("addr:housenumber"), street);
        // Exclude individual road segments, bus stops and other linear features.
        let name = if [
            "building",
            "amenity",
            "shop",
            "tourism",
            "leisure",
            "historic",
            "office",
            "craft",
            "place",
            "landuse",
            "healthcare",
        ]
        .iter()
        .any(|key| !field(key).is_empty())
        {
            field("name")
        } else {
            ""
        };
        if addresses.is_empty() && name.is_empty() {
            continue;
        }
        let points: Vec<[f64; 2]> = serde_json::from_value(way["points"].take()).unwrap();
        let Some(&first) = points.first() else {
            continue;
        };
        let (mut min, mut max) = (first, first);
        for p in &points {
            for i in 0..2 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
        let site = [(min[0] + max[0]) / 2., (min[1] + max[1]) / 2.];
        if !inside(site[0].round() as i32, site[1].round() as i32) {
            continue;
        }
        let priority = (!field("building").is_empty(), points.len());
        if addresses.is_empty() {
            let mut place = Destination::default();
            place.add(name, street, site, priority);
            standalone.push((String::new(), place));
        } else {
            for address in addresses {
                sites
                    .entry(address)
                    .or_default()
                    .add(name, street, site, priority);
            }
        }
    }

    let roads = signage::search_streets();
    let mut rows = BTreeSet::new();
    for (address, mut place) in sites.into_iter().chain(standalone) {
        let Some(arrival) = super::teleports::storefront(&address).or_else(|| {
            let point = approach(&roads, &place.street, place.site);
            landing(world, point, place.site)
        }) else {
            continue;
        };
        if place.names.is_empty() {
            place.names.insert(String::new());
        }
        for name in place.names {
            let clean = |s: &str| s.replace(['\t', '\r', '\n'], " ");
            rows.insert((clean(&name), clean(&address), arrival));
        }
    }
    let mut text = String::from("name\taddress\tx\ty\tz\tyaw\tpitch\n");
    for (name, address, [x, y, z, yaw, pitch]) in rows {
        writeln!(text, "{name}\t{address}\t{x}\t{y}\t{z}\t{yaw}\t{pitch}").unwrap();
    }
    fs::write(dir.join("madison/search.tsv"), text).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tenants_share_the_building() {
        let mut destination = Destination::default();
        destination.add("Cafe", "State Street", [2., 1.], (false, 1));
        destination.add("", "State Street", [5., 3.], (true, 5));
        destination.add("Books", "State Street", [8., 2.], (false, 20));
        assert_eq!(destination.site, [5., 3.]);
        assert_eq!(
            destination.names,
            BTreeSet::from(["Books".into(), "Cafe".into()])
        );
    }

    #[test]
    fn university_books_uses_the_mall_entrance() {
        assert_eq!(
            super::super::teleports::storefront("711 State Street"),
            Some([-352, 64, -256, 0, -6])
        );
    }

    #[test]
    fn street_numbers() {
        assert_eq!(
            addresses("311; 313, 315,", "State Street"),
            ["311 State Street", "313 State Street", "315 State Street"]
        );
        assert_eq!(
            addresses("708 1/4", "State Street"),
            ["708 1/4 State Street"]
        );
        assert!(addresses("311", "").is_empty());
        assert!(addresses("", "State Street").is_empty());
    }

    #[test]
    fn own_street_takes_priority_at_corners() {
        let roads = [
            signage::Segment {
                name: "Front".into(),
                start: [0., 0.],
                unit: [1., 0.],
                length: 100.,
            },
            signage::Segment {
                name: "Side".into(),
                start: [0., 0.],
                unit: [0., 1.],
                length: 100.,
            },
        ];
        assert_eq!(approach(&roads, "Front", [12., 20.]), [12., 7.]);
        assert_eq!(approach(&roads, "", [12., 20.]), [7., 20.]);
        assert_eq!(approach(&roads, "Side", [140., 20.]), [140., 20.]);
    }

    #[test]
    fn require_open_air_and_solid_ground() {
        assert_eq!(surface("smooth_stone", &[0; 100]), Some(0));
        assert_eq!(surface("water", &[0; 100]), None);
        assert_eq!(surface("grass_block", &[0, 1, 0]), None);
        assert_eq!(surface("smooth_stone", &[0, 0, 0, 0, 1]), None);
    }
}
