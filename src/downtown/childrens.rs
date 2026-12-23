//! Former Montgomery Ward, 100 N Hamilton. Surveyed roof deck at Y90.
//! Facades: Architect Magazine's Madison Children's Museum gallery.
//! Play features: madisonchildrensmuseum.org/exhibits/{rooftop-ramble,wonderground}/
use crate::{World, buildings::raster};

mod concourse;
mod exterior;
mod galleries;
mod overlook;
const TEAL: &str = "waxed_oxidized_cut_copper";
const PAINT: [&str; 7] = [
    "red_concrete",
    "orange_concrete",
    "yellow_concrete",
    "lime_concrete",
    "cyan_concrete",
    "blue_concrete",
    "purple_concrete",
];

fn fascia(w: &mut World, x: i32, y: i32, z: i32, width: i32, label: &str, north: bool) {
    for i in 0..width {
        w.set(x + i, y, z, "cyan_concrete");
    }
    w.inscription(
        [
            x as f64 + width as f64 * 0.5,
            y as f64 + 0.22,
            z as f64 + if north { -0.02 } else { 1.02 },
        ],
        [if north { 180. } else { 0. }, 0.],
        [1.65, 1.65],
        label,
        "#fff7d4",
        false,
    );
}

const STONE: &str = "smooth_sandstone";
const PANE: &str = "gray_stained_glass";
const AIR: &str = "air";
const RAIL: &str = "iron_bars";
const WOOD: &str = "stripped_spruce_log";
const LEAF: &str = "flowering_azalea_leaves[persistent=true]";
const LIGHT: &str = "ochre_froglight";

fn post(w: &mut World, x: i32, z: i32, a: i32, b: i32, m: &str) {
    for y in a..=b {
        w.set(x, y, z, m)
    }
}

pub fn detail(w: &mut World) {
    // Reuse the building generator's scan conversion, including the recessed
    // loading court and the short projecting bay on Hamilton.
    let ring = [vec![
        [753.091, -409.237],
        [754.309, -431.710],
        [755.286, -432.260],
        [755.726, -432.570],
        [755.877, -435.277],
        [755.472, -435.667],
        [754.551, -436.226],
        [755.389, -451.641],
        [752.090, -455.691],
        [737.325, -456.222],
        [732.052, -451.293],
        [726.927, -456.729],
        [716.706, -447.450],
        [751.717, -409.065],
        [752.510, -409.165],
        [753.091, -409.237],
    ]];
    let mut cells = std::collections::BTreeSet::new();
    let mut cuts = Vec::new();
    for z in -456..=-410 {
        raster(&ring, z, &mut cuts);
        for p in cuts.chunks_exact(2) {
            for x in p[0]..p[1] {
                cells.insert((x, z));
            }
        }
    }
    // Retire only the generated storefront at the tip.
    if w.get(754, 77, -410).starts_with("dark_oak_wall_sign") {
        w.signs.remove(&(754, 77, -410));
        w.set(754, 77, -410, AIR);
    }
    for z in -412..=-410 {
        if w.get(754, 78, z).starts_with("polished_blackstone_slab") {
            w.set(754, 78, z, AIR)
        }
    }
    w.lettering
        .retain(|l| !l.text.eq_ignore_ascii_case("Madison Children's Museum"));
    for &(x, z) in &cells {
        let west = !cells.contains(&(x - 1, z));
        let east = !cells.contains(&(x + 1, z));
        let south = !cells.contains(&(x, z + 1));
        let edge = west || east || south || !cells.contains(&(x, z - 1));
        let pinckney = (west || south) && (-447..-410).contains(&z);
        let tip = z == -410;
        let u = if pinckney { z + 448 } else { z + 456 };
        let bay = if pinckney {
            u % 3 != 0
        } else if tip {
            x == 752
        } else if east && z >= -430 {
            u % 4 < 2
        } else {
            u % 7 < 5
        };
        let shop = if tip {
            x == 752
        } else if pinckney {
            u % 6 != 0
        } else {
            u % 6 != 3
        };
        let shade = if pinckney {
            z >= -447
        } else {
            east && z >= -431
        };
        let ground = w.ground(x, z);
        for y in ground.min(74)..=99 {
            let m = if y > 90 {
                if edge && y == 91 {
                    STONE
                } else if edge && y <= 93 {
                    if u % 4 == 0 { RAIL } else { "glass" }
                } else {
                    AIR
                }
            } else if edge {
                match y {
                    90 => "cut_sandstone",
                    89 if !bay => "chiseled_sandstone",
                    89 => "smooth_quartz",
                    82..=88 if bay => {
                        if y == 85 {
                            if shade && !tip {
                                "lime_terracotta"
                            } else {
                                STONE
                            }
                        } else if shade {
                            "light_gray_stained_glass"
                        } else {
                            PANE
                        }
                    }
                    81 if shade && !bay => "chiseled_sandstone",
                    81 if shade => "cut_sandstone",
                    82..=88 if shade => "quartz_pillar",
                    80 if shop && (pinckney && z >= -426 || east && z >= -430 || tip) => {
                        "purple_concrete"
                    }
                    76..=79 if shop => {
                        if shade {
                            "glass"
                        } else {
                            PANE
                        }
                    }
                    75 if shop && ground < 75 => PANE,
                    _ => STONE,
                }
            } else {
                match y {
                    90 => "grass_block",
                    85 if !(727..=746).contains(&x) || !(-450..=-438).contains(&z) => AIR,
                    81 if (731..=737).contains(&x) && (-438..=-433).contains(&z) => AIR,
                    81 | 85 | 89 if x % 5 == 2 && z % 5 == -2 => LIGHT,
                    85 => "jungle_planks",
                    81 | 89 if x % 6 == 2 => "stripped_oak_log[axis=z]",
                    89 => "smooth_quartz",
                    74 | 81 => "birch_planks",
                    ..=73 => "stone_bricks",
                    _ => AIR,
                }
            };
            w.set(x, y, z, m)
        }
        // Sloped green sunshades and narrow dark frames above the display windows.
        let entry = if pinckney {
            (-429..=-424).contains(&z)
        } else {
            (-436..=-431).contains(&z)
        };
        if shade && !tip {
            exterior::bay(w, (x, z), &cells, pinckney, bay, entry);
        }
        if shade && shop && !tip && !entry && z < -411 {
            let (dx, dz) = if pinckney { (-1, 0) } else { (1, 0) };
            for d in 1..=2 {
                let (a, b) = (x + dx * d, z + dz * d);
                if (a > 745 || b < -415) && !cells.contains(&(a, b)) && w.get(a, 80 - d, b) == AIR {
                    w.set(
                        a,
                        80 - d,
                        b,
                        if d == 1 {
                            "lime_concrete"
                        } else {
                            "lime_stained_glass"
                        },
                    )
                }
            }
        }
    }
    // Paired entrance openings, including clearance through the diagonal jamb.
    for (x, z) in [
        (736, -427),
        (737, -426),
        (737, -427),
        (736, -428),
        (755, -434),
        (755, -433),
        (754, -434),
        (754, -433),
    ] {
        w.set(x, 74, z, "smooth_stone");
        post(w, x, z, 75, 77, AIR)
    }
    let words = ["madison", "children's", "museum"];
    for (i, s) in words.iter().enumerate() {
        let z = -427 + i as i32 * 6;
        let mut plane = i32::MAX;
        for j in 0..5 {
            w.set(754, 80, z + j, "purple_concrete");
            if let Some(x) = (718..=751).find(|&x| cells.contains(&(x, z + j))) {
                w.set(x, 80, z + j, "purple_concrete");
                plane = plane.min(x - z - j - 1);
            }
        }
        let mid = z as f64 + 3.;
        w.inscription(
            [mid + plane as f64 - 0.04, 80.10, mid],
            [45., 0.],
            [3.2, 2.6],
            s,
            "#ffffff",
            false,
        );
        w.inscription(
            [755.02, 80.10, z as f64 + 2.5],
            [-90., 0.],
            [2.6, 2.6],
            words[2 - i],
            "#ffffff",
            false,
        );
    }
    exterior::entrances(w);
    // Gallery floors linked by a continuous ladder inside the glazed clubhouse.
    post(w, 745, -447, 75, 94, "stripped_oak_log");
    for x in 740..=745 {
        w.set(x, 75, -436, "waxed_oxidized_cut_copper");
        w.set(x, 76, -436, "smooth_quartz_slab");
    }
    for (i, m) in ["red", "orange", "yellow", "lime", "cyan", "blue", "purple"]
        .iter()
        .enumerate()
    {
        let x = 738 + i as i32;
        post(
            w,
            x,
            -440,
            82,
            82 + (i as i32 * 5) % 3,
            &format!("{m}_concrete"),
        );
        w.set(x, 75, -432, &format!("{m}_carpet"));
    }
    // The yard sits five metres below the lobby. Cut a stair down through
    // the foundation, leaving the sidewalk and the rear wall above intact.
    for x in 748..=749 {
        for t in 0..=8 {
            let z = -448 - t;
            let y = 74 - t.min(5);
            w.set(
                x,
                y,
                z,
                if t < 5 {
                    "smooth_sandstone_stairs[facing=south]"
                } else {
                    "smooth_stone"
                },
            );
            post(w, x, z, y + 1, 77, AIR);
        }
        w.set(x, 75, -455, LIGHT);
    }
    concourse::detail(w);
    ramble(w);
    galleries::detail(w);
    post(w, 745, -446, 75, 91, "ladder[facing=south]");
    overlook::detail(w);
    wonderground(w);
}

fn ramble(w: &mut World) {
    // Yellow clubhouse, greenhouse glazing and fossil table.
    for x in 738..=752 {
        for z in -453..=-444 {
            w.set(x, 90, z, "birch_planks");
            if x == 738 || x == 752 || z == -453 || z == -444 {
                for y in 91..=94 {
                    let door = z == -444 && (744..=746).contains(&x) && y <= 93;
                    w.set(
                        x,
                        y,
                        z,
                        if door {
                            AIR
                        } else if x >= 747 && x % 4 != 0 && y < 94 {
                            "glass"
                        } else {
                            "yellow_terracotta"
                        },
                    )
                }
            }
            w.set(
                x,
                95,
                z,
                if (747..752).contains(&x) && z > -453 && z < -444 {
                    "glass"
                } else {
                    "smooth_quartz_slab"
                },
            );
        }
    }
    for x in 747..=751 {
        w.set(x, 91, -451, "mud_bricks");
        w.set(x, 92, -451, "potted_fern")
    }
    for x in 739..=741 {
        w.set(x, 91, -451, "sand");
        if x != 740 {
            w.set(x, 92, -451, "turtle_egg[eggs=3]")
        }
    }
    for x in 744..=746 {
        w.set(x, 90, -443, "packed_mud");
    }
    // Planting beds wrap the pond. A winding gravel walk leads to Capitol Point.
    for z in -442..=-415 {
        let x = (744 + ((z + 442) as f64 * 0.26).sin().round() as i32 * 2 + ((z + 430) / 2).max(0))
            .min(750);
        for a in x - 1..=x + 1 {
            if w.get(a, 90, z) == "grass_block" {
                w.set(a, 90, z, "packed_mud")
            }
        }
    }
    for x in 731i32..=751 {
        for z in -442i32..=-419 {
            if w.get(x, 90, z) != "grass_block" || w.get(x, 91, z) != AIR {
                continue;
            }
            let d = (x - 737).pow(2) * 2 + (z + 439).pow(2);
            let n = (x * 31 + z * 17).rem_euclid(23);
            if d <= 17 {
                w.set(x, 89, z, "clay");
                w.set(x, 90, z, "water");
                if n % 4 == 0 {
                    w.set(x, 91, z, "lily_pad")
                }
            } else if d <= 28 {
                w.set(x, 91, z, "andesite_slab")
            } else if n < 8 {
                w.set(
                    x,
                    91,
                    z,
                    [
                        "short_grass",
                        "fern",
                        "allium",
                        "oxeye_daisy",
                        LEAF,
                        "poppy",
                        "cornflower",
                        "dandelion",
                    ][n as usize],
                );
            }
        }
    }
    // Red henhouse, mesh run and pigeon loft.
    for x in 723..=730 {
        for z in -450..=-446 {
            if x <= 725 {
                post(
                    w,
                    x,
                    z,
                    91,
                    92,
                    if z == -448 && x == 725 {
                        AIR
                    } else {
                        "red_terracotta"
                    },
                );
                w.set(x, 93, z, "spruce_slab");
            } else if z == -450 || z == -446 || x == 730 {
                post(w, x, z, 91, 92, RAIL)
            }
        }
    }
    for x in 723..=725 {
        w.set(x, 94, -448, "bee_nest[facing=south]");
        w.set(x, 95, -448, "dark_oak_slab")
    }
    // Acorn climber and lookout with a central hatch.
    for (cx, cz, cap) in [(749, -437, true), (734, -447, false)] {
        for a in -2i32..=2 {
            for b in -2i32..=2 {
                let (x, z) = (cx + a, cz + b);
                let r = a * a + b * b;
                if r > 5 {
                    continue;
                }
                if r == 5 {
                    post(w, x, z, 91, 93, if cap { "dark_oak_fence" } else { WOOD })
                }
                w.set(x, 94, z, "spruce_planks");
                if r >= 4 {
                    w.set(x, 95, z, "oak_fence")
                }
                if cap {
                    w.set(x, if r < 4 { 97 } else { 96 }, z, "dark_oak_slab[type=top]")
                }
            }
        }
        post(w, cx, cz - 1, 91, 94, WOOD);
        post(w, cx, cz, 91, 94, "ladder[facing=south]");
        if cap {
            w.set(cx, 98, cz, "dark_oak_fence")
        }
    }
    // The long-legged kinetic bird at the point, with two fan-like heads.
    for x in [749, 751] {
        for z in [-417, -415] {
            post(w, x, z, 91, 93, "nether_brick_fence")
        }
    }
    for x in 749..=751 {
        for z in -417..=-415 {
            w.set(x, 94, z, "polished_blackstone_slab[type=top]")
        }
    }
    for x in [749, 751] {
        post(w, x, -415, 95, 96, "nether_brick_fence");
        w.set(x, 97, -415, "waxed_exposed_copper_grate");
        w.set(x, 97, -414, "lightning_rod[facing=south]")
    }
}

fn wonderground(w: &mut World) {
    // Inside the fenced OSM playground. Leave the perimeter trees and lane alone.
    for x in 731..=754 {
        for z in -482..=-459 {
            if 10 * (z + 467) < -9 * (x - 723) || w.ground(x, z) != 69 || w.get(x, 70, z) != AIR {
                continue;
            }
            let d = (x - 745) * (x - 745) + (z + 472) * (z + 472);
            w.set(
                x,
                69,
                z,
                if d < 90 {
                    "coarse_dirt"
                } else if d < 120 {
                    "smooth_sandstone"
                } else {
                    "moss_block"
                },
            );
        }
    }
    // Two-wide garden walk from the lower doorway under the sail.
    for x in 748..=749 {
        for z in -466..=-456 {
            w.set(x, 69, z, "packed_mud");
            post(w, x, z, 70, 72, AIR);
        }
    }
    // Thicket timber platforms, sagging rope bridge, enclosed orange chute.
    for (cx, cz) in [(741, -470), (751, -470), (751, -478)] {
        for a in -2i32..=2 {
            for b in -2i32..=2 {
                let (x, z) = (cx + a, cz + b);
                if a.abs() == 2 && b.abs() == 2 {
                    post(w, x, z, 70, 76, WOOD)
                }
                w.set(x, 73, z, "spruce_planks");
                if (a.abs() == 2 && b != 0) || (b.abs() == 2 && a != 0) {
                    w.set(x, 74, z, "spruce_fence")
                }
                w.set(
                    x,
                    77,
                    z,
                    if a.abs() < 2 {
                        "waxed_exposed_cut_copper"
                    } else {
                        "spruce_slab"
                    },
                );
            }
        }
        post(w, cx, cz - 1, 70, 73, WOOD);
        post(w, cx, cz, 70, 73, "ladder[facing=south]");
    }
    for t in 3..=7 {
        let y = if t == 5 { 72 } else { 73 };
        for s in -1i32..=1 {
            let m = if s == 0 { "oak_planks" } else { "oak_fence" };
            w.set(741 + t, y + s.abs(), -470 + s, m);
            if t <= 5 {
                w.set(751 + s, 73 - i32::from(t == 4) + s.abs(), -470 - t, m)
            }
        }
    }
    for t in 0..=6 {
        let y = 73 - (t * 4 / 6);
        let x = 749 - t;
        let z = -478;
        w.set(x, y, z, "orange_concrete");
        for dz in [-1, 1] {
            post(w, x, z + dz, y + 1, y + 2, "orange_stained_glass")
        }
        w.set(x, y + 4, z, "orange_concrete");
        for dz in [-1, 1] {
            w.set(x, y + 3, z + dz, "orange_concrete")
        }
    }
    // Short yellow slide and cream-and-turquoise camper.
    for t in 0..=4 {
        w.set(741, 73 - t, -468 + t, "yellow_concrete")
    }
    // Triangular summer shade sail and log seats.
    for (x, z) in [(739, -462), (746, -462), (746, -458)] {
        post(w, x, z, 70, 73, WOOD);
    }
    for x in 739..=746 {
        for z in -462..=-462 + (x - 739) * 4 / 7 {
            w.set(x, 74, z, "lime_wool");
        }
    }
    for x in 742..=744 {
        w.set(x, 70, -461, "stripped_oak_log[axis=x]")
    }
    for x in 732..=735 {
        for z in -468..=-466 {
            w.set(x, 70, z, "cyan_concrete");
            w.set(
                x,
                71,
                z,
                if x == 733 || x == 734 {
                    PANE
                } else {
                    "white_concrete"
                },
            );
            w.set(x, 72, z, "smooth_quartz_slab")
        }
    }
}

#[test]
#[ignore = "needs local orthophotos and full world grid"]
fn museum_landings() {
    let mut w = World::new();
    detail(&mut w);
    super::possible_opolis::detail(&mut w);
    for (x, y, z) in [
        (737, 75, -432),
        (736, 82, -442),
        (739, 82, -449),
        (750, 82, -440),
        (734, 86, -445),
        (740, 86, -443),
        (742, 86, -443),
        (742, 91, -449),
        (744, 91, -444),
        (752, 91, -410),
        (752, 91, -408),
        (745, 82, -436),
        (748, 70, -460),
    ] {
        assert_ne!(w.get(x, y - 1, z), AIR);
        for h in y..=y + 1 {
            assert_eq!(w.get(x, h, z), AIR, "{x}, {h}, {z}");
        }
    }
    // Every key must still sound after the mezzanine and climber are built.
    for (x, note) in (745..=752).zip([6, 8, 10, 11, 13, 15, 17, 18]) {
        assert_eq!(w.get(x, 81, -453), "clay");
        assert_eq!(
            w.get(x, 82, -453),
            format!("note_block[instrument=flute,note={note}]")
        );
        assert_eq!(w.get(x, 83, -453), AIR);
    }
    for (x, y, z, dx, dz, n) in [
        (739, 75, -429, 1, 0, 7),
        (735, 82, -442, -1, 0, 4),
        (742, 86, -444, 0, -1, 5),
    ] {
        for t in 0..n {
            let (a, b) = (x + t * dx, z + t * dz);
            assert!(w.get(a, y + t, b).contains("_stairs"));
            for h in y + t + 1..=y + t + 3 - i32::from(t == n - 1) {
                assert_eq!(w.get(a, h, b), AIR, "{a}, {h}, {b}");
            }
        }
    }
}
