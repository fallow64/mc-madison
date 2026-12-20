// Outdoor art. Anchors are in data/ways.jsonl. The small figures use stair
// profiles and fence posts to keep their silhouettes close to human scale.
use crate::World;
const GRAY: &str = "polished_andesite";
const GRANITE: &str = "polished_granite";
const BASE: &str = "smooth_stone";
const TRIM: &str = "smooth_stone_slab";
const BRONZE: &str = "waxed_weathered_cut_copper";
const DARK: &str = "polished_blackstone";
const STEEL: &str = "iron_block";
const SHAFT: &str = "nether_brick_fence";

fn plaque(w: &mut World, x: i32, y: i32, z: i32, face: &str, lines: [&str; 4]) {
    let (dx, dz) = match face {
        "north" => (0, -1),
        "east" => (1, 0),
        "west" => (-1, 0),
        _ => (0, 1),
    };
    w.sign(x + dx, y, z + dz, face, lines, "dark_oak", "white");
}

// Replace vegetation, street furniture or a generic mapped footprint inside
// the monument itself. Level its paving against the local terrain.
fn pad(w: &mut World, x: i32, y: i32, z: i32, h: i32, block: &str) {
    for j in w.ground(x, z).min(y)..=y {
        w.set(x, j, z, block)
    }
    for j in y + 1..=y + h {
        w.set(x, j, z, "air")
    }
}
fn capitol(w: &mut World) {
    for (x, z, face, title) in [
        (617, -203, "west", "Forward"),
        (891, -191, "east", "Heg"),
        (747, -59, "south", "Phillips"),
    ] {
        let y = w.ground(x, z);
        for a in -3i32..=3 {
            for b in -3i32..=3 {
                let d = a * a + b * b;
                if d > 10 {
                    continue;
                }
                pad(w, x + a, y, z + b, 6, if d > 6 { GRAY } else { BASE });
                if d <= 2 && !(title == "Phillips" && a == 0 && b == 1) {
                    w.set(
                        x + a,
                        y + 1,
                        z + b,
                        if title == "Phillips" {
                            "polished_blackstone_slab"
                        } else {
                            "polished_andesite_slab"
                        },
                    );
                }
            }
        }
        if title == "Phillips" {
            // Bronze seated on a square dark stone plinth, feet toward the walk.
            w.set(x, y + 1, z, DARK);
            w.set(x, y + 2, z, DARK);
            w.set(x, y + 3, z, "polished_blackstone_stairs[facing=north]");
            w.set(x, y + 2, z + 1, "polished_blackstone_stairs[facing=north]");
            w.set(x, y + 4, z, "polished_blackstone_wall");
            plaque(
                w,
                x,
                y + 1,
                z,
                face,
                ["Vel R. Phillips", "1924 – 2018", "", ""],
            );
            plaque(
                w,
                x,
                y + 2,
                z,
                "north",
                [
                    "What have you",
                    "done, today,",
                    "that's good?",
                    "Vel R. Phillips",
                ],
            );
        } else {
            for h in 1..=2 {
                w.set(
                    x,
                    y + h,
                    z,
                    if h == 1 {
                        GRAY
                    } else {
                        "chiseled_stone_bricks"
                    },
                );
            }
            if title == "Forward" {
                w.set(x, y + 3, z, BRONZE);
                w.set(
                    x,
                    y + 4,
                    z,
                    "waxed_weathered_cut_copper_stairs[facing=west]",
                );
                w.set(x, y + 5, z, "prismarine_wall");
                w.set(x - 1, y + 4, z, "prismarine_wall");
                w.set(x - 1, y + 5, z, "waxed_weathered_cut_copper_slab");
                plaque(w, x, y + 2, z, face, ["FORWARD", "", "", ""]);
            } else {
                w.set(x, y + 3, z, "polished_blackstone_wall");
                w.set(x, y + 4, z, DARK);
                w.set(x, y + 5, z, "polished_blackstone_wall");
                w.set(x, y + 4, z + 1, "polished_blackstone_slab");
                w.set(x, y + 3, z + 1, "iron_bars");
                plaque(
                    w,
                    x,
                    y + 2,
                    z,
                    face,
                    ["Hans Christian", "Heg", "Colonel", "15th Wis. Vols"],
                );
            }
        }
    }
    // The four circular plantings mark the entrances to Capitol Square.
    for (x, z, color) in [
        (605, -204, "red_tulip"),
        (747, -51, "allium"),
        (901, -191, "orange_tulip"),
        (760, -345, "poppy"),
    ] {
        let y = w.ground(x, z);
        for a in -3i32..=3 {
            for b in -3i32..=3 {
                let d = a * a + b * b;
                if d > 12 {
                    continue;
                }
                let (xx, zz) = (x + a, z + b);
                pad(w, xx, y, zz, 2, if d > 7 { GRAY } else { "moss_block" });
                w.set(
                    xx,
                    y + 1,
                    zz,
                    match d {
                        0 => "flowering_azalea_leaves[persistent=true]",
                        1 => "azalea_leaves[persistent=true]",
                        2 => "oxeye_daisy",
                        4..=7 => color,
                        _ => TRIM,
                    },
                );
            }
        }
    }
    // Circular memorial around the north flower bed, open to the south.
    let y = w.ground(760, -345);
    for a in -6i32..=6 {
        for b in -6i32..=6 {
            let d = a * a + b * b;
            if !(13..=38).contains(&d) {
                continue;
            }
            let (x, z) = (760 + a, -345 + b);
            pad(w, x, y, z, 3, if d > 29 { DARK } else { GRAY });
            if (18..=29).contains(&d) && (b < 0 || a.abs() > 2) {
                w.set(x, y + 1, z, DARK);
                w.set(
                    x,
                    y + 2,
                    z,
                    if b < -2 {
                        DARK
                    } else {
                        "polished_blackstone_slab"
                    },
                );
            }
        }
    }
    plaque(
        w,
        760,
        y + 2,
        -350,
        "north",
        ["Wisconsin", "Law", "Enforcement", "Memorial"],
    );
    for (x, z, dx, dz) in [
        (846, -298, -1, 1),
        (862, -280, -1, 1),
        (643, -115, 1, 0),
        (661, -96, 0, -1),
    ] {
        let y = w.ground(x, z);
        // Paired little curved fountain walls at opposite corners of the square.
        for a in -4i32..=4 {
            for b in -4i32..=4 {
                let d = a * a + b * b;
                if d > 18 || a * dx + b * dz < 0 {
                    continue;
                }
                pad(
                    w,
                    x + a,
                    y,
                    z + b,
                    3,
                    if d <= 8 { "prismarine_bricks" } else { BASE },
                );
                w.set(
                    x + a,
                    y + 1,
                    z + b,
                    if d >= 10 {
                        GRAY
                    } else if d == 0 {
                        "sea_lantern"
                    } else if a * dx + b * dz <= 1 {
                        TRIM
                    } else {
                        "water"
                    },
                );
                if (10..=16).contains(&d) {
                    w.set(x + a, y + 2, z + b, TRIM);
                }
            }
        }
        w.set(x, y + 2, z, "chiseled_stone_bricks");
        w.set(x, y + 3, z, TRIM);
    }
}

fn camp_randall(w: &mut World) {
    // The arch and its inscriptions are built together in sports::memorial.
    for (x, z) in [(-1314, 201), (-1365, 168)] {
        let h = w.ground(x, z);
        for a in -1..=1 {
            for b in -1..=1 {
                pad(w, x + a, h, z + b, 3, GRAY);
            }
            w.set(x + a, h + 2, z, "waxed_weathered_cut_copper_slab");
        }
        w.set(x, h + 1, z, "stripped_dark_oak_log[axis=z]");
        for b in [-1, 1] {
            w.set(x, h + 1, z + b, "dark_oak_trapdoor[open=true,facing=south]");
        }
        w.set(x + 1, h + 2, z, BRONZE);
    }
    let y = w.ground(-1318, 204);
    for dx in -1..=1 {
        for dz in -1..=1 {
            pad(w, -1318 + dx, y, 204 + dz, 6, GRAY);
            w.set(-1318 + dx, y + 1, 204 + dz, TRIM);
        }
    }
    for h in 1..=5 {
        w.set(
            -1318,
            y + h,
            204,
            match h {
                1 => GRAY,
                5 => "andesite_wall",
                _ => BASE,
            },
        )
    }
}

fn roads_diverge(w: &mut World) {
    // https://glassiesontheroad.com/wp-content/uploads/2025/08/Roads-Diverge.jpg
    // Stack the word games in reading order. Turn successive blades across
    // the pole and leave the middle of the paved landing open.
    const BLUE: &str = "blue_concrete";
    const GREEN: &str = "green_concrete";
    for (x, z, h, axis, blades) in [
        (
            738,
            -411,
            5,
            0,
            &[("Rock", GREEN), ("Paper", GREEN), ("Scissors", GREEN)][..],
        ),
        (
            739,
            -413,
            5,
            1,
            &[
                ("Should I Stay", BLUE),
                ("Or Should I Go", BLUE),
                ("Form", BLUE),
                ("Function", BLUE),
            ],
        ),
        (
            741,
            -414,
            6,
            0,
            &[
                ("Non", BLUE),
                ("Sense", BLUE),
                ("Yellow", GREEN),
                ("Wood", GREEN),
            ],
        ),
        (
            743,
            -412,
            5,
            1,
            &[("Duck", BLUE), ("Duck", BLUE), ("Goose", BLUE)],
        ),
        (
            742,
            -410,
            5,
            1,
            &[
                ("Change", BLUE),
                ("Where The", GREEN),
                ("Sidewalk Ends", GREEN),
            ],
        ),
        (
            740,
            -409,
            6,
            0,
            &[("Silence", BLUE), ("The Grass", GREEN), ("Land", GREEN)],
        ),
    ] {
        let y = w.ground(x, z);
        pad(w, x, y, z, h + 1, BASE);
        for j in 1..=h {
            w.set(
                x,
                y + j,
                z,
                if j == 1 {
                    "polished_blackstone_wall"
                } else {
                    SHAFT
                },
            );
        }
        for (i, &(word, color)) in blades.iter().enumerate() {
            let level = y + h - i as i32;
            w.set(x, level, z, color);
            let faces = if (i + axis) % 2 == 0 {
                [(0, -1, "north"), (0, 1, "south")]
            } else {
                [(-1, 0, "west"), (1, 0, "east")]
            };
            for (dx, dz, face) in faces {
                w.sign(
                    x + dx,
                    level,
                    z + dz,
                    face,
                    ["", word, "", ""],
                    "warped",
                    "white",
                );
            }
        }
    }
}

fn campus(w: &mut World) {
    // Both/And. The stone and the perforated, folded steel screens share a
    // low curved seat. Light the seams between the sheets from below.
    let y = w.ground(-446, -252);
    for a in -4i32..=4 {
        for b in -3i32..=3 {
            if a * a + 2 * b * b > 17 {
                continue;
            }
            let (x, z) = (-446 + a, -252 + b);
            pad(w, x, y, z, 8, if (x + z) % 3 == 0 { GRAY } else { BASE });
            if (10..=17).contains(&(a * a + 2 * b * b)) && b <= 0 {
                w.set(x, y + 1, z, "polished_granite_slab");
            }
        }
    }
    for (dx, dz, h) in [
        (0, 0, 7),
        (1, 0, 7),
        (1, -1, 6),
        (2, -1, 6),
        (2, -2, 5),
        (3, -2, 5),
    ] {
        let (x, z) = (-446 + dx, -252 + dz);
        for j in 1..=h {
            w.set(
                x,
                y + j,
                z,
                if j == 1 {
                    "ochre_froglight"
                } else if j == h - 1 && dx % 2 == 0 {
                    "orange_stained_glass"
                } else if j == 2 || j == 3 {
                    "waxed_exposed_copper_grate"
                } else {
                    STEEL
                },
            );
        }
    }
    for (dx, h) in [(-3, 2), (-2, 4), (-1, 3)] {
        for j in 1..=h {
            w.set(
                -446 + dx,
                y + j,
                -252,
                if j == h { "andesite_wall" } else { "andesite" },
            );
        }
    }
    // Hoard bust and low relief panels at Henry Mall.
    let y = w.ground(-1374, -290);
    for dx in -4i32..=4 {
        let x = -1374 + dx;
        pad(w, x, y, -290, 6, BASE);
        w.set(
            x,
            y + 1,
            -290,
            if dx.abs() == 4 {
                GRAY
            } else {
                "chiseled_stone_bricks"
            },
        );
        w.set(x, y + 2, -290, if dx.abs() == 4 { BASE } else { TRIM });
    }
    w.set(-1374, y + 2, -290, "smooth_quartz");
    w.set(-1374, y + 3, -290, BRONZE);
    w.set(-1374, y + 4, -290, "prismarine_wall");
    plaque(
        w,
        -1374,
        y + 2,
        -290,
        "south",
        ["William", "Dempster Hoard", "", ""],
    );
    // Basis at Ogg Hall. Three curved segments wrap a sunken-looking court.
    let y = w.ground(-496, 211);
    for a in -5i32..=5 {
        for b in -5i32..=5 {
            let d = a * a + b * b;
            if d > 24 {
                continue;
            }
            let (x, z) = (-496 + a, 211 + b);
            pad(w, x, y, z, 5, if d < 9 { BASE } else { GRAY });
            let angle = (a as f64)
                .atan2(b as f64)
                .rem_euclid(std::f64::consts::TAU / 3.);
            if angle < 0.45 {
                continue;
            }
            if (8..=12).contains(&d) {
                w.set(x, y + 1, z, "polished_granite_slab");
            }
            if d >= 15 {
                let pier = !(0.8..=1.8).contains(&angle);
                for j in 1..=3 {
                    if j == 3 || pier {
                        w.set(
                            x,
                            y + j,
                            z,
                            if j == 1 { GRANITE } else { "white_terracotta" },
                        );
                    }
                }
            }
        }
    }
}

fn south_side(w: &mut World) {
    // Spirit of Greenbush. The July 2026 City Cast photo shows the open
    // loop of marble above dark etched panels and checkerboard paving.
    // https://madison.citycast.fm/newsletters/city-cast-madison/2026-07-08
    let (x, z) = (-475, 533);
    let y = w.ground(x, z);
    for dx in -3i32..=3 {
        for dz in -3i32..=3 {
            let r = dx.abs().max(dz.abs());
            let tile = if r < 3 {
                "gravel"
            } else if (dx + dz) % 2 == 0 {
                GRANITE
            } else {
                "smooth_sandstone"
            };
            pad(w, x + dx, y, z + dz, 6, tile);
            if r == 3 {
                continue;
            }
            w.set(
                x + dx,
                y + 1,
                z + dz,
                if r == 2 {
                    "polished_blackstone_slab"
                } else {
                    DARK
                },
            );
            if r < 2 {
                w.set(
                    x + dx,
                    y + 2,
                    z + dz,
                    if (dx + dz) % 2 == 0 {
                        "chiseled_polished_blackstone"
                    } else {
                        DARK
                    },
                );
            }
        }
    }
    // Opposed, outward-facing heads and arms meeting over a gap.
    // https://isthmus.com/arts/saving-the-spirit-of-greenbush-statue/
    for side in [-1, 1] {
        w.set(
            x + side,
            y + 3,
            z,
            if side < 0 {
                "smooth_quartz_stairs[facing=east]"
            } else {
                "smooth_quartz_stairs[facing=west]"
            },
        );
        w.set(x + side, y + 4, z, "calcite");
        w.set(
            x + side,
            y + 5,
            z,
            if side < 0 {
                "smooth_quartz_stairs[facing=west,half=top]"
            } else {
                "smooth_quartz_stairs[facing=east,half=top]"
            },
        );
    }
    w.set(x, y + 3, z, "smooth_quartz_slab");
    w.set(x, y + 5, z, "smooth_quartz_slab[type=top]");
    // South panel, https://www.hmdb.org/m.asp?m=42112
    plaque(
        w,
        x,
        y + 2,
        z + 1,
        "south",
        [
            "Spirit of",
            "Greenbush",
            "Mos na harroni.",
            "Do not forget us.",
        ],
    );
    // Updraft. Twin steel fronds straddle the diagonal cycleway at the garden.
    let y = w.ground(-257, 889);
    for side in [-1, 1] {
        let (x, z) = if side < 0 { (-257, 889) } else { (-251, 895) };
        pad(w, x, y, z, 7, GRAY);
        for j in 1..=6 {
            let inset = if j > 4 { 1 } else { 0 };
            let (a, b) = (x - side * inset, z - side * inset);
            w.set(
                a,
                y + j,
                b,
                if j == 6 {
                    "iron_bars"
                } else {
                    "polished_blackstone_wall"
                },
            );
            if j >= 3 {
                w.set(
                    a - side,
                    y + j,
                    b,
                    if j % 2 == 0 {
                        "waxed_oxidized_cut_copper_slab"
                    } else {
                        "waxed_oxidized_copper_grate"
                    },
                );
                w.set(
                    a,
                    y + j,
                    b + side,
                    "waxed_weathered_cut_copper_slab[type=top]",
                );
            }
        }
    }
    for x in -261..=-259 {
        let y = w.ground(x, 889);
        w.set(x, y + 1, 889, "spruce_stairs[facing=north]");
    }
    // TimeKeeper on the lake path. Granite, weathering steel and blue arches.
    let y = w.ground(851, 362);
    for a in -4i32..=4 {
        let x = 851 + a;
        pad(w, x, y, 362, 4, BASE);
        match a {
            -4 | -3 => {
                w.set(x, y + 1, 362, "granite");
                w.set(x, y + 2, 362, "polished_granite_slab");
            }
            -2 | -1 => {
                w.set(x, y + 1, 362, "waxed_exposed_copper");
                w.set(x, y + 2, 362, "waxed_exposed_cut_copper_slab");
            }
            _ => {
                if a % 2 == 0 {
                    w.set(x, y + 1, 362, GRAY);
                    w.set(x, y + 2, 362, "blue_concrete");
                } else {
                    w.set(x, y + 2, 362, "blue_stained_glass");
                    w.set(x, y + 3, 362, "blue_concrete");
                }
            }
        }
    }
}

pub fn detail(w: &mut World) {
    capitol(w);
    camp_randall(w);
    roads_diverge(w);
    campus(w);
    south_side(w);
}
