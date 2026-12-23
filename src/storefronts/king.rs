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

mod dane;
mod shops;

pub fn detail(w: &mut World) {
    dane::detail(w);
    shops::detail(w);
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
        for z in -179..=-176 {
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
        // A deep square-ended light box like the one seen from the sidewalk
        // in secondcropcreative.com/music/mike-doughty. Keep the entire
        // ticket queue clear below a row of recessed lamps.
        for z in -179..=-176 {
            let rim = z == -179 || a == 4;
            let soffit = if rim {
                "mangrove_slab[type=top]"
            } else if a % 2 == 1 && z != -177 {
                BULB
            } else {
                "smooth_quartz_slab[type=top]"
            };
            w.set(x, g + 4, z, soffit);
            for h in 5..=6 {
                w.set(
                    x,
                    g + h,
                    z,
                    if rim { "pearlescent_froglight" } else { CREAM },
                );
            }
            if rim {
                w.set(x, g + 7, z, "red_concrete");
            }
        }
    }
    // Brass-framed ticket hatch and a pair of globe sconces on the piers.
    w.set(1018, g + 2, -176, "air");
    w.set(1018, g + 2, -175, "air");
    for x in [1012, 1024] {
        w.set(x, g + 4, -176, "polished_blackstone_slab[type=top]");
        w.set(x, g + 5, -176, BULB);
        w.set(x, g + 6, -176, "polished_blackstone_slab");
    }
    for x in 1015..=1021 {
        let a = (x - 1018i32).abs();
        for h in 6..=8 {
            if h < 8 || a <= 2 {
                let pane = if a == 2 && h < 8 {
                    "dark_oak_planks"
                } else {
                    "light_gray_stained_glass_pane[east=true,west=true]"
                };
                w.set(x, g + h, -175, pane);
            }
        }
        if a == 3 {
            w.set(x, g + 8, -174, BULB);
            for h in 6..=8 {
                w.set(x, g + h, -173, "red_wool");
            }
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
        -179,
        [5.65, 3.65],
        "MAJESTIC",
        "#FFF1B6",
    );
    front(
        w,
        1018.5,
        y + 6.13,
        -179,
        [2.25, 2.7],
        "EMILY ANN ROBERTS",
        "#641E20",
    );
    front(
        w,
        1018.5,
        y + 5.18,
        -179,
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
        for (h, size, line, ink) in [
            (7.08, [2.72, 3.35], "MAJESTIC", "#FFF1B6"),
            (6.12, [1.86, 2.65], "EMILY ANN", "#641E20"),
            (5.14, [1.68, 2.5], "ROBERTS 7/30", "#641E20"),
        ] {
            w.inscription([x, y + h, -177.], [yaw, 0.], size, line, ink, false);
        }
    }
}
