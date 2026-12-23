//! Helen C. White Hall. UW Libraries' College Library floor 3 plan, the
//! On Wisconsin "Hall, with a View" photo and UW Summer's student picks.
//! The north glazing steps south every ~21 m in the OSM footprint.
use crate::World;

const TOP: &str = "birch_slab[type=top]";
const SCREEN: &str = "dark_oak_trapdoor[facing=south,open=true]";
const LIGHT: &str = "ochre_froglight";

fn entry(w: &mut World) {
    // South court. Retain the spandrel above the glazed entry.
    for x in -630..=-628 {
        for z in -457..=-454 {
            for y in 70..=72 {
                w.set(x, y, z, "air");
            }
            w.set(x, 69, z, "polished_andesite");
        }
        w.set(x, 73, -455, LIGHT);
        w.set(x, 72, -454, "gray_stained_glass");
        // Three metres wide, with a through landing at 74. Cut back the
        // slab one tread early to allow the player's head to rise.
        for (base, start, rise) in [(70, -458, 4), (74, -464, 3)] {
            let first = if base == 70 { 0 } else { -1 };
            for n in first..rise {
                let z = start - n;
                for y in base..base + rise {
                    w.set(
                        x,
                        y,
                        z,
                        if n >= 0 && y == base + n {
                            "polished_andesite_stairs[facing=north]"
                        } else if y < base + n {
                            "smooth_quartz"
                        } else {
                            "air"
                        },
                    );
                }
            }
        }
        for z in -463..=-462 {
            w.set(
                x,
                73,
                z,
                if x == -629 {
                    LIGHT
                } else {
                    "polished_andesite"
                },
            );
            for y in 74..=75 {
                w.set(x, y, z, "air");
            }
        }
        w.set(x, 76, -462, LIGHT);
        w.set(x, 74, -457, "gray_stained_glass");
        w.set(x, 77, -462, "gray_stained_glass");
    }
    for x in [-631, -627] {
        for z in -461..=-458 {
            for y in 70..=74 {
                w.set(
                    x,
                    y,
                    z,
                    if y == 70 {
                        "stripped_oak_wood"
                    } else {
                        "gray_stained_glass"
                    },
                );
            }
        }
        for z in -466..=-463 {
            for y in 74..=77 {
                w.set(
                    x,
                    y,
                    z,
                    if y == 74 {
                        "stripped_oak_wood"
                    } else {
                        "gray_stained_glass"
                    },
                );
            }
        }
        for y in 70..=72 {
            w.set(x, y, -455, "stripped_dark_oak_wood");
        }
        w.set(x, 72, -456, LIGHT);
        w.set(x, 71, -456, "stripped_oak_wood");
        w.set(x, 70, -456, "stripped_oak_wood");
    }
}

// Shared tables, with the upright lid at the far edge of a pale desktop.
// Low piles of notes and small reading lamps interrupt the screens.
fn table(w: &mut World, x: i32, z: i32, lab: bool) {
    for dx in -2..=2 {
        w.set(
            x + dx,
            77,
            z,
            if dx.abs() == 2 {
                "stripped_oak_wood"
            } else {
                TOP
            },
        );
        if dx.abs() == 1 {
            w.set(x + dx, 77, z + 1, "mangrove_stairs[facing=south]");
            w.set(x + dx, 77, z - 1, "warped_stairs[facing=north]");
        }
    }
    w.set(x - 1, 78, z, SCREEN);
    w.set(
        x + 1,
        78,
        z,
        if lab {
            "dark_oak_trapdoor[facing=north,open=true]"
        } else {
            "white_carpet"
        },
    );
    w.set(
        x,
        78,
        z,
        if lab {
            "stone_pressure_plate"
        } else {
            "lantern"
        },
    );
}

fn group_room(w: &mut World, x: i32) {
    for dx in -3i32..=3 {
        for dz in -3i32..=3 {
            if dx.abs() == 3 || (dz == -3 || (dz == 3 && dx.abs() > 1)) {
                for y in 77..=78 {
                    w.set(
                        x + dx,
                        y,
                        -475 + dz,
                        if dx.abs() == 3 && dz.abs() == 3 {
                            "stripped_oak_wood"
                        } else if dz == -3 && dx.abs() < 2 {
                            "white_concrete"
                        } else {
                            "light_gray_stained_glass"
                        },
                    );
                }
            }
        }
    }
    for dx in -1..=1 {
        w.set(
            x + dx,
            77,
            -475,
            if dx == 0 { TOP } else { "stripped_oak_wood" },
        );
    }
    for dx in [-1, 1] {
        w.set(x + dx, 77, -474, "mangrove_stairs[facing=south]");
        w.set(x + dx, 77, -476, "warped_stairs[facing=north]");
    }
    w.set(x - 1, 78, -475, SCREEN);
    w.set(x + 1, 78, -475, "white_carpet");
    for dx in -1..=1 {
        w.set(x + dx, 79, -475, "sea_lantern");
    }
}

pub fn detail(w: &mut World) {
    // Replace only generic furnishings in the north window bays. Leave a
    // standing gap near each change of alignment for unobstructed views.
    for (lo, hi, wall) in [
        (-672, -667, -488),
        (-666, -646, -487),
        (-645, -625, -486),
        (-624, -604, -485),
    ] {
        for x in lo..=hi {
            for z in wall + 1..=-456 {
                if w.get(x, 76, z) == "smooth_stone" {
                    let carpet = if matches!(z, -470 | -480) {
                        "cyan_terracotta"
                    } else if matches!(z, -471 | -469 | -481 | -479) {
                        "light_gray_wool"
                    } else if (x + z).rem_euclid(9) == 0 {
                        "andesite"
                    } else {
                        "light_gray_concrete"
                    };
                    w.set(x, 76, z, carpet);
                }
                if z <= -481 {
                    for y in 77..=78 {
                        w.set(x, y, z, "air");
                    }
                }
            }
            if x == lo || x == hi {
                continue;
            }
            let d = x - lo;
            w.set(
                x,
                77,
                wall + 1,
                if d % 5 == 1 || x == hi - 1 {
                    "stripped_oak_wood"
                } else {
                    TOP
                },
            );
            if d % 3 == 2 {
                w.set(
                    x,
                    77,
                    wall + 2,
                    if d % 2 == 0 {
                        "mangrove_stairs[facing=south]"
                    } else {
                        "dark_oak_stairs[facing=south]"
                    },
                );
            }
            let item = match d {
                2 | 11 | 17 => SCREEN,
                3 | 8 | 16 => "white_carpet",
                6 | 14 => "lantern",
                19 => "potted_fern",
                _ => continue,
            };
            w.set(x, 78, wall + 1, item);
        }
    }
    // Recessed linear fixtures. Preserve the original switchback opening.
    for z in [-482, -476, -470, -464, -458] {
        for x in (-670..=-607).step_by(7) {
            for i in 0..3 {
                if w.get(x + i, 79, z) == "smooth_stone" {
                    w.set(x + i, 79, z, if z == -482 { LIGHT } else { "sea_lantern" });
                }
            }
        }
    }
    // 3191 quiet reading, then the central collection and glazed study
    // rooms flanking a clear axis from the landing to Lake Mendota.
    for x in [-665, -656] {
        for z in [-475, -465, -458] {
            table(w, x, z, false);
        }
    }
    for x in [-638, -620] {
        group_room(w, x);
    }
    for x in [
        -667, -663, -658, -654, -649, -642, -638, -634, -625, -621, -617,
    ] {
        let start = if x <= -649 { -472 } else { -467 };
        for z in start..start + 4 {
            for y in 77..=78 {
                w.set(
                    x,
                    y,
                    z,
                    if z == start && y == 78 {
                        "stripped_oak_wood"
                    } else {
                        "bookshelf"
                    },
                );
            }
        }
        w.set(x, 79, start + 1, LIGHT);
    }
    // East active-learning stations and a low, lake-coloured lounge.
    for z in [-474, -467, -460] {
        for x in [-611, -602] {
            table(w, x, z, true);
        }
    }
    for x in -614..=-608 {
        w.set(
            x,
            77,
            -478,
            if x == -611 {
                "smooth_quartz_slab[type=top]"
            } else {
                "warped_stairs[facing=south]"
            },
        );
    }
    w.set(-611, 78, -478, "potted_bamboo");
    // Leave the floor above flush, but thin the slab over the reading
    // rooms. A two-block ceiling hid most of the lake from eye height.
    // Preserve recessed lights, door lintels and the glazed room heads.
    for x in -671..=-600 {
        for z in -487..=-456 {
            if w.get(x, 79, z) == "smooth_stone"
                && matches!(
                    w.get(x, 78, z),
                    "air"
                        | "lantern"
                        | "white_carpet"
                        | "potted_fern"
                        | SCREEN
                        | "stone_pressure_plate"
                        | "dark_oak_trapdoor[facing=north,open=true]"
                )
            {
                w.set(x, 79, z, "smooth_stone_slab[type=top]");
            }
        }
    }
    entry(w);
    forecourt(w);
}

// The exposed court narrows at each bay of the east wing. Follow that
// return and stop at the apron, keeping the bike racks and drive intact.
fn forecourt(w: &mut World) {
    for z in -453..=-423 {
        let east = match z {
            -453..=-444 => -621,
            -443 => -620,
            -442 => -619,
            -441..=-440 => -618,
            _ => -617,
        };
        for x in -643..=east {
            if w.get(x, 69, z) != "smooth_stone" {
                continue;
            }
            let finish = if z == -453 && (-630..=-628).contains(&x) {
                "polished_andesite"
            } else if x == -643 || x == east || z == -453 {
                "polished_tuff"
            } else if matches!(x, -632 | -626) || matches!(z, -448 | -434 | -423) {
                "polished_andesite"
            } else if (-631..=-627).contains(&x) {
                "polished_diorite"
            } else if x == -638 || x == -622 || z == -441 {
                "stone"
            } else {
                continue;
            };
            w.set(x, 69, z, finish);
        }
    }
    // Carry the mullions out into the court to frame the library stair.
    // Recess lighting under the canopy so the address reads at night.
    for x in -634..=-624 {
        for z in -453..=-450 {
            w.set(
                x,
                73,
                z,
                if z == -450 {
                    "gray_concrete"
                } else if z == -451 && x % 3 == 0 {
                    LIGHT
                } else {
                    "smooth_quartz_slab[type=top]"
                },
            );
        }
    }
    for x in [-633, -625] {
        for y in 70..=72 {
            w.set(x, y, -451, "smooth_quartz");
        }
        w.set(x, 72, -450, "red_concrete");
        w.inscription(
            [x as f64 + 0.5, 72.14, -448.97],
            [0., 0.],
            [3., 3.],
            "W",
            "#FFF9EB",
            false,
        );
    }
    w.inscription(
        [-628.5, 73.15, -448.97],
        [0., 0.],
        [3.42, 2.95],
        "COLLEGE LIBRARY",
        "#FFF8E5",
        false,
    );
    for x in -642..=-635 {
        w.set(x, 73, -454, "gray_concrete");
    }
    w.inscription(
        [-638., 73.19, -452.97],
        [0., 0.],
        [2.55, 2.55],
        "Helen C. White Hall",
        "#FFF8E5",
        false,
    );
    for z in [-445, -438] {
        for dz in -2..=2 {
            w.set(
                -642,
                70,
                z + dz,
                if dz.abs() == 2 {
                    "polished_andesite"
                } else {
                    "spruce_slab"
                },
            );
            if dz.abs() == 2 {
                w.set(-642, 71, z + dz, "potted_fern");
            }
        }
    }
}
