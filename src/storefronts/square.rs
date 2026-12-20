//! Pinckney storefronts and the Mifflin side of Capitol Hill Apartments.
use crate::World;

const DARK: &str = "polished_blackstone";
const LIGHT: &str = "ochre_froglight";
const WHITE: &str = "smooth_quartz";

#[derive(Clone, Copy, PartialEq)]
enum Front {
    Old,
    Heritage,
    Plaza,
}
use Front::*;

impl Front {
    // u runs left to right from the sidewalk, d into the dining room.
    // One cardinal step changes both coordinates by one. Keeping both
    // parities fills the returns of the sawtooth windows and cornices.
    fn pos(self, u: i32, d: i32) -> (i32, i32) {
        debug_assert_eq!((u + d) % 2, 0);
        let (x, z) = ((u + d) / 2, (u - d) / 2);
        match self {
            Old => (789 + x, -366 + z),
            Heritage => (823 + x, -423 - z),
            Plaza => (897 + x, -255 + z),
        }
    }

    fn build(self, w: &mut World) {
        let (width, height, door, pier, wood) = match self {
            Old => (18, 5, 6, "smooth_sandstone", "dark_oak"),
            Heritage => (24, 5, 20, "bricks", "spruce"),
            Plaza => (42, 9, 20, WHITE, "birch"),
        };
        let (x, z) = self.pos(door, 0);
        let g = w.ground(x, z);
        let put = |w: &mut World, u, d, h, block: &str| {
            let (x, z) = self.pos(u, d);
            w.set(x, g + h, z, block);
        };
        let face = if self == Heritage { "north" } else { "south" };
        let sign = |w: &mut World, u, d, h, lines| {
            let (x, z) = self.pos(u, d);
            w.sign(
                x,
                g + h,
                z,
                face,
                lines,
                "dark_oak",
                if self == Old { "yellow" } else { "white" },
            );
        };

        for u in 0..=width {
            // Twin projecting glass bays flank the shared plaza entrance.
            let front = if self == Plaza {
                -(u.min(width - u).min((u - door).abs() - 2).clamp(0, 4))
            } else {
                0
            };
            let outside = match self {
                Old => -7,
                Heritage => -4,
                Plaza => -8,
            };
            for d in outside..=14 {
                if (u + d) % 2 != 0 {
                    continue;
                }
                let (x, z) = self.pos(u, d);
                if d < front {
                    if matches!(
                        w.get(x, w.ground(x, z), z),
                        "gray_concrete" | "white_concrete" | "yellow_concrete"
                    ) {
                        continue;
                    }
                    put(w, u, d, 0, "smooth_stone");
                    for h in 1..=4 {
                        put(w, u, d, h, "air");
                    }
                    if self == Heritage && u > 2 && u < 18 {
                        if d >= -2 {
                            put(w, u, d, 4, "black_wool");
                        }
                        if d == -3 {
                            put(w, u, d, 4, "black_wool");
                            put(w, u, d, 3, "polished_blackstone_slab[type=top]");
                        }
                    } else if self == Old && (5..=7).contains(&u) && d >= -2 {
                        put(w, u, d, 3, "red_wool");
                    }
                    continue;
                }
                let edge = u == 0 || u == width || d == 14;
                let post = match self {
                    Old => matches!(u, 4 | 8 | 16),
                    Heritage => matches!(u, 2 | 10 | 18 | 22),
                    Plaza => u % 6 == 0 || u == 22,
                };
                for h in 0..=height {
                    let block = if h == 0 {
                        match self {
                            Old if d % 2 == 0 => "polished_diorite",
                            Old => "polished_andesite",
                            Heritage => "spruce_planks",
                            Plaza => "smooth_sandstone",
                        }
                    } else if h == height {
                        if d <= front + 1 {
                            pier
                        } else if d % 6 == 0 && u % 6 == 0 {
                            LIGHT
                        } else if self == Plaza {
                            WHITE
                        } else {
                            "dark_oak_planks"
                        }
                    } else if edge {
                        if d == 14 && h == 3 && u > 3 && u < width - 3 {
                            "bookshelf"
                        } else {
                            pier
                        }
                    } else if d == front {
                        if self == Plaza {
                            if post || h == 4 || h == 8 {
                                "polished_diorite"
                            } else {
                                "light_blue_stained_glass"
                            }
                        } else if h == 4 {
                            DARK
                        } else if post {
                            pier
                        } else if h == 1 || u == 12 && self == Old {
                            "dark_oak_planks"
                        } else {
                            "glass"
                        }
                    } else {
                        "air"
                    };
                    put(w, u, d, h, block);
                }
            }
        }
        for (h, half) in [(1, "lower"), (2, "upper")] {
            put(
                w,
                door,
                0,
                h,
                &format!("{wood}_door[facing={face},half={half}]"),
            );
        }
        put(
            w,
            door,
            -2,
            1,
            if self == Plaza {
                "cyan_carpet"
            } else {
                "red_carpet"
            },
        );
        // Back bar, illuminated bottle shelves and stools.
        for u in (4..width - 2).step_by(2) {
            put(w, u, 12, 1, "barrel");
            put(
                w,
                u,
                12,
                2,
                if u % 6 == 0 {
                    "brewing_stand"
                } else {
                    "flower_pot"
                },
            );
            put(w, u, 12, 3, "spruce_slab[type=top]");
            put(
                w,
                u,
                8,
                1,
                if self == Plaza {
                    "calcite"
                } else {
                    "dark_oak_planks"
                },
            );
            put(w, u, 8, 2, "polished_granite_slab");
            if u % 4 == 0 {
                put(w, u, 6, 1, "spruce_stairs[facing=west]");
            }
        }
        let table = |w: &mut World, u, d, outside| {
            let (x, z) = self.pos(u, d);
            let chairs = if outside {
                "acacia"
            } else if self == Old {
                "crimson"
            } else {
                "dark_oak"
            };
            for (a, f) in [(-1, "west"), (1, "east")] {
                w.set(x + a, g + 1, z, &format!("{chairs}_stairs[facing={f}]"));
            }
            put(w, u, d, 1, "dark_oak_fence");
            put(
                w,
                u,
                d,
                2,
                if self == Heritage {
                    "spruce_pressure_plate"
                } else {
                    "white_carpet"
                },
            );
            if !outside {
                for h in 4..height {
                    put(w, u, d, h, "iron_bars");
                }
                put(w, u, d, 3, "lantern[hanging=true]");
            }
        };
        for u in (4..width - 1).step_by(4) {
            if (u - door).abs() > 2 {
                table(w, u, 4, false);
            }
        }
        match self {
            Old => {
                for u in (0..=18).step_by(2) {
                    put(
                        w,
                        u,
                        0,
                        4,
                        if u == 0 || u == 18 {
                            "gold_block"
                        } else {
                            DARK
                        },
                    );
                    put(w, u, -2, 5, "cut_sandstone_slab");
                    put(w, u, -2, 4, DARK);
                    put(
                        w,
                        u,
                        -2,
                        3,
                        if u == 2 || u == 16 {
                            "lantern[hanging=true]"
                        } else if u == 6 {
                            "red_wool"
                        } else {
                            "air"
                        },
                    );
                }
                for u in (1..18).step_by(2) {
                    put(w, u, -1, 4, DARK);
                }
                for (u, label) in [(5, "THE"), (9, "OLD"), (13, "FASHIONED")] {
                    sign(w, u, -3, 4, ["", label, "", ""]);
                }
                sign(
                    w,
                    9,
                    -1,
                    2,
                    ["23 N Pinckney", "The Old", "Fashioned", "Fish Fry"],
                );
                for u in [2, 12, 16] {
                    table(w, u, -4, true);
                }
            }
            Heritage => {
                sign(w, 9, -3, 4, ["", "HERITAGE", "TAVERN", ""]);
                sign(
                    w,
                    19,
                    -1,
                    2,
                    ["Heritage", "Tavern", "131 E Mifflin", "Dinner"],
                );
                for u in [4, 8, 12, 16] {
                    table(w, u, -2, true);
                }
                for u in [18, 22] {
                    put(w, u - 1, -1, 4, "smooth_sandstone");
                    put(w, u, -2, 4, "smooth_sandstone");
                    put(w, u, -2, 3, "lantern[hanging=true]");
                }
            }
            Plaza => {
                // Staggered brass pendants behind the double-height glass.
                for u in [6, 10, 14, 26, 30, 34, 38] {
                    let drop = if u % 8 == 2 { 5 } else { 6 };
                    for h in drop + 1..9 {
                        put(w, u, 0, h, "iron_bars");
                    }
                    put(w, u, 0, drop, LIGHT);
                    put(w, u, 0, drop - 1, "cut_copper_slab[type=top]");
                }
                for u in 15..=25 {
                    for d in -5..=0 {
                        if (u + d) % 2 == 0 {
                            put(w, u, d, 4, "smooth_quartz_slab[type=top]");
                        }
                    }
                }
                for (u, name) in [(16, "L'ETOILE"), (24, "GRAZE")] {
                    put(w, u, -6, 1, WHITE);
                    put(w, u, -6, 2, "warped_planks");
                    put(w, u, -6, 3, "sea_lantern");
                    sign(w, u + 1, -7, 2, ["", name, "", ""]);
                }
                // Graze patio wraps the southeast corner along the mapped
                // outdoor seating polygon, beyond the end of the glass.
                for u in 46..=56 {
                    for d in -6..=10 {
                        if (u + d) % 2 != 0 {
                            continue;
                        }
                        put(w, u, d, 0, "smooth_stone");
                        if d == -6 || u == 56 {
                            put(w, u, d, 1, WHITE);
                            put(w, u, d, 2, "flowering_azalea_leaves[persistent=true]");
                        }
                    }
                }
                for u in [48, 52] {
                    for d in [-2, 4, 8] {
                        table(w, u, d, true);
                    }
                }
            }
        }
    }
}

pub fn detail(w: &mut World) {
    for front in [Old, Heritage, Plaza] {
        front.build(w);
    }
}
