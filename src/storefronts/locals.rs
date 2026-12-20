//! Three stops along N Frances, from University south to Johnson.
use crate::World;

const DARK: &str = "polished_blackstone";
const RED: &str = "red_concrete";
const CREAM: &str = "smooth_sandstone";
const GLASS: &str = "light_gray_stained_glass";
const LIGHT: &str = "ochre_froglight";

// Inclusive z and x spans from ways.jsonl, using buildings::raster's integer
// scan lines. Keep the stepped bays, party walls and even the rear sheds.
type Span = (i32, i32, i32, i32);
fn room(
    w: &mut World,
    g: i32,
    rows: &[Span],
    top: i32,
    facade: impl Fn(i32, i32, i32) -> &'static str,
) {
    let inside = |x, z| {
        rows.iter()
            .any(|&(a, b, l, r)| (a..=b).contains(&z) && (l..=r).contains(&x))
    };
    for &(a, b, l, r) in rows {
        for z in a..=b {
            for x in l..=r {
                let edge = !inside(x - 1, z)
                    || !inside(x + 1, z)
                    || !inside(x, z - 1)
                    || !inside(x, z + 1);
                for y in w.ground(x, z).min(g) - 1..g {
                    w.set(x, y, z, "stone_bricks");
                }
                w.set(x, g, z, "spruce_planks");
                for h in 1..=top {
                    let block = if edge {
                        facade(x, h, z)
                    } else if h == top || h % 4 == 0 {
                        if x.rem_euclid(4) == 1 && z.rem_euclid(4) == 2 {
                            LIGHT
                        } else if h == top {
                            "polished_andesite"
                        } else {
                            "dark_oak_planks"
                        }
                    } else {
                        "air"
                    };
                    w.set(x, g + h, z, block);
                }
                // Remove remnants of the procedural roof inside this footprint.
                for y in g + top + 1..=g + 24 {
                    w.set(x, y, z, "air");
                }
            }
        }
    }
}

fn door(w: &mut World, x: i32, g: i32, z: i32, face: &str, wood: &str) {
    for (h, half) in [(1, "lower"), (2, "upper")] {
        w.set(
            x,
            g + h,
            z,
            &format!("{wood}_door[facing={face},half={half}]"),
        );
    }
    w.set(x, g + 3, z, GLASS);
}

fn bar(w: &mut World, x: i32, g: i32, z: i32, len: i32) {
    for i in 0..len {
        w.set(x, g + 1, z + i, "stripped_dark_oak_wood");
        w.set(x + 2, g + 1, z + i, "barrel[facing=up]");
        w.set(x + 2, g + 3, z + i, "spruce_slab[type=top]");
        if i % 2 == 0 {
            w.set(x - 1, g + 1, z + i, "red_nether_brick_slab");
            w.set(x + 2, g + 2, z + i, "brewing_stand");
            w.set(x, g + 3, z + i, "lantern[hanging=true]");
        } else {
            w.set(x + 2, g + 2, z + i, "potted_fern");
        }
    }
}

fn table(w: &mut World, x: i32, g: i32, z: i32) {
    w.set(x, g + 1, z, "dark_oak_fence");
    w.set(x, g + 2, z, "white_carpet");
    w.set(x, g + 1, z - 1, "spruce_stairs[facing=north]");
    w.set(x, g + 1, z + 1, "spruce_stairs[facing=south]");
}

// 602 University. Paired white oriels with red bands on a brick shell.
// Exterior reference: wandosbar.com, corner photo from across University.
fn wandos(w: &mut World) {
    let g = w.ground(-211, -73);
    room(
        w,
        g,
        &[
            (-94, -92, -215, -209),
            (-91, -88, -216, -209),
            (-87, -87, -216, -208),
            (-86, -85, -216, -209),
            (-84, -80, -216, -210),
            (-79, -77, -216, -209),
            (-76, -74, -216, -210),
            (-73, -73, -214, -212),
        ],
        12,
        |x, h, z| {
            let south = z >= -74;
            let east = x >= -210;
            if !(south || east) {
                return "bricks";
            }
            let bay = if south {
                (-214..=-212).contains(&x)
            } else {
                matches!(z,-88..=-85|-79..=-77)
            };
            let pane = if south {
                matches!(x, -215 | -213 | -212 | -210)
            } else {
                matches!(z,-92..=-91|-87..=-86|-83..=-82|-79..=-78|-76..=-75)
            };
            match h {
                2 | 3 if pane => GLASS,
                1..=3 => DARK,
                4 | 12 => RED,
                6 | 7 | 10 | 11 if pane => "black_stained_glass",
                5 | 8 | 9 if bay => RED,
                _ if bay => "white_concrete",
                _ => "bricks",
            }
        },
    );
    door(w, -211, g, -74, "north", "crimson");
    for x in -216..=-210 {
        w.set(x, g + 4, -72, "black_wool");
        w.set(x, g + 4, -73, "black_wool");
        w.set(x, g + 3, -71, "red_nether_brick_slab[type=top]");
    }
    for z in -84..=-72 {
        w.set(-208, g + 4, z, "black_wool");
        w.set(-207, g + 3, z, "red_nether_brick_slab[type=top]");
        if z >= -76 || z <= -80 {
            w.set(-209, g + 4, z, "black_wool");
        }
    }
    for (i, ch) in ["W", "A", "N", "D", "O", "’S"].iter().enumerate() {
        let y = g + 11 - i as i32;
        w.set(-209, y, -75, DARK);
        w.sign(-208, y, -75, "east", ["", ch, "", ""], "dark_oak", "white");
    }
    w.sign(
        -213,
        g + 4,
        -71,
        "south",
        ["", "WANDO'S", "BAR & GRILL", ""],
        "dark_oak",
        "white",
    );
    w.sign(
        -207,
        g + 4,
        -78,
        "east",
        ["", "WANDO'S", "Fishbowls", ""],
        "dark_oak",
        "white",
    );
    w.sign(
        -210,
        g + 2,
        -73,
        "south",
        ["602", "University", "Wando's", "Since 1994"],
        "crimson",
        "white",
    );
    bar(w, -213, g, -91, 9);
    for z in [-90, -86, -81, -77] {
        table(w, -215, g, z);
    }
    table(w, -211, g, -79);
}

// 529 University. Blue stucco, gold string courses and verdigris tile.
// Reference: restaurant.com/locations/vintage-spirits-grill-1994.
fn vintage(w: &mut World) {
    let g = w.ground(-181, -38);
    room(
        w,
        g,
        &[
            (-41, -41, -168, -161),
            (-40, -36, -168, -162),
            (-37, -37, -186, -179),
            (-36, -36, -186, -175),
            (-36, -36, -169, -169),
            (-35, -33, -186, -162),
            (-32, -30, -187, -162),
            (-29, -25, -170, -162),
            (-24, -22, -171, -162),
        ],
        5,
        |x, h, z| {
            let front = z <= -35 || x <= -186;
            match h {
                2 | 3
                    if front
                        && matches!(x,-186|-184..=-183|-179..=-177|-173..=-172|-166..=-163)
                        && z != -34 =>
                {
                    GLASS
                }
                4 if front => "yellow_terracotta",
                5 => "waxed_oxidized_cut_copper",
                _ => "blue_terracotta",
            }
        },
    );
    door(w, -181, g, -37, "south", "warped");
    for x in -185..=-172 {
        let z = if x <= -179 {
            -38
        } else if x <= -175 {
            -37
        } else {
            -36
        };
        w.set(
            x,
            g + 5,
            z,
            "waxed_oxidized_cut_copper_stairs[facing=south]",
        );
    }
    for y in 4..=10 {
        w.set(-186, g + y, -38, "yellow_concrete");
        let ch = ["E", "G", "A", "T", "N", "I", "V"][(y - 4) as usize];
        w.sign(
            -187,
            g + y,
            -38,
            "west",
            ["", ch, "", ""],
            "bamboo",
            "black",
        );
        w.sign(
            -186,
            g + y,
            -39,
            "north",
            ["", ch, "", ""],
            "bamboo",
            "black",
        );
    }
    w.sign(
        -186,
        g + 3,
        -38,
        "north",
        ["VINTAGE", "SPIRITS", "& GRILL", "→"],
        "warped",
        "white",
    );
    // The outdoor_seating polygon stops short of the University sidewalk.
    for x in -185..=-172 {
        for z in -41..=-38 {
            w.set(x, g, z, "smooth_stone");
            for h in 1..=4 {
                w.set(x, g + h, z, "air");
            }
            if (z == -41 && !(-182..=-181).contains(&x)) || x == -172 || x == -185 {
                w.set(x, g + 1, z, "iron_bars");
            }
        }
    }
    // Place the plaque beside the gate after paving.
    w.sign(
        -182,
        g + 2,
        -38,
        "north",
        ["529", "University", "Spirits", "& Grill"],
        "warped",
        "white",
    );
    for x in [-184, -178, -174] {
        for dx in -1..=1 {
            for dz in -1..=1 {
                w.set(
                    x + dx,
                    g + 3,
                    -39 + dz,
                    if dx == 0 || dz == 0 {
                        "cyan_wool"
                    } else {
                        "white_wool"
                    },
                );
            }
        }
        w.set(x, g + 1, -39, "spruce_planks");
        w.set(x, g + 2, -39, "oak_fence");
        w.set(x, g + 1, -40, "oak_stairs[facing=north]");
        w.set(x, g + 1, -38, "oak_stairs[facing=south]");
    }
    for x in [-185, -180, -172] {
        w.set(x, g + 1, -41, "flowering_azalea_leaves[persistent=true]");
        w.set(x, g + 2, -41, "potted_red_tulip");
    }
    bar(w, -165, g, -37, 12);
    for x in [-184, -177, -173] {
        table(w, x, g, -33);
    }
}

// 223 N Frances. Daily Cardinal, March 2026, exterior facing Frances.
// Carry the striped awning around the chamfer onto W Johnson.
fn gritty(w: &mut World) {
    let g = w.ground(-199, 90);
    room(
        w,
        g,
        &[
            (84, 84, -197, -186),
            (85, 85, -198, -186),
            (86, 86, -198, -182),
            (87, 87, -198, -178),
            (88, 92, -198, -174),
            (93, 93, -198, -175),
            (94, 100, -199, -175),
            (101, 103, -199, -182),
            (104, 104, -198, -182),
            (105, 105, -196, -182),
            (106, 107, -193, -182),
            (108, 108, -193, -190),
            (109, 109, -191, -190),
        ],
        8,
        |x, h, z| {
            let west = x <= -198;
            let north = z <= 87;
            let pane = if west {
                z % 4 != 0
            } else {
                north && x % 4 != 0
            };
            match h {
                1 if pane => RED,
                2 | 3 | 6 | 7 if pane => GLASS,
                1..=3 if west || north => DARK,
                4 | 8 => CREAM,
                _ => "stripped_spruce_wood",
            }
        },
    );
    door(w, -198, g, 90, "east", "dark_oak");
    for z in 85..=102 {
        let x = if z < 94 { -198 } else { -199 };
        let stripe = if z % 2 == 0 {
            "black_wool"
        } else {
            "white_wool"
        };
        w.set(x - 1, g + 4, z, stripe);
        w.set(x - 2, g + 3, z, stripe);
        if z % 4 == 1 {
            w.set(x - 1, g + 3, z, LIGHT);
        }
    }
    for x in -198..=-186 {
        let stripe = if x % 2 == 0 {
            "black_wool"
        } else {
            "white_wool"
        };
        w.set(x, g + 4, 83, stripe);
        w.set(x, g + 3, 82, stripe);
    }
    // One white loom letter per metre on a red fascia, read southward.
    let letters: [&[&str]; 6] = [
        &[
            "stripe_right",
            "half_horizontal",
            "stripe_left",
            "stripe_top",
            "stripe_bottom",
            "stripe_middle",
        ],
        &[
            "stripe_right",
            "half_horizontal_bottom",
            "stripe_downright",
            "stripe_middle",
            "stripe_top",
            "stripe_left",
        ],
        &["stripe_top", "stripe_center", "stripe_bottom"],
        &["stripe_top", "stripe_center"],
        &["stripe_top", "stripe_center"],
        &[
            "stripe_left",
            "stripe_right",
            "stripe_middle",
            "half_horizontal_bottom",
            "stripe_center",
        ],
    ];
    for (i, letter) in letters.iter().enumerate() {
        let z = 94 + i as i32;
        let layers: Vec<_> = letter
            .iter()
            .map(|&p| {
                (
                    p,
                    if p.starts_with("half_horizontal") {
                        "red"
                    } else {
                        "white"
                    },
                )
            })
            .collect();
        for h in 4..=5 {
            w.set(-200, g + h, z, RED);
        }
        w.banner(-201, g + 5, z, "west", "red", &layers);
    }
    w.sign(
        -199,
        g + 2,
        89,
        "west",
        ["The", "Nitty Gritty", "223", "N Frances"],
        "crimson",
        "white",
    );
    w.sign(
        -192,
        g + 3,
        81,
        "north",
        ["THE", "NITTY GRITTY", "Birthday Bar", ""],
        "crimson",
        "white",
    );
    w.sign(
        -201,
        g + 3,
        91,
        "west",
        ["BURGERS", "BIRTHDAYS", "BEER", ""],
        "dark_oak",
        "white",
    );
    bar(w, -186, g, 88, 14);
    for z in [87, 94, 98, 102] {
        for x in [-195, -191] {
            table(w, x, g, z);
        }
    }
    for z in [90, 94, 98] {
        table(w, -179, g, z);
    }
    for x in -195..=-191 {
        w.set(x, g + 1, 90, "dark_oak_planks");
        w.set(
            x,
            g + 2,
            90,
            if x % 2 == 0 {
                "cake"
            } else {
                "red_candle[lit=true]"
            },
        );
    }
}

pub fn detail(w: &mut World) {
    wandos(w);
    vintage(w);
    gritty(w);
}
