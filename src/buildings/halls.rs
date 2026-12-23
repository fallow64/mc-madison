//! Ground floors of three custom shells. The entrances and floor levels
//! follow the exterior builds. The interior arrangements are illustrative.
use crate::World;

const WARM: &str = "ochre_froglight";
const COOL: &str = "sea_lantern";
const OAK: &str = "stripped_oak_wood";
const WALNUT: &str = "stripped_dark_oak_wood";
const STEEL: &str = "polished_andesite";

pub(crate) fn detail(w: &mut World) {
    engineering(w);
    county(w);
    concourse(w);
}

// Test the whole bay, including the aisle around its furniture. A cutout
// for a stair, the hotel reception desk or the edge of the parcel can
// otherwise leave half a table outdoors.
fn clear(w: &World, x: i32, y: i32, z: i32, rx: i32, rz: i32) -> bool {
    (x - rx..=x + rx).all(|i| {
        (z - rz..=z + rz).all(|j| {
            matches!(w.get(i, y - 1, j), "smooth_stone" | "smooth_quartz")
                && (y..y + 3).all(|h| w.get(i, h, j) == "air")
        })
    })
}

fn post(w: &mut World, x: i32, y: i32, z: i32, top: i32, material: &str) {
    for h in y..=top {
        w.set(x, h, z, material);
    }
}

// The Engineering Drive vestibule lines up with a broad central aisle.
// The middle of the shop has a taller roof than the surrounding wings.
fn engineering(w: &mut World) {
    for x in -1464..=-1301 {
        for z in 30..112 {
            if w.get(x, 66, z) != "smooth_stone" || (67..72).any(|h| w.get(x, h, z) != "air") {
                continue;
            }
            let top = match w.get(x, 72, z) {
                "smooth_stone" => 71,
                "air" if w.get(x, 74, z) == "gray_concrete" && w.get(x, 73, z) == "air" => 73,
                _ => continue,
            };
            let u = x + 1384;
            let aisle = u.abs().min((z - 42).abs()).min((z - 89).abs());
            if aisle == 2 {
                w.set(x, 66, z, "polished_deepslate");
            }
            // Continuous cross beams and short suspended fluorescent strips.
            if (z - 42).rem_euclid(12) == 0 {
                w.set(x, top, z, STEEL);
                if u.abs() % 13 == 6 && aisle > 2 {
                    post(w, x, 67, z, top - 2, STEEL);
                    w.set(x, top - 1, z, "red_concrete");
                }
            }
            if z % 7 == 0 && u.rem_euclid(7) <= 1 {
                post(w, x, 72, z, top, "iron_chain");
                w.set(x, 71, z, COOL);
            }
        }
    }

    // Open study tables at the front, lab benches and tool cabinets in
    // the rear ranges. Keep a continuous cross passage through each wing.
    for z in [36, 51, 62, 71, 81, 97] {
        for x in (-1456..=-1310).step_by(13) {
            // Shift the eastern bank back from the entry's floor stripe.
            let x = if x > -1384 { x + 2 } else { x };
            if !clear(w, x, 67, z, 4, 2) {
                continue;
            }
            let study = z < 60 || x > -1340;
            for dx in -3i32..=3 {
                let end = dx.abs() == 3;
                let worktop = if study {
                    if end { OAK } else { "birch_slab[type=top]" }
                } else if dx == -3 {
                    "crafting_table"
                } else if end {
                    "smithing_table"
                } else {
                    STEEL
                };
                w.set(x + dx, 67, z, worktop);
                if dx.abs() == 2 || (study && dx == 0) {
                    w.set(x + dx, 67, z + 1, "mangrove_stairs[facing=south]");
                    if study {
                        w.set(x + dx, 67, z - 1, "spruce_stairs[facing=north]");
                    }
                }
            }
            if study {
                w.set(x - 2, 68, z, "dark_oak_trapdoor[facing=south,open=true]");
                w.set(x, 68, z, "white_carpet");
                w.set(
                    x + 3,
                    68,
                    z,
                    if (x + z) % 2 == 0 {
                        "potted_fern"
                    } else {
                        "lantern"
                    },
                );
            } else {
                let (a, b) = match (x + z).rem_euclid(3) {
                    0 => ("waxed_copper_block", "grindstone[face=floor,facing=south]"),
                    1 => ("anvil", "waxed_exposed_copper_grate"),
                    _ => ("lantern", "redstone_lamp"),
                };
                w.set(x - 1, 68, z, a);
                w.set(x + 1, 68, z, b);
            }
            // Leave the middle benches open for long projects. The end
            // rows have glazed screens under a red steel header.
            if z == 71 || (z == 51 && x % 2 == 0) {
                continue;
            }
            for dx in -3i32..=3 {
                let i = x + dx;
                let j = z - 2;
                let head = match w.get(i, 72, j) {
                    "smooth_stone" => 71,
                    "air" if w.get(i, 74, j) == "gray_concrete" => 73,
                    _ => continue,
                };
                if dx.abs() == 3 {
                    post(w, i, 67, j, head - 1, STEEL);
                } else {
                    w.set(
                        i,
                        67,
                        j,
                        if study {
                            "bookshelf"
                        } else {
                            "blue_terracotta"
                        },
                    );
                    post(w, i, 68, j, head - 1, "light_gray_stained_glass");
                }
                w.set(i, head, j, if dx == 0 { COOL } else { "red_concrete" });
            }
        }
    }
    for (z, name) in [(36, "Study tables"), (62, "Project labs"), (97, "Workshop")] {
        let x = -1388;
        if w.get(x, 68, z - 2) == STEEL {
            w.sign(
                x,
                68,
                z - 3,
                "north",
                ["", name, "", ""],
                "dark_oak",
                "white",
            );
        }
    }
}

// The public counter and waiting area sit either side of the diagonal
// route from the three MLK entrance doors. Match the sandstone piers.
fn county(w: &mut World) {
    for x in 830i32..944 {
        for z in 6..120 {
            let along = x + z - 951;
            let cross = x - z - 835;
            if along.abs() > 47
                || !(-70..=43).contains(&cross)
                || w.get(x, 79, z) != "smooth_stone"
                || w.get(x, 83, z) != "smooth_stone"
                || (80..83).any(|y| w.get(x, y, z) != "air")
            {
                continue;
            }
            let edge = along.abs().min(cross.abs());
            if edge == 4 || edge == 5 {
                w.set(x, 79, z, "cyan_terracotta");
            }
            if (x % 7 <= 1 && z % 7 == 0) || (edge <= 1 && z % 5 == 0) {
                w.set(x, 83, z, COOL);
            }
        }
    }

    for (x, z, name) in [
        (897, 78, "Records"),
        (918, 57, "Information"),
        (865, 56, "Permits"),
        (884, 32, "Payments"),
    ] {
        if !clear(w, x, 80, z, 6, 4) {
            continue;
        }
        for dx in -5..=5 {
            let i = x + dx;
            if dx.abs() == 5 || dx == 0 {
                post(w, i, 80, z, 82, "cut_sandstone");
            } else {
                w.set(i, 80, z, "polished_granite");
                w.set(i, 82, z, if dx.abs() == 2 { WARM } else { WALNUT });
                if dx.abs() == 4 {
                    w.set(i, 81, z, "potted_fern");
                } else if dx.abs() == 2 {
                    w.set(i, 81, z, "white_carpet");
                    w.set(i, 80, z + 1, "warped_stairs[facing=south]");
                }
            }
            w.set(i, 80, z + 3, if dx % 3 == 0 { WALNUT } else { "bookshelf" });
            w.set(
                i,
                81,
                z + 3,
                if dx % 3 == 0 {
                    WALNUT
                } else {
                    "light_gray_stained_glass"
                },
            );
            w.set(i, 82, z + 3, WALNUT);
        }
        w.sign(
            x,
            81,
            z - 1,
            "north",
            ["", name, "", ""],
            "dark_oak",
            "white",
        );
    }
    for (x, z) in [
        (895, 23),
        (905, 38),
        (871, 49),
        (849, 63),
        (860, 72),
        (875, 90),
        (885, 87),
        (900, 87),
        (881, 103),
        (926, 63),
    ] {
        if !clear(w, x, 80, z, 4, 3) {
            continue;
        }
        for dx in -2..=2 {
            w.set(x + dx, 80, z, "spruce_stairs[facing=north]");
            w.set(x + dx, 80, z + 1, "spruce_stairs[facing=south]");
        }
        post(w, x - 3, 80, z, 82, "cut_sandstone");
        w.set(x + 3, 80, z, OAK);
        w.set(x + 3, 81, z, "potted_bamboo");
    }

    // Pairs of limestone piers stand just outside the inlaid walk.
    for step in -3..=1 {
        for side in [-1, 1] {
            let x = 893 + step * 9 + side * 5;
            let z = 58 - step * 9 + side * 5;
            if clear(w, x, 80, z, 1, 1) {
                w.set(x, 80, z, STEEL);
                w.set(x, 81, z, "cut_sandstone");
                w.set(x, 82, z, WARM);
                if step == 0 && side == 1 {
                    w.sign(
                        x,
                        81,
                        z + 1,
                        "south",
                        ["", "MLK Blvd", "Exit  >", ""],
                        "warped",
                        "white",
                    );
                }
            }
        }
    }
}

// Continue the Concourse's warm coffered ceiling behind the reception
// desk. Keep the original brass entry and blackstone floor border intact.
fn concourse(w: &mut World) {
    for x in 515..616 {
        for z in -348..-250 {
            if w.get(x, 73, z) == "smooth_quartz"
                && w.get(x, 77, z) == "smooth_sandstone"
                && w.get(x, 76, z) == "air"
                && x % 6 == 0
                && z % 6 == 0
            {
                w.set(x, 77, z, WARM);
            }
        }
    }
    // A coffee counter with a lit back bar on the restaurant side.
    for x in 550..=560 {
        w.set(x, 74, -292, "polished_granite");
        w.set(x, 74, -289, WALNUT);
        w.set(x, 75, -289, if x % 2 == 0 { WARM } else { "bookshelf" });
        w.set(x, 76, -289, WALNUT);
        if x == 550 || x == 560 {
            post(w, x, 74, -292, 76, WALNUT);
        } else if x % 3 == 0 {
            w.set(x, 75, -292, "flower_pot");
            w.set(x, 74, -293, "dark_oak_stairs[facing=north]");
        }
    }
    w.sign(
        560,
        75,
        -293,
        "north",
        ["", "Coffee bar", "", ""],
        "dark_oak",
        "white",
    );
    // Carriage lamps and greenery frame the lobby walk beyond check-in.
    for (x, z) in [(559, -298), (565, -292), (573, -310), (579, -304)] {
        if clear(w, x, 74, z, 1, 1) {
            for dx in -1..=1 {
                w.set(x + dx, 74, z, WALNUT);
                if dx == 0 {
                    w.set(x, 75, z, WARM);
                    w.set(x, 76, z, "waxed_exposed_copper");
                } else {
                    w.set(x + dx, 75, z, "azalea_leaves[persistent=true]");
                }
            }
        }
    }

    // Conversation groups around patterned rugs, offset from the path
    // to the desk. Taller walnut piers mark each end of the lounge.
    for (x, z) in [
        (589, -335),
        (580, -327),
        (571, -319),
        (544, -295),
        (535, -287),
        (598, -325),
        (589, -317),
        (580, -309),
        (545, -276),
        (604, -318),
        (595, -310),
        (586, -302),
        (560, -278),
        (551, -270),
    ] {
        if !clear(w, x, 74, z, 4, 3) {
            continue;
        }
        for dx in -3i32..=3 {
            for dz in -2..=2 {
                w.set(
                    x + dx,
                    73,
                    z + dz,
                    if dx.abs() == 3 || dz.abs() == 2 {
                        "brown_terracotta"
                    } else if x % 2 == 0 {
                        "red_terracotta"
                    } else {
                        "cyan_terracotta"
                    },
                );
            }
        }
        for dx in -1..=1 {
            w.set(x + dx, 74, z - 2, "dark_oak_stairs[facing=north]");
            w.set(x + dx, 74, z + 2, "dark_oak_stairs[facing=south]");
            w.set(x + dx, 74, z, "spruce_slab");
        }
        post(w, x - 3, 74, z, 76, WALNUT);
        w.set(x + 3, 74, z, WALNUT);
        w.set(
            x + 3,
            75,
            z,
            if x % 3 == 0 {
                "potted_azalea_bush"
            } else {
                "lantern"
            },
        );
    }
}
