//! Upper floors only. Absolute Y from the 304771/305771 first returns.
//! The OSM outlines include the shops, bridges and low courtyard roofs.
//! Clip the narrower roof surveys to those outlines, including on diagonals.
use crate::{World, buildings::raster};
use std::{
    collections::BTreeSet,
    fs::File,
    io::{BufRead, BufReader},
};
type Cell = (i32, i32);
type Mask = BTreeSet<Cell>;
const AIR: &str = "air";
const METAL: &str = "polished_blackstone";
const GLASS: &str = "gray_stained_glass";
const PALE: &str = "smooth_sandstone";
const SLATE: &str = "gray_concrete";
const DECK: &str = "smooth_stone";
const DIR: [Cell; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

// Eaves traced at the break in the lidar surface, clockwise from the NW.
// The Hub's west end steps back from both Frances and State.
const HUB: &[Cell] = &[
    (-179, -213),
    (-159, -212),
    (-106, -209),
    (-108, -177),
    (-99, -185),
    (-87, -170),
    (-125, -136),
    (-140, -153),
    (-127, -164),
    (-126, -192),
    (-160, -193),
    (-161, -154),
    (-181, -154),
];
const JAMES: &[Cell] = &[
    (-109, -117),
    (-89, -135),
    (-77, -121),
    (-81, -118),
    (-58, -92),
    (-52, -98),
    (-61, -111),
    (-47, -124),
    (-35, -110),
    (-31, -114),
    (-17, -99),
    (-46, -73),
    (-54, -70),
    (-64, -69),
    (-106, -71),
    (-90, -85),
    (-75, -84),
    (-94, -106),
    (-100, -101),
];

fn mask(ring: Vec<[f64; 2]>) -> Mask {
    let lo = ring.iter().map(|p| p[1].floor() as i32).min().unwrap();
    let hi = ring.iter().map(|p| p[1].ceil() as i32).max().unwrap();
    let mut cells = Mask::new();
    let mut cuts = vec![];
    let rings = [ring];
    for z in lo..hi {
        raster(&rings, z, &mut cuts);
        for pair in cuts.chunks_exact(2) {
            cells.extend((pair[0]..pair[1]).map(|x| (x, z)))
        }
    }
    cells
}

#[derive(Default)]
struct Site {
    lot: Mask,
    water: Mask,
}
fn survey() -> [Site; 2] {
    let mut sites = [Site::default(), Site::default()];
    let mut pools = Mask::new();
    for line in BufReader::new(File::open("data/ways.jsonl").unwrap()).lines() {
        let line = line.unwrap();
        if !line.contains("The HUB Madison")
            && !line.contains("The James")
            && !line.contains("swimming_pool")
        {
            continue;
        }
        let mut v: serde_json::Value = serde_json::from_str(&line).unwrap();
        let t = &v["tags"];
        let dest = match t["name"].as_str() {
            Some("The HUB Madison") => &mut sites[0].lot,
            Some("The James") => &mut sites[1].lot,
            _ if t["leisure"] == "swimming_pool" && t["location"] == "roof" => &mut pools,
            _ => continue,
        };
        dest.extend(mask(serde_json::from_value(v["points"].take()).unwrap()));
    }
    for site in &mut sites {
        site.water = site.lot.intersection(&pools).copied().collect()
    }
    sites
}
fn plan(site: &Site, outline: &[Cell]) -> Mask {
    let ring = outline
        .iter()
        .chain(&outline[..1])
        .map(|&(x, z)| [x as f64, z as f64])
        .collect();
    let mut cells: Mask = mask(ring).intersection(&site.lot).copied().collect();
    // The north edge of the Hub's curved pool sits against the parapet.
    for &(x, z) in &site.water {
        cells.insert((x, z));
        for (a, b) in DIR {
            if site.lot.contains(&(x + a, z + b)) {
                cells.insert((x + a, z + b));
            }
        }
    }
    cells
}

fn edge(cells: &Mask, (x, z): Cell) -> bool {
    DIR.iter().any(|&(a, b)| !cells.contains(&(x + a, z + b)))
}

// Project along the actual elevation so the brick piers turn with Gorham.
fn bay(outline: &[Cell], (x, z): Cell) -> (usize, i32) {
    let mut best = (f64::MAX, 0, 0);
    for (i, (&(a, b), &(c, d))) in outline
        .iter()
        .zip(outline.iter().cycle().skip(1))
        .enumerate()
    {
        let (u, v) = ((c - a) as f64, (d - b) as f64);
        let len = u.hypot(v);
        let (dx, dz) = ((x - a) as f64, (z - b) as f64);
        let t = ((dx * u + dz * v) / len).clamp(0., len);
        let dist = (dx - u * t / len).hypot(dz - v * t / len);
        if dist < best.0 {
            best = (dist, i, t.round() as i32)
        }
    }
    (best.1, best.2)
}

fn facade(hub: bool, side: usize, t: i32, y: i32, top: i32) -> &'static str {
    let h = top - y;
    let sill = h % 3 == 0;
    if hub {
        // Buff masonry, grouped floor-to-ceiling lights and dark inset spandrels.
        if h == 0 {
            return "smooth_quartz";
        }
        if matches!(side, 0 | 1 | 11) && t < 5 {
            return if sill { "stripped_spruce_wood" } else { GLASS };
        }
        match t % 12 {
            0 | 3 | 6 | 10 | 11 => PALE,
            7..=9 if sill => "light_gray_concrete",
            _ if sill => "light_gray_terracotta",
            _ if t % 12 == 8 => "light_gray_stained_glass",
            _ => GLASS,
        }
    } else {
        // Two charcoal penthouse floors with black-framed projecting boxes.
        let street = matches!(side, 9..=12);
        let slot = t % 9;
        if h == 0 || h == 6 {
            return METAL;
        }
        if h < 6 {
            return match slot {
                0 | 4 => METAL,
                5 | 7 => "light_gray_concrete",
                _ if sill => SLATE,
                _ => GLASS,
            };
        }
        if street && matches!(slot, 0 | 1 | 5) {
            return "bricks";
        }
        if !street && matches!(slot, 1 | 2 | 6) {
            return if slot == 6 {
                "light_gray_concrete"
            } else {
                SLATE
            };
        }
        if sill || slot == 3 {
            SLATE
        } else if slot == 8 {
            "light_gray_stained_glass"
        } else {
            GLASS
        }
    }
}

// High service enclosures and the long diagonal spine behind the James deck.
fn plant(hub: bool, (x, z): Cell) -> i32 {
    if hub {
        if (-171..=-159).contains(&x) && (-202..=-194).contains(&z) {
            111
        } else if (-124..=-115).contains(&x) && (-192..=-166).contains(&z)
            || (x + 116).abs() + (z + 164).abs() <= 8
        {
            110
        } else {
            0
        }
    } else if (x + 59).abs() + (z + 85).abs() <= 7 || (x + 36).abs() + (z + 104).abs() <= 5 {
        111
    } else if (-115..=-85).contains(&z) && (22..=33).contains(&(x - z)) {
        108
    } else {
        0
    }
}

fn terrace(hub: bool, (x, z): Cell) -> bool {
    if hub {
        z <= -193 && x >= -159
    } else {
        z >= -100 && (-75..=-29).contains(&x)
    }
}
fn furnish(w: &mut World, hub: bool, cells: &Mask, water: &Mask, y: i32) {
    let free = |p| {
        cells.contains(&p)
            && terrace(hub, p)
            && !edge(cells, p)
            && plant(hub, p) == 0
            && !water.contains(&p)
            && !edge_from_water(water, p)
    };
    let row = if hub { -199 } else { -85 };
    let seats: &[i32] = if hub {
        &[
            -150, -148, -146, -144, -142, -140, -138, -136, -134, -132, -130, -128, -126, -124,
            -122, -120,
        ]
    } else {
        &[-48, -46, -44, -42, -40, -38]
    };
    for &x in seats {
        if free((x, row)) && free((x, row + 1)) {
            w.set(x, y + 1, row, "smooth_quartz_slab");
            w.set(x, y + 1, row + 1, "smooth_quartz_stairs[facing=south]");
        }
    }
    if hub {
        // Timber pergola with a pale canopy over the courtyard side.
        for x in -150..=-122 {
            for z in -196..=-194 {
                if !free((x, z)) {
                    continue;
                }
                let post = (x + 150) % 7 == 0;
                if post && z != -195 {
                    for h in 1..=2 {
                        w.set(x, y + h, z, "stripped_acacia_log")
                    }
                }
                w.set(
                    x,
                    y + 3,
                    z,
                    if post || z != -195 {
                        "acacia_slab"
                    } else {
                        "smooth_quartz_slab"
                    },
                );
            }
        }
    } else {
        // Red triangular shade sail between the spa and the round pool.
        for (x, z) in [(-65, -79), (-55, -79), (-60, -74)] {
            if free((x, z)) {
                for h in 1..=3 {
                    w.set(x, y + h, z, METAL)
                }
            }
        }
        for z in -79..=-74 {
            for x in -60 - (-74 - z)..=-60 + (-74 - z) {
                if free((x, z)) {
                    w.set(x, y + 4, z, "red_wool")
                }
            }
        }
    }
}
fn edge_from_water(water: &Mask, (x, z): Cell) -> bool {
    DIR.iter().any(|&(a, b)| water.contains(&(x + a, z + b)))
}

// Cut balconies into the surveyed envelope. Keep the slab edge and glass
// balustrade at the outer line and return the glazing around the recess.
fn balconies(w: &mut World, cells: &Mask, hub: bool, top: i32) {
    let recess: Mask = cells
        .iter()
        .copied()
        .filter(|&(x, z)| {
            if hub {
                (x <= -178 && (z <= -208 || z >= -160))
                    || (z <= -211 && x <= -175)
                    || (x <= -176 && z >= -156)
            } else {
                // Stacked balconies at the narrow ends of the two diagonal wings.
                (x >= -24 && z >= -102) || (x <= -99 && z >= -110)
            }
        })
        .collect();
    for &(x, z) in &recess {
        let rail = edge(cells, (x, z));
        let back = DIR
            .iter()
            .any(|&(a, b)| cells.contains(&(x + a, z + b)) && !recess.contains(&(x + a, z + b)));
        for y in (top - 27)..top {
            let b = match (top - y) % 3 {
                0 => {
                    if hub {
                        "stripped_spruce_wood"
                    } else {
                        DECK
                    }
                }
                _ if back => GLASS,
                2 if rail => "light_gray_stained_glass",
                _ => AIR,
            };
            w.set(x, y, z, b);
        }
    }
}

fn tower(w: &mut World, site: Site, hub: bool) {
    let (outline, top) = if hub { (HUB, 106) } else { (JAMES, 104) };
    let cells = plan(&site, outline);
    for &p @ (x, z) in &site.lot {
        if !cells.contains(&p) {
            // Leave the State storefronts and the lower stepped wings untouched.
            if hub && z < -213 {
                continue;
            }
            if (90..=111).any(|y| w.get(x, y, z) != AIR) {
                let cap = if hub && z < -207 { 87 } else { 74 };
                for y in cap + 1..=116 {
                    w.set(x, y, z, AIR)
                }
                w.set(x, cap, z, DECK);
            }
            continue;
        }
        // The NW end of the James drops about two storeys toward Gorham.
        let lower = |(a, b): Cell| !hub && a + b < -215;
        let step = lower(p);
        let top = if step { 98 } else { top };
        let outer = edge(&cells, p);
        let return_wall = !step
            && DIR
                .iter()
                .any(|&(a, b)| lower((x + a, z + b)) && cells.contains(&(x + a, z + b)));
        let (side, t) = if outer || return_wall {
            bay(outline, p)
        } else {
            (0, 0)
        };
        let wet = site.water.contains(&p);
        let rim = edge_from_water(&site.water, p);
        let roof = if step { 0 } else { plant(hub, p) };
        for y in 74..=116 {
            let b = if y > top {
                if y <= roof {
                    if y == roof {
                        DECK
                    } else if hub {
                        "light_gray_concrete"
                    } else {
                        METAL
                    }
                } else if outer && y == top + 1 {
                    if terrace(hub, p) {
                        "glass"
                    } else {
                        "smooth_stone_slab"
                    }
                } else {
                    AIR
                }
            } else if wet && y == top {
                "water"
            } else if wet && y == top - 1 {
                "light_blue_concrete"
            } else if rim && y == top {
                "smooth_quartz"
            } else if outer || (return_wall && y > 98) {
                facade(hub, side, t, y, top)
            } else if y == top {
                if terrace(hub, p) {
                    "birch_planks"
                } else {
                    DECK
                }
            } else if (top - y) % 3 == 0 {
                if x.rem_euclid(11) == 2 && z.rem_euclid(10) == 1 {
                    "ochre_froglight"
                } else {
                    "oak_planks"
                }
            } else {
                AIR
            };
            w.set(x, y, z, b)
        }
    }
    balconies(w, &cells, hub, top);
    crate::buildings::rooms::apartments(
        w,
        if hub { 101 } else { 102 },
        cells.iter().copied(),
        74..=top - 3,
    );
    furnish(w, hub, &cells, &site.water, top);
}
pub fn detail(w: &mut World) {
    let [hub, james] = survey();
    tower(w, hub, true);
    tower(w, james, false);
}
