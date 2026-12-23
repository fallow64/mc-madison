//! Period Garden Park, 110 E Gorham. James Steakley’s July 2016 views
//! 01, 02, 04 and 05 show the tiered fountain, clipped beds and iron benches.
//! https://commons.wikimedia.org/wiki/Category:Period_Garden_Park_(Madison,_Wisconsin)
use super::{BTreeSet, World, soil};

// Madison Neighborhood Grant Program, 2008 restoration, p.44. The three
// cast iron tiers fit inside the existing loop of pavers on Mansion Hill.
fn fountain(w: &mut World) {
    let y = w.ground(570, -643);
    for x in 567i32..=573 {
        for z in -646i32..=-640 {
            let r = (x - 570).pow(2) + (z + 643).pow(2);
            let height = match r {
                0 => 4,
                1 => 2,
                2 => 1,
                4..=5 => 2,
                8..=10 => 1,
                _ => continue,
            };
            let g = w.ground(x, z);
            if g != y
                || !matches!(w.get(x, g, z), "smooth_stone" | "stone_bricks")
                || (g + 1..=y + height).any(|h| w.get(x, h, z) != "air")
            {
                return;
            }
        }
    }
    for a in -3i32..=3 {
        for b in -3i32..=3 {
            let (x, z) = (570 + a, -643 + b);
            let r = a * a + b * b;
            if r > 10 {
                continue;
            }
            // Draw the eye into the basin from all four approaches. Keep
            // the water enclosed, with flowers just around the corners.
            if r >= 8 {
                w.set(x, y, z, "mud_bricks");
                w.set(
                    x,
                    y + 1,
                    z,
                    if r == 9 {
                        "polished_blackstone_slab"
                    } else {
                        "mud_brick_slab"
                    },
                );
                continue;
            }
            w.set(
                x,
                y,
                z,
                if r == 1 {
                    "sea_lantern"
                } else {
                    "polished_blackstone_bricks"
                },
            );
            w.set(
                x,
                y + 1,
                z,
                match r {
                    0 => "polished_blackstone_wall",
                    1 | 2 => "water",
                    4 => "light_blue_stained_glass",
                    _ => "coarse_dirt",
                },
            );
            if r == 5 {
                let flower = match (a - b).rem_euclid(4) {
                    0 => "allium",
                    1 => "poppy",
                    2 => "pink_tulip",
                    _ => "orange_tulip",
                };
                w.set(x, y + 2, z, flower);
            } else if r == 1 {
                w.set(x, y + 2, z, "polished_blackstone_slab[type=top]");
            }
        }
    }
    w.set(570, y + 2, -643, "chiseled_polished_blackstone");
    w.set(570, y + 3, -643, "polished_blackstone_wall");
    w.set(570, y + 4, -643, "water_cauldron[level=3]");
}

// Follow the mapped pedestrian routes. The split walk frames the parterre
// on the Gorham side. Leave the public pavement and the north spur alone.
// https://www.gardendestinations.com/exploring-the-gardens-of-madison-wisconsin/
fn walks(w: &mut World) {
    // Keep the step on the downhill side of the brick band.
    for x in 567..=568 {
        let y = w.ground(x, -638);
        if y + 1 == w.ground(570, -643) && w.get(x, y + 1, -638) == "air" {
            w.set(x, y + 1, -638, "stone_bricks");
            w.ground[crate::ix(x, -638)] = (y + 1) as u8;
        }
    }
    for x in 551..=585 {
        for z in -651..=-627 {
            let y = w.ground(x, z);
            let r = (x - 570).pow(2) + (z + 643).pow(2);
            let surface = w.get(x, y, z);
            if !matches!(surface, "stone_bricks" | "smooth_stone") || w.get(x, y + 1, z) != "air" {
                continue;
            }
            let material = if (22..=32).contains(&r) {
                "bricks"
            } else if r <= 21 {
                "smooth_sandstone"
            } else if surface == "stone_bricks"
                && x + z >= -81
                && x - z <= 1227
                && (x <= 568 || z <= -642)
            {
                if x >= 579 || x <= 554 {
                    "cut_sandstone"
                } else {
                    "bricks"
                }
            } else {
                continue;
            };
            w.set(x, y, z, material);
        }
    }
}

fn furnishings(w: &mut World) {
    // The backs face the planting beds. Recess the west bench into the
    // shade so the walk around the raised bed stays two blocks wide.
    for (x, z, dx, dz, seat) in [
        (565, -644, 0, 1, "polished_blackstone_stairs[facing=west]"),
        (574, -639, 1, 0, "polished_blackstone_stairs[facing=south]"),
    ] {
        let y = w.ground(x, z);
        let seats = [-1, 0, 1].map(|i| (x + i * dx, z + i * dz));
        if seats.iter().all(|&(a, b)| {
            w.ground(a, b) == y
                && (soil(w, a, b)
                    || (matches!(
                        w.get(a, y, b),
                        "smooth_sandstone" | "smooth_stone" | "stone_bricks" | "bricks"
                    ) && w.get(a, y + 1, b) == "air"
                        && w.get(a, y + 2, b) == "air"))
        }) {
            for (a, b) in seats {
                w.set(a, y, b, "smooth_sandstone");
                w.set(a, y + 1, b, seat);
            }
        }
    }

    // A black standard beside the bench, as in the view across the lawn.
    let y = w.ground(576, -639);
    if soil(w, 576, -639) && (3..=4).all(|h| w.get(576, y + h, -639) == "air") {
        w.set(576, y + 1, -639, "chiseled_polished_blackstone");
        w.set(576, y + 2, -639, "polished_blackstone_wall");
        w.set(576, y + 3, -639, "polished_blackstone_wall");
        w.set(576, y + 4, -639, "lantern");
    }

    // Park marker at the edge of the entrance, facing the sidewalk.
    if soil(w, 581, -642) && soil(w, 582, -642) {
        let y = w.ground(581, -642);
        w.set(581, y + 1, -642, "cut_sandstone");
        w.set(581, y + 2, -642, "polished_blackstone");
        w.sign(
            582,
            y + 2,
            -642,
            "east",
            ["Period", "Garden Park", "", "Mansion Hill"],
            "dark_oak",
            "white",
        );
        w.set(582, y + 1, -642, "fern");
    }
}

pub(super) fn detail(w: &mut World) {
    fountain(w);
    walks(w);
    furnishings(w);
    // Let the existing crown at the bend in the Pinckney walk trail
    // down like the weeping elm. Leave an opening toward the path.
    for (x, z) in [
        (560, -638),
        (561, -639),
        (562, -639),
        (563, -639),
        (564, -638),
        (560, -637),
        (560, -636),
        (560, -635),
        (561, -635),
    ] {
        let g = w.ground(x, z);
        if !soil(w, x, z) {
            continue;
        }
        for y in g + 3..=g + 6 {
            let b = w.get(x, y, z);
            if b == "air" {
                continue;
            }
            if b.contains("_leaves") {
                for h in g + 1 + (x - z) % 2..y {
                    w.set(x, h, z, "oak_leaves[persistent=true]");
                }
            }
            break;
        }
    }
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
            if !soil(w, x, z) {
                continue;
            }
            // Boxwood follows the triangular lawn between the two walks.
            if (-649..=-645).contains(&z) && (573..=1224 + z).contains(&x) {
                let inside = matches!((x, z), (575, -647) | (576, -646) | (577, -646));
                w.set(
                    x,
                    g + 1,
                    z,
                    if inside {
                        "pink_tulip"
                    } else {
                        "azalea_leaves[persistent=true]"
                    },
                );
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
