//! Cut paths and streets under buildings after the surface network is in place.
//! Keep the terrain model used by tracks and upper floors.
use crate::World;

const PAVING: &str = "smooth_stone";
const TRIM: &str = "polished_andesite";
const PANEL: &str = "light_gray_concrete";

// Sample the outdoor pavement, since the ground grid over a tunnel may
// instead describe a bridge, the rail bed or the foundation of a building.
fn approach(w: &World, x: i32, z: i32, nominal: i32) -> i32 {
    [nominal, nominal - 1, nominal + 1]
        .into_iter()
        .find(|&y| {
            matches!(w.get(x, y, z), "smooth_stone" | "stone_bricks" | "gravel")
                && w.get(x, y + 1, z) == "air"
        })
        .unwrap_or(nominal)
}

fn passage(w: &mut World, x: i32, z: i32, y: i32, height: i32, surface: &str) {
    w.set(x, y, z, surface);
    for h in 1..=height {
        w.set(x, y + h, z, "air");
    }
}

// A single outlying approach sample should not displace a whole tunnel.
// Use the median of the two entries and the surveyed design elevation.
fn grade(w: &World, a: (i32, i32), b: (i32, i32), nominal: i32) -> i32 {
    let mut heights = [
        approach(w, a.0, a.1, nominal),
        nominal,
        approach(w, b.0, b.1, nominal),
    ];
    heights.sort_unstable();
    heights[1]
}

fn east_campus_mall(w: &mut World) {
    // Twelve-foot concrete subway, north brick walk to south sidewalk.
    // The rail steel and sleepers occupy the *same* layer as the soffit.
    let y = grade(w, (-486, 350), (-487, 377), 60).min(60);
    for z in 351..=376 {
        let covered = (353..=375).contains(&z);
        for x in -488..=-485 {
            passage(w, x, z, y, 2, PAVING);
            if covered {
                // Gravity blocks cannot act as a ceiling. Stone-textured
                // infill at the exposed ballast keeps the track grade intact.
                let ceiling = match w.get(x, y + 3, z) {
                    "gravel" => "andesite",
                    "iron_block" | "spruce_planks" | "stone" | "polished_andesite"
                    | "smooth_stone" => continue,
                    _ => PAVING,
                };
                w.set(x, y + 3, z, ceiling);
            } else if matches!(
                w.get(x, y + 3, z),
                "grass_block" | "dirt" | "stone_bricks" | "smooth_stone"
            ) {
                w.set(x, y + 3, z, "air");
            }
        }
        if covered {
            for x in [-489, -484] {
                let end = matches!(z, 353 | 375);
                // Flush lights leave both blocks of clearance unobstructed.
                let light = matches!((x, z), (-489, 358) | (-484, 364) | (-489, 370));
                w.set(x, y + 1, z, if end { PAVING } else { TRIM });
                w.set(
                    x,
                    y + 2,
                    z,
                    if light {
                        "ochre_froglight"
                    } else if end {
                        PAVING
                    } else {
                        PANEL
                    },
                );
                if end && matches!(w.get(x, y + 3, z), "air" | "grass_block" | "dirt") {
                    w.set(x, y + 3, z, PAVING);
                }
            }
        }
    }
    // Sign on the abutment, outside the full width of the walk.
    if w.get(-484, y + 2, 352) == "air" {
        w.sign(
            -484,
            y + 2,
            352,
            "north",
            ["", "NO MOTOR", "VEHICLES", ""],
            "birch",
            "black",
        );
    }
}

// Howard Temin Lakeshore Path. Keep the laboratory's lake-facing window
// band. Its line steps one metre south at each recorded facade jog.
fn temin_center(x: i32) -> i32 {
    match x {
        ..=-772 => -533,
        -771..=-763 => -532,
        -762..=-754 => -531,
        _ => -530,
    }
}

fn hasler(w: &mut World) {
    let y = grade(w, (-784, -533), (-750, -530), 62);
    for x in -784..=-751 {
        let z = temin_center(x);
        // Overlap both widths at a bend so no diagonal pinches to two.
        let south = temin_center(x + 1) + 1;
        for offset in -1..=south - z {
            let b = z + offset;
            passage(w, x, b, y, 3, PAVING);
            if x == -784 {
                if w.get(x, y - 1, b) == "air" {
                    w.set(x, y - 1, b, "stone");
                }
                w.set(x, y, b, "gravel");
                continue;
            }
            if x < -751 {
                let lamp = offset == 0 && matches!(x, -780 | -772 | -764 | -756);
                w.set(x, y + 4, b, if lamp { "sea_lantern" } else { PAVING });
            }
        }
        if (-783..=-752).contains(&x) {
            // A continuous partition isolates the route from the lab, with
            // a scuff-resistant base and piers under the floor above.
            let pier = (x + 783) % 8 == 0 || x == -752;
            for h in 1..=3 {
                w.set(
                    x,
                    y + h,
                    south + 1,
                    if h == 1 {
                        TRIM
                    } else if pier {
                        "smooth_sandstone"
                    } else {
                        "white_terracotta"
                    },
                );
            }
        }
    }
}

fn university_square(w: &mut World) {
    let y = grade(w, (-459, 1), (-459, 15), 65);
    for z in 2..=13 {
        for x in -460..=-458 {
            passage(w, x, z, y, 3, PAVING);
            if z >= 3 {
                let light = x == -459 && matches!(z, 5 | 10);
                w.set(x, y + 4, z, if light { "ochre_froglight" } else { PANEL });
                if w.get(x, y + 5, z) == "air" {
                    w.set(x, y + 5, z, "oak_planks");
                }
            }
        }
        if z >= 3 {
            for x in [-461, -457] {
                let pier = matches!(z, 3 | 8 | 13);
                for h in 1..=4 {
                    let material = if h == 1 {
                        TRIM
                    } else if pier || h == 4 {
                        PANEL
                    } else {
                        "gray_stained_glass"
                    };
                    w.set(x, y + h, z, material);
                }
            }
        }
    }
}

fn hospital_skywalks(w: &mut World) {
    // South Brooks at Milton. Carry the north approach through to the
    // intersection below the existing second floor at y=65.
    for z in 672..=674 {
        for x in -774..=-750 {
            let surface = match x {
                -767..=-757 => "gray_concrete",
                -756..=-752 => "andesite",
                _ => PAVING,
            };
            passage(w, x, z, 60, 4, surface);
        }
    }
    // The generated ground-floor door also had a projecting awning.
    for x in -771..=-769 {
        if w.get(x, 64, 675) == "polished_blackstone_slab[type=top]" {
            w.set(x, 64, 675, "air");
        }
    }

    // South Park has two covered carriageways. Remove the spurious
    // parking deck at y=63 and retain the continuous deck at y=66.
    for z in 671..=675 {
        // The northbound bike lane shifts east three blocks at the junction.
        let bike = -622 + (z - 670) / 2;
        for x in -651..=-614 {
            let surface = match x {
                -646 => "green_terracotta",
                -645 => "white_concrete",
                _ if x == bike => "green_terracotta",
                _ if x == bike - 1 => "white_concrete",
                -633 | -631 => TRIM,
                -632 => PAVING,
                -647..=-618 => "gray_concrete",
                _ => PAVING,
            };
            passage(w, x, z, 60, 5, surface);
        }
    }
}

// Both layer=-1 paths follow the lake-facing rim of the parking decks.
// Drop one block below the outdoor paths so the garage floor at 61 stays
// intact. Recess the lights in the paving along the inner wall.
fn monona_terrace(w: &mut World) {
    let mut bay = |x, z, lamp| {
        if w.get(x, 59, z) == "stone_bricks" && w.get(x, 60, z) == "stone_bricks" {
            passage(w, x, z, 58, 2, if lamp { "sea_lantern" } else { PAVING });
        }
    };

    // Concrete footway from the southwest corner to the trail spur.
    for z in 244..=257 {
        for offset in 721..=724 {
            bay(z + offset, z, offset == 721 && matches!(z, 246 | 251 | 256));
        }
    }

    // Northeast cycleway. Follow the stepped edge as the diagonal
    // straightens out at the eastern mouth.
    for (i, edge) in [
        54, 55, 56, 57, 57, 58, 59, 60, 61, 62, 63, 63, 64, 64, 64, 65, 65, 65, 65, 65, 65,
    ]
    .into_iter()
    .enumerate()
    {
        for inset in 0..4 {
            bay(
                1159 + i as i32,
                edge - inset,
                inset == 3 && matches!(i, 2 | 8 | 14 | 19),
            );
        }
    }

    // Leave a level landing outside each low soffit before rising.
    for (x, z) in [
        (968, 243),
        (969, 244),
        (980, 257),
        (1158, 54),
        (1159, 55),
        (1180, 65),
        (1179, 66),
    ] {
        passage(w, x, z, 58, 2, PAVING);
    }
    for (x, z, slab) in [
        (969, 243, "smooth_stone_slab"),
        (981, 257, "smooth_stone_slab"),
        (1157, 54, "andesite_slab"),
        (1158, 55, "andesite_slab"),
        (1181, 65, "andesite_slab"),
        (1180, 66, "andesite_slab"),
    ] {
        w.set(x, 58, z, PAVING);
        w.set(x, 59, z, slab);
    }

    // The gallery's raised trail deck is independent of the ground grid
    // used by grade::finish. Step up across the diagonal asphalt seam.
    for z in 237..=240 {
        w.set(786 + z, 60, z, "andesite_slab");
    }
}

pub fn detail(w: &mut World) {
    east_campus_mall(w);
    hasler(w);
    university_square(w);
    hospital_skywalks(w);
    monona_terrace(w);
}
