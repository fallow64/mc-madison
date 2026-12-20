//! Sett Recreation. Union South's F0 map puts the games room against
//! Orchard and Dayton. Fit the eight lanes lengthwise inside the OSM wing.
//! https://union.wisc.edu/visit/union-south
//! https://union.wisc.edu/events-and-activities/games-and-bowling
use crate::World;

const BEAM: &str = "stripped_spruce_wood";
const LIGHT: &str = "ochre_froglight";
const TRIM: &str = "dark_oak_planks";

pub fn detail(w: &mut World) {
    // Excavate beneath the lobby slab. Keep it as the ceiling except
    // at the stair and the two-storey rock wall.
    for x in -1184i32..=-1157 {
        for z in 71..=125 {
            let edge = matches!(x, -1184 | -1157) || matches!(z, 71 | 125);
            let rib = if matches!(z, 71 | 125) {
                x % 6 == 0
            } else {
                z % 6 == 0
            };
            let floor = if z >= 96 {
                "spruce_planks"
            } else if (x + z).rem_euclid(7) == 0 {
                "brown_wool"
            } else {
                "brown_terracotta"
            };
            w.set(x, 60, z, floor);
            for y in 61..=65 {
                let b = if !edge {
                    if y == 65 && z % 6 == 0 {
                        if x % 5 == 0 { LIGHT } else { BEAM }
                    } else {
                        "air"
                    }
                } else if rib {
                    BEAM
                } else if y == 61 || y == 65 {
                    TRIM
                } else if y == 64 && z >= 96 {
                    "red_terracotta"
                } else {
                    "smooth_sandstone"
                };
                w.set(x, y, z, b);
            }
        }
    }
    // Descend south from the east doors. Solid stringers under the
    // glass keep the full width free of rail collision boxes.
    for x in -1167..=-1163 {
        for z in 73..=79 {
            if matches!(x, -1167 | -1163) || z == 79 {
                w.set(x, 67, z, "light_gray_stained_glass");
                w.set(x, 66, z, if z == 79 { LIGHT } else { BEAM });
                if z < 79 {
                    for y in 61..66 {
                        w.set(
                            x,
                            y,
                            z,
                            if y == 64 && z % 3 == 0 {
                                LIGHT
                            } else {
                                "cut_sandstone"
                            },
                        );
                    }
                }
            } else {
                let step = 66 - (z - 73);
                for y in 61..=66 {
                    w.set(
                        x,
                        y,
                        z,
                        if y < step {
                            BEAM
                        } else if y == step {
                            "oak_stairs[facing=north]"
                        } else {
                            "air"
                        },
                    );
                }
            }
        }
    }
    climbing(w);
    for x in [-1174, -1168, -1162] {
        billiards(w, x);
    }
    // Shoe counter and open cubbies across from the stair.
    for x in -1179..=-1171 {
        for y in 61..=63 {
            w.set(x, y, 72, "chiseled_bookshelf[facing=south]");
        }
        w.set(x, 61, 75, BEAM);
        w.set(x, 62, 75, "smooth_quartz_slab");
        if x % 3 == 0 {
            w.set(x, 65, 74, LIGHT);
        }
    }
    for pair in 0..4 {
        lanes(w, -1182 + 6 * pair);
    }
}

fn climbing(w: &mut World) {
    // The shaft opens into the lobby, capped by discovery's untouched
    // Y71 deck. Two breaks in the crest let climbers step west onto Y67.
    for z in 77..=89 {
        for x in -1182..=-1178 {
            if matches!(z, 77 | 89) || x == -1178 {
                if w.get(x, 67, z) == "air" {
                    w.set(x, 67, z, "light_gray_stained_glass");
                }
            } else {
                w.set(x, 66, z, "air");
                w.set(x, 65, z, "air");
                w.set(
                    x,
                    60,
                    z,
                    if z % 4 == 0 {
                        "gray_wool"
                    } else {
                        "light_gray_wool"
                    },
                );
            }
        }
    }
    for z in 78..=88 {
        let route = matches!(z, 80 | 86);
        let top = if route { 66 } else { 68 + z % 3 };
        for y in 61..=top {
            let rock = match (z * 3 + 2 * y + y / 3) % 13 {
                0 => "red_concrete",
                3 => "yellow_concrete",
                5 => "cyan_terracotta",
                1 | 2 | 4 | 7 => "dripstone_block",
                6 | 8 => "terracotta",
                _ => "granite",
            };
            w.set(-1183, y, z, rock);
            if route {
                w.set(-1182, y, z, "ladder[facing=east]");
            } else if (y + z) % 4 == 0 {
                w.set(-1182, y, z, "granite_stairs[facing=west]");
            }
        }
        if !route && z % 3 == 0 {
            w.set(-1181, 70, z, LIGHT);
        }
    }
}

fn billiards(w: &mut World, x: i32) {
    for dx in -1..=1 {
        for z in 83..=87 {
            let rail = dx != 0 || matches!(z, 83 | 87);
            w.set(
                x + dx,
                61,
                z,
                if dx != 0 && z % 2 == 1 {
                    "black_concrete"
                } else if rail {
                    TRIM
                } else {
                    "green_wool"
                },
            );
        }
    }
    w.set(x, 62, 84, "white_candle");
    w.set(x, 62, 86, "red_candle[candles=4]");
    for z in 84..=86 {
        w.set(x, 65, z, BEAM);
        w.set(x, 64, z, if z == 85 { LIGHT } else { "green_terracotta" });
    }
}

fn lanes(w: &mut World, x: i32) {
    // Paired approaches, shared gutter, ten pins per deck.
    for a in x..x + 6 {
        let d = a - x;
        for z in 96..=123 {
            let b = if z < 100 {
                "oak_planks"
            } else if d % 3 == 2 {
                "polished_deepslate_slab"
            } else if z == 100 {
                "black_terracotta"
            } else if d % 3 == 0 {
                "birch_planks"
            } else {
                "stripped_birch_log[axis=z]"
            };
            w.set(a, 60, z, b);
        }
        w.set(a, 61, 124, "black_concrete");
        w.set(a, 62, 124, "black_concrete");
        w.set(a, 63, 124, LIGHT);
        w.set(a, 64, 124, if d % 3 == 2 { TRIM } else { "red_concrete" });
        if d % 3 != 2 {
            w.set(a, 65, 97, BEAM);
            w.set(a, 64, 97, "black_concrete");
            w.set(a, 63, 97, "cyan_stained_glass");
        }
    }
    for lane in [x, x + 3] {
        // Split rows of 1, 2, 3 and 4 across two blocks.
        for (row, counts) in [[1, 0], [1, 1], [1, 2], [2, 2]].into_iter().enumerate() {
            for (side, pins) in counts.into_iter().enumerate() {
                if pins != 0 {
                    w.set(
                        lane + side as i32,
                        61,
                        120 + row as i32,
                        &format!("white_candle[candles={pins}]"),
                    );
                }
            }
        }
    }
    // White return hood with the balls behind it, flanked by lounge chairs.
    w.set(x + 2, 61, 97, "smooth_quartz_stairs[facing=north]");
    w.set(x + 2, 61, 96, "smooth_quartz");
    w.set(x + 2, 61, 95, "polished_blackstone_slab[type=top]");
    w.set(x + 2, 62, 95, "blue_candle[candles=3]");
    for (a, face) in [(x, "west"), (x + 4, "east")] {
        for z in 92..=94 {
            w.set(a, 61, z, &format!("spruce_stairs[facing={face}]"));
        }
    }
    w.set(x + 2, 61, 93, "dark_oak_slab");
}
