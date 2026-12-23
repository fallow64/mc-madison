//! Weeks Hall, Dayton wing. Exhibit subjects, mounts and case colors from
//! https://museum.geoscience.wisc.edu/visit/exhibits/ and UW's visitor guide.
//! The layout is compressed. Keep the courtyard and the low south roof intact.
use crate::World;

const WOOD: &str = "stripped_dark_oak_wood";
const LIGHT: &str = "ochre_froglight";
const DARK: &str = "polished_blackstone";

pub fn detail(w: &mut World) {
    // The pavement is three blocks below the public floor. Take up the
    // difference inside the foundation, under the existing transom.
    for x in -1047..=-1042 {
        for z in 247..=250 {
            let step = 312 - z;
            for y in 63..=68 {
                let block = if x == -1047 || x == -1042 {
                    if y == 66 && z == 249 { LIGHT } else { WOOD }
                } else if z == 250 && y >= 67 {
                    if y == 67 { WOOD } else { "gray_stained_glass" }
                } else if y == step {
                    "polished_andesite_stairs[facing=north]"
                } else if y > step {
                    "air"
                } else {
                    "polished_andesite"
                };
                w.set(x, y, z, block);
            }
        }
    }
    w.sign(
        -1042,
        65,
        251,
        "south",
        ["Weeks Hall", "UW Geology", "Museum", "1215 W Dayton"],
        "dark_oak",
        "white",
    );

    // Low, glazed mineral lobby opens to a clear span at the tower line.
    for z in 218..=249 {
        let hall = z <= 239;
        let (west, east, top) = if hall {
            (-1057, -1032, 77)
        } else {
            (-1053, -1036, 71)
        };
        for x in west..=east {
            if (z == 249 && x <= -1049) || (z >= 247 && (-1047..=-1042).contains(&x)) {
                continue;
            }
            let edge =
                x == west || x == east || z == 218 || (z == 239 && !(-1048..=-1041).contains(&x));
            let rail = (x - west) % 5 == 0 || z == 239;
            for y in 65..=top {
                let block = if y == 65 {
                    if z >= 239 && (-1046..=-1043).contains(&x) {
                        "polished_andesite"
                    } else if [226, 237, 245].contains(&z) && (x + 1055) % 5 == 0 {
                        LIGHT
                    } else {
                        "smooth_sandstone"
                    }
                } else if y == top {
                    if (x - west) % 5 == 2 && z % 5 <= 1 {
                        LIGHT
                    } else if rail {
                        "smooth_stone"
                    } else {
                        "smooth_quartz"
                    }
                } else if edge {
                    if y == 66 || y == 71 || (z == 239 && [-1049, -1040].contains(&x)) {
                        WOOD
                    } else if y > 71 {
                        "white_terracotta"
                    } else {
                        "smooth_quartz"
                    }
                } else {
                    "air"
                };
                w.set(x, y, z, block);
            }
        }
    }
    // Cap the opening above the lower lobby.
    for x in -1048..=-1041 {
        for y in 71..=76 {
            w.set(
                x,
                y,
                239,
                if y == 71 {
                    "stripped_dark_oak_log[axis=x]"
                } else {
                    "white_terracotta"
                },
            );
        }
    }
    for (x, face) in [(-1057, "west"), (-1032, "east")] {
        for z in [227, 232, 237] {
            for y in 67..=70 {
                w.set(x, y, z, if y == 68 || y == 69 { LIGHT } else { WOOD });
            }
        }
        let inside = if x == -1057 { x + 1 } else { x - 1 };
        for z in [229, 230, 231, 233, 234, 235] {
            w.set(inside, 66, z, &format!("spruce_stairs[facing={face}]"));
        }
    }
    entrance(w);
    minerals(w);
    cave(w);
    mastodon(w);
}

fn entrance(w: &mut World) {
    // Extend the existing dark eave over the sidewalk. The outermost
    // step is at sidewalk level, so the canopy stays above the transom.
    for x in -1048..=-1041 {
        for z in 251..=252 {
            let block = if z == 251 && matches!(x, -1046 | -1043) {
                LIGHT
            } else {
                "dark_oak_slab[type=top]"
            };
            w.set(x, 68, z, block);
        }
    }
    for x in -1047..=-1042 {
        // Remove remnants of the former floor above the stairwell and
        // line the opening with the same quartz as the case gallery.
        for z in 247..=249 {
            w.set(x, 69, z, "air");
            w.set(x, 70, z, "air");
            w.set(
                x,
                71,
                z,
                if z == 248 && matches!(x, -1046 | -1043) {
                    LIGHT
                } else {
                    "smooth_quartz"
                },
            );
        }
        if matches!(x, -1047 | -1042) {
            w.set(x, 66, 250, LIGHT);
            w.set(x, 67, 250, WOOD);
        }
    }
    w.sign(
        -1047,
        65,
        251,
        "south",
        ["UW Geology", "Museum", "Minerals", "& Fossils"],
        "dark_oak",
        "white",
    );

    // Layered stone jambs and lintel frame the sightline to the skeleton.
    for (x, border, title) in [(-1049, -1047, "Mastodon"), (-1040, -1042, "Wisconsin cave")] {
        for z in 239..=246 {
            w.set(border, 65, z, "polished_granite");
        }
        for (dy, rock) in [
            WOOD,
            "polished_granite",
            "smooth_sandstone",
            "polished_andesite",
            LIGHT,
        ]
        .into_iter()
        .enumerate()
        {
            w.set(x, 66 + dy as i32, 239, rock);
        }
        w.sign(
            x,
            68,
            240,
            "south",
            ["", title, "Ahead", ""],
            "dark_oak",
            "white",
        );
    }

    // A small guide counter and a waiting bench flank the stair, clear
    // of the meteorite plinths and both mineral case aisles.
    for x in -1049..=-1047 {
        w.set(x, 66, 245, WOOD);
    }
    w.set(-1049, 67, 245, "potted_fern");
    w.set(-1048, 66, 245, "lectern[facing=south]");
    w.sign(
        -1047,
        66,
        246,
        "south",
        ["", "Museum", "Guides", ""],
        "birch",
        "black",
    );
    for x in -1041..=-1039 {
        w.set(x, 66, 248, "spruce_stairs[facing=south]");
    }
}

fn minerals(w: &mut World) {
    for (x, d, face) in [(-1053, 1, "east"), (-1036, -1, "west")] {
        let uv = d == 1;
        for z in 240..=247 {
            for i in 0..=2 {
                for y in 66..=70 {
                    let b = if z == 240 || z == 247 || y == 66 || y == 70 {
                        if y == 70 && i == 1 && z % 2 == 0 {
                            LIGHT
                        } else if uv {
                            DARK
                        } else {
                            WOOD
                        }
                    } else if i == 0 {
                        if uv {
                            "black_concrete"
                        } else {
                            "gray_terracotta"
                        }
                    } else if i == 2 {
                        "glass"
                    } else {
                        "air"
                    };
                    w.set(x + d * i, y, z, b);
                }
            }
        }
        let specimens = if uv {
            [
                "redstone_block",
                "verdant_froglight",
                "amethyst_block",
                "pearlescent_froglight",
                "shroomlight",
                "emerald_ore",
            ]
        } else {
            [
                "smooth_basalt",
                "calcite",
                "calcite",
                "amethyst_block",
                "raw_copper_block",
                "oxidized_copper",
            ]
        };
        for (j, b) in specimens.into_iter().enumerate() {
            let z = 241 + j as i32;
            w.set(x + d, 67, z, b);
            if j == 2 || j == 3 {
                w.set(
                    x + d,
                    68,
                    z,
                    if uv {
                        "amethyst_cluster[facing=up]"
                    } else {
                        "calcite"
                    },
                );
            }
            if j == 1 && !uv {
                w.set(x + d, 68, z, "small_amethyst_bud[facing=up]");
            }
        }
        w.sign(
            x + 3 * d,
            68,
            247,
            face,
            if uv {
                ["", "Fluorescent", "minerals", ""]
            } else {
                ["", "Calcite", "& minerals", ""]
            },
            "birch",
            "black",
        );
    }
    for (x, rock, name) in [
        (-1049, "raw_iron_block", "Trenton"),
        (-1040, "gilded_blackstone", "Tissint"),
    ] {
        w.set(x, 66, 242, WOOD);
        w.set(x, 67, 242, rock);
        w.set(x, 68, 242, "glass");
        w.sign(
            x,
            66,
            243,
            "south",
            ["", name, "meteorite", ""],
            "birch",
            "black",
        );
    }
}

// Two openings onto one passage. Keep two continuous lanes under the
// flowstone, with the longer formations in the pockets on either side.
fn cave(w: &mut World) {
    for x in -1056..=-1033 {
        let u = x + 1057;
        let mouth = matches!(u, 2..=4 | 21..=23);
        for z in 219..=225 {
            let n = (u * 17 + z * 13 + u * z) % 11;
            let crown = if z <= 220 || z >= 223 {
                70 + n % 2
            } else {
                71 + n % 2
            };
            for y in 65..=76 {
                let rock = match (n + y * 2 + u / 3) % 9 {
                    0 | 1 => "dripstone_block",
                    2 => "calcite",
                    3 | 4 => "tuff",
                    _ => "smooth_sandstone",
                };
                let block = if z == 225 && y >= 72 {
                    // Low hills and a pale sky behind the mount.
                    let ridge = 72 + [0, 1, 1, 2, 1, 0, 0, 1][(u / 2 % 8) as usize];
                    if y == 72 {
                        "green_terracotta"
                    } else if y <= ridge {
                        "cyan_terracotta"
                    } else if y == 75 && (u == 17 || u == 18) {
                        LIGHT
                    } else if y == 76 && matches!(u, 4..=7 | 12..=13) {
                        "white_concrete"
                    } else {
                        "light_blue_terracotta"
                    }
                } else if y == 65 {
                    if z == 221 && u % 8 == 2 {
                        LIGHT
                    } else {
                        "andesite"
                    }
                } else if z == 219 || (z >= 224 && !mouth) || y >= crown {
                    if y == crown && z == 222 && u % 4 == 0 {
                        LIGHT
                    } else if y > 72 {
                        "stone"
                    } else {
                        rock
                    }
                } else if (z == 220 || (z == 223 && !mouth)) && n < 4 && y <= 66 + n % 3 {
                    if n == 1 { LIGHT } else { "calcite" }
                } else {
                    "air"
                };
                w.set(x, y, z, block);
            }
            // Fused pillars with flared bases between the shorter pendants.
            if (z == 220 && matches!(u, 5 | 14 | 20)) || (z == 223 && matches!(u, 9 | 17)) {
                for y in 66..=crown {
                    w.set(
                        x,
                        y,
                        z,
                        match y {
                            67..=68 => "sandstone_wall[up=true]",
                            69 => "smooth_sandstone",
                            _ => "calcite",
                        },
                    );
                }
            } else if z == 220 || (z == 223 && !mouth) || (z == 222 && u % 4 == 1) {
                let long = z != 222 && n % 2 == 0;
                w.set(x, crown, z, "dripstone_block");
                if long {
                    w.set(
                        x,
                        crown - 1,
                        z,
                        "pointed_dripstone[vertical_direction=down,thickness=frustum]",
                    );
                }
                w.set(
                    x,
                    crown - 1 - i32::from(long),
                    z,
                    "pointed_dripstone[vertical_direction=down,thickness=tip]",
                );
                if n >= 5 && z != 222 {
                    w.set(x, 65, z, "dripstone_block");
                    w.set(
                        x,
                        66,
                        z,
                        "pointed_dripstone[vertical_direction=up,thickness=tip]",
                    );
                }
            }
        }
    }
    w.sign(
        -1052,
        68,
        226,
        "south",
        ["", "Wisconsin", "cave", ""],
        "birch",
        "black",
    );
}

fn mastodon(w: &mut World) {
    // Dark cast against the pale walls. Number stations from the hip
    // toward the skull, with a pair of outboard ribs at each arch.
    let mut put = |i, y, j, b: &str| w.set(-1051 + i, y, 232 + j, b);
    for i in -2i32..=11 {
        for j in -3i32..=3 {
            if (i == -2 || i == 11) && j.abs() == 3 {
                continue;
            }
            let b = if j.abs() == 3 || i == -2 || i == 11 {
                "stripped_acacia_wood"
            } else if j.abs() == 2 && [0, 8].contains(&i) {
                DARK
            } else if j.abs() == 2 && [2, 6, 10].contains(&i) {
                LIGHT
            } else {
                "light_gray_terracotta"
            };
            put(i, 66, j, b);
        }
    }
    const CAST: &str = "packed_mud";
    const SHAFT: &str = "mud_brick_wall[up=true]";
    for i in 0..=10 {
        let y = if (2..=8).contains(&i) { 74 } else { 73 };
        put(i, y, 0, CAST);
        if i % 2 == 0 {
            put(i, y + 1, 0, "mud_brick_slab");
        }
    }
    for i in [2, 8] {
        put(i, 73, 0, CAST);
    }
    for side in [-1, 1] {
        let j = 2 * side;
        let inward = if side < 0 { "south" } else { "north" };
        for i in [0, 8] {
            put(i, 73, side, CAST);
            put(i, 73, j, &format!("mud_brick_stairs[facing={inward}]"));
            put(i, 72, j, CAST);
            put(i, 71, j, SHAFT);
            put(i, 70, j, CAST);
            put(i, 69, j, SHAFT);
            put(i, 68, j, SHAFT);
            put(i, 67, j, "mud_brick_stairs[facing=west]");
            put(i + 1, 67, j, "mud_brick_slab");
        }
        for i in [2, 4, 6] {
            put(i, 74, side, "mud_brick_slab");
            put(i, 73, side, CAST);
            put(i, 73, j, &format!("mud_brick_stairs[facing={inward}]"));
            put(i, 72, j, SHAFT);
            put(i, 71, j, SHAFT);
            put(
                i,
                70,
                j,
                &format!("mud_brick_stairs[half=top,facing={inward}]"),
            );
            put(i, 70, side, "mud_brick_slab[type=top]");
            put(i, 70, 0, "mud_brick_slab[type=top]");
        }
        // Domed cranium, recessed orbits, cheekbones and jaw.
        put(10, 74, side, "mud_brick_stairs[facing=east]");
        put(11, 74, side, CAST);
        put(12, 74, side, "mud_brick_stairs[facing=west]");
        put(10, 73, side, CAST);
        put(12, 73, side, CAST);
        put(11, 72, side, CAST);
        put(12, 72, side, CAST);
        // Sweep down, then turn up at the free ends over the aisle.
        put(13, 72, side, "smooth_quartz_stairs[facing=west]");
        put(13, 71, side, "smooth_quartz_slab[type=top]");
        put(14, 71, side, "smooth_quartz_slab[type=top]");
        put(15, 71, side, "smooth_quartz_slab[type=top]");
        put(16, 71, side, "smooth_quartz_slab[type=top]");
        put(16, 72, side, "smooth_quartz");
        put(16, 73, side, "smooth_quartz_stairs[facing=west]");
        put(15, 73, side, "smooth_quartz_slab[type=top]");
    }
    for i in 10..=12 {
        put(i, 74, 0, CAST);
        put(i, 73, 0, DARK);
        put(i, 71, 0, "mud_brick_slab[type=top]");
    }
    put(11, 75, 0, "mud_brick_slab");
    put(12, 73, 0, CAST);
    put(10, 72, 0, CAST);
    put(-1, 73, 0, "mud_brick_stairs[facing=east]");
    for y in 70..=72 {
        put(-1, y, 0, SHAFT);
    }
    for i in [0, 8] {
        for y in 67..=72 {
            put(i, y, 0, "iron_bars");
        }
    }
    w.sign(
        -1043,
        66,
        236,
        "south",
        ["", "Mastodon", "", ""],
        "birch",
        "black",
    );
}
