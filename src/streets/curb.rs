//! Small fixtures from individual OSM points. Snap to the nearest free
//! curb within a metre of the observation, leaving a way past on the inside.
use crate::{World, inside, world::models::Model};
use std::f32::consts::FRAC_PI_2;

const STEEL: &str = "polished_andesite";
const IRON: &str = "polished_blackstone";
const BLUE: &str = "blue_concrete";
const WHITE: &str = "smooth_quartz";

fn collection_box(m: &mut Model) {
    for u in [-0.28, 0.28] {
        for v in [-0.22, 0.22] {
            m.put(BLUE, [u, 0.17, v], [0.09, 0.34, 0.09]);
        }
    }
    m.put(BLUE, [0., 0.64, 0.], [0.76, 0.81, 0.64]);
    // Rolled shoulders, projecting mail slot and the pickup card.
    m.put(BLUE, [0., 1.13, 0.], [0.76, 0.17, 0.41]);
    for side in [-1., 1.] {
        m.angled(
            BLUE,
            [0., 1.08, side * 0.22],
            [0.24, 0.18, 0.76],
            FRAC_PI_2,
            -side * 0.60,
        );
    }
    m.put(IRON, [0., 0.98, 0.33], [0.59, 0.10, 0.03]);
    m.put(BLUE, [0., 1.06, 0.36], [0.65, 0.055, 0.14]);
    m.put(WHITE, [0., 0.76, 0.33], [0.29, 0.25, 0.018]);
    m.put("red_concrete", [0., 0.83, 0.344], [0.29, 0.035, 0.015]);
}

fn hydrant(m: &mut Model, body: &'static str) {
    m.put(IRON, [0., 0.06, 0.], [0.43, 0.12, 0.43]);
    m.put(body, [0., 0.44, 0.], [0.31, 0.74, 0.31]);
    m.put(body, [0., 0.76, 0.], [0.39, 0.065, 0.39]);
    m.put(body, [0., 0.855, 0.], [0.21, 0.12, 0.21]);
    m.put(STEEL, [0., 0.56, 0.], [0.61, 0.17, 0.17]);
    m.put(STEEL, [0., 0.48, -0.21], [0.23, 0.23, 0.13]);
}

fn site(w: &World, x: i32, z: i32) -> Option<(i32, i32, i32, usize)> {
    let mut best = None;
    for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
        let (u, v) = (x + a, z + b);
        let y = w.ground(u, v);
        if !matches!(
            w.get(u, y, v),
            "grass_block" | "smooth_stone" | "bricks" | "stone_bricks" | "polished_andesite"
        ) || !(1..=3).all(|h| w.get(u, y + h, v) == "air")
        {
            continue;
        }
        for (dir, (dx, dz)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
            let Some(distance) = (1..=5).find(|d| {
                let (i, j) = (u + d * dx, v + d * dz);
                matches!(
                    w.get(i, w.ground(i, j), j),
                    "gray_concrete" | "green_terracotta"
                )
            }) else {
                continue;
            };
            // Keep a continuous strip along the sidewalk behind each fixture.
            if !(-1..=1).all(|d| {
                let (i, j) = (u - dx + d * dz, v - dz - d * dx);
                let g = w.ground(i, j);
                (g - y).abs() <= 1
                    && (1..=2).all(|h| w.get(i, g + h, j) == "air")
                    && !matches!(w.get(i, g, j), "water" | "air" | "gray_concrete")
            }) {
                continue;
            }
            let score = (a.abs() + b.abs(), distance, dir, u, y, v);
            if best.is_none_or(|old| score < old) {
                best = Some(score)
            }
        }
    }
    best.map(|(_, _, dir, u, y, v)| (u, y, v, dir))
}

pub fn detail(w: &mut World) {
    let (mut boxes, mut hydrants) = (0, 0);
    for line in std::fs::read_to_string("data/ways.jsonl").unwrap().lines() {
        if !line.contains("\"fire_hydrant\"") && !line.contains("\"post_box\"") {
            continue;
        }
        let node: serde_json::Value = serde_json::from_str(line).unwrap();
        let tags = &node["tags"];
        let mail = tags["amenity"] == "post_box" && tags["operator:short"] == "USPS";
        if !mail && (tags["emergency"] != "fire_hydrant" || tags["fire_hydrant:type"] == "wall") {
            continue;
        }
        let points = node["points"].as_array().unwrap();
        if points.len() != 1 {
            continue;
        }
        let [x, z] = [0, 1].map(|i| points[0][i].as_f64().unwrap().round() as i32);
        if !inside(x, z) {
            continue;
        }
        let Some((x, y, z, dir)) = site(w, x, z) else {
            continue;
        };
        w.set(x, y + 1, z, "barrier");
        let mut m = w.model(x, y + 1, z, dir as f32 * FRAC_PI_2, 0.8);
        if mail {
            collection_box(&mut m);
            boxes += 1;
        } else {
            hydrant(
                &mut m,
                if tags["colour"] == "black" {
                    IRON
                } else {
                    "red_concrete"
                },
            );
            hydrants += 1;
        }
        if std::env::var_os("MADISON_PROBES").is_some() {
            eprintln!("CURB {mail} {x} {y} {z} {dir}");
        }
    }
    eprintln!("Street corners: {boxes} postal boxes, {hydrants} hydrants");
}
