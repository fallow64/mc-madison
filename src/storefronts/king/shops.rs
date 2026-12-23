//! King Street shop bays. Keep the two different floor levels at the party
//! walls, with continuous stone courses framing each change in storefront.
use super::{BULB, CREAM, DARK, World, front};

const PANE: &str = "glass_pane[east=true,west=true]";
const PENDANT: &str = "lantern[hanging=true]";

pub(super) fn detail(w: &mut World) {
    for (lo, hi, z, door, name, trim, color) in [
        (987, 999, -176, 993, "ancora", "dark_prismarine", "#FFF2D5"),
        (
            1000,
            1011,
            -175,
            1006,
            "Oz by Oz",
            "dark_oak_planks",
            "#FFBE75",
        ),
        (
            1025,
            1032,
            -174,
            1029,
            "GOOD NEWS",
            "oxidized_cut_copper",
            "#E8FFF6",
        ),
    ] {
        let g = w.ground(door, z - 2);
        let ice = lo == 1025;
        let top = if ice { 14 } else { 10 };
        let brick = match lo {
            987 => CREAM,
            1000 => "bricks",
            _ => "mud_bricks",
        };
        for x in lo..=hi {
            let edge = x == lo || x == hi;
            let entry = x == door || x == door - 1;
            let pier = x == door - 2 || x == door + 1;
            let bracket = x == door - 4 || x == door + 3;
            let sash = !edge && (x - lo) % 3 != 0;
            for d in -2..=9 {
                for h in 0..=top {
                    let b = if d < 0 {
                        match h {
                            0 => "smooth_stone",
                            5 if d == -1 => "smooth_sandstone_slab[type=top]",
                            _ if d == -1 && h == top => "smooth_sandstone_slab",
                            _ if d == -1 && h == top - 1 && !sash => {
                                "smooth_sandstone_stairs[facing=south,half=top]"
                            }
                            9 if d == -1 && ice => "smooth_sandstone_slab[type=top]",
                            4 if d == -1 && (edge || bracket) => "polished_blackstone_bricks",
                            3 if d == -1 && bracket => PENDANT,
                            _ if d == -1 || h <= 4 => "air",
                            _ => continue,
                        }
                    } else if h == 0 {
                        "spruce_planks"
                    } else if d == 0 {
                        match h {
                            1..=3 if entry => "air",
                            1..=3 if edge => DARK,
                            1..=3 if pier => trim,
                            1 | 4 => trim,
                            2..=3 => PANE,
                            5 => CREAM,
                            _ if h == top => "cut_sandstone",
                            6..=8 | 10..=12 if sash => {
                                "light_gray_stained_glass_pane[east=true,west=true]"
                            }
                            _ => brick,
                        }
                    } else if h > 5 {
                        // Build actual shallow rooms behind the upper sash windows.
                        if d > 5 {
                            continue;
                        }
                        if edge || d == 5 {
                            brick
                        } else if h == top || h == 9 || h == 13 {
                            "dark_oak_planks"
                        } else {
                            "air"
                        }
                    } else if edge || d == 9 {
                        "bricks"
                    } else if h == 5 {
                        if d == 6 && (x - door).abs() == 2 {
                            BULB
                        } else {
                            "dark_oak_planks"
                        }
                    } else if d == 1 && pier {
                        trim
                    } else {
                        "air"
                    };
                    w.set(x, g + h, z + d, b);
                }
            }
            if sash && (x - lo) % 3 == 1 && x < hi - 1 {
                for floor in (5..top - 1).step_by(4) {
                    upstairs(w, x, g + floor, z, (x - lo) / 3 + floor / 4 + lo);
                }
            }
        }
        front(
            w,
            (lo + hi + 1) as f64 / 2.,
            g as f64 + 4.10,
            z,
            [if ice { 3.55 } else { 4. }, 3.],
            name,
            color,
        );
        match lo {
            987 => ancora(w, g, z),
            1000 => oz(w, g, z),
            _ => good_news(w, g, z),
        }
    }
}

fn upstairs(w: &mut World, x: i32, y: i32, z: i32, bay: i32) {
    // A window desk, a reading chair, or a dark bay behind drawn curtains.
    match bay % 3 {
        0 => {
            w.set(x, y + 1, z + 1, "spruce_slab[type=top]");
            w.set(x, y + 2, z + 1, "lantern");
            w.set(x, y + 1, z + 2, "spruce_stairs[facing=south]");
            w.set(x, y + 1, z + 4, "bookshelf");
            w.set(x, y + 2, z + 4, "bookshelf");
        }
        1 => {
            w.set(x, y + 1, z + 2, "mangrove_stairs[facing=south]");
            w.set(x, y + 3, z + 3, PENDANT);
        }
        _ => {
            for h in 1..=3 {
                w.set(x, y + h, z + 1, "brown_wool");
            }
        }
    }
}

fn pendant(w: &mut World, x: i32, g: i32, z: i32) {
    w.set(x, g + 4, z, "iron_chain[axis=y]");
    w.set(x, g + 3, z, PENDANT);
}

fn table(w: &mut World, x: i32, g: i32, z: i32, top: &str) {
    w.set(x - 1, g + 1, z, "spruce_stairs[facing=west]");
    w.set(x, g + 1, z, "dark_oak_slab[type=top]");
    w.set(x + 1, g + 1, z, "spruce_stairs[facing=east]");
    w.set(x, g + 2, z, top);
    pendant(w, x, g, z);
}

fn ancora(w: &mut World, g: i32, z: i32) {
    // Morning light on the two window tables, then a runner to the till.
    table(w, 989, g, z + 2, "potted_white_tulip");
    table(w, 996, g, z + 2, "flower_pot");
    for x in 992..=993 {
        for d in 1..=4 {
            w.set(x, g + 1, z + d, "cyan_carpet");
        }
    }
    for x in 988..=995 {
        w.set(x, g + 1, z + 6, "stripped_spruce_log[axis=y]");
        w.set(x, g + 1, z + 8, "barrel[facing=north]");
        w.set(x, g + 3, z + 9, "black_concrete");
        w.set(x, g + 4, z + 9, "black_concrete");
    }
    // Espresso machine and grinder, register, and a glass-fronted pastry case.
    for (x, b) in [
        (988, "smoker[facing=north]"),
        (989, "polished_andesite"),
        (990, "flower_pot"),
        (992, "lectern[facing=north]"),
        (993, "cake"),
        (994, "cake[bites=2]"),
        (995, "cake[bites=4]"),
    ] {
        w.set(x, g + 2, z + 6, b);
    }
    for x in 993..=995 {
        w.set(x, g + 2, z + 5, PANE);
        w.set(x, g + 1, z + 5, "spruce_planks");
        w.set(x, g + 3, z + 6, "glass");
    }
    for x in [988, 989, 990, 995] {
        w.set(x, g + 2, z + 8, "decorated_pot");
    }
    for (x, line) in [(990., "ESPRESSO"), (994., "COLD BREW")] {
        front(w, x, g as f64 + 3.69, z + 9, [1.95, 2.15], line, "#FFEDD0");
    }
    // Low banquette and a leafy corner behind the window.
    for d in 5..=7 {
        w.set(998, g + 1, z + d, "warped_stairs[facing=east]");
    }
    w.set(997, g + 1, z + 6, "dark_oak_slab[type=top]");
    w.set(997, g + 2, z + 6, "lantern");
    w.set(998, g + 1, z + 2, "composter");
    w.set(998, g + 2, z + 2, "azalea_leaves[persistent=true]");
}

fn oz(w: &mut World, g: i32, z: i32) {
    // Green strands to the left of the doorway and amber pendants as in
    // the bar's oz_space4 photograph.
    for x in 1001..=1003 {
        for h in 2..=3 {
            w.set(
                x,
                g + h,
                z + 1,
                "green_stained_glass_pane[east=true,west=true]",
            );
        }
    }
    table(w, 1008, g, z + 2, "potted_fern");
    for x in [1002, 1005, 1008] {
        pendant(w, x, g, z + 5);
    }
    for x in 1001..=1008 {
        w.set(x, g + 1, z + 6, "dark_oak_planks");
        w.set(x, g + 1, z + 8, "barrel[facing=north]");
        w.set(
            x,
            g + 2,
            z + 8,
            if x % 2 == 0 {
                "brewing_stand"
            } else {
                "flower_pot"
            },
        );
        w.set(x, g + 3, z + 8, "dark_oak_slab[type=top]");
        w.set(
            x,
            g + 4,
            z + 8,
            if x % 3 == 0 {
                "lantern"
            } else {
                "decorated_pot"
            },
        );
    }
    for x in [1002, 1004, 1006] {
        w.set(x, g + 1, z + 4, "mangrove_stairs[facing=north]");
    }
    w.set(1001, g + 1, z + 3, "jukebox");
    w.set(1001, g + 1, z + 2, "bookshelf");
    w.set(1001, g + 2, z + 2, "bookshelf");
    w.set(1001, g + 3, z + 2, "lantern");
}

fn good_news(w: &mut World, g: i32, z: i32) {
    for (x, flavor) in [
        (1026, "brown_concrete"),
        (1027, "pink_concrete"),
        (1028, "white_concrete"),
        (1029, "lime_terracotta"),
    ] {
        w.set(x, g + 1, z + 5, flavor);
        w.set(x, g + 2, z + 5, "glass");
        w.set(x, g + 1, z + 8, "smooth_quartz");
    }
    front(
        w,
        1028.,
        g as f64 + 1.21,
        z + 5,
        [2.1, 2.1],
        "ICE CREAM",
        "#173D35",
    );
    w.set(1026, g + 2, z + 8, "cake");
    w.set(1029, g + 2, z + 8, "flower_pot");
    for x in [1026, 1031] {
        pendant(w, x, g, z + 2);
        w.set(x, g + 1, z + 2, "warped_slab[type=top]");
        w.set(x, g + 2, z + 2, "potted_pink_tulip");
        w.set(x, g + 1, z + 3, "birch_stairs[facing=south]");
    }
}
