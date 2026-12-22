//! Mapped public gardens and small residential borders.
use crate::World;
use std::collections::BTreeSet;

fn soil(w: &World, x: i32, z: i32) -> bool {
    let y = w.ground(x, z);
    matches!(w.get(x, y, z), "grass_block" | "moss_block")
        && matches!(
            w.get(x, y + 1, z),
            "air"
                | "fern"
                | "short_grass"
                | "allium"
                | "oxeye_daisy"
                | "poppy"
                | "dandelion"
                | "orange_tulip"
                | "pink_tulip"
                | "cornflower"
                | "azure_bluet"
                | "azalea"
                | "flowering_azalea"
                | "azalea_leaves[persistent=true]"
                | "flowering_azalea_leaves[persistent=true]"
        )
        && w.get(x, y + 2, z) == "air"
}

// Madison Neighborhood Grant Program, 2008 restoration, p.44. The three
// cast iron tiers fit inside the existing loop of pavers on Mansion Hill.
fn fountain(w: &mut World) {
    let y = w.ground(570, -643);
    for x in 568i32..=572 {
        for z in -645i32..=-641 {
            let r = (x - 570).pow(2) + (z + 643).pow(2);
            let height = match r {
                0 => 4,
                1 => 2,
                2..=5 => 1,
                _ => continue,
            };
            let g = w.ground(x, z);
            if (g - y).abs() > 1
                || !matches!(w.get(x, g, z), "smooth_stone" | "stone_bricks")
                || (g + 1..=y + height).any(|h| w.get(x, h, z) != "air")
            {
                return;
            }
        }
    }
    for a in -2i32..=2 {
        for b in -2i32..=2 {
            let (x, z) = (570 + a, -643 + b);
            let r = a * a + b * b;
            if r > 5 {
                continue;
            }
            w.set(x, y, z, "polished_blackstone_bricks");
            w.set(
                x,
                y + 1,
                z,
                match r {
                    0 => "polished_blackstone_wall",
                    1 | 2 => "water",
                    _ => "polished_blackstone",
                },
            );
            if r == 1 {
                w.set(x, y + 2, z, "polished_blackstone_slab[type=top]");
            }
        }
    }
    w.set(570, y + 2, -643, "chiseled_polished_blackstone");
    w.set(570, y + 3, -643, "polished_blackstone_wall");
    w.set(570, y + 4, -643, "water_cauldron[level=3]");
}

fn period(w: &mut World) {
    fountain(w);
    // Street-side ironwork. Leave the entrances at both ends open. Connect
    // only actual horizontal neighbours, including the diagonal stair steps.
    let mut fence = BTreeSet::new();
    let line = |x| -623 - (9 * (x - 560)) / 10;
    for x in 561..=581 {
        for z in line(x)..=line(x - 1) {
            if soil(w, x, z) {
                fence.insert((x, w.ground(x, z) + 1, z));
            }
        }
    }
    for &(x, y, z) in &fence {
        let join = |dx, dz| fence.contains(&(x + dx, y, z + dz));
        let bars = format!(
            "iron_bars[north={},east={},south={},west={}]",
            join(0, -1),
            join(1, 0),
            join(0, 1),
            join(-1, 0)
        );
        w.set(x, y, z, &bars);
    }
    for x in 552..=583 {
        for z in -658..=-625 {
            let g = w.ground(x, z);
            let r = (x - 570) * (x - 570) + (z + 643) * (z + 643);
            if r < 31
                && matches!(w.get(x, g, z), "smooth_stone" | "stone_bricks")
                && w.get(x, g + 1, z) == "air"
            {
                w.set(
                    x,
                    g,
                    z,
                    if r <= 9 {
                        "polished_andesite"
                    } else {
                        "bricks"
                    },
                );
            }
            if !soil(w, x, z) || fence.contains(&(x, g + 1, z)) {
                continue;
            }
            let d = line(x) - z;
            let along = x + z + 76;
            // Plant long ribbons along the fence and two shorter, curved
            // borders following the turn of the circular walk.
            let curved_border = along.abs() < 4 && (554..=565).contains(&x) && z <= -633;
            if !((1..=4).contains(&d) || (31..=60).contains(&r) || curved_border) {
                continue;
            }
            if x - z < 1188 || x - z > 1228 || x + z < -84 || d <= 0 {
                continue;
            }
            let h = (x * 71 + z * 29 + x * z * 11).rem_euclid(17);
            let plant = if d == 1 && h < 9 && w.get(x, g, z) == "grass_block" {
                w.set(x, g + 2, z, "rose_bush[half=upper]");
                "rose_bush[half=lower]"
            } else if d == 1 || (r >= 51 && h < 5) {
                "azalea"
            } else if h < 3 {
                "fern"
            } else if h < 6 {
                "oxeye_daisy"
            } else {
                ["poppy", "pink_tulip", "allium", "flowering_azalea"][((x - z) / 6 % 4) as usize]
            };
            w.set(x, g + 1, z, plant);
        }
    }
}

// UW Botany's garden plan (Garden Art, p.19) shows the kidney-shaped upper
// pond and lower pool on opposite sides of the short bridge. Trace their
// OSM shorelines as inclusive spans, omitting the bridge and its abutments.
fn pond(w: &mut World) {
    let level = w.ground(-874, -128);
    let mut cells = BTreeSet::new();
    for (z, left, right) in [
        (-137, -876, -875),
        (-136, -877, -873),
        (-135, -877, -872),
        (-134, -877, -871),
        (-133, -877, -870),
        (-132, -877, -870),
        (-131, -877, -870),
        (-130, -877, -869),
        (-129, -876, -871),
        (-128, -876, -875),
        (-126, -874, -872),
        (-125, -875, -871),
        (-124, -875, -870),
        (-123, -876, -870),
        (-122, -875, -870),
        (-121, -874, -870),
        (-120, -873, -870),
        (-119, -871, -870),
    ] {
        for x in left..=right {
            let y = w.ground(x, z);
            if soil(w, x, z)
                && (level..=level + 1).contains(&y)
                && w.get(x, level - 1, z) == "dirt"
                && [(0, 1), (1, 0), (-1, 0), (0, -1)].iter().all(|&(a, b)| {
                    w.ground(x + a, z + b) >= level && w.get(x + a, level, z + b) != "air"
                })
            {
                cells.insert((x, z));
            }
        }
    }
    for &(x, z) in &cells {
        let y = w.ground(x, z);
        for h in level + 1..=y + 1 {
            w.set(x, h, z, "air");
        }
        w.set(
            x,
            level - 1,
            z,
            if (x + z) % 3 == 0 { "gravel" } else { "clay" },
        );
        w.set(x, level, z, "water");
        if matches!(
            (x, z),
            (-876, -134) | (-875, -133) | (-876, -132) | (-871, -131) | (-872, -122) | (-873, -122)
        ) {
            w.set(x, level + 1, z, "lily_pad");
        }
        for (a, b) in [(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)] {
            if cells.contains(&(a, b)) || !soil(w, a, b) {
                continue;
            }
            let g = w.ground(a, b);
            let rock = match (a + 3 * b).rem_euclid(7) {
                0 | 1 => "mossy_cobblestone_slab",
                2 => "andesite_slab",
                3 => "mossy_cobblestone",
                _ => "fern",
            };
            w.set(a, g + 1, b, rock);
        }
    }
}

fn botany(w: &mut World) {
    pond(w);
    // Class of 1952 Plaza. Follow the surveyed pavement, keeping both
    // lawn islands green and the north-south walk as a darker axis.
    for x in -870..=-854 {
        for z in -135..=-120 {
            let g = w.ground(x, z);
            let r = (x + 862) * (x + 862) + (z + 127) * (z + 127);
            if r <= 60 && w.get(x, g, z) == "smooth_stone" && w.get(x, g + 1, z) == "air" {
                w.set(x, g, z, if r >= 43 { "bricks" } else { "cut_sandstone" });
            }
        }
    }
    // Curved drifts within the mapped beds to either side of the lawns.
    // Keep them low, including under the broad existing canopy.
    for (cx, cz, rx, rz, tilt, colors) in [
        (-915, -142, 3, 11, 0, ["fern", "allium", "azure_bluet"]),
        (
            -900,
            -149,
            10,
            3,
            5,
            ["allium", "cornflower", "oxeye_daisy"],
        ),
        (
            -897,
            -126,
            7,
            3,
            1,
            ["pink_tulip", "flowering_azalea", "oxeye_daisy"],
        ),
        (-885, -108, 18, 2, 0, ["poppy", "orange_tulip", "dandelion"]),
        (-866, -137, 3, 4, 0, ["fern", "cornflower", "azure_bluet"]),
        (-856, -136, 3, 4, 0, ["allium", "pink_tulip", "oxeye_daisy"]),
        (-841, -107, 12, 2, 0, ["dandelion", "orange_tulip", "poppy"]),
    ] {
        for x in cx - rx..=cx + rx {
            let a = x - cx;
            let middle = cz + a * tilt / 10;
            for z in middle - rz..=middle + rz {
                let b = z - middle;
                if a * a * rz * rz + b * b * rx * rx > rx * rx * rz * rz || !soil(w, x, z) {
                    continue;
                }
                let y = w.ground(x, z);
                let color = if b < 0 {
                    0
                } else if b == 0 {
                    1
                } else {
                    2
                };
                let flower = if (x * z + 3 * x - z) % 7 == 0 {
                    "fern"
                } else {
                    colors[color]
                };
                w.set(x, y + 1, z, flower);
            }
        }
    }
}

type Point = (i32, i32);
const SIDES: [Point; 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

// Look down as well as up. A basement landing can be three blocks below
// the lawn, and the ground grid predates the excavation.
fn clear_border<'a>(get: impl Fn(i32, i32, i32) -> &'a str) -> bool {
    matches!(get(0, 0, 0), "grass_block" | "moss_block")
        && matches!(get(0, 1, 0), "air" | "short_grass")
        && get(0, 2, 0) == "air"
        && (-2i32..=2).all(|a| {
            (-2i32..=2).all(|b| {
                let near = a.abs().max(b.abs()) <= 1;
                (-3..=3).all(|h| {
                    let block = get(a, h, b);
                    !block.contains("_door[")
                        && !(near
                            && (block.contains("_stairs") || (h <= 1 && block.contains("glass"))))
                })
            })
        })
}

// A short run along a rasterized wall can step diagonally. Don't bridge
// gaps in the grass or carry the bed over a retaining edge.
fn border(cells: &BTreeSet<Point>, start: Point, limit: usize) -> Vec<Point> {
    let mut bed = vec![start];
    let mut i = 0;
    while i < bed.len() && bed.len() < limit {
        let (x, z) = bed[i];
        for (a, b) in SIDES
            .into_iter()
            .chain([(1, 1), (-1, 1), (-1, -1), (1, -1)])
        {
            let p = (x + a, z + b);
            if cells.contains(&p) && !bed.contains(&p) {
                bed.push(p);
                if bed.len() == limit {
                    break;
                }
            }
        }
        i += 1;
    }
    bed
}

fn residential(w: &mut World) {
    use std::io::{BufRead, BufReader};
    let ways = BufReader::new(std::fs::File::open("data/ways.jsonl").unwrap());
    let mut cuts = Vec::new();
    for line in ways.lines() {
        let line = line.unwrap();
        if !line.contains("\"building\":\"house\"") && !line.contains("\"building\":\"detached\"") {
            continue;
        }
        let mut way: serde_json::Value = serde_json::from_str(&line).unwrap();
        let ring: Vec<[f64; 2]> = serde_json::from_value(way["points"].take()).unwrap();
        if ring.len() < 4 || ring.first() != ring.last() {
            continue;
        }
        let [x0, z0] = ring[0].map(|v| v.round() as i32);
        let seed = (x0 * 73 + z0 * 31).unsigned_abs() as usize;
        if seed.is_multiple_of(5) {
            continue;
        }
        let lo = ring.iter().map(|p| p[1].ceil() as i32).min().unwrap();
        let hi = ring.iter().map(|p| p[1].ceil() as i32).max().unwrap();
        let mut cells = BTreeSet::new();
        for z in lo..hi {
            crate::buildings::raster(std::slice::from_ref(&ring), z, &mut cuts);
            for pair in cuts.chunks_exact(2) {
                for x in pair[0]..pair[1] {
                    if !crate::inside(x, z) {
                        continue;
                    }
                    for (a, b) in SIDES {
                        let (u, v) = (x + a, z + b);
                        let g = w.ground(u, v);
                        if g == 0 || !matches!(w.get(u, g, v), "grass_block" | "moss_block") {
                            continue;
                        }
                        if (1..=2).all(|h| w.get(x, g + h, z) != "air")
                            && clear_border(|dx, h, dz| w.get(u + dx, g + h, v + dz))
                        {
                            cells.insert((u, v));
                        }
                    }
                }
            }
        }
        // Prefer greenery in the orthophoto and the edge facing a walk.
        // A shaded side yard gets ferns rather than a second flowering row.
        let best = cells
            .iter()
            .filter_map(|&(x, z)| {
                let g = w.ground(x, z);
                let bed = border(&cells, (x, z), 3 + seed % 3);
                if bed.len() < 3 || bed.iter().any(|&(a, b)| w.ground(a, b) != g) {
                    return None;
                }
                let [r, c, b] = w.color(x, z).map(i32::from);
                let green = c > r + 3 && c > b + 6;
                let walk = SIDES.iter().any(|&(a, b)| {
                    (1..=5).any(|d| {
                        let (u, v) = (x + a * d, z + b * d);
                        matches!(
                            w.get(u, w.ground(u, v), v),
                            "andesite" | "smooth_stone" | "polished_andesite" | "dirt_path"
                        )
                    })
                });
                (green || walk).then_some((
                    4 * usize::from(walk) + 2 * usize::from(green) + bed.len(),
                    bed,
                    c,
                ))
            })
            .max_by_key(|p| p.0);
        let Some((_, bed, brightness)) = best else {
            continue;
        };
        let bloom = [
            "oxeye_daisy",
            "allium",
            "cornflower",
            "pink_tulip",
            "poppy",
            "azure_bluet",
        ][seed / 7 % 6];
        for (i, (x, z)) in bed.into_iter().enumerate() {
            let g = w.ground(x, z);
            let plant = match i {
                0 if seed.is_multiple_of(4) => "flowering_azalea",
                0 => "azalea",
                3 => "fern",
                _ if brightness < 75 => "fern",
                _ => bloom,
            };
            w.set(x, g, z, "coarse_dirt");
            w.set(x, g + 1, z, plant);
        }
    }
}

pub fn detail(w: &mut World) {
    period(w);
    botany(w);
    residential(w);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leave_lower_entries_windows_and_planted_ground_clear() {
        let allowed = |pos, block| {
            clear_border(|x, y, z| {
                if (x, y, z) == pos {
                    block
                } else if y == 0 {
                    "grass_block"
                } else {
                    "air"
                }
            })
        };
        assert!(!allowed((2, -2, 0), "spruce_door[half=lower]"));
        assert!(!allowed((1, 0, 1), "stone_stairs[facing=north]"));
        assert!(!allowed((1, 1, 0), "gray_stained_glass_pane"));
        assert!(!allowed((0, 0, 0), "andesite"));
        assert!(!allowed((0, 1, 0), "poppy"));
        assert!(!allowed((0, 2, 0), "oak_slab"));
        assert!(allowed((1, 2, 0), "glass"));
        assert!(allowed((0, 1, 0), "short_grass"));
    }

    #[test]
    fn follows_diagonal_without_crossing_gaps() {
        let cells = BTreeSet::from([(0, 0), (1, 1), (2, 2), (4, 2), (5, 2)]);
        assert_eq!(border(&cells, (0, 0), 5), [(0, 0), (1, 1), (2, 2)]);
        assert_eq!(border(&cells, (0, 0), 2), [(0, 0), (1, 1)]);
    }
}
