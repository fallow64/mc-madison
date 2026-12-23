//! OSM has pedestrian lamps missing from the municipal inventories. After
//! both surveys, infer occasional low posts along dark gaps on public walks.
use super::{Acorn, Light, World, crowded, inside};
use serde_json::Value;
use std::cmp::Reverse;

type Site = (i32, i32);
const LIT: i32 = 21;
const UNSPECIFIED: i32 = 23;

// Block light loses one level per face traversed. A diagonal street
// therefore needs closer posts in metres for the same dark interval.
fn light_distance((x, z): Site, posts: &[Site]) -> i32 {
    posts
        .iter()
        .map(|&(u, v)| (x - u).abs() + (z - v).abs())
        .min()
        .unwrap_or(i32::MAX)
}

// sports::memorial rebuilds the Camp Randall walks and clears their
// first three blocks after planting. Keep supplemental posts off that site.
fn memorial((x, z): Site) -> bool {
    (-1402..=-1291).contains(&x) && (119..=318).contains(&z)
}

fn acorn((x, z): Site, green: bool) -> Light {
    Light {
        x,
        z,
        style: Acorn,
        wood: false,
        green,
        silver: false,
        cool: false,
    }
}

// Unmarked sidewalks can continue a lit street. Keep larger pools of
// darkness there. Never infer lights on unmarked trails or unlit shoreways.
fn spacing(tags: &Value) -> Option<i32> {
    if !matches!(
        tags["access"].as_str(),
        None | Some("yes" | "public" | "permissive")
    ) || tags["foot"] == "no"
        || tags["area"] == "yes"
        || tags["crossing"].is_string()
        || tags["cycleway"] == "crossing"
        || tags["indoor"] == "yes"
        || !matches!(tags["footway"].as_str(), None | Some("sidewalk" | "path"))
    {
        return None;
    }
    match (tags["highway"].as_str()?, tags["lit"].as_str()) {
        ("footway" | "pedestrian" | "cycleway" | "path", Some("yes")) => Some(LIT),
        ("footway", None) if tags["footway"] == "sidewalk" => Some(UNSPECIFIED),
        _ => None,
    }
}

fn nearby_light(w: &World, (x, z): Site) -> bool {
    let g = w.ground(x, z);
    for dx in -7i32..=7 {
        for dz in -7i32..=7 {
            if dx * dx + dz * dz > 49 {
                continue;
            }
            for y in g + 1..=g + 6 {
                let b = w.get(x + dx, y, z + dz);
                if b == "lantern"
                    || b.starts_with("lantern[")
                    || b.starts_with("end_rod")
                    || matches!(b, "sea_lantern" | "glowstone" | "shroomlight")
                {
                    return true;
                }
            }
        }
    }
    false
}

pub(super) fn detail(w: &mut World, posts: &mut Vec<Site>) {
    let city = posts.len();
    let mut walks = Vec::new();
    for line in std::fs::read_to_string("data/ways.jsonl").unwrap().lines() {
        let mut way: Value = serde_json::from_str(line).unwrap();
        let tags = &way["tags"];
        if tags["highway"] == "street_lamp" {
            let [x, z]: [f64; 2] = serde_json::from_value(way["points"][0].take()).unwrap();
            let site = (x.round() as i32, z.round() as i32);
            // A second survey of the same pole must not slide down the curb.
            if inside(site.0, site.1)
                && !memorial(site)
                && posts
                    .iter()
                    .all(|&(u, v)| (site.0 - u).pow(2) + (site.1 - v).pow(2) >= 13 * 13)
                && !nearby_light(w, site)
            {
                acorn(site, false).place(w, posts, 13);
            }
        } else if let Some(gap) = spacing(tags) {
            let green = tags["footway"] != "sidewalk";
            let path: Vec<[f64; 2]> = serde_json::from_value(way["points"].take()).unwrap();
            walks.push((gap, green, path));
        }
    }
    let mapped = posts.len();
    let mut candidates = Vec::new();
    for (gap, green, path) in walks {
        for edge in path.windows(2) {
            let [x, z] = edge[0];
            let (dx, dz) = (edge[1][0] - x, edge[1][1] - z);
            let n = (dx.hypot(dz) / 5.).ceil() as i32;
            for i in 0..n {
                let t = (i as f64 + 0.5) / n as f64;
                let (u, v) = ((x + dx * t).round() as i32, (z + dz * t).round() as i32);
                let g = w.ground(u, v);
                if !matches!(
                    w.get(u, g, v),
                    "smooth_stone" | "stone_bricks" | "bricks" | "andesite"
                ) || (1..=2).any(|h| w.get(u, g + h, v) != "air")
                {
                    continue;
                }
                // Only the grass beside the walk, never the walking surface.
                for a in -2..=2 {
                    for b in -2..=2 {
                        let site = (u + a, v + b);
                        let h = w.ground(site.0, site.1);
                        if a * a + b * b > 5
                            || memorial(site)
                            || (h - g).abs() > 1
                            || !matches!(w.get(site.0, h, site.1), "grass_block" | "moss_block")
                        {
                            continue;
                        }
                        let d = light_distance(site, posts);
                        // Only extend an existing row onto an unmarked walk.
                        if d >= gap && (gap == LIT || d <= 32) {
                            candidates.push((gap, Reverse(d), site, green));
                        }
                    }
                }
            }
        }
    }
    // Prefer the centre of each gap. Leave a full gap on both sides
    // between inferred lamps, including those from intersecting ways.
    candidates.sort_unstable();
    candidates.dedup();
    for (gap, _, site, green) in candidates {
        let (x, z) = site;
        let g = w.ground(x, z);
        if light_distance(site, &posts[mapped..]) < 2 * gap
            || (1..=6).any(|h| w.get(x, g + h, z) != "air")
            || crowded(w, x, z)
            || nearby_light(w, site)
        {
            continue;
        }
        acorn(site, green).fixture(0, 4, 0, |_, h, b| w.set(x, g + h, z, b));
        posts.push(site);
    }
    eprintln!(
        "Pedestrian lighting: {} additional mapped posts, {} inferred on walk verges",
        mapped - city,
        posts.len() - mapped
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn diagonal_and_axial_gaps_have_the_same_light_loss() {
        let posts = [(0, 0), (60, 0)];
        assert_eq!(
            light_distance((48, 11), &posts),
            light_distance((0, 23), &posts)
        );
    }

    #[test]
    fn respect_unlit_and_nonpublic_walks() {
        let mut tags = json!({"highway":"cycleway","name":"Brittingham Park Path","lit":"no"});
        assert_eq!(spacing(&tags), None);
        assert_eq!(
            spacing(&json!({"highway":"footway","footway":"sidewalk","lit":"no"})),
            None
        );
        assert_eq!(
            spacing(&json!({"highway":"footway","footway":"sidewalk"})),
            Some(UNSPECIFIED)
        );
        tags["lit"] = json!("yes");
        assert_eq!(spacing(&tags), Some(LIT));
        tags["access"] = json!("private");
        assert_eq!(spacing(&tags), None);
        assert_eq!(
            spacing(&json!({"highway":"footway","footway":"crossing","lit":"yes"})),
            None
        );
    }
}
