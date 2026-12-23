// Survey coordinates and absolute heights from the campus footprints and lidar.
// Keep the generated side and rear elevations, replacing the distinctive bays.
use crate::World;

const CREAM: &str = "smooth_sandstone";
const BROWN: &str = "packed_mud";
const WHITE: &str = "smooth_quartz";
const SLATE: &str = "deepslate_tiles";
const WINDOW: &str = "gray_stained_glass";
const IRON: &str = "polished_blackstone_wall";
const STONE: &str = "polished_andesite";

pub fn detail(w: &mut World) {
    bascom(w);
    hill(w);
    science(w);
    gym(w);
    library_mall(w);
    chazen(w);
}

fn column(w: &mut World, x: i32, z: i32, lo: i32, hi: i32, block: &str) {
    for y in lo..=hi {
        w.set(x, y, z, block)
    }
}

fn globe(w: &mut World, x: i32, y: i32, z: i32) {
    w.set(x, y + 1, z, "polished_blackstone");
    column(w, x, z, y + 2, y + 4, IRON);
    w.set(x, y + 5, z, "pearlescent_froglight");
    w.set(x, y + 6, z, "polished_blackstone_button[face=floor]");
}

fn bascom(w: &mut World) {
    // Recessed wings with sash windows, a white cornice and roof balustrade.
    for u in -29i32..=29 {
        if u.abs() < 9 {
            continue;
        }
        let x = -861 - (u as f32 * 0.185).round() as i32;
        let z = -316 + u;
        for a in x - 2..=x {
            column(w, a, z, 92, 105, "cut_sandstone");
            w.set(a, 106, z, WHITE);
            column(w, a, z, 107, 109, "air");
        }
        for a in x + 1..=x + 3 {
            column(w, a, z, 94, 109, "air")
        }
        for y in [97, 106] {
            w.set(
                x + 1,
                y,
                z,
                if y == 97 {
                    "sandstone_slab[type=top]"
                } else {
                    "quartz_stairs[half=top,facing=west]"
                },
            );
        }
        w.set(
            x,
            107,
            z,
            if u % 4 == 0 {
                "quartz_block"
            } else {
                "iron_bars[north=true,south=true]"
            },
        );
        if (u.abs() - 9) % 4 < 2 {
            for y in [94, 99, 103] {
                column(w, x, z, y, y + 2, WINDOW);
                w.set(x + 1, y - 1, z, "smooth_quartz_slab[type=top]");
            }
        }
    }
    // Shear each run of masonry to follow Lincoln Drive. The recessed
    // loggia has three round arches, a balcony and paired outside columns.
    for u in -9i32..=9 {
        let front = -850 - (u as f32 * 0.185).round() as i32;
        let z = -314 + u;
        let d = u.abs();
        let arch = d.min((d - 5).abs());
        let peak = 110 - d / 3;
        for x in front - 11..=front + 2 {
            if d == 9 && x > front - 7 {
                continue;
            }
            column(w, x, z, 93, 114, "air");
            w.set(x, 92, z, STONE);
            if x > front {
                if d <= 7 && x == front + 1 {
                    w.set(x, 93, z, "polished_andesite_stairs[facing=west]")
                }
                continue;
            }
            w.set(x, 93, z, "cut_sandstone");
            if x <= front - 6 {
                column(w, x, z, 94, 106, CREAM);
                if arch <= 1 {
                    column(
                        w,
                        x,
                        z,
                        94,
                        96,
                        if arch == 0 { "dark_oak_planks" } else { WINDOW },
                    );
                    column(w, x, z, 100, 104, WINDOW)
                }
            } else if arch >= 2 || d == 8 {
                column(w, x, z, 94, 98, "cut_sandstone");
            } else if arch == 1 {
                w.set(
                    x,
                    97,
                    z,
                    if u.rem_euclid(5) == 1 {
                        "sandstone_stairs[facing=south,half=top]"
                    } else {
                        "sandstone_stairs[facing=north,half=top]"
                    },
                );
            }
            w.set(x, 98, z, WHITE);
            if x == front {
                if matches!(d, 2 | 6 | 7) {
                    column(w, x, z, 99, 105, "quartz_pillar");
                    for y in [99, 105] {
                        w.set(x, y, z, "chiseled_quartz_block")
                    }
                } else {
                    w.set(x, 99, z, "iron_bars[north=true,south=true]")
                }
            }
            if x == front - 2 && d <= 6 {
                // Scarlet fabric behind the columns, with a white varsity W.
                for (i, row) in ["#.....#", "#..#..#", "#..#..#", ".##.##."]
                    .iter()
                    .enumerate()
                {
                    let ink = d <= 3 && row.as_bytes()[(u + 3) as usize] == b'#';
                    w.set(
                        x,
                        104 - i as i32,
                        z,
                        if ink { "white_wool" } else { "red_wool" },
                    );
                }
                for y in [100, 105] {
                    w.set(x, y, z, "red_wool")
                }
            }
            column(w, x, z, 106, peak, WHITE);
            if x == front && d <= 1 {
                w.set(
                    x,
                    108,
                    z,
                    if d == 0 {
                        WINDOW
                    } else {
                        "chiseled_quartz_block"
                    },
                )
            }
            w.set(
                x,
                peak + 1,
                z,
                if d % 3 == 2 {
                    "smooth_quartz_slab"
                } else {
                    "smooth_quartz"
                },
            );
        }
        if d <= 8 {
            w.set(front + 1, 98, z, "quartz_slab[type=top]");
            w.set(front + 1, 106, z, "quartz_stairs[half=top,facing=west]");
            w.set(front + 1, peak, z, "smooth_quartz_slab");
        }
    }
    column(w, -858, -314, 111, 121, "iron_bars");
    w.set(-858, 122, -314, "gold_block");
    for u in 1..=5 {
        for v in 0..3 {
            w.set(
                -858,
                121 - v,
                -314 + u,
                if u <= 2 && v <= 1 {
                    "blue_wool"
                } else if v == 1 {
                    "white_wool"
                } else {
                    "red_wool"
                },
            );
        }
    }
    w.sign(
        -849,
        106,
        -314,
        "east",
        ["", "BASCOM HALL", "", ""],
        "birch",
        "black",
    );
    for (x, z) in [(-846, -322), (-849, -307)] {
        globe(w, x, w.ground(x, z), z)
    }
}

// Half-height treads spread the lidar rise across each mapped flight.

fn flight(
    w: &mut World,
    (x, z): (i32, i32),
    len: i32,
    width: i32,
    top: i32,
    bottom: i32,
    rails: bool,
) {
    for i in 0..=len {
        let h = 2 * top - (2 * i * (top - bottom) + len / 2) / len;
        for j in -width..=width {
            let (a, b) = (x + i, z + j);
            column(w, a, b, bottom - 1, h / 2, STONE);
            column(w, a, b, h / 2 + 1, top + 2, "air");
            if rails && (j == 0 || j.abs() == width) {
                w.set(a, h / 2 + 1, b, "polished_andesite");
                w.set(a, h / 2 + 2, b, "iron_bars[east=true,west=true]");
            } else if h % 2 == 1 {
                w.set(a, h / 2 + 1, b, "polished_andesite_slab");
            }
        }
    }
}
fn hill(w: &mut World) {
    flight(w, (-838, -322), 6, 2, 92, 91, false);
    flight(w, (-841, -303), 6, 2, 92, 91, false);
    flight(w, (-603, -266), 7, 5, 68, 66, true);
    // Lincoln faces east from a pale granite plinth. Bronze chair,
    // outstretched boots, lap, arms and bearded head.
    for i in -5i32..=5 {
        for j in -6i32..=6 {
            let (x, z) = (-833 + i, -311 + j);
            let r = i * i + j * j;
            if r > 30 {
                continue;
            }
            column(w, x, z, 90, 91, STONE);
            column(w, x, z, 92, 95, "air");
            if r <= 10 {
                w.set(x, 92, z, "smooth_stone_slab")
            }
            if i.abs() <= 1 && j.abs() <= 1 {
                column(w, x, z, 92, 93, "polished_diorite");
                w.set(x, 94, z, "smooth_stone");
            } else if r >= 20 && i <= 0 {
                w.set(x, 92, z, "moss_block");
                w.set(
                    x,
                    93,
                    z,
                    match r % 3 {
                        0 => "red_tulip",
                        1 => "oxeye_daisy",
                        _ => "dandelion",
                    },
                );
            }
        }
    }
    let bronze = "waxed_weathered_copper";
    for dz in -1..=1 {
        let z = -311 + dz;
        column(w, -834, z, 95, 96, "waxed_exposed_cut_copper");
        w.set(-833, 95, z, bronze);
        if dz != 0 {
            w.set(
                -832,
                95,
                z,
                "waxed_weathered_cut_copper_stairs[facing=west]",
            );
            w.set(-833, 96, z, "waxed_weathered_cut_copper_slab");
        }
    }
    column(w, -833, -311, 96, 97, bronze);
    w.set(
        -832,
        97,
        -311,
        "polished_blackstone_button[face=wall,facing=east]",
    );
    w.sign(
        -831,
        93,
        -311,
        "east",
        ["", "ABRAHAM", "LINCOLN", ""],
        "dark_oak",
        "white",
    );
    // Subtle mowing stripes on the lawn, retaining the surveyed diagonal walks.
    for x in -826..-616 {
        let center = -311 + (x + 833) * 19 / 100;
        for z in center - 23..=center + 23 {
            let y = w.ground(x, z);
            if w.get(x, y, z) == "moss_block" || w.get(x, y, z) == "grass_block" {
                w.set(
                    x,
                    y,
                    z,
                    if (z - center + 24) % 12 < 4 {
                        "moss_block"
                    } else {
                        "grass_block"
                    },
                );
            }
        }
    }
}

const RED: &str = "red_terracotta";
const TRIM: &str = "polished_granite";
const BRICK: &str = "bricks";

// Romanesque openings with inset glazing and a projecting brick hood.
fn lancet(w: &mut World, x: i32, y: i32, z: i32, height: i32) {
    for u in -1i32..=1 {
        let head = y + height - u.abs();
        column(w, x, z + u, y, head - 1, WINDOW);
        w.set(x + 1, y - 1, z + u, "polished_diorite_slab[type=top]");
        w.set(
            x + 1,
            head,
            z + u,
            if u == 0 {
                "brick_slab"
            } else if u < 0 {
                "brick_stairs[facing=south]"
            } else {
                "brick_stairs[facing=north]"
            },
        );
        if u == 0 {
            column(w, x + 1, z + u, y, head - 1, "iron_bars")
        }
    }
}

fn science(w: &mut World) {
    // The two Park Street pavilions flank the taller central stair tower.
    for (front, center) in [(-604, -390), (-606, -343)] {
        for u in -7i32..=7 {
            let z = center + u;
            let d = u.abs();
            column(w, front, z, 69, 73, "polished_tuff");
            column(w, front, z, 74, 89, if d == 7 { BRICK } else { RED });
            for y in [73, 78, 89] {
                w.set(front + 1, y, z, TRIM)
            }
            let peak = 90 + (8 - d) / 2;
            for x in front - 3..=front + 1 {
                column(w, x, z, 90, peak, SLATE);
                if d <= 3 {
                    column(w, x, z, 90, peak, RED)
                }
                w.set(
                    x,
                    peak + 1,
                    z,
                    if d % 2 == 0 {
                        "deepslate_tile_slab"
                    } else {
                        SLATE
                    },
                );
            }
        }
        for j in [-5, 0, 5] {
            for (y, h) in [(70, 3), (75, 3), (80, 4), (85, 4)] {
                lancet(w, front, y, center + j, h)
            }
        }
        lancet(w, front + 1, 90, center, 3)
    }
    for dz in -8i32..=8 {
        let z = -366 + dz;
        let d = dz.abs();
        for x in -622..=-606 {
            let r = (x + 614i32).abs().max(d);
            let peak = 101 + (8 - r) * 5 / 4;
            column(w, x, z, 98, 112, "air");
            column(w, x, z, 98, 100, BRICK);
            column(w, x, z, 101, peak, SLATE);
            if r > 0 && r % 4 != 0 {
                w.set(x, peak + 1, z, "deepslate_tile_slab")
            }
            if x >= -611 && d <= 5 {
                column(w, x, z, 99, 105 - d, RED);
                w.set(
                    x,
                    106 - d,
                    z,
                    if dz < 0 {
                        "deepslate_tile_stairs[facing=south]"
                    } else {
                        "deepslate_tile_stairs[facing=north]"
                    },
                );
            }
        }
        column(w, -606, z, 69, 73, "polished_tuff");
        column(w, -606, z, 74, 99, if d >= 7 { BRICK } else { RED });
        column(w, -605, z, 70, 101, "air");
        for y in [73, 78, 88, 90, 94, 99] {
            w.set(-605, y, z, if y == 99 { BRICK } else { TRIM })
        }
        if d <= 4 {
            let h = match d {
                0 | 1 => 79,
                2 => 78,
                3 => 77,
                _ => 73,
            };
            column(w, -606, z, 74, h, "dark_oak_planks");
            if d <= 2 {
                column(w, -606, z, 74, h - 1, WINDOW)
            }
            column(w, -605, z, 74, h, "air");
            column(w, -605, z, h + 1, if d == 4 { 77 } else { h + 1 }, BROWN);
        }
    }
    for u in [-4, 0, 4] {
        for (y, h) in [(81, 4), (86, 3), (91, 3), (95, 4)] {
            lancet(w, -606, y, -366 + u, h)
        }
    }
    for z in [-367, -365] {
        column(w, -606, z, 101, 102, WINDOW)
    }
    column(w, -614, -366, 112, 114, "lightning_rod");
    flight(w, (-605, -366), 6, 3, 73, 69, false);
    for z in [-370, -361] {
        flight(w, (-597, z), 5, 2, 69, 67, false)
    }
    for z in [-370, -362] {
        globe(w, -603, 72, z);
        column(w, -603, z, 69, 72, TRIM);
        w.set(-605, 73, z, TRIM);
    }
    w.sign(
        -604,
        75,
        -362,
        "east",
        ["SCIENCE HALL", "550 N Park St", "Geography", ""],
        "dark_oak",
        "white",
    );
    w.sign(
        -605,
        89,
        -366,
        "east",
        ["", "SCIENCE HALL", "", ""],
        "dark_oak",
        "white",
    );
}

// Round towers, overhanging corbel tables and machicolated parapets.
fn turret(w: &mut World, x: i32, z: i32, r: i32, base: i32, top: i32) {
    for i in -r - 1..=r + 1 {
        for j in -r - 1..=r + 1 {
            let d = i * i + j * j;
            if d > (r + 1) * (r + 1) {
                continue;
            }
            let (a, b) = (x + i, z + j);
            if d <= r * r + r / 2 {
                column(w, a, b, base, top, RED);
                for y in [base, top - 3, top] {
                    w.set(a, y, b, BRICK)
                }
                if (i == 0 || j == 0) && d == r * r && r >= 3 {
                    for y in [base + 3, top - 7] {
                        column(w, a, b, y, y + 2, WINDOW);
                        w.set(a, y - 1, b, TRIM)
                    }
                }
            } else {
                if (i + j) % 2 == 0 {
                    w.set(a, top - 2, b, "brick_wall")
                }
                column(w, a, b, top - 1, top, BRICK);
            }
            if d >= r * r && (i + j) % 2 == 0 {
                w.set(a, top + 1, b, "brick_slab")
            }
        }
    }
}
fn gym(w: &mut World) {
    // Offset arch to the west of the gym's stepped south gable.
    for u in -12i32..=12 {
        let x = -404 + u;
        let peak = 91 - u.abs() / 2;
        for z in -390..=-387 {
            column(w, x, z, 74, peak, RED);
            column(w, x, z, peak + 1, 94, "air");
            w.set(x, peak + 1, z, "brick_slab");
        }
        for y in [75, 83] {
            w.set(x, y, -386, BRICK)
        }
        if u.abs() <= 6 && u % 3 == 0 {
            column(w, x, -387, 77, 80, WINDOW)
        }
        if matches!(u.abs(), 3 | 5) {
            column(w, x, -387, 84, 86, WINDOW)
        }
        for z in -386..=-381 {
            column(w, x, z, 62, 64, "polished_tuff");
            column(w, x, z, 65, 74, RED);
            column(w, x, z, 75, 90, "air");
            w.set(x, 75, z, "brick_slab");
        }
        for y in [65, 70, 74] {
            w.set(x, y, -380, TRIM)
        }
        let d = (u + 5).abs();
        if d <= 6 {
            let head = match d {
                0..=1 => 69,
                2 => 68,
                3 => 67,
                4 => 66,
                _ => 62,
            };
            for z in -385..=-380 {
                w.set(x, 62, z, STONE);
                column(w, x, z, 63, head, if z == -385 { WINDOW } else { "air" });
                column(
                    w,
                    x,
                    z,
                    head + 1,
                    70,
                    if z == -380 && d <= 5 { BRICK } else { RED },
                );
            }
            if u % 2 == 0 {
                column(w, x, -381, 71, 72, WINDOW)
            }
        } else if (2..=9).contains(&u) && u % 4 != 2 {
            for y in [64, 68, 71] {
                column(w, x, -381, y, y + if u % 4 == 0 { 2 } else { 1 }, WINDOW);
            }
        }
    }
    for (x, z) in [(-416, -385), (-391, -384), (-415, -438), (-387, -436)] {
        turret(w, x, z, 4, 63, 82)
    }
    for u in [-9i32, 0, 9] {
        turret(w, -404 + u, -387, 1, 85 - u.abs() / 3, 93 - u.abs() / 3)
    }
    for x in [-414, -404] {
        w.set(x, 66, -379, "lantern");
        w.set(x, 65, -379, "polished_blackstone_wall");
        w.set(x, 64, -379, "polished_blackstone");
        w.set(x, 63, -379, "polished_tuff");
    }
    w.sign(
        -403,
        64,
        -379,
        "south",
        ["", "RED GYM", "", ""],
        "dark_oak",
        "white",
    );
}

fn library_mall(w: &mut World) {
    // The circular walk joins the diagonal spokes and two east-west walks.
    // A small jet rises above the central nozzle when players approach.
    for i in -13i32..=13 {
        for j in -13i32..=13 {
            let r = i * i + j * j;
            if r > 169 {
                continue;
            }
            let (x, z) = (-451 + i, -309 + j);
            // Pale radial joints, an outer band and a darker splash apron.
            let paving = if r > 144 || (77..=88).contains(&r) {
                STONE
            } else if r <= 48 {
                "polished_tuff"
            } else if i == 0 || j == 0 || i.abs() == j.abs() {
                "polished_diorite"
            } else {
                "smooth_stone"
            };
            column(w, x, z, 62, 63, paving);
            column(w, x, z, 64, 67, "air");
            if r <= 20 {
                let tile = match r {
                    8 | 16 => "sea_lantern",
                    0..=5 | 17.. => "dark_prismarine",
                    _ => "prismarine_bricks",
                };
                w.set(x, 62, z, tile);
                w.set(x, 63, z, "water");
            } else if r <= 34 {
                w.set(x, 63, z, TRIM);
                w.set(x, 64, z, "polished_granite_slab");
            }
        }
    }
    w.set(-451, 63, -309, "polished_blackstone_wall[waterlogged=true]");
    w.set(-451, 64, -309, "polished_blackstone_slab");
    for (x, z) in [(-463, -315), (-439, -314), (-463, -303), (-439, -303)] {
        globe(w, x, 63, z);
        // A short bracket carries a cardinal pennant on the lawn side.
        let side = if x < -451 { -1. } else { 1. };
        let mut m = w.model(x, 64, z, 0., 1.);
        m.put(
            "polished_blackstone",
            [side * 0.69, 3.85, 0.],
            [1.48, 0.08, 0.08],
        );
        m.put("red_wool", [side * 0.88, 3., 0.], [0.98, 1.64, 0.055]);
        m.put("white_wool", [side * 0.88, 2.33, 0.], [0.98, 0.07, 0.06]);
        for (offset, yaw) in [(0.04, 0.), (-0.04, 180.)] {
            w.inscription(
                [
                    x as f64 + 0.5 + f64::from(side) * 0.88,
                    66.78,
                    z as f64 + 0.5 + offset,
                ],
                [yaw, 0.],
                [4., 3.4],
                "W",
                "#FFF8EA",
                false,
            );
        }
    }

    // Keep the two east-west walks open. Set the seats on level footings
    // just inside the turf, behind the change in grade on the east.
    for (x, z, back) in [
        (-471, -313, 1),
        (-471, -307, -1),
        (-432, -311, 1),
        (-432, -304, -1),
    ] {
        let y = w.ground(x, z);
        for dx in -2i32..=2 {
            let a = x + dx;
            w.set(a, y, z, STONE);
            let seat = if dx.abs() == 2 {
                "polished_granite"
            } else if back == 1 {
                "spruce_stairs[facing=south]"
            } else {
                "spruce_stairs[facing=north]"
            };
            w.set(a, y + 1, z, seat);
            if dx.abs() == 2 {
                w.set(a, y + 2, z, "lantern");
            }
            for depth in 1..=2 {
                let b = z + depth * back;
                let g = w.ground(a, b);
                if w.get(a, g, b) == "grass_block" {
                    let plant = match (depth, dx) {
                        (1, 0) => "flowering_azalea_leaves[persistent=true]",
                        (1, _) => "azalea_leaves[persistent=true]",
                        (_, -2 | 1) => "oxeye_daisy",
                        (_, -1 | 0) => "poppy",
                        _ => "fern",
                    };
                    w.set(a, g + 1, b, plant);
                }
            }
        }
    }

    // The mapped bins at the diagonal approaches sit right in the view
    // of the fountain. Pair them at the verge, with separate recycling lids.
    for (x, z) in [(-446, -296), (-443, -297), (-459, -320), (-456, -323)] {
        if w.get(x, 64, z) == "cauldron" {
            w.set(x, 64, z, "air");
        }
    }
    for (x, z) in [(-440, -298), (-462, -320)] {
        for (dx, lid) in [(0, "gray_carpet"), (1, "blue_carpet")] {
            w.set(x + dx, 63, z, STONE);
            w.set(x + dx, 64, z, "polished_blackstone");
            w.set(x + dx, 65, z, lid);
        }
    }

    // Study break on the south lawn. The 2024 Dane ortho shows two tree
    // groups at the far end and a clear view across the grass in between.
    for x in -450..=-448 {
        for z in -290..=-289 {
            w.set(
                x,
                64,
                z,
                if x == -449 {
                    "white_carpet"
                } else {
                    "red_carpet"
                },
            );
        }
    }
    let mut m = w.model(-450, 64, -290, 0.25, 0.65);
    for (h, cover) in [(0.063, "warped_planks"), (0.157, "mangrove_planks")] {
        m.put(cover, [0., h + 0.047, 0.], [0.39, 0.094, 0.52]);
        m.put("birch_planks", [0.015, h + 0.047, 0.], [0.37, 0.06, 0.48]);
    }
    m.put("white_terracotta", [0.52, 0.19, 0.25], [0.16, 0.25, 0.16]);
    m.put("brown_terracotta", [0.52, 0.18, 0.25], [0.17, 0.1, 0.17]);
    m.put("black_concrete", [0.52, 0.33, 0.25], [0.19, 0.04, 0.19]);
    for side in [-1., 1.] {
        m.angled(
            "smooth_quartz",
            [side * 0.16 + 1.54, 0.12, 0.55],
            [0.33, 0.045, 0.45],
            0.,
            side * 0.22,
        );
    }
}

const BRONZE: &str = "dark_oak_planks";
const LAMP: &str = "ochre_froglight";
const GLASS: &str = "light_gray_stained_glass";

fn chazen(w: &mut World) {
    // Square off the small survey skew, removing the old generated parapets,
    // stair-step edges and mechanical plant as well as the solid infill.
    for x in -513..=-404 {
        for z in -172..=-111 {
            if x > -406 && !(-156..=-141).contains(&z) {
                continue;
            }
            column(w, x, z, 66, 89, "air");
            column(w, x, z, 62, 64, "andesite");
            let joint = (x + 460) % 5 == 0 || (z + 132) % 6 == 0;
            w.set(x, 65, z, if joint { STONE } else { "smooth_stone" });
        }
    }
    chazen_wing(w, false);
    chazen_wing(w, true);

    // University Avenue gets a continuous stone frieze. Set the window
    // back one metre on the court, framed by the pier and a deep reveal.
    for x in -470..=-449 {
        for z in -132..=-117 {
            if (-468..=-467).contains(&x) && (-131..=-118).contains(&z) {
                column(w, x, z, 66, 71, "cut_sandstone");
            }
            w.set(x, 72, z, CREAM);
            w.set(
                x,
                78,
                z,
                if z == -132 || z == -117 {
                    STONE
                } else {
                    "smooth_stone"
                },
            );
            if z == -117 || x <= -467 && z <= -131 {
                column(
                    w,
                    x,
                    z,
                    73,
                    77,
                    if x <= -467 || (x + 466) % 6 == 0 {
                        "cut_sandstone"
                    } else {
                        CREAM
                    },
                );
            } else if z == -131 {
                column(
                    w,
                    x,
                    z,
                    73,
                    77,
                    if (x + 466) % 4 == 0 || x == -449 {
                        BRONZE
                    } else {
                        GLASS
                    },
                );
                w.set(x, 77, z, BRONZE);
            } else if z > -131 {
                w.set(x, 72, z, "birch_planks");
                if x % 4 == 0 && z % 4 == 0 {
                    w.set(x, 78, z, LAMP)
                }
            }
        }
        for z in [-132, -117] {
            w.set(x, 79, z, "smooth_stone_slab");
        }
        // Downlights mounted under the timber gallery deck.
        for z in [-129, -125, -121, -118] {
            w.set(
                x,
                71,
                z,
                if (x + 459) % 4 == 0 {
                    LAMP
                } else {
                    "smooth_sandstone_slab[type=top]"
                },
            );
        }
    }
    for x in [-463, -456] {
        chazen_art(w, x, 74, -118);
        for a in -1..=1 {
            w.set(x + a, 73, -124, "spruce_slab")
        }
    }

    // Garden edges, café terrace and broad half-step approaches.
    for x in -513..=-406 {
        for (z, outer) in [(-172, -173), (-111, -110)] {
            if w.ground(x, outer) < 65 {
                w.set(x, 65, z, "smooth_stone_slab");
                if w.ground(x, outer) < 64 {
                    let inward = if z == -172 { 1 } else { -1 };
                    w.set(x, 65, z, "air");
                    w.set(
                        x,
                        64,
                        z,
                        if inward == 1 {
                            "andesite_stairs[facing=south]"
                        } else {
                            "andesite_stairs[facing=north]"
                        },
                    );
                    w.set(x, 65, z + inward, "smooth_stone_slab");
                }
            }
        }
    }
    for x in [-469, -451] {
        for z in [-163, -143, -136] {
            for a in -2..=2 {
                w.set(x, 66, z + a, "smooth_sandstone");
                w.set(x, 67, z + a, "azalea_leaves[persistent=true]");
                w.set(x + if x == -469 { 1 } else { -1 }, 66, z + a, "spruce_slab");
            }
        }
    }
    for z in [-163, -158] {
        w.set(-454, 66, z, "dark_oak_fence");
        w.set(-454, 67, z, "spruce_pressure_plate");
        w.set(-455, 66, z, "spruce_stairs[facing=west]");
        w.set(-453, 66, z, "spruce_stairs[facing=east]");
    }
    for x in [-465, -451] {
        for z in [-112, -100] {
            let g = if z == -112 { 65 } else { w.ground(x, z) };
            column(w, x, z, g + 1, g + 4, "andesite_wall");
            let dx = if x == -465 { 1 } else { -1 };
            w.set(x + dx, g + 4, z, "pearlescent_froglight");
            for a in [x, x + dx] {
                w.set(a, g + 5, z, "smooth_stone_slab")
            }
        }
    }
}

// Depth runs away from the courtyard in each wing. Share the gallery datum
// but give the Weese building punched windows and the addition a glass lobby.
fn chazen_wing(w: &mut World, east: bool) {
    let at = |d: i32| if east { -448 + d } else { -471 - d };
    let (north, south, top, face) = if east {
        (-167, -115, 78, "west")
    } else {
        (-170, -118, 79, "east")
    };
    let stone = if east { CREAM } else { "end_stone_bricks" };
    for d in 0..=40 {
        let x = at(d);
        for z in north..=south {
            let edge = d == 0 || d == 40 || z == north || z == south;
            let link = d == 0 && (-130..=-119).contains(&z);
            let bay = if z == north || z == south {
                d
            } else {
                z - north
            };
            let rib = bay % 5 == 0;
            w.set(
                x,
                65,
                z,
                if d % 8 == 0 {
                    "polished_diorite"
                } else {
                    "smooth_stone"
                },
            );
            w.set(x, 72, z, if edge { stone } else { "birch_planks" });
            w.set(x, top, z, "smooth_stone");
            if d % 5 == 2 && (z - north) % 5 == 2 {
                w.set(x, 72, z, LAMP);
                w.set(x, top, z, LAMP);
            }
            if edge {
                let lobby = east && (d == 0 || d < 12 && (z == north || z == south));
                let frame = if east { BRONZE } else { "cut_sandstone" };
                column(
                    w,
                    x,
                    z,
                    66,
                    71,
                    if rib {
                        frame
                    } else if lobby {
                        GLASS
                    } else {
                        stone
                    },
                );
                if !lobby && !rib {
                    column(w, x, z, 67, 68, WINDOW);
                    w.set(x, 70, z, WINDOW);
                }
                if !link {
                    for y in 73..top {
                        w.set(x, y, z, if y % 3 == 0 { "cut_sandstone" } else { stone });
                    }
                }
                w.set(x, top + 1, z, "smooth_stone_slab");
            }
        }
    }
    // Cantilevered fascia, timber soffits and a bronze box window.
    for z in north..=-133 {
        let x = at(-1);
        w.set(x, 71, z, if z % 5 == 0 { LAMP } else { BRONZE });
        w.set(x, 72, z, stone);
        w.set(x, top, z, "smooth_stone_slab");
        if east && (-146..=-142).contains(&z) {
            for a in [x, at(0)] {
                column(
                    w,
                    a,
                    z,
                    73,
                    77,
                    if z == -146 || z == -142 {
                        BRONZE
                    } else {
                        GLASS
                    },
                );
                w.set(a, 73, z, BRONZE);
                w.set(a, 77, z, BRONZE);
            }
        }
    }
    for d in 0..=40 {
        let x = at(d);
        w.set(
            x,
            71,
            south + 1,
            if d % 5 == 2 {
                LAMP
            } else {
                "smooth_sandstone_slab[type=top]"
            },
        );
        if east {
            column(
                w,
                x,
                south + 1,
                72,
                77,
                if d % 6 == 0 { "cut_sandstone" } else { CREAM },
            );
            w.set(x, 75, south + 1, "cut_sandstone");
            w.set(x, 78, south + 1, "smooth_stone_slab");
        }
    }
    for z in [-153, -152] {
        let hinge = if (z == -153) == east { "right" } else { "left" };
        for (y, half) in [(66, "lower"), (67, "upper")] {
            w.set(
                at(0),
                y,
                z,
                &format!("dark_oak_door[facing={face},half={half},hinge={hinge}]"),
            );
        }
    }
    for z in -155..=-150 {
        for d in -3..=0 {
            w.set(
                at(d),
                69,
                z,
                if d == -2 && z % 3 == 0 {
                    LAMP
                } else {
                    "dark_oak_slab[type=top]"
                },
            );
        }
    }
    w.sign(
        at(-1),
        68,
        -154,
        face,
        if east {
            ["CHAZEN", "Museum of Art", "", "Free admission"]
        } else {
            ["ELVEHJEM", "Galleries", "", "Chazen"]
        },
        "dark_oak",
        "white",
    );
    if east {
        w.sign(
            -437,
            68,
            south + 1,
            "south",
            ["", "CHAZEN", "Museum of Art", ""],
            "dark_oak",
            "white",
        );
    }

    // A seven-rise stair in each lobby leads directly to the bridge.
    for d in 4..=8 {
        for i in 0..7 {
            let (x, z) = (at(d), -143 + i);
            column(w, x, z, 66, 65 + i, "cut_sandstone");
            column(w, x, z, 66 + i, 72, "air");
            if d == 4 || d == 8 {
                column(w, x, z, 66 + i, 72, WHITE);
                w.set(x, 73, z, GLASS);
            } else {
                w.set(x, 66 + i, z, "smooth_sandstone_stairs[facing=south]");
                w.set(x, 73, -144, GLASS);
            }
        }
    }
    // Break up the long spans without blocking the lobby or bridge axis.
    for d in [11, 24, 36] {
        for z in [-160, -148, -134, -122] {
            let x = at(d);
            column(w, x, z, 66, 71, "cut_sandstone");
            column(w, x, z, 73, top - 1, WHITE);
            for a in [-1, 1] {
                w.set(x + a, 71, z, "smooth_sandstone_slab[type=top]");
                w.set(x + a, top - 1, z, "quartz_slab[type=top]");
            }
        }
    }
    // Freestanding exhibition walls with openings along both sides.
    for floor in [65, 72] {
        for z in [-155, -141, -127] {
            for d in 13..=35 {
                column(w, at(d), z, floor + 1, floor + 5, WHITE);
            }
            for d in [18, 29] {
                chazen_art(w, at(d), floor + 2, z - 1);
                chazen_art(w, at(d), floor + 2, z + 1);
                for a in -1..=1 {
                    w.set(at(d + a), floor + 1, z + 6, "spruce_slab")
                }
            }
        }
        // Folded copper loop on a travertine plinth.
        for (a, y) in [
            (0, 0),
            (1, 0),
            (-1, 1),
            (1, 1),
            (-1, 2),
            (0, 3),
            (1, 3),
            (2, 2),
        ] {
            w.set(at(7 + a), floor + 2 + y, -159, "oxidized_cut_copper");
        }
        for a in -1..=2 {
            w.set(at(7 + a), floor + 1, -159, CREAM)
        }
    }

    // Individually hooded lanterns on the addition, one high central
    // monitor over the older galleries. Carry the openings through the deck.
    let lights = if east {
        vec![(2, 9), (15, 21), (27, 33)]
    } else {
        vec![(10, 31)]
    };
    for (lo, hi) in lights {
        let count = if east { 7 } else { 1 };
        for n in 0..count {
            let start = north + 3 + n * 7;
            let end = if east { start + 4 } else { south - 7 };
            let cap = if east { 83 } else { 85 };
            for d in lo..=hi {
                for z in start..=end {
                    let x = at(d);
                    let rim = d == lo || d == hi || z == start || z == end;
                    if rim {
                        column(
                            w,
                            x,
                            z,
                            top + 1,
                            cap - 1,
                            if d == lo || d == hi {
                                if (z - start) % 4 == 0 { BRONZE } else { GLASS }
                            } else if east {
                                BRONZE
                            } else {
                                CREAM
                            },
                        );
                    } else {
                        w.set(x, top, z, "air")
                    }
                    w.set(
                        x,
                        cap,
                        z,
                        if !east && !rim && d % 5 != 0 {
                            GLASS
                        } else {
                            "polished_andesite_slab"
                        },
                    );
                    if d == lo {
                        w.set(at(d - 1), cap, z, "polished_andesite_slab")
                    }
                }
            }
        }
    }
}

fn chazen_art(w: &mut World, x: i32, y: i32, z: i32) {
    for a in -3..=3i32 {
        for b in 0..3 {
            let color = match (x + z + a.div_euclid(2) + b / 2).rem_euclid(5) {
                0 => "terracotta",
                1 => "cyan_terracotta",
                2 => "yellow_terracotta",
                3 => "red_terracotta",
                _ => "white_terracotta",
            };
            w.set(x + a, y + b, z, if a.abs() == 3 { BRONZE } else { color });
        }
    }
}
