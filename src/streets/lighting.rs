//! City of Madison luminaires and utility lights (UTM 16N). Run after
//! architecture and signals, before planting. Heights are voxel estimates.
mod walks;

use crate::world::gis;
use crate::{World, inside};

const DIRS: [(i32, i32, &str, &str); 4] = [
    (1, 0, "east", "west"),
    (-1, 0, "west", "east"),
    (0, 1, "south", "north"),
    (0, -1, "north", "south"),
];

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Acorn,
    State,
    Drop,
    Avenue,
    Box,
    Cobra,
}
use Style::*;

struct Light {
    x: i32,
    z: i32,
    style: Style,
    wood: bool,
    green: bool,
    silver: bool,
    cool: bool,
}

fn inventory() -> Vec<Light> {
    let mut lights = Vec::new();
    for page in ["lighting", "utility", "lightsW", "utilityW"] {
        for f in gis::features(page) {
            let a = &f["attributes"];
            if !a["Removal_Date"].is_null() {
                continue;
            }
            let p = &f["geometry"];
            let x = (p["x"].as_f64().unwrap() - 305148.088).round() as i32;
            let z = (4771671.624 - p["y"].as_f64().unwrap()).round() as i32;
            if !inside(x, z) {
                continue;
            }
            let style = match a["Fixture_Type"].as_str().unwrap_or("").trim() {
                "State Street" => State,
                "Tear Drop" => Drop,
                "E Washington" => Avenue,
                "Cobra" | "Talon" => Cobra,
                "Shoebox" | "KIM" | "Lumark" => Box,
                _ if page.starts_with("utility") => Cobra,
                _ => Acorn,
            };
            let color = a["Color"].as_str().unwrap_or("");
            let silver = color == "Gray" || (color.is_empty() && matches!(style, Cobra | Box));
            let green = color.eq_ignore_ascii_case("green") || style == Avenue;
            lights.push(Light {
                x,
                z,
                style,
                wood: a["Pole_Type"] == "Wood",
                silver,
                green,
                cool: a["Color_Temp"] == "4000K",
            });
        }
    }
    // Prefer distinctive fittings at co-located or multi-head records.
    lights.sort_by_key(|l| match l.style {
        State | Drop | Avenue => 0,
        Acorn => 1,
        _ => 2,
    });
    lights
}

fn pavement(b: &str) -> bool {
    matches!(
        b,
        "smooth_stone"
            | "bricks"
            | "stone_bricks"
            | "dirt_path"
            | "gravel"
            | "packed_mud"
            | "stone"
    )
}

fn verge(w: &World, x: i32, z: i32) -> Option<i32> {
    let g = w.ground(x, z);
    let floor = w.get(x, g, z);
    if matches!(floor, "grass_block" | "moss_block") {
        return Some(0);
    }
    if !pavement(floor) {
        return None;
    }
    // Only use the outer row of a walk with room to pass beside the pole.
    let mut edge = false;
    let mut room = 0;
    for (dx, dz, _, _) in DIRS {
        let (u, v) = (x + dx, z + dz);
        let h = w.ground(u, v);
        let b = w.get(u, h, v);
        edge |= matches!(
            b,
            "grass_block"
                | "moss_block"
                | "polished_andesite"
                | "gray_concrete"
                | "gray_terracotta"
        );
        if pavement(b) && (h - g).abs() <= 1 && (1..=2).all(|i| w.get(u, h + i, v) == "air") {
            room += 1;
        }
    }
    (edge && room >= 3).then_some(3)
}

fn crowded(w: &World, x: i32, z: i32) -> bool {
    for dx in -4i32..=4 {
        for dz in -4i32..=4 {
            let d = dx * dx + dz * dz;
            if d > 16 {
                continue;
            }
            let (u, v) = (x + dx, z + dz);
            let h = w.ground(u, v);
            // Signals have a yellow collar and a black-backed head.
            if w.get(u, h + 4, v) == "yellow_terracotta"
                || w.get(u, h + 6, v) == "black_concrete" && w.get(u, h + 5, v) == "black_concrete"
                || d <= 9 && (1..=3).any(|i| w.get(u, h + i, v).contains("_door"))
                // Keep poles clear of both faces of mounted street names.
                || d <= 4 && (2..=5).any(|i| w.get(u,h+i,v).contains("_wall_sign["))
                || d <= 2
                    && (1..=2)
                        .any(|i| !matches!(w.get(u, h + i, v), "air" | "short_grass" | "fern"))
            {
                return true;
            }
        }
    }
    false
}

impl Light {
    // Look down each possible arm, favoring streets over walks and nearer
    // lanes over distant ones. Broad uninterrupted pavement gets a high mast.
    fn aim(&self, w: &World, x: i32, z: i32) -> Option<(usize, i32, i32)> {
        let (score, dir, wide) = DIRS
            .iter()
            .enumerate()
            .map(|(i, &(dx, dz, _, _))| {
                let mut score = 0;
                let mut road = 0;
                for n in 1..=8 {
                    let (u, v) = (x + n * dx, z + n * dz);
                    let h = w.ground(u, v);
                    if !inside(u, v) || (h - w.ground(x, z)).abs() > 2 {
                        break;
                    }
                    let b = w.get(u, h, v);
                    if matches!(
                        b,
                        "gray_concrete" | "gray_terracotta" | "white_concrete" | "yellow_concrete"
                    ) {
                        score += 4 * (9 - n);
                        road += 1;
                    } else if pavement(b) {
                        score += 9 - n;
                    }
                }
                (score, i, road >= 6)
            })
            .max()?;
        if score == 0 {
            return None;
        }
        let (height, reach) = match self.style {
            Acorn => (4, 0),
            State => (6, 2),
            Drop => (7, 2),
            Avenue => (9, 3),
            Box => (if wide { 8 } else { 6 }, 1),
            Cobra if wide && !self.wood => (10, 3),
            Cobra => (8, 2),
        };
        Some((dir, height, reach))
    }

    fn place(&self, w: &mut World, used: &mut Vec<(i32, i32)>, gap: i32) {
        let mut sites = Vec::new();
        for dx in -3..=3 {
            for dz in -3..=3 {
                let (x, z) = (self.x + dx, self.z + dz);
                let d = dx * dx + dz * dz;
                if d > 9 || !inside(x, z) {
                    continue;
                }
                if let Some(cost) = verge(w, x, z) {
                    sites.push((2 * d + cost, x, z));
                }
            }
        }
        sites.sort_unstable();
        for (_, x, z) in sites {
            if used
                .iter()
                .any(|&(u, v)| (u - x).pow(2) + (v - z).pow(2) < gap * gap)
            {
                continue;
            }
            let Some((dir, h, len)) = self.aim(w, x, z) else {
                continue;
            };
            let (dx, dz, _, _) = DIRS[dir];
            let g = w.ground(x, z);
            if g + h + 2 >= 192
                || (1..=h + 2).any(|i| w.get(x, g + i, z) != "air")
                || (1..=len).any(|n| {
                    let (u, v) = (x + n * dx, z + n * dz);
                    !inside(u, v)
                        || g + h - w.ground(u, v) < 5
                        || (h - 2..=h + 1).any(|i| w.get(u, g + i, v) != "air")
                })
                || crowded(w, x, z)
            {
                continue;
            }

            self.fixture(dir, h, len, |n, rise, block| {
                w.set(x + n * dx, g + rise, z + n * dz, block)
            });
            used.push((x, z));
            return;
        }
    }
    // Coordinates are metres along the checked arm and above the sidewalk.
    // Keep the luminous point in its original cell, including on pendant arms.
    fn fixture(&self, dir: usize, h: i32, len: i32, mut put: impl FnMut(i32, i32, &str)) {
        let (_, _, out, back) = DIRS[dir];
        let (base, shaft, rail, knee, shade) = if self.green {
            (
                "prismarine_wall",
                "warped_fence",
                "waxed_oxidized_cut_copper_slab",
                "waxed_oxidized_cut_copper_stairs",
                "waxed_oxidized_copper_trapdoor",
            )
        } else if self.silver {
            (
                "andesite_wall",
                "pale_oak_fence",
                "light_gray_concrete_slab",
                "polished_andesite_stairs",
                "iron_trapdoor",
            )
        } else {
            (
                "polished_blackstone_wall",
                "nether_brick_fence",
                "polished_blackstone_slab",
                "polished_blackstone_stairs",
                "dark_oak_trapdoor",
            )
        };
        let shaft = if self.wood { "spruce_fence" } else { shaft };
        let socket = if matches!(self.style, State | Drop | Avenue) {
            h - 1
        } else {
            h
        };
        // Cast pedestal and slender shaft. A fence post is twice as thick
        // as the old bars and has a solid centre for the standing lantern.
        for y in 1..socket {
            if y == 1 && !self.wood {
                put(0, y, &format!("{base}[up=true]"));
            } else {
                put(0, y, shaft);
            }
        }
        if self.style == Acorn {
            put(0, h, "lantern");
            return;
        }
        let beam = socket + 1;
        // The upper half of the knee meets the underside of the rail.
        // Its full-height end faces the mast. Explicit joins eliminate
        // the half-block of daylight at the root of the arm.
        if len >= 2 {
            put(0, socket, &format!("{shaft}[{out}=true]"));
            put(1, socket, &format!("{knee}[facing={back},half=top]"));
        } else {
            put(0, socket, shaft);
        }
        put(0, beam, &format!("{base}[up=true,{out}=low]"));
        for n in 1..len {
            put(n, beam, rail);
        }
        // A flat shoebox housing or a shallow visor, both flush to the
        // bottom of the rail to support the lantern hook on block updates.
        if self.style == Box {
            put(len, beam, rail);
        } else {
            put(len, beam, &format!("{shade}[half=bottom,facing={back}]"));
        }
        // The shader gives copper lanterns a strong green cast. Keep the
        // patina on the metalwork, and use a small white tube on 4000 K sites.
        put(
            len,
            socket,
            if self.cool {
                "end_rod[facing=down]"
            } else {
                "lantern[hanging=true]"
            },
        );
    }
}

pub fn detail(w: &mut World) {
    let lights = inventory();
    let mut used = Vec::new();
    for light in &lights {
        let gap = if matches!(light.style, Acorn | State) {
            8
        } else {
            11
        };
        light.place(w, &mut used, gap);
    }
    eprintln!(
        "Lighting: {} posts from {} active records",
        used.len(),
        lights.len()
    );
    walks::detail(w, &mut used);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn every_fixture_keeps_its_socket_and_support_inside_the_clearance_check() {
        for (style, h, len, socket) in [
            (Acorn, 4, 0, 4),
            (State, 6, 2, 5),
            (Drop, 7, 2, 6),
            (Avenue, 9, 3, 8),
            (Box, 6, 1, 6),
            (Box, 8, 1, 8),
            (Cobra, 8, 2, 8),
            (Cobra, 10, 3, 10),
        ] {
            for (dir, &(_, _, out, back)) in DIRS.iter().enumerate() {
                let light = Light {
                    x: 0,
                    z: 0,
                    style,
                    wood: false,
                    green: style == Avenue,
                    silver: style == Cobra,
                    cool: style == Avenue,
                };
                let mut parts = BTreeMap::new();
                light.fixture(dir, h, len, |n, y, s| {
                    assert!((0..=len).contains(&n));
                    assert!((if n == 0 { 1..=h + 2 } else { h - 2..=h + 1 }).contains(&y));
                    assert!(parts.insert((n, y), s.to_owned()).is_none());
                });
                assert!((1..socket).all(|y| parts.contains_key(&(0, y))));
                if style == Acorn {
                    assert_eq!(parts[&(0, h)], "lantern");
                } else {
                    assert!(parts[&(0, socket + 1)].contains(&format!("{out}=low")));
                    assert!((1..=len).all(|n| parts.contains_key(&(n, socket + 1))));
                    let cap = &parts[&(len, socket + 1)];
                    assert!(cap.ends_with("_slab") || cap.contains("half=bottom"));
                    assert!(matches!(
                        parts[&(len, socket)].as_str(),
                        "lantern[hanging=true]" | "end_rod[facing=down]"
                    ));
                    if len > 1 {
                        assert!(parts[&(1, socket)].contains(&format!("facing={back}")));
                    }
                }
            }
        }
    }
}
