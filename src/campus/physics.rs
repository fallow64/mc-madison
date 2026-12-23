//! Chamberlin Hall, University Avenue. The orange and blue rooms, wood
//! benches and exhibits follow UW's walkthrough and exhibit catalogue:
//! https://www.physics.wisc.edu/ingersollmuseum/ . Layout compressed to
//! the clear bays between the existing second-floor columns.
use crate::World;

const FRAME: &str = "stripped_dark_oak_wood";
const BENCH: &str = "stripped_oak_wood";
const LIGHT: &str = "ochre_froglight";
const KEY: &str = "stone_button[face=wall,facing=south,powered=false]";

pub fn detail(w: &mut World) {
    // Reuse one pair of street windows, leaving the transom in place.
    for x in -976..=-975 {
        for y in 73..=74 {
            w.set(x, y, -126, "air");
        }
        w.set(x, 75, -126, "brown_stained_glass");
        w.set(x, 72, -126, "polished_andesite");
        w.set(x, 76, -128, LIGHT);
        for z in -129..=-127 {
            for y in 73..=75 {
                w.set(x, y, z, "air");
            }
        }
        for i in 0..4 {
            let z = -130 - i;
            for y in 73..=76 {
                let b = match y - 73 - i {
                    0 => "polished_andesite_stairs[facing=north]",
                    1.. => "air",
                    _ => "polished_andesite",
                };
                w.set(x, y, z, b);
            }
            w.set(x, 80, z, if i == 2 { LIGHT } else { "smooth_quartz" });
        }
    }
    // Remove the other half of the desk in the new vestibule.
    for y in 73..=74 {
        w.set(-977, y, -128, "air");
    }
    for x in [-977, -974] {
        for z in -133..=-130 {
            w.set(x, 76, z, FRAME);
            w.set(x, 77, z, "light_gray_stained_glass");
            for y in 73..76 {
                w.set(x, y, z, if y == 74 && z == -131 { LIGHT } else { BENCH });
            }
        }
    }
    for x in -976..=-975 {
        w.set(x, 77, -129, FRAME);
    }

    vestibule(w);
    landing(w);

    for x in -1001..=-979 {
        for z in -143..=-132 {
            let blue = x <= -992;
            let door = x == -979 && (-139..=-136).contains(&z);
            let edge = x == -1001 || x == -979 || z == -143 || z == -132;
            let trim = matches!(x, -1000 | -980) || matches!(z, -142 | -133);
            w.set(
                x,
                76,
                z,
                if trim {
                    "polished_andesite"
                } else {
                    "smooth_sandstone"
                },
            );
            if matches!(z, -140 | -135) && (x + 1000) % 4 == 0 {
                w.set(x, 80, z, "sea_lantern");
            }
            if !edge {
                continue;
            }
            for y in 77..=79 {
                let b = if door && y < 79 {
                    "air"
                } else if door || x == -979 && matches!(z, -140 | -135) {
                    FRAME
                } else if z == -132 && y > 77 && !blue && x % 4 != 0 {
                    "white_stained_glass"
                } else if blue && y == 77 {
                    "light_blue_concrete"
                } else if blue {
                    "blue_concrete"
                } else if y == 77 {
                    BENCH
                } else {
                    "orange_concrete"
                };
                w.set(x, y, z, b);
            }
        }
    }
    for z in [-140, -135] {
        w.set(-979, 78, z, LIGHT);
    }
    // The two columns double as display uprights.
    for x in [-993, -984] {
        w.set(x, 77, -135, FRAME);
        w.set(
            x,
            78,
            -135,
            if x == -993 {
                "blue_concrete"
            } else {
                "orange_concrete"
            },
        );
        w.set(x, 79, -135, LIGHT);
    }
    sound(w);
    circuits(w);
    mechanics(w);
}

// A shallow bronze canopy fits between the two projecting stone piers.
fn vestibule(w: &mut World) {
    for x in -977..=-974 {
        for z in -125..=-124 {
            w.set(x, 76, z, "waxed_weathered_cut_copper_slab");
        }
        if matches!(x, -977 | -974) {
            for y in 73..=75 {
                w.set(x, y, -126, if y == 75 { LIGHT } else { FRAME });
            }
        }
    }
    w.sign(
        -977,
        74,
        -125,
        "south",
        ["Chamberlin", "Hall", "1150", "University Ave"],
        "dark_oak",
        "white",
    );
    w.sign(
        -974,
        74,
        -125,
        "south",
        ["Ingersoll", "Physics", "Museum", "Upstairs"],
        "dark_oak",
        "white",
    );

    // The original east entrance also serves the museum. Follow the stone
    // border to the stairs, with the offices still open on either side.
    for x in -978..=-957 {
        for z in -129..=-128 {
            w.set(x, 72, z, "smooth_sandstone");
        }
        w.set(x, 72, -130, "polished_andesite");
        if x % 4 == 0 {
            w.set(x, 76, -128, LIGHT);
        }
    }
    for x in -977..=-974 {
        w.set(x, 72, -127, "polished_andesite");
    }
    for x in -973..=-957 {
        if matches!(x, -969..=-968 | -961..=-960) {
            continue;
        }
        for y in 73..=75 {
            let block = match (x % 4, y) {
                (0, _) => FRAME,
                (_, 73) => BENCH,
                _ => "white_stained_glass",
            };
            w.set(x, y, -130, block);
        }
    }
    w.sign(
        -964,
        74,
        -129,
        "south",
        ["Ingersoll", "Physics", "Museum", "<-- Stairs"],
        "birch",
        "black",
    );
}

// Keep a through corridor between the column rows. The two colors from
// the exhibit rooms meet at the turn from the stairs.
fn landing(w: &mut World) {
    for x in -978..=-966 {
        for z in -141..=-135 {
            let block = match z {
                -140 | -135 => "polished_andesite",
                _ => "smooth_sandstone",
            };
            w.set(x, 76, z, block);
        }
        if x % 4 == 0 {
            w.set(x, 80, -138, LIGHT);
        }
        if matches!(x, -971 | -970) {
            continue;
        }
        w.set(x, 77, -141, BENCH);
        w.set(
            x,
            78,
            -141,
            if x % 3 == 0 {
                FRAME
            } else {
                "white_stained_glass"
            },
        );
        w.set(x, 79, -141, FRAME);
    }
    for x in -978..=-974 {
        let color = if x <= -976 {
            "orange_concrete"
        } else {
            "blue_concrete"
        };
        w.set(x, 78, -141, color);
        w.set(x, 79, -141, if x == -976 { LIGHT } else { color });
    }
    w.sign(
        -976,
        78,
        -140,
        "south",
        ["L.R. Ingersoll", "Physics", "Museum", "<--"],
        "dark_oak",
        "white",
    );
    // Reading bench in the bay east of the stair column.
    for x in -974..=-966 {
        for y in 77..=79 {
            w.set(
                x,
                y,
                -135,
                if matches!(x, -974 | -966) {
                    FRAME
                } else if y == 77 {
                    BENCH
                } else {
                    "white_stained_glass"
                },
            );
        }
    }
    for x in -973..=-969 {
        let seat = match x {
            -973 | -969 => "bookshelf",
            _ => "oak_stairs[facing=south]",
        };
        w.set(x, 77, -136, seat);
    }
    w.set(-969, 78, -136, "potted_fern");
    w.sign(
        -978,
        78,
        -135,
        "east",
        ["Ingersoll", "Physics", "Museum", ""],
        "dark_oak",
        "white",
    );
}

fn sound(w: &mut World) {
    // Each key strongly powers just its own block. The same pulse
    // lights the lamp above and strikes the bell behind it. Leave air
    // over each note block. C D E G C spans exactly one octave.
    for x in -991..=-981 {
        w.set(x, 77, -141, BENCH);
        w.set(x, 77, -142, FRAME);
    }
    for (i, (note, color)) in [
        (6, "red_concrete"),
        (8, "orange_concrete"),
        (10, "yellow_concrete"),
        (13, "lime_concrete"),
        (18, "light_blue_concrete"),
    ]
    .into_iter()
    .enumerate()
    {
        let x = -990 + 2 * i as i32;
        w.set(x, 77, -142, "gold_block");
        w.set(
            x,
            78,
            -142,
            &format!("note_block[instrument=bell,note={note},powered=false]"),
        );
        w.set(x, 78, -141, color);
        w.set(x, 79, -141, "redstone_lamp[lit=false]");
        w.set(x, 78, -140, KEY);
    }
}

fn circuits(w: &mut World) {
    // Circuit puzzle. A press toggles the bulbs on either side.
    // From dark, the two outside keys together give four lights.
    for x in -999..=-993 {
        w.set(x, 77, -143, BENCH);
        if x % 2 == 0 {
            w.set(x, 78, -143, "smooth_quartz");
            w.set(x, 78, -142, KEY);
        } else {
            w.set(x, 78, -143, "waxed_copper_bulb[lit=false,powered=false]");
        }
    }
    // Three independently switched backlit filters. Vanilla lighting
    // is white, so the RGB channels remain distinct.
    for (x, glass) in [
        (-999, "red_stained_glass"),
        (-997, "lime_stained_glass"),
        (-995, "blue_stained_glass"),
    ] {
        w.set(x, 77, -133, FRAME);
        w.set(x, 77, -134, "lever[face=wall,facing=north,powered=false]");
        w.set(x, 78, -133, "redstone_lamp[lit=false]");
        w.set(x, 78, -134, glass);
    }
    // Transverse wave on the blue end wall.
    for (i, dy) in [0, 1, 1, 0, -1, -1, 0, 1, 1, 0].into_iter().enumerate() {
        w.set(-1001, 78 + dy, -142 + i as i32, "pearlescent_froglight");
    }
}

fn mechanics(w: &mut World) {
    // Newton's cradle in a blue portal frame.
    for x in -991..=-985 {
        w.set(x, 80, -137, "blue_concrete");
        if matches!(x, -991 | -985) {
            for y in 77..=79 {
                w.set(x, y, -137, "blue_concrete");
            }
        } else {
            w.set(x, 79, -137, "iron_chain[axis=y]");
            w.set(x, 78, -137, "iron_block");
        }
    }
    // Gravity pit. An octagonal lip slopes down toward a dark throat.
    for dx in -2i32..=2 {
        for dz in -2i32..=2 {
            let (x, z) = (-997 + dx, -138 + dz);
            match dx * dx + dz * dz {
                0 => w.set(x, 76, z, "black_concrete"),
                1 | 2 => w.set(x, 76, z, "polished_blackstone"),
                4 | 5 => {
                    let face = if dx == 2 {
                        "east"
                    } else if dx == -2 {
                        "west"
                    } else if dz == 2 {
                        "south"
                    } else {
                        "north"
                    };
                    w.set(
                        x,
                        77,
                        z,
                        &format!("polished_deepslate_stairs[facing={face}]"),
                    );
                }
                _ => {}
            }
        }
    }
    // Coupled pendulums on a common rail by the glazed partition.
    for x in -990..=-986 {
        w.set(x, 80, -133, "stripped_oak_log[axis=x]");
        if x == -989 || x == -987 {
            w.set(x, 79, -133, "iron_chain[axis=y]");
            w.set(x, 78, -133, "gold_block");
        }
    }
}
