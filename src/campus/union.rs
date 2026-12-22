//! Lake Mendota side of Memorial Union. Coordinates trace the OSM outlines
//! and seating polygons. The kiosks, stage and boats depict summer use.
use crate::World;
mod langdon;

fn column(w: &mut World, x: i32, z: i32, lo: i32, hi: i32, block: &str) {
    for y in lo..=hi {
        w.set(x, y, z, block)
    }
}

// Reclaim the sailing club roof as the upper Terrace. The generated
// multi-storey facade here would otherwise obscure the lake entirely.
fn hoofers(w: &mut World) {
    for x in -567..=-524 {
        let Some(front) = (-497..=-477).find(|&z| w.get(x, 75, z) != "air") else {
            continue;
        };
        for z in front..=-476 {
            if w.get(x, 75, z) == "air" {
                continue;
            }
            column(w, x, z, 66, 81, "air");
            w.set(x, 65, z, "smooth_stone");
            if x == -524 || z == -477 || w.get(x + 1, 64, z) == "air" && x > -542 {
                column(w, x, z, w.ground(x, z), 64, "cut_sandstone");
            }
            if z == front {
                let bay = (x + 566) % 5;
                column(w, x, z, w.ground(x, z), 64, "polished_andesite");
                if bay > 0 {
                    column(w, x, z, 62, 63, "light_gray_stained_glass");
                    w.set(x, 61, z, "stripped_spruce_log");
                }
                if x % 5 == 0 && w.ground(x, z) < 62 {
                    w.set(x, 62, z, "sea_lantern");
                    w.set(x, 62, z - 1, "spruce_trapdoor[open=true,facing=south]");
                }
                w.set(x, 65, z, "smooth_sandstone");
                w.set(x, 66, z, "iron_bars[east=true,west=true]");
                if x % 6 == 0 {
                    column(w, x, z, 66, 68, "dark_oak_fence");
                    w.set(x, 69, z, "dark_oak_fence[north=true]");
                    w.banner(
                        x,
                        69,
                        z - 1,
                        "north",
                        "red",
                        &[("diagonal_left", "white"), ("stripe_bottom", "red")],
                    );
                }
                if x == -553 || x == -550 {
                    w.sign(
                        x,
                        64,
                        z - 1,
                        "north",
                        if x == -553 {
                            ["", "WISCONSIN", "HOOFERS", ""]
                        } else {
                            ["", "SAILING", "CLUB", ""]
                        },
                        "dark_oak",
                        "white",
                    )
                }
            }
        }
    }
    // Broad steps down to the plaza, east of the theatre.
    for z in -475..=-469 {
        for x in -539..=-529 {
            let h = (65 - (x + 535).max(0) / 2).max(w.ground(x, z));
            column(w, x, z, w.ground(x, z), h, "smooth_stone");
            if x >= -535 && x % 2 != 0 && h > w.ground(x + 1, z) {
                w.set(x, h, z, "polished_andesite_stairs[facing=west]");
            }
        }
    }
}

// Two serving windows beneath striped valances and a low copper hip roof.
fn kiosk(w: &mut World, x: i32, z: i32, y: i32, brats: bool) {
    let (rx, rz) = if brats { (3, 4) } else { (4, 2) };
    for i in -5i32..=5 {
        for j in -5i32..=5 {
            let (a, b) = (x + i, z + j);
            if brats || j.abs() <= 3 {
                column(w, a, b, w.ground(a, b) + 1, 77, "air")
            }
            let edge = (rx - i.abs()).min(rz - j.abs());
            if edge >= 0 {
                column(w, a, b, w.ground(a, b).min(y), y, "stone_bricks");
                if edge == 0 {
                    w.set(a, y + 1, b, "bricks");
                    if i.abs() >= rx - 1 && j.abs() >= rz - 1 || j == -rz {
                        column(w, a, b, y + 2, y + 3, "stripped_dark_oak_log");
                    }
                    w.set(a, y + 4, b, "dark_oak_planks");
                } else {
                    w.set(
                        a,
                        y + 4,
                        b,
                        if i == 0 && j == 0 {
                            "sea_lantern"
                        } else {
                            "spruce_planks"
                        },
                    );
                }
            }
            if edge >= -1 {
                w.set(
                    a,
                    y + 5,
                    b,
                    if edge < 0 {
                        "waxed_weathered_cut_copper_slab"
                    } else {
                        "waxed_weathered_cut_copper"
                    },
                );
                if edge >= 1 {
                    w.set(a, y + 6, b, "waxed_weathered_cut_copper_slab");
                }
            }
            if (j == rz + 1 && i.abs() < rx) || (i.abs() == rx + 1 && j.abs() < rz) {
                w.set(a, y + 1, b, "smooth_quartz_slab[type=top]");
                w.set(
                    a,
                    y + 4,
                    b,
                    if (i + j) % 2 == 0 {
                        "white_wool"
                    } else if brats {
                        "red_wool"
                    } else {
                        "orange_wool"
                    },
                );
            }
        }
    }
    for i in [-1, 1] {
        w.set(x + i, y + 1, z - rz + 1, "smoker[facing=south]");
    }
    w.set(x, y + 1, z - rz + 1, "barrel[facing=south]");
    w.set(x, y + 2, z + rz, "cake");
    w.sign(
        x,
        y + 4,
        z + rz + 2,
        "south",
        if brats {
            ["", "BRAT STAND", "Ice Cream", ""]
        } else {
            ["", "BBQ STAND", "Smokehouse", ""]
        },
        "dark_oak",
        "white",
    );
}

fn stage(w: &mut World) {
    for i in -5i32..=5 {
        let x = -501 + i;
        for z in -483..=-475 {
            column(w, x, z, 62, 69, "air");
            column(w, x, z, w.ground(x, z).min(60), 62, "polished_andesite");
            if i.abs() < 5 && z > -483 {
                w.set(x, 62, z, "dark_oak_planks");
            }
            if i.abs() == 4 && (z == -482 || z == -476) {
                column(w, x, z, 63, 66, "polished_blackstone_wall");
            }
            // Green standing-seam stage canopy, with the truss exposed
            // from either shore. Keep the centre open behind the players.
            let eave = i.abs() >= 4;
            if matches!(z, -482 | -476) {
                w.set(x, 67, z, "polished_blackstone");
                if i.abs() <= 2 {
                    w.set(x, 68, z, "iron_bars[east=true,west=true]");
                }
            }
            let h = if eave {
                67
            } else if i.abs() >= 2 {
                68
            } else {
                69
            };
            if matches!(i.abs(), 1 | 3) && !matches!(z, -482 | -476) {
                w.set(x, h - 1, z, "polished_deepslate_slab[type=top]");
            }
            w.set(
                x,
                h,
                z,
                if i.abs() == 5 || i.abs() == 3 || i.abs() == 1 {
                    "waxed_weathered_cut_copper_slab"
                } else {
                    "waxed_weathered_cut_copper"
                },
            );
        }
        if i.abs() < 4 && i % 2 == 0 {
            w.set(x, 66, -476, "lantern[hanging=true]");
        }
    }
    for x in [-505, -497] {
        column(w, x, -477, 63, 64, "black_concrete");
        column(w, x, -476, 63, 64, "chiseled_polished_blackstone");
    }
    w.sign(
        -501,
        69,
        -474,
        "south",
        ["UW Credit Union", "TERRACE", "STAGE", ""],
        "dark_oak",
        "white",
    );
    w.set(-501, 63, -480, "note_block");
    w.set(-502, 63, -480, "note_block");
    w.set(-500, 63, -480, "dark_oak_fence");
    w.set(-500, 64, -480, "light_weighted_pressure_plate");
    for x in [-503, -499] {
        w.set(x, 63, -477, "iron_bars");
        w.set(x, 64, -477, "lightning_rod[facing=up]");
    }
    for x in -503..=-499 {
        // The approach is already level with the deck at y=62.
        w.set(x, 62, -474, "polished_andesite");
    }
}

// Replace a hollow ring of generated walls with an open loggia. Carry
// the limestone and tiled cornice across the lake-facing arched windows.
fn arcade(w: &mut World) {
    for x in -502..=-461 {
        for z in -447..=-438 {
            column(w, x, z, 64, 69, "air");
            w.set(x, 63, z, "smooth_stone");
            if (-501..=-462).contains(&x) && z >= -445 {
                w.set(
                    x,
                    68,
                    z,
                    if z == -445 {
                        "cut_sandstone"
                    } else {
                        "smooth_sandstone"
                    },
                );
                if z == -445 {
                    let bay = (x + 501) % 5;
                    match bay {
                        0 => {
                            column(w, x, z, 64, 67, "bone_block");
                            w.set(x, 64, z, "chiseled_sandstone");
                        }
                        1 => w.set(x, 67, z, "smooth_sandstone_stairs[facing=west,half=top]"),
                        4 => w.set(x, 67, z, "smooth_sandstone_stairs[facing=east,half=top]"),
                        _ => {}
                    }
                    w.set(x, 68, z - 1, "smooth_sandstone_slab[type=top]");
                    if bay == 0 {
                        w.set(x, 67, z + 1, "lantern[hanging=true]");
                    }
                }
                if z == -441 && (x + 501) % 5 == 0 {
                    column(w, x, z, 64, 67, "bone_block");
                }
                if z == -443 && (x + 501) % 5 == 2 {
                    w.set(x, 68, z, "sea_lantern");
                }
                w.set(
                    x,
                    69,
                    z,
                    if z == -445 || z == -438 || x == -501 || x == -462 {
                        "brick_slab"
                    } else {
                        "bricks"
                    },
                );
            }
        }
    }
    // Return the narrow side walls to the old east wing at the back.
    for x in [-501, -463] {
        for z in -437..=-428 {
            for a in x - 1..=x + 1 {
                column(w, a, z, 64, 69, "air");
                w.set(a, 68, z, "cut_sandstone");
                if z % 4 == 0 && a == x {
                    column(w, a, z, 64, 67, "bone_block");
                }
            }
        }
    }
    // The Daily Scoop is in the east wing.
    w.sign(
        -466,
        66,
        -446,
        "north",
        ["", "DAILY SCOOP", "Ice Cream", ""],
        "dark_oak",
        "white",
    );
    for x in -492..=-470 {
        let z = if x <= -485 { -437 } else { -436 };
        let u = (x + 492) % 4;
        for base in [69, 74] {
            column(w, x, z, base, base + 4, "smooth_sandstone");
            if u == 1 || u == 2 {
                column(w, x, z, base + 1, base + 3, "gray_stained_glass");
                w.set(x, base, z - 1, "smooth_sandstone_slab[type=top]");
            }
        }
        w.set(
            x,
            79,
            z - 1,
            if u == 0 {
                "smooth_sandstone_stairs[half=top,facing=south]"
            } else {
                "smooth_sandstone_slab[type=top]"
            },
        );
    }
}

const CHAIRS: [&str; 3] = ["yellow_concrete", "orange_concrete", "lime_terracotta"];

fn table(w: &mut World, x: i32, z: i32, n: usize, upper: bool) {
    let g = if upper { 65 } else { w.ground(x, z) };
    if !(-1..=1).all(|i| {
        (-1..=1).all(|j| {
            let (a, b) = (x + i, z + j);
            (upper || w.ground(a, b) == g)
                && !matches!(
                    w.get(a, g, b),
                    "air" | "water" | "grass_block" | "moss_block"
                )
                && (1..=3).all(|dy| w.get(a, g + dy, b) == "air")
        })
    }) {
        return;
    }
    let color = CHAIRS[n % 3];
    let featured = upper || matches!(z, -473 | -453) && (-512..=-475).contains(&x);
    w.set(x, g + 1, z, "barrier");
    let mut m = w.model(x, g + 1, z, 0., 1.);
    m.put("gray_concrete", [0., 0.38, 0.], [0.12, 0.76, 0.12]);
    m.put("gray_concrete", [0., 0.04, 0.], [0.48, 0.08, 0.48]);
    m.put(color, [0., 0.79, 0.], [0.92, 0.08, 0.92]);
    for (k, (dx, dz)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
        if k == n % 7 && !(featured && dz != 0) {
            continue;
        }
        let mix = (n + [1, 0, 2, 1][k] + (n / 3) % 3) % 3;
        let paint = CHAIRS[mix];
        w.set(x + dx, g + 1, z + dz, "barrier");
        let mut chair = w.model(
            x + dx,
            g + 1,
            z + dz,
            k as f32 * std::f32::consts::FRAC_PI_2,
            1.,
        );
        chair.put(paint, [0., 0.46, 0.], [0.61, 0.08, 0.59]);
        for i in [-0.24, 0.24] {
            chair.put(paint, [i, 0.21, 0.21], [0.065, 0.42, 0.065]);
            chair.put(paint, [i, 0.39, -0.24], [0.065, 0.78, 0.065]);
        }
        // Two overlapping squares give the stamped back an octagonal edge.
        chair.put(paint, [0., 0.87, -0.25], [0.54, 0.54, 0.065]);
        chair.angled(
            paint,
            [0., 0.87, -0.25],
            [0.53, 0.53, 0.06],
            0.,
            std::f32::consts::FRAC_PI_4,
        );
        if featured {
            w.inscription(
                [
                    x as f64 + 0.5 + 1.29 * dx as f64,
                    g as f64 + 1.70,
                    z as f64 + 0.5 + 1.29 * dz as f64,
                ],
                [180. + 90. * k as f32, 0.],
                [1.55, 1.55],
                "☀",
                ["#75451B", "#FFE7AC", "#FFF4C6"][mix],
                false,
            );
        }
    }
}

// A horizontal chain runs through the middle of its voxel. Full post caps
// meet its ends, and bottom slabs catch the links and support the hooks.
fn lights(w: &mut World, x: i32, z: i32) {
    const LINE: i32 = 69;
    for i in 0..=32 {
        let a = x + i;
        match i % 16 {
            0 => {
                column(w, a, z, w.ground(a, z) + 1, LINE - 1, "dark_oak_fence");
                w.set(a, LINE, z, "dark_oak_log");
                w.set(a, LINE + 1, z, "lantern");
                let base = ["yellow", "orange", "cyan"][(i / 16) as usize];
                w.banner(
                    a,
                    LINE,
                    z - 1,
                    "north",
                    base,
                    &[
                        ("cross", "white"),
                        ("straight_cross", "white"),
                        ("circle", base),
                        ("border", base),
                    ],
                );
            }
            offset @ (4 | 8 | 12) => {
                w.set(a, LINE, z, "polished_blackstone_slab[type=bottom]");
                // Drop only the centre pendant to keep a low, scalloped rhythm.
                let drop = if offset == 8 {
                    w.set(a, LINE - 1, z, "iron_chain[axis=y]");
                    2
                } else {
                    1
                };
                w.set(a, LINE - drop, z, "lantern[hanging=true]");
            }
            _ => w.set(a, LINE, z, "iron_chain[axis=x]"),
        }
    }
}

// Projecting central bay overlooking the Rathskeller steps.
fn loggia(w: &mut World) {
    for x in -527..=-505 {
        let step = ((x + 516i32).abs() / 4).min(2);
        let z = -429 + step;
        let u = (x + 528) % 4;
        for b in 0..=4 {
            if w.get(x, 77, z + b) == "air" {
                column(w, x, z + b, 65, 79, "smooth_sandstone");
                w.set(x, 80, z + b, "brick_slab");
            }
        }
        column(w, x, z, 64, 79, "smooth_sandstone");
        for base in [64, 69, 74] {
            if u == 0 {
                column(w, x, z - 1, base + 1, base + 4, "bone_block");
                w.set(x, base, z - 1, "chiseled_sandstone");
            } else {
                column(w, x, z, base + 1, base + 3, "gray_stained_glass");
                w.set(x, base, z - 1, "smooth_sandstone_slab[type=top]");
                if u != 2 {
                    let f = if u == 1 { "west" } else { "east" };
                    w.set(
                        x,
                        base + 3,
                        z - 1,
                        &format!("smooth_sandstone_stairs[facing={f},half=top]"),
                    );
                }
            }
        }
        w.set(x, 79, z - 1, "cut_sandstone");
        w.set(x, 79, z - 2, "smooth_sandstone_slab[type=top]");
        if step == 0 {
            w.set(x, 69, z - 2, "smooth_sandstone");
            w.set(x, 70, z - 2, "sandstone_wall[east=low,west=low,up=false]");
        }
    }
    w.sign(
        -516,
        69,
        -432,
        "north",
        ["", "MEMORIAL", "UNION", ""],
        "dark_oak",
        "white",
    );
}

fn seating(w: &mut World) {
    for (i, (x, z)) in [
        (-562, -490),
        (-557, -489),
        (-551, -488),
        (-546, -487),
        (-540, -485),
        (-535, -484),
        (-531, -481),
        (-561, -486),
        (-556, -485),
        (-550, -485),
        (-545, -483),
        (-541, -481),
        (-536, -479),
    ]
    .into_iter()
    .enumerate()
    {
        table(w, x, z, i, true)
    }
    for row in 0i32..9 {
        for col in 0i32..16 {
            let x = -536 + 5 * col + row % 2;
            let z = -473 + row * 5;
            if (x < -517 && z < -463)
                || (x >= -502 && z >= -443)
                || (x > -473 && z < -468)
                || (x + 501i32).abs() < 2
                || (x + 516i32).abs() < 2
                || (x + 479i32).abs() < 2
            {
                continue;
            }
            table(w, x, z, (row * 13 + col * 5 + col * row) as usize, false);
        }
    }
    lights(w, -517, -461);
    lights(w, -517, -451);
    picnic_row(w);
}

// The shore seating strip follows the picnic-table nodes, north of the
// through path. Leave gaps for the stairs, dock and swim-pier approaches.
fn picnic_row(w: &mut World) {
    for (x, z) in [
        (-521, -493),
        (-516, -492),
        (-509, -490),
        (-504, -489),
        (-499, -488),
        (-494, -487),
        (-489, -486),
        (-484, -485),
        (-472, -483),
        (-466, -482),
        (-461, -483),
    ] {
        let y = w.ground(x, z);
        let clear = |a, b| {
            w.ground(a, b) == y
                && matches!(
                    w.get(a, y, b),
                    "smooth_stone" | "grass_block" | "stone" | "moss_block"
                )
                && w.get(a, y + 1, b) == "air"
                && w.get(a, y + 2, b) == "air"
        };
        if !(-1..=1).all(|i| clear(x + i, z) && clear(x + i, z - 1)) {
            continue;
        }
        for i in -1..=1 {
            let plank = match i {
                -1 => "spruce_stairs[half=top,facing=west]",
                1 => "spruce_stairs[half=top,facing=east]",
                _ => "spruce_slab[type=top]",
            };
            w.set(x + i, y + 1, z, plank);
            w.set(x + i, y + 1, z - 1, "oak_slab");
        }
    }
}

// Two long narrow gardens east of the stage, visible in the aerial and
// in OSM. Sink planting into the paving to keep the sightline to the lake.
fn borders(w: &mut World) {
    for (start, end, z) in [(-486, -474, -465), (-473, -467, -464), (-493, -488, -480)] {
        for x in start..=end {
            let y = w.ground(x, z);
            if !matches!(
                w.get(x, y, z),
                "smooth_stone" | "grass_block" | "moss_block"
            ) || w.get(x, y + 1, z) != "air"
                || w.get(x, y + 2, z) != "air"
            {
                continue;
            }
            if x == start || x == end {
                w.set(x, y, z, "polished_andesite");
                continue;
            }
            w.set(x, y, z, "grass_block");
            let plant = match (x - start) % 8 {
                0 | 1 => "fern",
                2 | 3 => "oxeye_daisy",
                4 => "azalea",
                5 | 6 => "poppy",
                _ => "short_grass",
            };
            w.set(x, y + 1, z, plant);
        }
    }
}

fn sailboat(w: &mut World, x: i32, z: i32, dir: i32, color: &str, under_sail: bool) {
    let y = w.ground(x, z);
    let stripe = match color {
        "red" => "red_concrete",
        "cyan" => "cyan_concrete",
        "yellow" => "yellow_concrete",
        "orange" => "orange_concrete",
        "lime" => "lime_concrete",
        "light_blue" => "light_blue_concrete",
        _ => "blue_concrete",
    };
    let mut m = w.model(
        x,
        y + 1,
        z,
        if dir == 1 { 0. } else { std::f32::consts::PI },
        3.,
    );
    let white = "white_concrete";
    let spar = "polished_andesite";
    m.put(white, [-0.22, 0., 0.], [5.5, 0.64, 2.16]);
    m.put("spruce_planks", [-0.65, 0.33, 0.], [4.5, 0.09, 1.8]);
    for side in [-1., 1.] {
        m.put(stripe, [-0.22, 0.12, side * 1.08], [5.5, 0.16, 0.035]);
        m.put(white, [-0.22, 0.42, side * 0.98], [5.5, 0.22, 0.20]);
    }
    m.put(white, [2., 0.41, 0.], [1., 0.18, 1.8]);
    m.put(white, [2.82, 0.17, 0.], [0.64, 0.74, 1.5]);
    m.put(white, [3.35, 0.24, 0.], [0.46, 0.6, 0.79]);
    m.put(spar, [0., 4.88, 0.], [0.12, 9.12, 0.12]);
    m.put(spar, [-1.48, 2., 0.], [3.04, 0.1, 0.1]);
    m.put(stripe, [-0.46, 9.16, 0.], [0.84, 0.42, 0.09]);
    if under_sail {
        // Narrow cloth panels step down toward the ends of both sails.
        for i in 0..8 {
            let length = 3. - 0.34 * i as f32;
            m.put(
                if i == 1 { stripe } else { "white_wool" },
                [-length / 2. - 0.06, 2.47 + 0.84 * i as f32, 0.],
                [length, 0.84, 0.075],
            );
        }
        for i in 0..6 {
            let length = 2.45 - 0.38 * i as f32;
            m.put(
                "white_wool",
                [length / 2. + 0.17, 2.08 + 0.78 * i as f32, 0.],
                [length, 0.78, 0.075],
            );
        }
    } else {
        m.put("white_wool", [-1.5, 2.19, 0.], [2.88, 0.28, 0.33]);
    }
}

fn waterfront(w: &mut World) {
    // Stay west of the buoy line enclosing the swim pier.
    for (x, z, dir, c, raised) in [
        (-580, -519, 1, "blue", false),
        (-566, -516, 1, "red", false),
        (-617, -534, -1, "cyan", false),
        (-521, -506, 1, "yellow", false),
        (-560, -546, -1, "red", true),
        (-511, -534, 1, "orange", true),
        (-473, -583, 1, "blue", true),
        (-603, -581, -1, "lime", true),
        (-540, -611, 1, "light_blue", true),
        (-665, -600, -1, "yellow", true),
    ] {
        sailboat(w, x, z, dir, c, raised);
    }
    for i in 0..=10 {
        let x = -493 + 2 * i;
        let z = -491 - 6 * i;
        let y = w.ground(x, z);
        if w.get(x, y, z) == "water" {
            w.set(x, y, z, "red_concrete");
            w.set(x, y + 1, z, "smooth_quartz_slab");
        }
    }
    for x in -620..=-456 {
        for z in -555..=-490 {
            let y = w.ground(x, z) + 1;
            if w.get(x, y, z) != "oak_planks" {
                continue;
            }
            if (x + z) % 6 == 0 && w.get(x + 1, y, z) == "air" && w.get(x - 1, y, z) == "oak_planks"
            {
                w.set(x, y, z, "stripped_spruce_log");
                w.set(x, y + 1, z, "spruce_fence");
                w.set(x, y + 2, z, "lantern");
            }
        }
    }
}

// At the breaks between the seating levels, turn the first high
// paving block into a stair. Leave the path, tree pits and furniture alone.
fn steps(w: &mut World) {
    for x in -529..=-463 {
        for z in -474..=-446 {
            let y = w.ground(x, z);
            if !matches!(
                w.get(x, y, z),
                "smooth_stone" | "stone" | "polished_andesite" | "stone_bricks"
            ) || w.get(x, y + 1, z) != "air"
                || w.get(x, y, z - 1) != "air"
                || w.ground(x, z - 1) != y - 1
                || w.ground(x, z + 1) < y
            {
                continue;
            }
            w.set(x, y, z, "polished_andesite_stairs[facing=south]");
        }
    }
}

pub fn detail(w: &mut World) {
    hoofers(w);
    kiosk(w, -523, -468, 63, true);
    kiosk(w, -466, -475, 61, false);
    stage(w);
    arcade(w);
    loggia(w);
    seating(w);
    borders(w);
    steps(w);
    waterfront(w);
    super::rathskeller::detail(w);
    langdon::detail(w);
}
