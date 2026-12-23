//! 1301 Regent. Family Destinations Guide's patio and lounge photos
//! (familydestinationsguide.com/bookstore-bar-wisconsin/) and the curved
//! bar and planted skylight at leopoldsmadison.com/barcaffe.
use super::{CREAM, FRAME, LIGHT, World};

const WALNUT: &str = "dark_oak_planks";
const PLANT: &str = "azalea_leaves[persistent=true]";

pub(super) fn detail(w: &mut World) {
    let g = w.ground(-1183, 548);
    // Retain the rear glazing at 562 and stop at the party wall with Fabiola's.
    for x in -1194..=-1181 {
        for z in 545..=561 {
            let patio = z < 549;
            let wall = x == -1194 || x == -1181;
            for y in w.ground(x, z).min(g) - 1..g {
                w.set(x, y, z, "stone_bricks");
            }
            w.set(
                x,
                g,
                z,
                if patio {
                    "smooth_stone"
                } else {
                    "spruce_planks"
                },
            );
            for h in 1..=3 {
                let block = if patio {
                    "air"
                } else if wall {
                    "bricks"
                } else if z == 549 {
                    match x {
                        -1183 => "air",
                        -1190 | -1184 => "bricks",
                        -1182 => FRAME,
                        _ if h == 1 => CREAM,
                        _ => "glass_pane[east=true,west=true]",
                    }
                } else {
                    "air"
                };
                w.set(x, g + h, z, block);
            }
            if !patio {
                let beam = matches!(z, 549 | 554 | 560);
                w.set(x, g + 4, z, if beam || wall { WALNUT } else { CREAM });
            }
        }
    }
    patio(w, g);
    stacks(w, g);
    cafe(w, g);
}

fn patio(w: &mut World, g: i32) {
    for x in -1194..=-1181 {
        w.set(x, g + 5, 549, "bricks");
        w.set(
            x,
            g + 5,
            548,
            if x % 3 == 0 {
                "light_blue_wool"
            } else {
                "cyan_wool"
            },
        );
        w.set(x, g + 4, 548, "cyan_wool");
        w.set(x, g + 4, 547, "cyan_concrete");
        if x % 3 == 0 {
            w.set(x, g + 3, 548, "lantern[hanging=true]");
        }
    }
    w.inscription(
        [-1187., g as f64 + 4.07, 546.96],
        [180., 0.],
        [4.1, 3.65],
        "LEOPOLD'S",
        "#FFF6D7",
        true,
    );
    for (h, half) in [(1, "lower"), (2, "upper")] {
        w.set(
            -1183,
            g + h,
            549,
            &format!("spruce_door[facing=south,half={half},open=true]"),
        );
    }
    w.set(-1183, g + 3, 549, "glass");
    w.sign(
        -1182,
        g + 2,
        548,
        "north",
        ["1301", "Books", "Bar", "Caffè"],
        "dark_oak",
        "white",
    );

    for x in -1194..=-1185 {
        if matches!(x, -1194 | -1189 | -1185) {
            w.set(x, g + 1, 545, "composter");
            w.set(x, g + 2, 545, PLANT);
        } else {
            w.set(x, g + 1, 545, "birch_fence[east=true,west=true]");
        }
    }
    for x in [-1192, -1187] {
        w.set(x - 1, g + 1, 546, "mangrove_stairs[facing=west]");
        w.set(x + 1, g + 1, 546, "mangrove_stairs[facing=east]");
        w.set(x, g + 1, 546, "spruce_slab[type=top]");
        w.set(x, g + 2, 546, "potted_red_tulip");
    }
    // A folded parasol at the patio edge leaves the door and aisle unobstructed.
    w.set(-1194, g + 1, 546, "dark_oak_fence");
    w.set(-1194, g + 2, 546, "warped_fence");
    w.set(-1194, g + 3, 546, "warped_fence");
    w.set(-1194, g + 4, 546, "warped_slab");
}

fn stacks(w: &mut World, g: i32) {
    // Long wall, low window displays, then two short freestanding ranges.
    for z in 550..=561 {
        for h in 1..=3 {
            w.set(
                -1193,
                g + h,
                z,
                if matches!(z, 554 | 559) {
                    "stripped_dark_oak_log"
                } else {
                    "bookshelf"
                },
            );
        }
    }
    for x in [-1192, -1191, -1188, -1187, -1186] {
        w.set(x, g + 1, 550, "bookshelf");
    }
    w.set(-1191, g + 2, 550, "potted_fern");
    w.set(-1186, g + 2, 550, "lantern");
    for x in [-1190, -1187] {
        for z in 553..=555 {
            for h in 1..=2 {
                w.set(x, g + h, z, "bookshelf");
            }
            w.set(x, g + 3, z, "dark_oak_slab");
        }
        w.set(x, g + 1, 552, "lectern[facing=north]");
    }
    for x in -1184..=-1182 {
        for z in 550..=554 {
            w.set(
                x,
                g,
                z,
                if x == -1183 {
                    "red_wool"
                } else {
                    "red_terracotta"
                },
            );
        }
    }
    // Reading corner opposite the bar, under the rear windows.
    for x in -1192..=-1189 {
        w.set(x, g + 1, 561, "mangrove_stairs[facing=south]");
        w.set(x, g, 559, "red_wool");
        w.set(x, g, 560, "red_wool");
    }
    w.set(-1191, g + 1, 559, "smooth_quartz_slab[type=top]");
    w.set(-1191, g + 2, 559, "flower_pot");
    w.set(-1189, g + 1, 559, "mangrove_stairs[facing=east]");
    w.set(-1192, g + 1, 558, WALNUT);
    w.set(-1192, g + 2, 558, "lantern");
}

fn cafe(w: &mut World, g: i32) {
    // Skylight cuts through the stepped stone roof over the central aisle.
    for z in 556..=558 {
        for x in [-1189, -1185] {
            w.set(x, g + 5, z, WALNUT);
        }
    }
    for x in -1188..=-1186 {
        for z in 556..=558 {
            w.set(x, g + 4, z, "air");
            w.set(x, g + 5, z, "air");
            w.set(x, g + 6, z, "glass");
        }
        for z in [555, 559] {
            w.set(x, g + 5, z, WALNUT);
            w.set(x, g + 4, z, PLANT);
        }
    }
    for (x, z) in [
        (-1191, 551),
        (-1186, 552),
        (-1191, 556),
        (-1190, 560),
        (-1184, 557),
        (-1184, 560),
    ] {
        w.set(x, g + 3, z, "lantern[hanging=true]");
    }

    // Glossy blue tile and brass lighting above the back bar.
    for z in 556..=561 {
        w.set(-1182, g + 1, z, "barrel[facing=west]");
        w.set(-1181, g + 2, z, "light_blue_glazed_terracotta[facing=west]");
        w.set(-1181, g + 3, z, if z % 2 == 0 { LIGHT } else { WALNUT });
        w.set(-1182, g + 3, z, "dark_oak_slab[type=top]");
    }
    // A pair of taps and real vanilla bottle shelves behind the counter.
    for z in [557, 558] {
        w.set(-1182, g + 2, z, "tripwire_hook[facing=west]");
        w.set(-1182, g + 3, z, WALNUT);
    }
    for (z, items) in [
        (556, ["glass_bottle", "honey_bottle", "glass_bottle"]),
        (559, ["honey_bottle", "honey_bottle", "glass_bottle"]),
        (560, ["glass_bottle", "bowl", "bowl"]),
    ] {
        w.shelf([-1182, g + 2, z], "west", "dark_oak", items);
    }
    w.set(-1182, g + 2, 561, "potted_fern");
    w.inscription(
        [-1182.02, g as f64 + 3.21, 558.],
        [90., 0.],
        [1.1, 1.25],
        "BAR & CAFFÈ",
        "#ffe7af",
        false,
    );
    for z in 556..=560 {
        w.set(-1185, g + 1, z, "stripped_dark_oak_wood");
        if z % 2 == 0 {
            w.set(-1186, g + 1, z, "acacia_slab[type=top]");
        }
    }
    for x in [-1184, -1183] {
        w.set(x, g + 1, 561, "stripped_dark_oak_wood");
    }
    w.set(-1185, g + 2, 557, "cake");
    w.set(-1185, g + 2, 560, "brewing_stand");
    // Leave the east end open so staff can step behind the counter.
    w.set(-1184, g + 1, 555, "stripped_dark_oak_wood");
    w.set(-1184, g + 2, 555, "potted_flowering_azalea_bush");
}
