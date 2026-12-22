//! The littoral zone. Keep terrain's distance-to-land depth profile, the
//! surface source blocks (also used by biome selection), and the pier piles.
use crate::{R, World, inside, ix};
use std::collections::HashSet;
use std::io::{BufRead, BufReader};

type Cells = HashSet<(i32, i32)>;

#[derive(Default)]
struct Beaches {
    sand: Cells,
    swimming: Cells,
}

impl Beaches {
    fn mapped() -> Self {
        let mut areas = Self::default();
        let file = std::fs::File::open("data/ways.jsonl").unwrap();
        for line in BufReader::new(file).lines() {
            let line = line.unwrap();
            if !line.contains("\"beach\"") && !line.contains("\"swimming_area\"") {
                continue;
            }
            let way: serde_json::Value = serde_json::from_str(&line).unwrap();
            let tags = &way["tags"];
            // Brittingham's grassy bathing lawn has its own separate sand strip.
            let sand = tags["natural"] == "beach" && tags["surface"] != "grass";
            if !sand && tags["leisure"] != "swimming_area" {
                continue;
            }
            let p: Vec<[f64; 2]> = serde_json::from_value(way["points"].clone()).unwrap();
            if p.len() < 4 || p.first() != p.last() {
                continue;
            }
            let lo = p.iter().map(|v| v[1].ceil() as i32).min().unwrap();
            let hi = p.iter().map(|v| v[1].ceil() as i32).max().unwrap();
            for z in lo.max(-R)..hi.min(R) {
                let mut hits = vec![];
                for edge in p.windows(2) {
                    let [x0, z0] = edge[0];
                    let [x1, z1] = edge[1];
                    if (z0 > z as f64) != (z1 > z as f64) {
                        hits.push((x0 + (x1 - x0) * (z as f64 - z0) / (z1 - z0)).ceil() as i32);
                    }
                }
                hits.sort_unstable();
                for span in hits.chunks_exact(2) {
                    for x in span[0].max(-R)..span[1].min(R) {
                        if !inside(x, z) {
                            continue;
                        }
                        if sand {
                            areas.sand.insert((x, z));
                        }
                        // Continue the pale bottom a little way into the lake.
                        for a in -6i32..=6 {
                            for b in -6i32..=6 {
                                if a * a + b * b <= 36 {
                                    areas.swimming.insert((x + a, z + b));
                                }
                            }
                        }
                    }
                }
            }
        }
        areas
    }
}

fn grain(x: i32, z: i32) -> u32 {
    let h = (x as u32).wrapping_mul(73856093) ^ (z as u32).wrapping_mul(19349663);
    let h = (h ^ (h >> 16)).wrapping_mul(0x7feb352d);
    h ^ (h >> 15)
}

// Interpolate at two scales so a ribbon of plants can break into individual
// tufts without tracing the square corners of the noise grid.
fn patch(x: i32, z: i32, scale: i32) -> f32 {
    let (i, j) = (x.div_euclid(scale), z.div_euclid(scale));
    let (u, v) = (
        x.rem_euclid(scale) as f32 / scale as f32,
        z.rem_euclid(scale) as f32 / scale as f32,
    );
    let row = |k| (1. - u) * (grain(i, k) & 255) as f32 + u * (grain(i + 1, k) & 255) as f32;
    ((1. - v) * row(j) + v * row(j + 1)) / 255.
}

#[derive(PartialEq, Eq, Debug)]
enum Bank {
    Bay,
    Woods,
    Stone,
}
fn bank(x: i32, z: i32) -> Bank {
    // The Arboretum side of the bay and the west campus path are softer
    // than Law Park, John Nolen Drive, the Union and the downtown seawalls.
    if z > 850 && x < 310 {
        Bank::Bay
    } else if z < -400 && !(-690..=700).contains(&x) {
        Bank::Woods
    } else {
        Bank::Stone
    }
}

fn shore(w: &mut World, x: i32, z: i32, level: i32, beaches: &Beaches) {
    let y = w.ground(x, z);
    if !(level..=level + 1).contains(&y)
        || !matches!(w.get(x, y, z), "grass_block" | "moss_block")
        || w.get(x, y + 1, z) != "air"
        || w.get(x, y + 2, z) != "air"
        || beaches.swimming.contains(&(x, z))
    {
        return;
    }
    let h = grain(x, z);
    let habitat = bank(x, z);
    let clump = patch(x, z, 8);
    if habitat == Bank::Stone || clump < 0.31 {
        // Keep neighbouring pieces of riprap in the same material family.
        // Carry the facing down to the waterline on the higher banks.
        let rock = match (patch(x + 31, z, 5) > 0.5, h % 5) {
            (true, 0) => "mossy_cobblestone",
            (true, _) => "cobblestone",
            (false, 0 | 1) => "stone",
            (false, _) => "andesite",
        };
        w.set(x, y, z, rock);
        if y > level && w.get(x, level, z) == "dirt" {
            w.set(x, level, z, rock);
        }
        if y == level && patch(x, z + 17, 4) > 0.54 && !h.is_multiple_of(5) {
            w.set(
                x,
                y + 1,
                z,
                if matches!(rock, "andesite" | "stone") {
                    "andesite_slab"
                } else {
                    "cobblestone_slab"
                },
            );
        }
    } else if y == level && w.get(x, y, z) == "grass_block" && clump > 0.58 && !h.is_multiple_of(3)
    {
        // This cell shares a horizontal face with a source at soil height.
        w.set(x, y + 1, z, "sugar_cane");
        if h % 5 < 3 {
            w.set(x, y + 2, z, "sugar_cane");
        }
    } else if h.is_multiple_of(17) {
        w.set(x, y + 1, z, "firefly_bush");
    } else if h % 4 < 2 {
        w.set(x, y + 1, z, if h & 4 == 0 { "fern" } else { "short_grass" });
    }
}

// The lake mask still cuts a rectangular inlet through Alumni Park. Dane
// 2024 shows stepped stone edging, the concrete Temin walk and two beds
// flanking a narrower park path. Both ends of the promenade are at 60.
fn goodspeed_shore(w: &mut World) {
    for x in -411..=-384 {
        // Follow the OSM centreline as it bends north to the pier.
        let path = -477 - ((x + 401).max(0) + 3) / 6;
        for z in path - 5..=-464 {
            if w.get(x, 60, z) != "water" || w.get(x, 61, z) != "air" {
                continue;
            }
            let offset = z - path;
            let bed = (-409..=-387).contains(&x)
                && (matches!(offset, 4..=6) || (offset >= 10 && z <= -468));
            let surface = match offset {
                -5 => "stone_brick_slab",
                -4 => "stone_bricks",
                -3 => "polished_andesite",
                _ if bed => "grass_block",
                _ if offset > 3 => "stone_bricks",
                _ => "smooth_stone",
            };
            // Backfill to the existing bottom, stopping at any pier support.
            for y in (49..60).rev() {
                if w.get(x, y, z) != "water" {
                    break;
                }
                w.set(x, y, z, if bed && y >= 58 { "dirt" } else { "stone" });
            }
            w.set(x, 60, z, surface);
            // Half steps from the west spur to the upper walk at 62.
            if (-408..=-405).contains(&x) && z >= -467 {
                w.set(
                    x,
                    61,
                    z,
                    if z == -467 {
                        "smooth_stone_slab"
                    } else {
                        "smooth_stone"
                    },
                );
                if z == -464 {
                    w.set(x, 62, z, "smooth_stone_slab");
                }
            }
            if bed && grain(x, z).is_multiple_of(3) {
                w.set(x, 61, z, "azalea");
            }
        }
    }
}

// The Edgewater's two diagonal public stairs run from the pier to the
// Grand Plaza, then up to the Wisconsin Place drive. Both sit above the
// terrain grid. Restrict half steps to the tuff-supported plaza deck.
fn edgewater_steps(w: &mut World) {
    for (xs, zs, ys) in [
        (249..=268, -729..=-710, 61..=72),
        (275..=307, -724..=-693, 73..=76),
    ] {
        for z in zs {
            for x in xs.clone() {
                for y in ys.clone() {
                    let slab = match w.get(x, y, z) {
                        "smooth_stone" => "smooth_stone_slab",
                        "polished_andesite" => "polished_andesite_slab",
                        _ => continue,
                    };
                    if matches!(w.get(x, y - 1, z), "polished_tuff" | "tuff_bricks")
                        && w.get(x, y + 1, z) == "air"
                        && [(x + 1, z), (x, z + 1)].into_iter().any(|(a, b)| {
                            matches!(w.get(a, y + 1, b), "smooth_stone" | "polished_andesite")
                                && w.get(a, y + 2, b) == "air"
                        })
                    {
                        w.set(x, y + 1, z, slab);
                    }
                }
            }
        }
    }
}

// These mapped approaches end a full block above their dry footing.
// Follow the stagger of the end boards without widening the pier over water.
fn landings(w: &mut World) {
    for (x, y, z, dx, dz) in [
        // Goodspeed and the small Mendota landing east of campus.
        (-383, 61, -482, 0, -1),
        (-382, 61, -482, 0, -1),
        (-381, 61, -482, 0, -1),
        (-380, 61, -482, 0, -1),
        (-64, 61, -550, 0, -1),
        (-63, 61, -551, 0, -1),
        // Monona Bay trail connections.
        (-335, 59, 982, 1, 0),
        (-334, 59, 981, 0, 1),
        (338, 59, 916, 1, 0),
        (337, 59, 917, 1, 0),
        (338, 59, 918, 1, 0),
        // Law Park's gangway sits one block across a dip from the lawn.
        (1235, 59, 25, 1, 0),
        (1236, 59, 24, 0, 1),
    ] {
        if w.get(x + dx, y, z + dz) == "spruce_planks"
            && matches!(
                w.get(x, y - 1, z),
                "grass_block" | "andesite" | "smooth_stone" | "stone_bricks"
            )
            && matches!(w.get(x, y, z), "air" | "short_grass")
            && (1..=2).all(|h| w.get(x, y + h, z) == "air")
        {
            w.set(x, y, z, "spruce_slab");
        }
    }
}

pub fn detail(w: &mut World) {
    goodspeed_shore(w);
    landings(w);
    edgewater_steps(w);
    let beaches = Beaches::mapped();
    for &(x, z) in &beaches.sand {
        let y = w.ground(x, z);
        if (58..=62).contains(&y)
            && matches!(w.get(x, y, z), "grass_block" | "moss_block")
            && matches!(w.get(x, y + 1, z), "air" | "short_grass" | "fern")
            && w.get(x, y - 1, z) == "dirt"
        {
            w.set(x, y + 1, z, "air");
            w.set(x, y, z, "sand");
        }
    }
    let water = w.id("water");
    for z in -R..R {
        for x in -R..R {
            let i = ix(x, z);
            let y = w.ground[i] as usize;
            if !matches!(y, 58 | 60) {
                continue;
            }
            let column = &w.blocks[i];
            if column[y] != water
                || column[y - 11] == water
                || column[y + 1] != 0
                || column[y + 2] != 0
            {
                continue;
            }
            let depth = (1..=11).find(|d| column[y - d] != water).unwrap() as i32;
            let y = y as i32;
            let bed = y - depth;
            if !matches!(w.get(x, bed, z), "gravel" | "sand") || w.get(x, bed - 1, z) != "stone" {
                continue;
            }
            if depth == 1 {
                for (a, b) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                    shore(w, x + a, z + b, y, &beaches);
                }
            }
            if beaches.swimming.contains(&(x, z)) {
                w.set(x, bed, z, "sand");
                continue;
            }
            let habitat = bank(x, z);
            let h = grain(x, z);
            let silt = patch(x, z, 17) * 0.7 + patch(x, z, 5) * 0.3;
            // Feather into the original sand and gravel beyond the photic zone.
            if depth > 7 && h % 5 < (depth - 7) as u32 {
                continue;
            }
            let material = if depth <= 2 && habitat == Bank::Stone {
                [
                    "gravel",
                    "andesite",
                    "cobblestone",
                    "gravel",
                    "mossy_cobblestone",
                ][(h % 5) as usize]
            } else if silt < 0.34 {
                "sand"
            } else if silt > 0.63 {
                "clay"
            } else if h.is_multiple_of(5) {
                "coarse_dirt"
            } else {
                "gravel"
            };
            w.set(x, bed, z, material);
            if !(2..=7).contains(&depth) {
                continue;
            }
            let limit = match habitat {
                Bank::Bay => 0.45,
                Bank::Woods => 0.54,
                Bank::Stone => 0.65,
            };
            let cover = patch(x + 105, z, 9) * 0.65 + patch(x, z + 43, 4) * 0.35;
            if cover > limit && h % 5 < 3 {
                if depth >= 3 && cover > limit + 0.08 && h & 1 == 0 {
                    w.set(x, bed + 1, z, "tall_seagrass[half=lower]");
                    w.set(x, bed + 2, z, "tall_seagrass[half=upper]");
                } else {
                    w.set(x, bed + 1, z, "seagrass");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires data/ways.jsonl from scripts/fetch.sh"]
    fn sand_stops_at_brittingham_lawn() {
        let b = Beaches::mapped();
        assert!(b.sand.contains(&(137, 1055)));
        assert!(!b.sand.contains(&(132, 1038)));
        assert!(b.sand.contains(&(940, -1047)));
        assert!(b.swimming.contains(&(-454, -501)));
    }
}
