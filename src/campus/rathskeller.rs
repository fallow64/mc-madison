//! Memorial Union 1211, after union::detail. The 1R plan places the
//! dining hall behind the projecting lake bay. Lower the generic floor
//! to the Terrace sill to gain a fourth block beneath the cork vaults.
use crate::World;

fn bay(w: &mut World, x: i32, z: i32) {
    for i in -4i32..=4 {
        for j in -4i32..=4 {
            let (a, b) = (x + i, z + j);
            let (u, v) = (i.abs(), j.abs());
            let rib = u == 4 || v == 4;
            w.set(
                a,
                69,
                b,
                if rib {
                    "stripped_dark_oak_wood"
                } else {
                    "stripped_spruce_wood"
                },
            );
            // Shallow groins, with a pale rib crossing between capitals.
            if rib || u.min(v) >= 2 {
                w.set(
                    a,
                    68,
                    b,
                    if rib {
                        "smooth_sandstone_slab[type=top]"
                    } else if u.min(v) == 3 {
                        "spruce_planks"
                    } else {
                        "spruce_slab[type=top]"
                    },
                );
            }
            if u == 4 && v == 4 {
                w.set(a, 65, b, "polished_blackstone_bricks");
                w.set(a, 66, b, "bone_block");
                w.set(a, 67, b, "chiseled_sandstone");
                w.set(a, 68, b, "dark_oak_planks");
            } else if rib && u.min(v) == 3 {
                let face = if u == 3 {
                    if i < 0 { "west" } else { "east" }
                } else if j < 0 {
                    "north"
                } else {
                    "south"
                };
                w.set(a, 68, b, "smooth_sandstone");
                w.set(
                    a,
                    67,
                    b,
                    &format!("smooth_sandstone_stairs[half=top,facing={face}]"),
                );
            }
        }
    }
    w.set(x, 68, z, "dark_oak_fence[east=true,west=true]");
    for (dx, arm) in [(-1, "east"), (1, "west")] {
        w.set(x + dx, 68, z, &format!("dark_oak_fence[{arm}=true]"));
        w.set(x + dx, 67, z, "lantern[hanging=true]");
    }
}

// Tiled mural surround and recessed glowing hearth behind a grate.
fn hearth(w: &mut World, x: i32, z: i32, inward: i32) {
    for j in -2i32..=2 {
        let a = x + inward;
        w.set(a, 64, z + j, "polished_blackstone");
        w.set(a, 68, z + j, "cut_sandstone");
        w.set(
            a,
            67,
            z + j,
            match j.abs() {
                2 => "yellow_terracotta",
                1 => "brown_glazed_terracotta",
                _ => "chiseled_sandstone",
            },
        );
        if j.abs() == 2 {
            w.set(a, 65, z + j, "bricks");
            w.set(a, 66, z + j, "terracotta");
        } else {
            w.set(x, 65, z + j, "shroomlight");
            w.set(a, 65, z + j, "iron_bars[north=true,south=true]");
            w.set(x, 66, z + j, "polished_blackstone");
            if j != 0 {
                let face = if j < 0 { "north" } else { "south" };
                w.set(
                    a,
                    66,
                    z + j,
                    &format!("brick_stairs[facing={face},half=top]"),
                );
            }
        }
    }
}

fn table(w: &mut World, x: i32, z: i32) {
    for j in -1..=1 {
        w.set(x, 65, z + j, "dark_oak_slab[type=top]");
        for (dx, face) in [(-1, "west"), (1, "east")] {
            w.set(x + dx, 65, z + j, &format!("spruce_stairs[facing={face}]"));
        }
    }
    w.set(x, 66, z, "flower_pot");
    w.set(x, 66, z + 1, "white_candle[candles=2]");
}

pub fn detail(w: &mut World) {
    for x in -528..=-504 {
        for z in -422..=-398 {
            let wall = x == -528 || x == -504 || z == -422 || z == -398;
            w.set(
                x,
                64,
                z,
                if (x + z) % 2 == 0 {
                    "bricks"
                } else {
                    "terracotta"
                },
            );
            for y in 65..=68 {
                w.set(
                    x,
                    y,
                    z,
                    if !wall {
                        "air"
                    } else if y == 65 {
                        "dark_oak_planks"
                    } else {
                        "smooth_sandstone"
                    },
                );
            }
        }
    }
    for x in [-524, -516, -508] {
        for z in [-418, -410, -402] {
            bay(w, x, z);
        }
    }
    for (x, d) in [(-528, 1), (-504, -1)] {
        hearth(w, x, -410, d);
        for z in [-418, -402] {
            table(w, x + d * 4, z);
        }
    }
    for x in [-522, -510] {
        table(w, x, -410);
    }
    for x in [-518, -514] {
        for z in [-418, -410] {
            table(w, x, z);
        }
    }

    // Low stage and roughly 15-foot projection screen.
    for x in -519..=-513 {
        for z in -401..=-399 {
            w.set(x, 65, z, "spruce_slab");
        }
        for y in 66..=68 {
            w.set(
                x,
                y,
                -398,
                if x == -519 || x == -513 {
                    "red_wool"
                } else {
                    "white_concrete"
                },
            );
        }
        if x == -519 || x == -513 {
            w.set(x, 65, -399, "note_block");
            w.set(x, 66, -399, "black_wool");
        }
    }

    // Leave the loggia's stone piers, arch soffits and glass transom in place.
    for z in -428..=-422 {
        for x in -519..=-513 {
            if (x == -519 && z == -428) || (x == -513 && z <= -427) {
                continue;
            }
            w.set(x, 64, z, "smooth_stone");
            for y in 65..=68 {
                w.set(
                    x,
                    y,
                    z,
                    if x == -519 || x == -513 {
                        "smooth_sandstone"
                    } else {
                        "air"
                    },
                );
            }
        }
    }
    for (x, hinge) in [(-515, "right"), (-514, "left")] {
        for (y, half) in [(65, "lower"), (66, "upper")] {
            w.set(
                x,
                y,
                -429,
                &format!("oak_door[facing=south,half={half},hinge={hinge},open=true]"),
            );
        }
    }
}
