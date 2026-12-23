//! The art studio's paint window and Rainbow Room:
//! https://madisonchildrensmuseum.org/exhibits/art-studio/
use super::*;

pub(super) fn detail(w: &mut World) {
    mezzanine(w);
    studio(w);
    // Expose the diner's chrome canopy to both levels. Lightboxes
    // over the booths repeat the counter's stripes.
    for z in -444..=-435 {
        for x in 747..=752 {
            w.set(
                x,
                85,
                z,
                if x == 747 || x == 752 {
                    if z % 2 == 0 {
                        "red_concrete"
                    } else {
                        "white_concrete"
                    }
                } else if x == 750 {
                    LIGHT
                } else {
                    "iron_block"
                },
            );
        }
        if z % 4 == 0 {
            post(w, 749, z, 86, 88, "iron_chain");
        }
    }
    for z in [-449, -433] {
        for x in 749..=751 {
            w.set(x, 82, z, "bamboo_planks");
            for dz in [-1, 1] {
                w.set(
                    x,
                    82,
                    z + dz,
                    if dz > 0 {
                        "red_nether_brick_stairs[facing=south]"
                    } else {
                        "red_nether_brick_stairs[facing=north]"
                    },
                );
            }
        }
        post(w, 750, z, 86, 88, "iron_chain");
        w.set(750, 85, z, LIGHT);
    }
    fascia(w, 747, 85, -435, 6, "DINER", false);
    fascia(w, 738, 85, -438, 8, "Possible-opolis", false);
    // Walk-through ice cave in the west bay,
    // beside the end of the high bridge.
    for x in 723..=727 {
        for z in -449..=-445 {
            w.set(
                x,
                81,
                z,
                if (x + z) % 3 == 0 {
                    "cyan_wool"
                } else {
                    "light_blue_wool"
                },
            );
        }
        for z in [-449, -445] {
            post(
                w,
                x,
                z,
                82,
                83,
                if x % 2 == 0 {
                    "packed_ice"
                } else {
                    "light_blue_stained_glass"
                },
            );
            w.set(x, 84, z, "snow_block");
        }
        if x < 727 {
            for z in -448..=-446 {
                w.set(
                    x,
                    85,
                    z,
                    if x % 2 == 0 {
                        "sea_lantern"
                    } else {
                        "packed_ice"
                    },
                );
            }
        }
    }
    for x in [724, 726] {
        post(w, x, -447, 86, 88, "iron_chain");
        for dz in [-1, 1] {
            w.set(x, 86, -447 + dz, "amethyst_block");
        }
    }
    // A playable major scale. Keep the air above each key clear and
    // mount the coloured pipes one block behind the keyboard.
    for (x, note) in (745..=752).zip([6, 8, 10, 11, 13, 15, 17, 18]) {
        w.set(x, 81, -453, "clay");
        w.set(
            x,
            82,
            -453,
            &format!("note_block[instrument=flute,note={note}]"),
        );
        w.set(x, 82, -454, "stripped_spruce_log");
        for y in 83..=84 + (x - 745) % 4 {
            w.set(x, y, -454, PAINT[(x - 745) as usize % 7]);
        }
    }
}

fn mezzanine(w: &mut World) {
    // The bridge is also the way to the rooftop garden. Walk off the
    // driver's side onto a balcony, turn left, then climb to the north.
    for x in 727..=746 {
        for z in [-450, -438] {
            w.set(
                x,
                86,
                z,
                if x % 4 == 0 {
                    LIGHT
                } else {
                    "cyan_stained_glass"
                },
            );
            if x % 6 == 1 && (x, z) != (745, -438) {
                post(w, x, z, 82, 84, "stripped_mangrove_log");
            }
        }
    }
    for z in -449..=-439 {
        for x in [727, 746] {
            w.set(
                x,
                86,
                z,
                if z % 4 == 0 {
                    TEAL
                } else {
                    "cyan_stained_glass"
                },
            );
        }
    }
    for i in 0..5 {
        let z = -444 - i;
        for x in 742..=743 {
            post(w, x, z, 86, 86 + i, "stripped_birch_log");
            w.set(x, 86 + i, z, "bamboo_stairs[facing=north]");
            if i > 0 {
                post(w, x, z, 87 + i, 93, AIR);
            }
        }
        for x in [741, 744] {
            w.set(x, 86 + i, z, TEAL);
            w.set(
                x,
                87 + i,
                z,
                if i % 2 == 0 {
                    LIGHT
                } else {
                    "yellow_stained_glass"
                },
            );
            if i > 0 {
                w.set(x, 91, z, "yellow_stained_glass");
            }
        }
    }
    // Keep the doorway to the east of the stair void and its guard.
    w.set(744, 91, -445, AIR);
    fascia(w, 741, 90, -444, 4, "Rooftop", false);
    for x in 742..=743 {
        w.set(x, 89, -444, AIR);
    }
    // Outline the old ladder and frame the view from the greenhouse.
    for y in [79, 84, 88, 93] {
        w.set(745, y, -447, LIGHT);
    }
    for x in [740, 746, 750] {
        w.set(x, 94, -450, "iron_chain");
        w.set(x, 93, -450, "lantern[hanging=true]");
    }
    for z in -449..=-445 {
        w.set(751, 91, z, "mud_bricks");
        w.set(
            751,
            92,
            z,
            if z % 2 == 0 {
                "potted_azalea_bush"
            } else {
                "potted_flowering_azalea_bush"
            },
        );
    }
}

fn studio(w: &mut World) {
    // Rainbow glass ribs make a walk-through paint swatch. The side
    // facing the workshop is open, so the color reads from the stairs.
    for (i, color) in ["red", "orange", "yellow", "lime", "cyan", "blue", "purple"]
        .iter()
        .enumerate()
    {
        let z = -425 + i as i32;
        let glass = format!("{color}_stained_glass");
        for x in 746..=751 {
            w.set(
                x,
                81,
                z,
                if x == 746 || x == 751 {
                    PAINT[i]
                } else {
                    "smooth_quartz"
                },
            );
            w.set(x, 87, z, if x == 746 || x == 751 { LIGHT } else { &glass });
        }
        for x in [746, 751] {
            post(w, x, z, 85, 86, &glass);
            if x == 751 || i == 0 || i == 6 {
                post(w, x, z, 82, 84, &glass);
            }
        }
        w.set(743 + i as i32, 81, -427, PAINT[i]);
    }
    fascia(w, 746, 86, -425, 6, "Art Studio", true);
    // Pigment workbench, stools, clay, looms and a tiled sailboat.
    for x in 747..=749 {
        w.set(
            x,
            82,
            -422,
            if x == 748 {
                "crafting_table"
            } else {
                "loom[facing=north]"
            },
        );
        w.set(
            x,
            83,
            -422,
            if x == 748 {
                "flower_pot"
            } else {
                "decorated_pot"
            },
        );
        for z in [-423, -421] {
            w.set(x, 82, z, "bamboo_slab");
        }
    }
    for (i, row) in ["..r...", ".ww.y.", "www.yy", "..b...", "rrrrrr", ".bbbb."]
        .iter()
        .enumerate()
    {
        for (j, c) in row.bytes().enumerate() {
            w.set(
                747 + j as i32,
                87 - i as i32,
                -417,
                match c {
                    b'r' => PAINT[0],
                    b'w' => "white_concrete",
                    b'y' => PAINT[2],
                    b'b' => PAINT[5],
                    _ => "light_blue_stained_glass",
                },
            );
        }
    }
    // Hanging folded-paper birds lead back to the workshop.
    for (x, y, z, c) in [
        (742, 86, -429, 0),
        (749, 85, -430, 2),
        (746, 87, -433, 3),
        (739, 86, -433, 5),
        (750, 86, -415, 1),
    ] {
        post(w, x, z, y + 1, 88, "iron_chain");
        w.set(x, y, z, LIGHT);
        w.set(x, y, z + 1, PAINT[c]);
        for s in [-1, 1] {
            w.set(x + s, y, z, PAINT[c]);
            w.set(x + 2 * s, y + 1, z, PAINT[c]);
        }
    }
}
