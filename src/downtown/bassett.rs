//! West Johnson to West Dayton, late summer 2026. Hub was delivered in
//! August (Core Spaces, Aug 26). The low returns there predate construction.
//! Lux and Domain roof planes sampled from 305771.grid. Coordinates below
//! retain the shared OSM edges so the raster agrees with buildings::buildings.
use crate::{World, buildings::raster};
use std::collections::HashMap;

const AIR: &str = "air";
const GLASS: &str = "light_blue_stained_glass";
const DARK: &str = "polished_deepslate";
const IVORY: &str = "smooth_quartz";
const RAIL: &str = "gray_stained_glass";
#[derive(Clone, Copy, PartialEq)]
enum Site {
    Lux,
    Domain,
    Hub,
}
use Site::*;

const LUX: &[[f64; 2]] = &[
    [58.06333, -0.810709],
    [72.833235, -14.127004],
    [90.814289, 5.658881],
    [96.328641, 11.729213],
    [97.8218, 13.372325],
    [69.352274, 39.046327],
    [54.444508, 22.638033],
    [64.806853, 13.297295],
    [65.590407, 11.252322],
    [65.693226, 9.076779],
    [65.126207, 6.959925],
    [58.06333, -0.810709],
];
const DOMAIN: &[[f64; 2]] = &[
    [90.932828, 28.636299],
    [104.551602, 16.254071],
    [98.54576, 9.702907],
    [96.328641, 11.729213],
    [90.814289, 5.658881],
    [92.972515, 3.697584],
    [91.826821, 2.442283],
    [91.165883, 3.045848],
    [76.445316, -13.068078],
    [78.243626, -14.695084],
    [77.935607, -15.037313],
    [87.504127, -23.689391],
    [85.781841, -25.583567],
    [121.195529, -57.617181],
    [122.127729, -56.590268],
    [123.758432, -58.055346],
    [123.03972, -58.853875],
    [126.435509, -61.924689],
    [125.771887, -62.654958],
    [133.081857, -69.259733],
    [137.474597, -64.432925],
    [136.144916, -63.237125],
    [151.037011, -46.851683],
    [150.091982, -46.000578],
    [154.200519, -41.4931],
    [151.591273, -39.144522],
    [153.345188, -37.216117],
    [125.871232, -12.436027],
    [137.855975, 0.754394],
    [139.837825, -1.022997],
    [154.872193, 15.522088],
    [149.70346, 20.187321],
    [150.098826, 20.609841],
    [145.774573, 24.52113],
    [145.355731, 24.064597],
    [143.29775, 25.939851],
    [141.733203, 24.228025],
    [139.717196, 26.060017],
    [141.163419, 27.635092],
    [137.733763, 30.749407],
    [138.57927, 31.673812],
    [114.110171, 53.938746],
    [90.932828, 28.636299],
];
const DOMAIN_POOL: &[[f64; 2]] = &[
    [124.517938, -23.266979],
    [127.692906, -19.452995],
    [134.881425, -26.083468],
    [131.115822, -29.758691],
    [124.517938, -23.266979],
];
const LUX_POOL: &[[f64; 2]] = &[
    [76.825644, 18.15279],
    [79.863026, 21.362677],
    [86.155631, 15.006785],
    [83.260268, 12.245539],
    [76.825644, 18.15279],
];
const HUB: &[[f64; 2]] = &[
    [83.836432, 29.178516],
    [70.582168, 41.348814],
    [43.319891, 11.861661],
    [-1.212047, 52.726463],
    [25.046329, 81.129247],
    [55.370446, 53.296512],
    [84.111111, 84.381835],
    [111.565374, 59.16785],
    [83.836432, 29.178516],
];

fn cells(ring: &[[f64; 2]], mut visit: impl FnMut(i32, i32)) {
    let rings = [ring.to_vec()];
    let mut cuts = vec![];
    for z in -70..=85 {
        raster(&rings, z, &mut cuts);
        for pair in cuts.chunks_exact(2) {
            for x in pair[0]..pair[1] {
                visit(x, z)
            }
        }
    }
}

// u runs from Johnson towards Dayton. v increases towards Bassett.
fn local(x: i32, z: i32) -> (i32, i32) {
    (
        (674 * x + 739 * z + 500).div_euclid(1000),
        (674 * z - 739 * x + 500).div_euclid(1000),
    )
}

fn height(site: Site, u: i32, v: i32) -> i32 {
    match site {
        Lux => 103,
        Domain if v < -122 => 85,
        Domain if u >= 65 && v < -92 => 66,
        Domain if u >= 79 => 82,
        Domain => 101,
        // The two-storey brick base continues through the slots in the towers.
        Hub if (u < 49 && (v - 6).abs() < 4) || (v > 26 && (u - 57).abs() < 4) => 69,
        Hub if u > 112 || (u > 79 && v > -10) => 94,
        Hub => 101,
    }
}

fn facade(site: Site, u: i32, v: i32, along: i32, floor: i32, slab: bool) -> &'static str {
    if floor < 2 {
        let pier = along.rem_euclid(6) == 0;
        return match site {
            Hub if pier || slab => "mud_bricks",
            Lux if pier || slab => "bricks",
            Domain if pier => "polished_granite",
            _ if slab => DARK,
            _ => GLASS,
        };
    }
    match site {
        Hub => {
            // Paired metal fins, bronze recesses and two- and three-level frames.
            let bay = along.rem_euclid(16);
            if bay == 0 || bay == 15 {
                "stripped_spruce_wood"
            } else if bay == 4 || bay == 11 || (slab && matches!(floor, 5 | 8 | 11)) {
                IVORY
            } else if matches!(bay, 3 | 7 | 8 | 12) {
                "light_gray_concrete"
            } else if slab {
                DARK
            } else {
                RAIL
            }
        }
        Lux => {
            if u < 54 && v > -59 || v > -27 {
                if slab { IVORY } else { GLASS }
            } else if along.rem_euclid(6) < 2 {
                "bricks"
            } else if slab {
                "smooth_stone"
            } else {
                GLASS
            }
        }
        Domain => {
            let bay = along.rem_euclid(8);
            if v < -128 && u < 49 {
                if bay < 2 {
                    "red_terracotta"
                } else if slab {
                    DARK
                } else {
                    GLASS
                }
            } else if bay == 0 || floor == 6 && slab {
                "smooth_sandstone"
            } else if bay <= 2 {
                if floor < 6 {
                    "red_terracotta"
                } else {
                    "light_gray_concrete"
                }
            } else if slab {
                DARK
            } else {
                GLASS
            }
        }
    }
}

fn build(w: &mut World, site: Site, ring: &[[f64; 2]]) {
    let mut tops = HashMap::new();
    cells(ring, |x, z| {
        let (u, v) = local(x, z);
        tops.insert((x, z), height(site, u, v));
    });
    w.signs.retain(|&(x, _, z), _| !tops.contains_key(&(x, z)));
    cells(ring, |x, z| {
        let (u, v) = local(x, z);
        let roof = tops[&(x, z)];
        let g = w.ground(x, z);
        // Distances to the nearest lower terrace, including the diagonal edges.
        let mut near = [i32::MAX; 4];
        for dx in -3i32..=3 {
            for dz in -3i32..=3 {
                let d = dx.abs() + dz.abs();
                if d == 0 || d > 3 {
                    continue;
                }
                let h = tops.get(&(x + dx, z + dz)).copied().unwrap_or(0);
                near[d as usize] = near[d as usize].min(h);
            }
        }
        // Keep a continuous bay rhythm through the staircase raster and recesses.
        let along = match site {
            Hub if v >= 33 || v <= -40 || (v >= -8 && u > 79) => u,
            Hub => v,
            Lux if v >= -28 || v <= -60 || (u < 52 && v >= -44) => u,
            Lux => v,
            Domain
                if u <= 45
                    || u >= 112
                    || (u - 65).abs() <= 3 && v < -92
                    || (u - 79).abs() <= 3 && v >= -92 =>
            {
                v
            }
            Domain => u,
        };
        let base = match site {
            Hub => 61,
            Lux => 62,
            Domain if roof == 85 => 65,
            Domain if roof == 101 => 63,
            Domain => 61,
        };
        let floors = match roof {
            82 | 85 => 6,
            69 => 2,
            94 => 10,
            _ => 12,
        };
        let lobby = match site {
            Hub => u < 47 && (v - 6).abs() <= 3,
            Lux => u < 47 && (v + 52).abs() <= 3,
            Domain => u > 108 && (v + 87).abs() <= 3,
        };
        for y in g.min(base)..=114 {
            let h = y - base;
            let edge = y.min(roof) > near[1];
            let inner = y > near[2];
            let mat = if y > roof + 1 {
                AIR
            } else if y == roof + 1 {
                if edge { RAIL } else { AIR }
            } else if y == roof {
                if edge { IVORY } else { "smooth_stone" }
            } else if y <= base {
                if lobby {
                    "polished_diorite"
                } else {
                    "stone_bricks"
                }
            } else if lobby && h <= 4 {
                let offset = match site {
                    Hub => v - 6,
                    Lux => v + 52,
                    Domain => v + 87,
                };
                if h == 4 {
                    if (u + v).rem_euclid(4) == 0 {
                        "ochre_froglight"
                    } else {
                        DARK
                    }
                } else if edge && offset.abs() == 2 {
                    if site == Hub {
                        "waxed_cut_copper"
                    } else {
                        DARK
                    }
                } else if h == 1
                    && offset.abs() <= 1
                    && u == match site {
                        Hub => 45,
                        Lux => 45,
                        Domain => 109,
                    }
                {
                    "stripped_dark_oak_wood"
                } else if offset.abs() == 3 || (edge && offset.abs() >= 2) {
                    GLASS
                } else {
                    AIR
                }
            } else {
                let step = |n: i32| {
                    if n == 0 {
                        0
                    } else {
                        4 + (n - 1) * (roof - base - 4) / (floors - 1)
                    }
                };
                let floor = if roof == 66 {
                    0
                } else {
                    (0..floors).rev().find(|&n| step(n) <= h).unwrap_or(0)
                };
                let level = h - step(floor);
                let balcony = floor >= 2
                    && match site {
                        Lux => (u < 55 && v > -60) || (v > -28 && u < 73),
                        Domain => along.rem_euclid(8) >= 4 && !(v < -128 && u < 49),
                        Hub => (along + 2).rem_euclid(16) < 4,
                    };
                if balcony && (edge || inner) {
                    if level == 0 {
                        if site == Lux { IVORY } else { "smooth_stone" }
                    } else if edge && level == 1 {
                        RAIL
                    } else {
                        AIR
                    }
                } else if edge {
                    facade(site, u, v, along, floor, level == 0)
                } else if floor >= 2 && y > near[3] && !inner {
                    if level == 0 { DARK } else { GLASS }
                } else if level == 0 && u.rem_euclid(11) == 0 && v.rem_euclid(10) == 0 {
                    "ochre_froglight"
                } else if level == 0 {
                    "birch_planks"
                } else {
                    AIR
                }
            };
            w.set(x, y, z, mat);
        }
    });
    let mut columns: Vec<_> = tops.into_keys().collect();
    columns.sort_unstable();
    let seed = match site {
        Hub => 103,
        Lux => 104,
        Domain => 105,
    };
    crate::buildings::rooms::apartments(w, seed, columns, 69..=100);
}

fn pool(w: &mut World, ring: &[[f64; 2]], y: i32) {
    cells(ring, |x, z| {
        w.set(x, y - 1, z, "cyan_glazed_terracotta");
        w.set(x, y, z, "water");
    });
}

pub fn detail(w: &mut World) {
    build(w, Hub, HUB);
    // Recess two lights in the storefront ceiling behind the Bassett corner glass.
    for (x, z) in [(1, 53), (5, 49)] {
        w.set(x, 65, z, "ochre_froglight");
    }
    build(w, Lux, LUX);
    build(w, Domain, DOMAIN);
    pool(w, LUX_POOL, 103);
    pool(w, DOMAIN_POOL, 66);
    // Paired chaise rows alongside the two mapped pools.
    for (ring, y, a, b, start, end) in [
        (DOMAIN, 66, 65, 73, -117, -109),
        (LUX, 103, 63, 71, -52, -45),
    ] {
        cells(ring, |x, z| {
            let (u, v) = local(x, z);
            if (start..=end).contains(&v)
                && (v - start) % 3 == 0
                && [a, a + 1, b, b + 1].contains(&u)
            {
                w.set(
                    x,
                    y + 1,
                    z,
                    if u == a || u == b + 1 {
                        "spruce_slab"
                    } else {
                        "smooth_quartz_slab"
                    },
                );
            }
        });
    }
    // Hub pool and sun deck, and screened lift overruns. The deck layout
    // is estimated from the amenities photography, not a lidar observation.
    cells(HUB, |x, z| {
        let (u, v) = local(x, z);
        if (49..=66).contains(&u) && (-17..=-7).contains(&v) {
            let wet = (52..=63).contains(&u) && (-14..=-10).contains(&v);
            w.set(x, 101, z, if wet { "water" } else { "birch_planks" });
            if wet {
                w.set(x, 100, z, "prismarine_bricks")
            } else if v == -8 && u.rem_euclid(3) == 0 {
                w.set(x, 102, z, "smooth_quartz_slab")
            }
        }
    });
    for (a, b, y, h) in [
        (57, 17, 101, 4),
        (94, -24, 101, 3),
        (59, -57, 103, 5),
        (56, -76, 101, 4),
    ] {
        for x in 0..150 {
            for z in -65..85 {
                let (u, v) = local(x, z);
                if (u - a).abs() <= 4 && (v - b).abs() <= 3 {
                    for i in 1..=h {
                        w.set(
                            x,
                            y + i,
                            z,
                            if i == h {
                                "smooth_stone"
                            } else if i == 2 {
                                "polished_basalt"
                            } else {
                                "light_gray_concrete"
                            },
                        )
                    }
                }
            }
        }
    }
}
