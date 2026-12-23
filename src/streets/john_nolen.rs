// John Nolen Drive. Apply after the garage and Monona Terrace have been built.
use crate::World;
use std::f64::consts::FRAC_1_SQRT_2 as K;

pub fn detail(w: &mut World) {
    tunnel(w);
    rail_tunnel(w);
    causeway(w);
}

// Reedsburg Subdivision under Monona Terrace. The mapped portals round
// to (923,220) and (1134,9). One step in x-z is 1/sqrt(2) metres.
fn rail_tunnel(w: &mut World) {
    for x in 915..=1142 {
        for side in -5i32..=5 {
            let z = 1143 - x + side;
            let along = x - z - 703;
            let end = along.min(422 - along);
            if end < -8 {
                continue;
            }
            let a = side.abs();
            // Blend into the exposed tracks without cutting the banks.
            if end < 0 && a > 2 {
                continue;
            }
            let portal = (0..4).contains(&end);
            let rib = portal || along.rem_euclid(17) < 2;
            let wall = a >= 4 || rib && a == 3;
            // Match roads.rs's paired iron tracks and spruce sleepers.
            let bed = match a {
                1 => "iron_block",
                0 | 2 if along.rem_euclid(4) == 0 => "spruce_planks",
                0 | 2 => "gravel",
                3 if !wall => "polished_andesite",
                _ => "stone_bricks",
            };
            w.set(x, 58, z, "stone");
            w.set(x, 59, z, bed);
            for y in 60..=64 {
                let block = if !wall {
                    "air"
                } else if portal {
                    "smooth_quartz"
                } else if rib || y == 60 {
                    "polished_andesite"
                } else {
                    "stone_bricks"
                };
                w.set(x, y, z, block);
            }
            if end >= 0 {
                let beam = if a == 2 && rib {
                    "sea_lantern"
                } else if portal {
                    "smooth_quartz"
                } else if rib {
                    "polished_andesite"
                } else {
                    "smooth_stone"
                };
                w.set(x, 65, z, beam);
            }
        }
    }
}

fn tunnel(w: &mut World) {
    // The paired OSM portals straddle x+z=1176. Both exposed ends of the
    // roadway measure 58.8–59.2 in the ground grid. Under the garage the
    // interpolated terrain instead picks up the grade of the hill above.
    for x in 905..=1185 {
        for z in -10..=272 {
            let along = (x - z - 914) as f64 * K;
            let s = along.abs();
            let v = (x + z - 1176) as f64 * K;
            let a = v.abs();
            if s > 181. || a > 13.5 {
                continue;
            }
            let covered = s < 150.;
            let portal = (147.0..150.).contains(&s);
            let bay = (along + 6.).rem_euclid(12.);
            let column = portal || (covered && (bay - 6.).abs() < 1.);
            // Keep the two lane lines one diagonal pixel wide each.
            let paint = if !(1.1..=11.95).contains(&a) {
                "smooth_stone"
            } else if a < 1.8 {
                "yellow_concrete"
            } else if a > 11.25 || ((a - 4.95).abs() < 0.35 || (a - 8.49).abs() < 0.35) && bay < 3.
            {
                "white_concrete"
            } else {
                "gray_concrete"
            };
            w.set(x, 58, z, "polished_andesite");
            w.set(x, 59, z, paint);
            for y in 60..=64 {
                let block = if !(1.1..=11.95).contains(&a) && y == 60 {
                    "polished_andesite"
                } else if column && !(1.1..=11.95).contains(&a) {
                    "smooth_quartz"
                } else if covered && a > 12.65 {
                    if y == 62 {
                        "light_gray_concrete"
                    } else {
                        "smooth_stone"
                    }
                } else {
                    "air"
                };
                w.set(x, y, z, block);
            }
            if covered {
                // Cross beams, longitudinal ribs and paired rows of flush
                // fixtures. Even the lowest headers clear five air blocks.
                let lamp = ((a - 3.54).abs() < 0.5 || (a - 9.9).abs() < 0.5)
                    && (bay < 1.5 || portal && s < 148.5);
                let soffit = if lamp {
                    "sea_lantern"
                } else if portal {
                    "smooth_quartz"
                } else if column || (a - 6.4).abs() < 0.5 {
                    "polished_andesite"
                } else {
                    "smooth_stone_slab[type=top]"
                };
                w.set(x, 65, z, soffit);
                w.set(
                    x,
                    66,
                    z,
                    if portal {
                        "smooth_quartz"
                    } else {
                        "smooth_stone"
                    },
                );
            }
        }
    }
}

// (z, x at median, half-gap between pavements). In the OSM snapshot
// construction traffic shares the west span. Trace the two permanent decks
// from the aerial and class-17 returns instead. The railway is west of both,
// and the Capital City State Trail runs just outside the eastern parapet.
const PROFILE: &[(i32, f64, f64)] = &[
    (674, 594., 0.5),
    (700, 584., 2.),
    (730, 572., 2.),
    (757, 562., 2.),
    (775, 555., 2.),
    (805, 545., 2.),
    (843, 537., 2.),
    (870, 531., 2.),
    (900, 524., 2.),
    (932, 518., 1.8),
    (984, 505., 1.),
    (1030, 495., 0.6),
    (1076, 485., 0.6),
    (1120, 478., 0.6),
    (1160, 476., 0.6),
    (1198, 478., 0.6),
    (1236, 485., 0.6),
    (1260, 492., 0.6),
    (1285, 501., 0.6),
    (1306, 511., 0.6),
    (1348, 534., 0.6),
    (1386, 557., 0.6),
    (1418, 577., 0.6),
    (1452, 598., 0.6),
    (1487, 619., 0.6),
];

fn deck_height(z: i32) -> i32 {
    match z {
        695..=762 | 798..=905 => 61,
        1326..=1400 | 1466.. => 59,
        _ => 60,
    }
}

// The surveyed construction lanes leave a strip of asphalt outside
// the south deck. Give both surfaces the same elevation where they meet.
pub(super) fn south_approach(mut sample: impl FnMut(i32, i32, u8)) {
    for pair in PROFILE.windows(2) {
        let [(z0, x0, _), (z1, x1, _)] = [pair[0], pair[1]];
        if z0 < 1285 {
            continue;
        }
        for z in z0..z1 {
            let t = f64::from(z - z0) / f64::from(z1 - z0);
            let cx = (x0 + t * (x1 - x0)).round() as i32;
            for x in cx - 17..=cx + 14 {
                sample(x, z, deck_height(z) as u8);
            }
        }
    }
}

fn causeway(w: &mut World) {
    let mut distance = 0.;
    let mut next_light = 32.;
    let mut rails = std::collections::BTreeSet::new();
    for pair in PROFILE.windows(2) {
        let [(z0, x0, g0), (z1, x1, g1)] = [pair[0], pair[1]];
        let slope = (x1 - x0) / (z1 - z0) as f64;
        let scale = slope.hypot(1.);
        for z in z0..z1 {
            let t = (z - z0) as f64 / (z1 - z0) as f64;
            let center = x0 + t * (x1 - x0);
            let gap = g0 + t * (g1 - g0);
            // One common grade across each cross section. Suppress cars,
            // parapets and water returns from the elevation samples.
            let y = deck_height(z);
            // This deck can sit above the terrain grid. Carry each
            // half-rise over the full width, including both paint colors.
            let ramp = deck_height(z - 4) > y || deck_height(z + 4) > y;
            let third = ((1076 - z) as f64 / 70.).clamp(0., 1.);
            for x in center as i32 - 21..=center as i32 + 21 {
                let v = (x as f64 - center) / scale;
                let west = v < 0.;
                let width = if west { 9. + 3. * third } else { 9. };
                let offset = v.abs() - gap;
                let station = z as f64 + v * slope / scale;
                let span = [(699., 757.), (843., 899.), (1418., 1452.)]
                    .into_iter()
                    .find(|&(start, end)| station >= start && station <= end);
                let edge = width - offset;
                if edge <= 0. {
                    // Remove obsolete temporary deck railings from roads.rs.
                    let south = (1418..=1457).contains(&z);
                    if west && edge > -5. && ((690..=910).contains(&z) || south) {
                        // The south parapet continues onto both banks.
                        // Keep the ground surface and the rail bridge to the west.
                        if south && w.get(x, 60, z) == "chiseled_stone_bricks" {
                            let mut h = 58;
                            while h > 1 && w.get(x, h, z) == "stone_bricks" {
                                w.set(x, h, z, "water");
                                h -= 1;
                            }
                        }
                        for h in 59..=64 {
                            if w.get(x, h, z).starts_with("iron_bars[")
                                || (w.ground(x, z) == 58 || south && h > w.ground(x, z))
                                    && matches!(
                                        w.get(x, h, z),
                                        "gray_concrete"
                                            | "white_concrete"
                                            | "yellow_concrete"
                                            | "polished_andesite"
                                            | "chiseled_stone_bricks"
                                            | "smooth_stone"
                                    )
                            {
                                w.set(x, h, z, "air");
                            }
                        }
                    }
                    // At the ends of the two high spans a narrow asphalt
                    // shoulder continues beside the deck. It lies outside
                    // the bridge profile and below the stone edge.
                    if edge > -2.5
                        && y == 61
                        && span.is_none()
                        && w.get(x, y - 1, z) == "gray_concrete"
                        && w.get(x, y, z) == "air"
                        && w.get(x, y + 1, z) == "air"
                    {
                        w.set(x, y, z, "gray_concrete_slab");
                    }
                    continue;
                }
                let bridge = span.is_some();
                let median = offset < 0.;
                let along = distance + v * slope;
                let dash = along.rem_euclid(12.) < 3.;
                let stripe = (offset - 4.5).abs() < 0.5 / scale
                    || west && third > 0.45 && (offset - 7.75).abs() < 0.5 / scale;
                let surface = if median {
                    if bridge || gap < 1. {
                        "smooth_stone"
                    } else {
                        "grass_block"
                    }
                } else if offset < 1. {
                    "yellow_terracotta"
                } else if edge < 1. {
                    "polished_andesite"
                } else if stripe && dash {
                    "light_gray_concrete"
                } else {
                    "gray_concrete"
                };
                for h in y + 1..=y + 8 {
                    w.set(x, h, z, "air");
                }
                if let Some((start, end)) = span {
                    // Paired girders on transverse pile caps. Water is at 58.
                    let pitch = (end - start) / ((end - start) / 14.).round();
                    let bent = (station - start + 0.7).rem_euclid(pitch) < 1.4;
                    if median && gap > 1. {
                        for h in 59..=y {
                            w.set(x, h, z, "air");
                        }
                        continue;
                    }
                    if bent && ((offset - 2.).abs() < 0.8 || (edge - 2.).abs() < 0.8) {
                        let mut h = y - 2;
                        while h > 1 && matches!(w.get(x, h, z), "water" | "air") {
                            w.set(x, h, z, "stone_bricks");
                            h -= 1;
                        }
                    }
                    w.set(
                        x,
                        y - 1,
                        z,
                        if bent {
                            "stone_bricks"
                        } else {
                            "polished_andesite"
                        },
                    );
                } else {
                    for h in w.ground(x, z).min(y - 1)..y {
                        w.set(x, h, z, "stone");
                    }
                }
                w.set(x, y, z, surface);
                if bridge && (edge < 1.3 || offset < 1.) {
                    w.set(x, y + 1, z, "smooth_stone");
                    rails.insert((x, y + 2, z));
                } else if median && (gap < 1. || offset > -0.8) {
                    w.set(x, y + 1, z, "smooth_stone_slab");
                } else if ramp && !median {
                    let slab = match surface {
                        "yellow_terracotta" => "smooth_red_sandstone_slab",
                        "polished_andesite" => "polished_andesite_slab",
                        "light_gray_concrete" => "light_gray_concrete_slab",
                        _ => "gray_concrete_slab",
                    };
                    w.set(x, y + 1, z, slab);
                }
            }
            // Twin luminaires on the median. On the open spans use the
            // inner parapet instead of placing the pole in the water.
            if distance >= next_light {
                next_light += 48.;
                let split = (699..=757).contains(&z) || (843..=899).contains(&z);
                let x = if split {
                    (center - (gap + 0.5) * scale).round()
                } else {
                    center.round()
                } as i32;
                rails.remove(&(x, y + 2, z));
                w.set(x, y + 1, z, "polished_andesite");
                for h in 2..=8 {
                    w.set(x, y + h, z, "iron_bars");
                }
                for dx in -3i32..=3 {
                    w.set(x + dx, y + 9, z, "polished_basalt[axis=x]");
                    if dx.abs() == 3 {
                        w.set(x + dx, y + 8, z, "sea_lantern");
                    }
                }
            }
            distance += scale;
        }
    }
    for &(x, y, z) in &rails {
        let joins = |dx, dz| rails.contains(&(x + dx, y, z + dz));
        w.set(
            x,
            y,
            z,
            &format!(
                "iron_bars[north={},south={},east={},west={}]",
                joins(0, -1),
                joins(0, 1),
                joins(1, 0),
                joins(-1, 0)
            ),
        );
    }
}
