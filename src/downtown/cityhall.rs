//! 215 Martin Luther King Jr Blvd. City Engineering's July 2025 flagpole
//! bid talk, slides 8–9 (street elevation), Dane 2024 ortho 2-1 and
//! 306771.grid (solar arrays, light court, rear stair and plant).
use crate::{World, buildings::raster};

const ASHLAR: &str = "cut_sandstone";
const TRIM: &str = "smooth_quartz";
const SASH: &str = "dark_prismarine";
const GLASS: &str = "gray_stained_glass";
const LIGHT: &str = "ochre_froglight";
const AIR: &str = "air";

// OSM Madison Municipal Building, including the small rear projection.
const RING: &[[f64; 2]] = &[
    [987.5967291194247, 12.31296550668776],
    [988.6002232630271, 11.407838423736393],
    [991.0676183209289, 9.166075301356614],
    [992.9659243307542, 7.452764970250428],
    [1014.868890716054, -12.364983901381493],
    [1007.8992479012813, -20.009665755555034],
    [996.6233147388557, -32.389199029654264],
    [997.9616125156172, -33.60714231617749],
    [998.419950112584, -33.105084598995745],
    [1000.2261625343235, -34.732094823382795],
    [1002.3837832965073, -36.68256400432438],
    [1001.9332719346858, -37.17328462470323],
    [1002.694343035575, -37.86300576198846],
    [994.8475151750026, -46.46623894199729],
    [994.1033581007505, -45.798267517238855],
    [993.6922944593243, -46.2434101421386],
    [991.5011612077942, -44.260551657527685],
    [989.5944109897828, -42.53636764269322],
    [990.0289532899042, -42.05721422750503],
    [988.8077920811484, -40.94709176477045],
    [980.4162458442152, -50.16600041650236],
    [973.5337158775656, -57.71933168452233],
    [968.0724718697602, -52.77284577861428],
    [966.1406618510373, -51.027150637470186],
    [954.1313441136153, -40.16475085169077],
    [951.6977807747899, -37.96649857703596],
    [950.8781355732353, -37.222873630933464],
    [949.6068552262732, -36.06972299609333],
    [948.2688641654095, -34.86289454810321],
    [947.4908727313741, -34.15143056027591],
    [946.2700183216948, -33.05242107529193],
    [947.4709522303892, -31.729015215300024],
    [949.0121975186048, -30.051390625536442],
    [952.5126326180762, -26.206343622878194],
    [963.4960926826461, -14.146249176934361],
    [965.589597573271, -11.830526056699455],
    [968.5603319435031, -8.556262885220349],
    [970.410280703567, -6.558667488396168],
    [978.3832962166052, 2.192665632814169],
    [980.0585497833672, 4.029692347161472],
    [987.5967291194247, 12.31296550668776],
];

pub fn detail(w: &mut World) {
    let mut cuts = Vec::new();
    let rings = [RING.to_vec()];
    for z in -58..=13 {
        raster(&rings, z, &mut cuts);
        for span in cuts.chunks_exact(2) {
            for x in span[0]..span[1] {
                let (i, j) = (x as f64 - 946.27, z as f64 + 33.05);
                let (u, d) = (i * 0.672 + j * 0.741, i * 0.741 - j * 0.672);
                let end = w.roof(x, z).clamp(99, 120);
                for y in w.ground(x, z).min(77)..=end {
                    w.set(x, y, z, block(u, d, y));
                }
            }
        }
    }

    // Cardinal pairs cut through the stepped diagonal jambs.
    for (x, z) in [(966, -16), (969, -13), (972, -10)] {
        for (dz, hinge) in [(0, "left"), (1, "right")] {
            w.set(x, 79, z + dz, "smooth_stone");
            for (y, half) in [(80, "lower"), (81, "upper")] {
                for dx in -1..=1 {
                    w.set(x + dx, y, z + dz, AIR);
                }
                w.set(
                    x,
                    y,
                    z + dz,
                    &format!("waxed_weathered_copper_door[facing=east,half={half},hinge={hinge}]"),
                );
            }
            w.set(x, 82, z + dz, GLASS);
        }
    }
    // Close the returns between pairs where the doorway moves east.
    for (x, z) in [
        (965, -17),
        (966, -17),
        (966, -14),
        (967, -14),
        (968, -14),
        (969, -14),
        (969, -11),
        (970, -11),
        (971, -11),
        (972, -11),
        (972, -8),
        (973, -8),
    ] {
        for y in 80..=83 {
            w.set(x, y, z, ASHLAR);
        }
    }
    w.inscription(
        [966.65, 84.14, -9.55],
        [47.8, 0.],
        [2.65, 2.45],
        "MADISON MUNICIPAL BUILDING",
        "#55483C",
        false,
    );
}

fn block(u: f64, d: f64, y: i32) -> &'static str {
    let a = (u - 30.7).abs();
    let side = 30.7 - a;
    let court = side > 10.2 && d > 21.;
    let wing_edge = if court {
        (side - 10.2).min(d - 21.)
    } else {
        0.
    };
    let rear = if d > 36.8 {
        (45. - d).min((u - 22.1).min(35. - u))
    } else {
        36.8 - d
    };
    let edge = d.min(side).min(rear);

    if y < 79 {
        return if y < 77 && edge < 1. && d > 8. && u.rem_euclid(4.) < 2. {
            GLASS
        } else {
            "polished_andesite"
        };
    }
    if y <= 83 {
        if a < 6. && d < 4. {
            // Keep both risers inside the scanline, clear of the access ramp.
            return match y {
                79 if d < 0.88 => "smooth_stone_slab",
                79 => "smooth_stone",
                83 if d > 2. => "smooth_sandstone",
                _ if d > 2.55 && y == 82 && (a - 1.8).abs() < 0.7 => ASHLAR,
                _ if d > 2.55 && a > 4.8 => ASHLAR,
                _ => AIR,
            };
        }
        if y == 79 {
            return if d < 1.4 {
                "smooth_stone"
            } else if a < 12. && d < 14. && (a > 11. || d > 13.) {
                SASH
            } else {
                "polished_diorite"
            };
        }
        if edge < 1.55 {
            let bay = if side < d.min(rear) { d - 4. } else { u - 30.7 };
            let window = if d < 1.55 && a > 23. {
                (a - 27.).abs()
            } else {
                offset(bay, 3.6)
            };
            return if window < 0.96 && y < 83 && side.min(d).min(rear) > 0.55 {
                if y == 82 { SASH } else { GLASS }
            } else if window < 0.96 && y < 83 {
                AIR
            } else {
                ASHLAR
            };
        }
        if a < 12. && d < 14. {
            return match y {
                _ if a > 10.8 || d > 12.8 => {
                    if y == 80 {
                        "stripped_dark_oak_wood"
                    } else {
                        TRIM
                    }
                }
                _ if (a - 6.).abs() < 0.66 && (d - 7.).abs() < 0.7 => "quartz_pillar",
                80 if d > 10. && d < 11.3 && a < 4. => "stripped_spruce_wood",
                80 if (a - 9.).abs() < 0.6 && (d - 7.).abs() < 2. => "dark_oak_slab",
                83 if offset(u - 30.7, 5.) < 0.7 && offset(d - 5., 5.) < 0.7 => LIGHT,
                _ => AIR,
            };
        }
        return if y == 83 && offset(d, 6.) < 0.6 && offset(u, 6.) < 0.6 {
            LIGHT
        } else {
            AIR
        };
    }
    if y == 84 {
        return if edge < 1.6 {
            TRIM
        } else if court && wing_edge > 1. {
            "moss_block"
        } else {
            "smooth_stone"
        };
    }
    if court {
        if d < 29. && d > 23. && u > 14. && u < 29. {
            return match y {
                85 | 86 if offset(u, 4.) < 1.4 => "light_gray_concrete",
                87 if offset(u, 4.) < 1.4 => "iron_trapdoor",
                _ => AIR,
            };
        }
        return if y == 85 && (wing_edge < 0.85 || edge < 0.8) {
            "smooth_stone_slab"
        } else {
            AIR
        };
    }
    let wall = edge.min((10.2 - side).max(21. - d));
    if y >= 93 {
        if y == 93 {
            return if wall < 1.6 {
                TRIM
            } else {
                "light_gray_concrete"
            };
        }
        if wall < 0.9 && y == 94 {
            return if d < 1. && a < 23. && offset(a, 3.6) < 1.2 {
                "diorite_wall"
            } else {
                TRIM
            };
        }
        if u > 1.8 && u < 10. && (6.5..15.5).contains(&d) && y <= 95 {
            return if y == 95 {
                "smooth_stone"
            } else {
                "stone_bricks"
            };
        }
        if (10.3..13.4).contains(&u) && (18.5..24.).contains(&d) && y <= 98 {
            return if y == 98 {
                "polished_andesite_slab"
            } else {
                "stone_bricks"
            };
        }
        if y == 94
            && ((13.5..33.).contains(&u) || (36.5..56.).contains(&u))
            && (7.5..13.5).contains(&d)
            && offset(d - 9., 2.) < 0.8
        {
            return "daylight_detector";
        }
        return AIR;
    }
    if y == 92 {
        return if wall < 1.5 {
            "smooth_sandstone"
        } else {
            "smooth_stone"
        };
    }
    if d < 2.4 && a < 23.4 {
        let bay = offset(a, 3.6);
        if bay > if y == 85 || y == 91 { 1.01 } else { 1.24 } {
            return if y == 91 {
                "chiseled_quartz_block"
            } else if y == 85 {
                TRIM
            } else {
                "quartz_pillar"
            };
        }
        if d < 1.15 {
            return AIR;
        }
        return if y == 89 || bay > 0.97 {
            SASH
        } else {
            "light_gray_stained_glass"
        };
    }
    if wall < 1.6 {
        let bay = if d < 1.6 {
            (a - 27.).abs()
        } else if d > 20. && side > 10. {
            offset(a, 3.6)
        } else {
            offset(d - 4., 3.6)
        };
        let width = match y {
            85..=87 => 1.23,
            88 => 0.76,
            90..=91 => 0.99,
            _ => 0.,
        };
        if bay < width {
            return if wall < 0.55 {
                AIR
            } else if bay > 0.86 {
                SASH
            } else {
                GLASS
            };
        }
        return if y == 89 && d > 1.6 {
            TRIM
        } else {
            "smooth_sandstone"
        };
    }
    if y == 89 {
        "smooth_stone"
    } else if matches!(y, 88 | 91) && offset(u, 7.) < 0.7 && offset(d, 6.) < 0.7 {
        LIGHT
    } else {
        AIR
    }
}

fn offset(t: f64, pitch: f64) -> f64 {
    ((t + pitch / 2.).rem_euclid(pitch) - pitch / 2.).abs()
}
