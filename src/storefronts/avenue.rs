//! Regent Street shop windows. Integer frontage spans from ways.jsonl.
//! Only fit out the first few metres, preserving the rest of each building.
use crate::World;

const FRAME: &str = "polished_blackstone";
const LIGHT: &str = "ochre_froglight";
const GLASS: &str = "light_gray_stained_glass";
const CREAM: &str = "smooth_sandstone";

struct Shop {
    left: i32,
    right: i32,
    front: i32,
    entry: i32,
    inward: i32,
}

impl Shop {
    fn fit(&self, w: &mut World, sill: &str, counter: &str) -> i32 {
        let Self {
            left,
            right,
            front,
            entry,
            inward,
        } = *self;
        let g = w.ground(entry, front - inward);
        let face = if inward == 1 { "north" } else { "south" };
        for x in left..=right {
            let pier = x == left || x == right;
            for d in 0..=6 {
                let z = front + inward * d;
                for y in w.ground(x, z).min(g) - 1..g {
                    w.set(x, y, z, "stone_bricks");
                }
                w.set(x, g, z, "spruce_planks");
                for h in 1..=4 {
                    let block = if h == 4 {
                        if d == 0 {
                            FRAME
                        } else if d == 3 && x.rem_euclid(3) == 0 {
                            LIGHT
                        } else {
                            CREAM
                        }
                    } else if pier {
                        "bricks"
                    } else if d == 0 {
                        if x == entry {
                            "air"
                        } else if h == 1 {
                            sill
                        } else {
                            GLASS
                        }
                    } else if d == 1 && (x - entry).abs() == 1 {
                        FRAME
                    } else if d == 6 {
                        if (x - entry).abs() <= 1 {
                            "air"
                        } else {
                            "dark_oak_planks"
                        }
                    } else if d == 4 && (x - entry).abs() > 1 && h == 1 {
                        counter
                    } else {
                        "air"
                    };
                    w.set(x, g + h, z, block);
                }
            }
        }
        // Recess the door one block behind the shop windows.
        for (h, half) in [(1, "lower"), (2, "upper")] {
            w.set(
                entry,
                g + h,
                front + inward,
                &format!("dark_oak_door[facing={face},half={half}]"),
            );
        }
        w.set(entry, g + 3, front + inward, GLASS);
        g
    }
}

fn patio(w: &mut World, x: i32, g: i32, cloth: &str) {
    for (dx, face) in [(-1, "west"), (1, "east")] {
        w.set(
            x + dx,
            g + 1,
            546,
            &format!("crimson_stairs[facing={face}]"),
        );
    }
    w.set(x, g + 1, 546, "dark_oak_fence");
    w.set(x, g + 2, 546, cloth);
    w.set(x, g + 1, 545, "spruce_planks");
    w.set(x, g + 2, 545, "potted_flowering_azalea_bush");
}

// Saveur's night view of Fabiola's and the Leopold's patio photo in
// Family Destinations Guide show the paired neon boards and teal pinstripes.
fn books_and_spaghetti(w: &mut World) {
    for (left, right, entry, books) in [(-1194, -1181, -1183, true), (-1180, -1168, -1178, false)] {
        let shop = Shop {
            left,
            right,
            entry,
            front: 549,
            inward: 1,
        };
        let g = shop.fit(w, "green_terracotta", "dark_oak_planks");
        for x in left..=right {
            for z in 545..=548 {
                w.set(x, g, z, "smooth_stone");
                for h in 1..=3 {
                    w.set(x, g + h, z, "air");
                }
            }
            let canvas = if books {
                if x.rem_euclid(4) == 0 {
                    "light_blue_wool"
                } else {
                    "cyan_wool"
                }
            } else {
                "black_wool"
            };
            w.set(x, g + 4, 548, canvas);
            w.set(
                x,
                g + 4,
                547,
                if books {
                    canvas
                } else {
                    "smooth_sandstone_slab[type=top]"
                },
            );
            if (x - left) % 4 == 0 && x != entry {
                w.set(x, g + 3, 548, "lantern[hanging=true]");
                if x != left && x != right {
                    for h in 1..=3 {
                        w.set(x, g + h, 549, "bricks");
                    }
                }
            }
            if books && x < entry - 1 {
                for h in 1..=3 {
                    w.set(x, g + h, 554, "bookshelf");
                }
            } else if !books && x > entry + 1 {
                w.set(x, g + 1, 554, "red_glazed_terracotta");
                if x % 2 == 0 {
                    w.set(x, g + 2, 554, "flower_pot");
                }
            }
        }
        for x in if books {
            [-1192, -1187]
        } else {
            [-1174, -1170]
        } {
            patio(w, x, g, if books { "white_carpet" } else { "red_carpet" });
        }
        let center = if books { -1184 } else { -1177 };
        for x in center - 3..=center + 3 {
            w.set(
                x,
                g + 5,
                549,
                if x == center - 3 || x == center + 3 {
                    LIGHT
                } else if books {
                    "warped_planks"
                } else {
                    "red_concrete"
                },
            );
        }
        w.sign(
            center,
            g + 5,
            548,
            "north",
            if books {
                ["", "LEOPOLD'S", "Books Bar Café", ""]
            } else {
                ["", "FABIOLA'S", "Spaghetti", "House & Deli"]
            },
            "dark_oak",
            if books { "yellow" } else { "red" },
        );
    }
}

// indiecoffee.net exterior photograph, black metal surrounds and box sign.
fn indie(w: &mut World) {
    let g = Shop {
        left: -1094,
        right: -1089,
        entry: -1091,
        front: 534,
        inward: 1,
    }
    .fit(w, "bricks", "barrel[facing=up]");
    for x in -1094..=-1089 {
        w.set(x, g + 5, 534, "bricks");
        w.set(x, g + 5, 533, "polished_blackstone_slab");
        // The blade sign hangs below the canopy. Remove the generic eave
        // left directly in the sightline from both ends of the street.
        if w.get(x, g + 4, 533).ends_with("_slab[type=top]") {
            w.set(x, g + 4, 533, "air");
        }
        if x == -1094 || x == -1089 {
            for h in 1..=4 {
                w.set(x, g + h, 534, FRAME);
            }
        }
    }
    w.set(-1091, g + 4, 533, LIGHT);
    for (x, z, face) in [
        (-1091, 532, "north"),
        (-1092, 533, "west"),
        (-1090, 533, "east"),
    ] {
        w.sign(
            x,
            g + 4,
            z,
            face,
            ["", "indie", "COFFEE", ""],
            "dark_oak",
            "white",
        );
    }
    w.set(-1091, g + 3, 534, "lantern[hanging=true]");
    w.set(-1093, g + 2, 538, "brewing_stand");
    w.set(-1090, g + 2, 538, "cake");
}

// The red neon over 1134 and brunch window in NA Beer Finder's photo.
// Stop before the projecting Budget Bicycle service shop to the east.
fn butterbird(w: &mut World) {
    let g = Shop {
        left: -1011,
        right: -996,
        entry: -1006,
        front: 517,
        inward: -1,
    }
    .fit(w, "red_terracotta", CREAM);
    for x in -1011..=-996 {
        w.set(x, g + 5, 517, "bricks");
        w.set(
            x,
            g + 4,
            517,
            if (-1009..=-1003).contains(&x) {
                "red_concrete"
            } else {
                "bricks"
            },
        );
        if [-1008, -1004, -1000].contains(&x) {
            for h in 1..=3 {
                w.set(x, g + h, 517, "bricks");
            }
            w.set(x, g + 3, 518, "redstone_wall_torch[facing=south]");
        }
        if (x + 1006).abs() > 1 && x > -1011 && x < -996 {
            w.set(x, g + 1, 512, "crimson_planks");
            if x % 3 == 0 {
                w.set(x, g + 2, 513, "white_carpet");
            }
        }
    }
    w.sign(
        -1006,
        g + 4,
        518,
        "south",
        ["", "BUTTERBIRD", "1134", ""],
        "dark_oak",
        "red",
    );
    w.sign(
        -1002,
        g + 2,
        518,
        "south",
        ["Butterbird", "", "WEEKEND", "BRUNCH"],
        "birch",
        "red",
    );
}

pub fn detail(w: &mut World) {
    books_and_spaghetti(w);
    indie(w);
    butterbird(w);
}
