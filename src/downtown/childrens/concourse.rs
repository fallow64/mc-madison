//! https://madisonchildrensmuseum.org/exhibits/community-concourse/
use super::*;

pub(super) fn detail(w: &mut World) {
    // The two entries meet at a striped ticket booth. The under-stair
    // cubby can be entered from either side of the flight.
    for (i, m) in PAINT.iter().enumerate() {
        let x = 738 + i as i32;
        for z in -435..=-433 {
            w.set(x, 74, z, m)
        }
        w.set(x + 1, 79, -436, m);
        w.set(x + 1, 79, -435, if i % 2 == 0 { LIGHT } else { m });
    }
    fascia(w, 740, 78, -436, 6, "welcome!", false);
    for x in [740, 745] {
        post(w, x, -436, 76, 77, "oak_fence");
        w.set(x, 80, -436, WOOD);
    }
    w.set(742, 76, -436, "bell[attachment=floor,facing=south]");
    w.set(744, 76, -436, "potted_poppy");
    for x in 743..=745 {
        for z in -431..=-428 {
            post(w, x, z, 75, 76, AIR);
            w.set(x, 74, z, "blue_wool");
        }
    }
    w.set(745, 75, -430, "barrel[facing=west]");
    w.set(745, 75, -429, "chest[facing=west]");
    // Recessed lamps run along the two lime canopies.
    for (x, z) in [(736, -427), (737, -426), (755, -434), (755, -433)] {
        w.set(x, 78, z, LIGHT);
        w.set(x, 79, z, "purple_concrete");
    }
    for x in [747, 750] {
        for z in -454..=-448 {
            post(
                w,
                x,
                z,
                69,
                74,
                if z % 2 == 0 { TEAL } else { "stripped_oak_log" },
            );
            w.set(
                x,
                75,
                z,
                if z % 3 == 0 {
                    LIGHT
                } else {
                    "lime_stained_glass"
                },
            );
        }
        post(w, x, -448, 76, 78, WOOD);
    }
    fascia(w, 747, 78, -448, 4, "Wonderground", false);
    tree(w);
    seymore(w);
    lunchbox(w);
    // Sunflowers in the Hamilton display windows. Each flower's
    // centre is a lamp the visitor can switch on.
    for (i, z) in [-446, -441, -437, -430, -425, -420].into_iter().enumerate() {
        let x = if z < -444 {
            754
        } else if z < -426 {
            753
        } else {
            752
        };
        let y = 78 + i as i32 % 2;
        w.set(x, 75, z, "terracotta");
        post(w, x, z, 76, y - 1, "green_concrete");
        w.set(x, 76, z + 1, LEAF);
        for (a, b) in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
            w.set(x, y + a, z + b, PAINT[i % 3]);
        }
        w.set(x, y, z, "redstone_lamp");
        w.set(x - 1, y, z, "lever[face=wall,facing=west]");
    }
}

fn tree(w: &mut World) {
    // Hollow oak rising through a cut-out in the studio floor. The
    // ladder opens onto a tree fort connected to the workshop.
    for x in 731i32..=737 {
        for z in -438i32..=-433 {
            let d = (x - 734).pow(2) + (z + 436).pow(2);
            w.set(x, 74, z, if d < 7 { "green_wool" } else { "lime_wool" });
            if d <= 5 || (x >= 735 && z == -435) {
                w.set(x, 81, z, "jungle_planks");
            } else {
                w.set(x, 81, z, "lime_stained_glass");
            }
        }
    }
    for (x, z) in [(733, -436), (734, -437), (735, -436)] {
        post(w, x, z, 75, 84, "oak_wood");
        for i in 1..=2 {
            let a = x + (x - 734) * i;
            let b = z + (z + 436) * i;
            post(w, a, b, 75, 76 - i + 1, "oak_wood");
            post(w, a, b, 78 + i, 79 + i, "oak_wood");
        }
    }
    post(w, 734, -436, 75, 81, "ladder[facing=south]");
    // Join the limbs overhead, leaving the ladder exit clear.
    post(w, 734, -436, 84, 85, "oak_wood");
    post(w, 734, -437, 82, 85, "oak_wood");
    for (cx, cz, y) in [(732, -435, 85), (736, -434, 85), (734, -437, 87)] {
        for a in -2i32..=2 {
            for b in -2i32..=2 {
                if a * a + b * b > 5 {
                    continue;
                }
                let (x, z) = (cx + a, cz + b);
                if w.get(x, y, z) == AIR {
                    w.set(
                        x,
                        y,
                        z,
                        if (a + b) % 3 == 0 {
                            LEAF
                        } else {
                            "azalea_leaves[persistent=true]"
                        },
                    );
                }
                if a * a + b * b <= 2 && w.get(x, y + 1, z) == AIR {
                    w.set(x, y + 1, z, LEAF);
                }
            }
        }
        w.set(cx, y, cz, LIGHT);
    }
    for (x, z) in [(731, -435), (736, -433), (736, -438), (732, -434)] {
        post(w, x, z, 79, 80, "iron_chain");
        w.set(x, 78, z, "lantern[hanging=true]");
        w.set(x, 81, z, "jungle_planks");
        w.set(x, 82, z, "oak_fence");
    }
    // This edge projects over the timber roots. The lime glass floor
    // lets visitors look back down through the canopy.
    fascia(w, 731, 80, -433, 6, "Wildernest", false);
    for x in [731, 736] {
        w.set(x, 79, -433, LIGHT);
    }
}

fn seymore(w: &mut World) {
    // A winding blue lake under a giant perch. Swim through its open
    // mouth, past the illuminated ribs and out between the tail fins.
    for x in 721i32..=742 {
        for z in -451i32..=-438 {
            let d = (x - 732).pow(2) + 3 * (z + 445).pow(2);
            if d < 120 && w.get(x, 74, z) == "birch_planks" {
                w.set(
                    x,
                    74,
                    z,
                    if d > 95 {
                        "sandstone"
                    } else if d > 66 {
                        "light_blue_wool"
                    } else if (x + z) % 7 == 0 {
                        "cyan_wool"
                    } else {
                        "blue_wool"
                    },
                );
            }
        }
    }
    for x in 725..=737 {
        let r: i32 = if x <= 726 || x >= 737 {
            1
        } else if x == 727 || x == 736 {
            2
        } else {
            3
        };
        for dz in -r..=r {
            let z = -445 + dz;
            let edge = dz.abs() == r;
            w.set(x, 74, z, "smooth_quartz");
            w.set(
                x,
                if edge { 77 } else { 78 },
                z,
                if x % 3 == 0 { LIGHT } else { TEAL },
            );
            if edge {
                w.set(x, 75, z, "yellow_terracotta");
                w.set(
                    x,
                    76,
                    z,
                    if x == 735 {
                        "polished_blackstone"
                    } else if x % 3 == 0 {
                        "cyan_concrete"
                    } else {
                        "lime_terracotta"
                    },
                );
                if x == 735 {
                    w.set(x, 77, z, "white_concrete");
                }
            }
        }
        if (729..=734).contains(&x) {
            w.set(x, 79, -445, "orange_concrete");
        }
    }
    for i in 1..=2 {
        for s in [-1, 1] {
            post(w, 725 - i, -445 + s * (i + 1), 75, 78, "orange_concrete");
        }
    }
    // Reed beds, a dock and a shallow wooden boat with a tiller.
    for (x, z) in [
        (726, -441),
        (729, -449),
        (735, -450),
        (739, -442),
        (743, -449),
    ] {
        post(w, x, z, 75, 76, "lime_terracotta");
        w.set(x, 77, z, "brown_wool");
        w.set(x + 1, 75, z, LEAF);
    }
    for x in 738..=744 {
        for z in -446..=-444 {
            w.set(x, 74, z, "oak_planks");
        }
    }
    for x in 736..=741 {
        for z in [-452, -449] {
            w.set(x, 75, z, "spruce_slab");
        }
        for z in -451..=-450 {
            w.set(x, 74, z, "spruce_planks");
        }
    }
    for x in [736, 741] {
        for z in -451..=-450 {
            w.set(x, 75, z, "spruce_slab");
        }
    }
    w.set(741, 75, -450, "spruce_planks");
    w.set(741, 76, -450, "lever[face=floor,facing=east]");
    // Pendant bubbles along the water's edge illuminate the perch.
    for (x, z, y) in [
        (727, -442, 79),
        (731, -440, 78),
        (737, -441, 79),
        (741, -445, 78),
        (741, -448, 79),
        (736, -449, 78),
    ] {
        post(w, x, z, y + 1, 80, "light_blue_stained_glass");
        w.set(x, y, z, "sea_lantern");
    }
    // Upper lip and side fins.
    for dz in -1..=1 {
        w.set(737, 77, -445 + dz, "orange_terracotta");
    }
    for s in [-1, 1] {
        for x in 730..=732 {
            w.set(x, 76, -445 + 4 * s, "orange_concrete");
        }
    }
}

fn lunchbox(w: &mut World) {
    for x in 744..=750 {
        for z in -426..=-422 {
            if w.get(x, 74, z) == "birch_planks" {
                w.set(
                    x,
                    74,
                    z,
                    if (x + z) % 2 == 0 {
                        "smooth_quartz"
                    } else {
                        "yellow_terracotta"
                    },
                );
            }
        }
        w.set(
            x,
            75,
            -424,
            if x == 747 {
                "smoker[facing=north]"
            } else {
                "stripped_mangrove_log"
            },
        );
        for z in -425..=-424 {
            w.set(x, 78, z, if x % 2 == 0 { "red_wool" } else { "white_wool" });
        }
    }
    fascia(w, 744, 79, -425, 7, "Lunchbox Cafe", true);
    for x in [744, 750] {
        post(w, x, -424, 76, 77, "oak_fence");
        w.set(x, 80, -425, LIGHT);
    }
    w.set(745, 76, -424, "cake");
    w.set(749, 76, -424, "potted_dandelion");
    for (x, z) in [(744, -421), (749, -421), (749, -417), (751, -414)] {
        w.set(x, 75, z, "bamboo_planks");
        w.set(x, 75, z + 1, "mangrove_stairs[facing=south]");
        w.set(x, 75, z - 1, "mangrove_stairs[facing=north]");
        w.set(x, 80, z, "iron_chain");
        w.set(x, 79, z, "lantern[hanging=true]");
    }
}
