//! South side of King Street, 107–117. OSM ways.jsonl and tile 306771.
//! Marquee and box office: Downtown Madison's Majestic Theatre photograph.
//! Bill: majesticmadison.com/event/emily-ann-roberts/ (July 30, 2026).
use crate::World;

const BRASS: &str = "cut_copper";
const DARK: &str = "polished_blackstone";
const CREAM: &str = "smooth_sandstone";
const BULB: &str = "ochre_froglight";
const GLASS: &str = "gray_stained_glass";

fn front(w: &mut World, x: f64, y: f64, z: i32, size: [f32; 2], text: &str, color: &str) {
    w.inscription(
        [x, y, z as f64 - 0.035],
        [180., 0.],
        size,
        text,
        color,
        false,
    );
}

pub fn detail(w: &mut World) {
    // The retail block steps down the grade toward Doty.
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
            "warped_planks",
            "#B5FEFF",
        ),
    ] {
        let g = w.ground(door, z - 2);
        let ice = lo == 1025;
        let top = if ice { 14 } else { 10 };
        let mid = (lo + hi + 1) as f64 / 2.;
        for x in lo..=hi {
            let edge = x == lo || x == hi;
            let entry = x == door || x == door - 1;
            for d in -2..=9 {
                for h in 0..=top {
                    let block = if d < 0 {
                        if d == -1 && (h == top || h == 5 || h == 9 && ice) {
                            "smooth_sandstone_slab[type=top]"
                        } else if h == 0 {
                            "smooth_stone"
                        } else if h <= 4 || d == -1 {
                            "air"
                        } else {
                            continue;
                        }
                    } else if h == 0 {
                        "spruce_planks"
                    } else if d == 0 {
                        match h {
                            1..=3 if entry => "air",
                            1..=3 if edge => DARK,
                            1 => trim,
                            2..=3 => "glass",
                            4 => trim,
                            5 => CREAM,
                            _ if h == top => "cut_sandstone",
                            _ if !edge && (x - lo) % 3 != 0 && matches!(h,6..=8|10..=12) => GLASS,
                            _ if ice => "mud_bricks",
                            _ => "smooth_sandstone",
                        }
                    } else if h > 5 {
                        continue;
                    } else if edge || d == 9 {
                        "bricks"
                    } else if h == 5 {
                        if d % 4 == 2 && (x - door).abs() == 2 {
                            BULB
                        } else {
                            "dark_oak_planks"
                        }
                    } else if d == 6 && x < hi - 2 && h == 1 {
                        "barrel[facing=up]"
                    } else if d == 6 && x < hi - 2 && h == 2 {
                        if ice { "glass" } else { "dark_oak_slab" }
                    } else if d == 3 && x == lo + 2 && h == 1 {
                        "spruce_fence"
                    } else if d == 3 && x == lo + 2 && h == 2 {
                        "light_weighted_pressure_plate"
                    } else if d == 3 && x == lo + 1 && h == 1 {
                        "spruce_stairs[facing=west]"
                    } else {
                        "air"
                    };
                    w.set(x, g + h, z + d, block);
                }
            }
        }
        front(
            w,
            mid,
            g as f64 + 4.12,
            z,
            [if ice { 3.4 } else { 4. }, 3.],
            name,
            color,
        );
        if ice {
            front(w, 1027., g as f64 + 3.2, z, [1.9, 1.9], "ICE CREAM", color);
        }
    }
    let g = w.ground(1018, -179);
    auditorium(w, g);
    marquee(w, g);
}

fn auditorium(w: &mut World, g: i32) {
    // Integer scanlines of the dogleg. Leave the exterior of the Cantwell
    // Building intact along the southwest party wall.
    for z in -175..=-145 {
        let left = 1012.max(1169 + z);
        let right = if z < -161 {
            1024
        } else {
            (1184 + z).min(879 - z)
        };
        for x in left..=right {
            let a = (x - 1018i32).abs();
            let side = x == left || x == right;
            let stage = x + z >= 869;
            let ceiling = if z <= -168 { 15 } else { 10 };
            for h in 0..=ceiling {
                let b = if h == 0 {
                    "dark_oak_planks"
                } else if z == -175 {
                    match h {
                        1..=3 if a == 2 || a == 3 => "air",
                        1..=3 if a == 6 => CREAM,
                        1 => DARK,
                        2..=3 if a == 5 => GLASS,
                        2..=3 if a <= 1 => "glass",
                        2..=3 => "dark_oak_planks",
                        4 => CREAM,
                        5..=8 if a <= 3 && (h < 8 || a <= 2) => GLASS,
                        9 | 14 | 15 => CREAM,
                        10..=13 if matches!(a, 1 | 3) => "red_terracotta",
                        _ if a >= 5 && h % 2 == 0 => "cut_sandstone",
                        _ => "bricks",
                    }
                } else if side || x + z >= 878 {
                    if stage {
                        "red_wool"
                    } else if h == 3 && z % 4 == 0 {
                        BULB
                    } else {
                        "dark_oak_planks"
                    }
                } else if h == ceiling {
                    if x % 4 == 2 && z % 4 == 0 { BULB } else { DARK }
                } else if z == -168 && h >= 10 {
                    "bricks"
                } else if z <= -169 && h == 5 {
                    "dark_oak_planks"
                } else if z == -169 && h == 6 {
                    "iron_bars"
                } else if z <= -173 && a <= 1 && h == 1 {
                    BRASS
                } else if z <= -173 && a <= 1 && h == 2 && (a == 1 || z == -173) {
                    "glass"
                } else if stage && h == 1 {
                    DARK
                } else if x + z == 870 && matches!(x, 1021 | 1027) && h <= 4 {
                    "black_concrete"
                } else if x + z == 875 && h == 2 && x % 2 == 0 {
                    "note_block"
                } else if (869..=870).contains(&(x + z)) && h == 8 {
                    "iron_bars"
                } else if x + z == 869 && h == 7 && x % 2 == 0 {
                    "pearlescent_froglight"
                } else if z >= -166 && x + z < 866 && h == 1 && !side {
                    "red_carpet"
                } else {
                    "air"
                };
                w.set(x, g + h, z, b);
            }
        }
    }
}

fn marquee(w: &mut World, g: i32) {
    for x in 1012..=1024 {
        let a = (x - 1018i32).abs();
        // Clear the generic frontage and the OSM projection beneath the sign.
        for z in -178..=-176 {
            w.set(x, g, z, "smooth_stone");
            for h in 1..=16 {
                w.set(x, g + h, z, "air");
            }
        }
        for h in 1..=16 {
            let block = match h {
                1 if a <= 1 => BRASS,
                2 if a <= 1 => "glass",
                3 if a <= 1 => CREAM,
                8 if a == 3 => CREAM,
                9 | 15 => "smooth_sandstone_slab[type=top]",
                10 | 14 if a <= 3 => "cut_sandstone",
                11..=13 if a <= 4 && a % 2 == 0 => "bricks",
                16 if x % 2 == 0 => "sandstone_slab",
                _ => continue,
            };
            w.set(x, g + h, -176, block);
        }
        if a > 4 {
            continue;
        }
        let nose = if a == 4 { -177 } else { -178 };
        for z in nose..=-176 {
            for h in 4..=6 {
                let b = if h == 4 {
                    if z == nose { "red_concrete" } else { BULB }
                } else if z == nose || a == 4 {
                    "pearlescent_froglight"
                } else {
                    CREAM
                };
                w.set(x, g + h, z, b);
            }
        }
        w.set(x, g + 7, nose, "red_concrete");
        if a == 4 {
            w.set(x, g + 7, -176, "red_concrete");
        }
    }
    let y = g as f64;
    for x in [1013, 1023] {
        w.set(x, g + 2, -175, "red_terracotta");
        w.set(x, g + 3, -175, DARK);
        front(
            w,
            x as f64 + 0.5,
            y + 3.28,
            -175,
            [0.95, 1.55],
            "JUL 30",
            "#FFF2CC",
        );
        front(
            w,
            x as f64 + 0.5,
            y + 2.35,
            -175,
            [0.83, 1.28],
            "8 PM",
            "#FFF2CC",
        );
    }
    front(
        w,
        1018.5,
        y + 7.04,
        -178,
        [4.25, 3.65],
        "MAJESTIC",
        "#FFF1B6",
    );
    front(
        w,
        1018.5,
        y + 6.13,
        -178,
        [2.25, 2.7],
        "EMILY ANN ROBERTS",
        "#641E20",
    );
    front(
        w,
        1018.5,
        y + 5.18,
        -178,
        [2.15, 2.35],
        "JUL 30   •   8 PM",
        "#641E20",
    );
    front(
        w,
        1018.5,
        y + 3.22,
        -176,
        [1.8, 1.8],
        "BOX OFFICE",
        "#701F18",
    );
    for (x, yaw) in [(1013.96, 90.), (1023.04, -90.)] {
        w.inscription(
            [x, y + 7.18, -176.],
            [yaw, 0.],
            [1.24, 2.25],
            "MAJESTIC",
            "#FFE4A3",
            true,
        );
    }
}
