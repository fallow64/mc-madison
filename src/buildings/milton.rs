//! The Milton Street approach to South Park. The hospital roof, drive,
//! pedestrian route and entrance are mapped separately. Fittings and the
//! interior beyond the doors are interpretations of those connections.
use crate::{World, ix};

const AIR: &str = "air";
const GLASS: &str = "light_blue_stained_glass";
const FRAME: &str = "polished_deepslate";
const STONE: &str = "smooth_stone";
const POST: &str = "polished_andesite";
const LIGHT: &str = "ochre_froglight";

pub(crate) fn detail(w: &mut World) {
    dropoff(w);
    vestibule(w);
    connection(w);
    garden_wall(w);
    vicinato(w);
}

fn dropoff(w: &mut World) {
    // The drive runs east at z=695, with the sidewalk one bay farther
    // south. Keep the slab over both lanes. Set the post line behind the
    // curb so even the corner columns clear the turning path.
    for z in 683..=698 {
        for x in -690..=-664 {
            let column = matches!(x, -689 | -681 | -673 | -665) && matches!(z, 684 | 691);
            let light = matches!(x, -686 | -679 | -672 | -666) && matches!(z, 686 | 694 | 697);
            let surface = if z >= 697 {
                STONE
            } else if z == 696 || z == 692 {
                POST
            } else if z >= 693 {
                "gray_concrete"
            } else if z == 691 || z == 684 || x == -665 || x == -689 {
                "stone_bricks"
            } else {
                "andesite"
            };
            w.ground[ix(x, z)] = 60;
            w.set(x, 60, z, surface);
            for y in 61..65 {
                let block = if column {
                    if y == 61 { FRAME } else { "smooth_quartz" }
                } else {
                    AIR
                };
                w.set(x, y, z, block);
            }
            let soffit = if light {
                LIGHT
            } else if x == -664 || x == -690 || z == 683 || z == 698 {
                FRAME
            } else if z == 691 || z == 684 {
                POST
            } else {
                "smooth_stone"
            };
            w.set(x, 65, z, soffit);
            w.set(x, 66, z, "light_gray_concrete");
        }
    }
    // Keep a clear through route from the city walk to the double doors.
    for x in -689..=-659 {
        w.set(x, 60, 698, STONE);
        for y in 61..=64 {
            w.set(x, y, 698, AIR);
        }
    }
    // A continuous band over the open vehicle bay. Leave the clear
    // width of the doors legible from the street and from the benches.
    for z in 684..=697 {
        w.set(-664, 65, z, "cyan_concrete");
    }
    w.inscription(
        [-662.98, 65.13, 691.7],
        [-90., 0.],
        [3.25, 2.7],
        "Meriter   /   Drop-off",
        "#F6FEFB",
        false,
    );

    w.inscription(
        [-672.0, 64.16, 698.98],
        [180., 0.],
        [2.45, 2.35],
        "Entrance",
        "#F6FEFB",
        false,
    );
    for x in [-675, -674, -673, -672, -671] {
        for z in 692..=696 {
            w.set(
                x,
                60,
                z,
                if z % 2 == 0 {
                    "light_gray_concrete"
                } else {
                    "gray_concrete"
                },
            );
        }
    }
    for x in [-687, -683, -677, -669, -666] {
        w.set(x, 61, 691, POST);
        w.set(x, 62, 691, "yellow_concrete_slab");
    }
    for x in [-686, -680, -669] {
        for i in 0..=2 {
            w.set(x + i, 61, 689, "spruce_stairs[facing=north]");
        }
        for i in -1..=3 {
            w.set(x + i, 61, 688, "polished_andesite");
            w.set(
                x + i,
                62,
                688,
                match i {
                    -1 | 3 => "azalea_leaves[persistent=true]",
                    0 if x == -678 => "flowering_azalea_leaves[persistent=true]",
                    _ => "oak_leaves[persistent=true]",
                },
            );
        }
    }
}

fn vestibule(w: &mut World) {
    // The hospital wing starts a storey above the drive. The mapped
    // entrance on its north wall was buried behind a stone foundation.
    for x in -688..=-667 {
        for z in 699..=711 {
            let rim = x == -688 || x == -667 || z == 711;
            let mullion = matches!(x, -687 | -682 | -677 | -674 | -671 | -668);
            w.ground[ix(x, z)] = 60;
            w.set(
                x,
                60,
                z,
                if (-674..=-671).contains(&x) {
                    POST
                } else {
                    STONE
                },
            );
            for y in 61..=64 {
                let v = if rim {
                    "smooth_sandstone"
                } else if z == 699 {
                    if mullion {
                        FRAME
                    } else if y == 64 {
                        "cyan_terracotta"
                    } else {
                        GLASS
                    }
                } else {
                    AIR
                };
                w.set(x, y, z, v);
            }
            let light = (x + 673) % 5 == 0 && matches!(z, 701 | 706 | 709);
            w.set(x, 65, z, if light { LIGHT } else { STONE });
        }
    }
    for x in -675..=-670 {
        w.set(x, 64, 699, "cyan_concrete");
    }
    for (x, hinge) in [(-673, "left"), (-672, "right")] {
        for (y, half) in [(61, "lower"), (62, "upper")] {
            w.set(
                x,
                y,
                699,
                &format!("birch_door[facing=north,hinge={hinge},half={half},open=true]"),
            );
        }
        w.set(x, 63, 699, "sea_lantern");
    }
    // Glazed windbreaks beside the mat and a waiting area looking out.
    for z in 700..=702 {
        for x in [-675, -670] {
            for y in 61..=63 {
                w.set(x, y, z, if z == 702 { FRAME } else { GLASS });
            }
        }
        for x in -674..=-671 {
            w.set(x, 60, z, "cyan_wool");
        }
    }
    for x in [-685, -680] {
        for slot in 0..=2 {
            w.set(x + slot, 61, 701, "warped_stairs[facing=north]");
            w.set(x + slot, 61, 705, "warped_stairs[facing=south]");
        }
        w.set(x - 1, 61, 703, "dark_oak_planks");
        w.set(x - 1, 62, 703, "potted_fern");
    }
    for x in -677..=-670 {
        w.set(
            x,
            61,
            708,
            if x == -675 {
                "birch_slab"
            } else {
                "stripped_birch_wood"
            },
        );
        if x == -676 || x == -671 {
            w.set(x, 62, 708, "polished_blackstone_pressure_plate");
            w.set(x, 62, 709, "black_concrete");
            w.set(x, 61, 709, "dark_oak_planks");
        }
    }
    for x in -683..=-680 {
        w.set(
            x,
            62,
            710,
            if x % 3 == 0 {
                "cyan_terracotta"
            } else {
                "light_blue_terracotta"
            },
        );
        w.set(
            x,
            63,
            710,
            if x % 3 == -1 {
                "blue_terracotta"
            } else {
                "white_terracotta"
            },
        );
    }
    w.sign(
        -673,
        63,
        710,
        "north",
        ["", "Information", "", ""],
        "warped",
        "white",
    );
}

// Bring the sheltered arrival up to the first public floor of the
// hospital. The waiting seats stop one clear landing short of the stair.
fn connection(w: &mut World) {
    for z in 707..=712 {
        let y = 61 + z - 707;
        for x in -686..=-685 {
            for h in 61..y {
                w.set(x, h, z, "smooth_sandstone");
            }
            w.set(x, y, z, "polished_andesite_stairs[facing=south]");
            for h in y + 1..=y + 3 {
                w.set(x, h, z, AIR);
            }
        }
        for x in [-687, -684] {
            if z >= 709 {
                for h in 61..=66 {
                    w.set(x, h, z, if h == y { FRAME } else { "smooth_sandstone" });
                }
                w.set(x, 67, z, GLASS);
            }
        }
        if z >= 709 {
            w.set(-685, 70, z, LIGHT);
        }
    }
    // Close off the low end of the stairwell at the upper floor.
    for x in -687..=-684 {
        w.set(x, 67, 708, GLASS);
    }
    for z in 714..=718 {
        w.set(-689, 67, z, "warped_stairs[facing=west]");
        w.set(-688, 70, z, LIGHT);
    }
    for z in [713, 719] {
        w.set(-689, 67, z, "stripped_birch_wood");
        w.set(-689, 68, z, "potted_fern");
    }
}

// Vicinato. The courtyard wing changes depth five times and the shorter
// wing loses a storey. Keep the brick piers and the copper spandrels,
// fitting a loggia to the window group rather than every third block.
fn vicinato(w: &mut World) {
    for (wall, first, last) in [
        (-859, 714, 717),
        (-862, 723, 724),
        (-862, 730, 732),
        (-861, 735, 737),
        (-863, 745, 747),
        (-863, 750, 752),
        (-863, 759, 761),
        (-851, 766, 768),
        (-851, 771, 772),
        (-851, 776, 777),
    ] {
        let high = if first < 734 { 70 } else { 74 };
        for y in (66..=high).step_by(4) {
            if !(first..=last).all(|z| {
                w.get(wall, y + 2, z).ends_with("glass")
                    && (1..=2).all(|i| (0..=3).all(|j| w.get(wall + i, y + j, z) == AIR))
            }) {
                continue;
            }
            // The railing returns consume the two end cells. The door
            // needs a clear inner landing as well as a clear room inside.
            let Some(door) = (first..=last)
                .filter(|&z| {
                    w.get(wall - 1, y, z) == "oak_planks"
                        && (1..=2).all(|h| w.get(wall - 1, y + h, z) == AIR)
                })
                .min_by_key(|&z| (2 * z - first - last).abs())
            else {
                continue;
            };
            let left = first.min(door - 1);
            let right = last.max(door + 1);
            if !(left..=right).all(|z| {
                (1..=2).all(|i| (0..=3).all(|h| w.get(wall + i, y + h, z) == AIR))
                    && w.get(wall, y, z) != AIR
            }) {
                continue;
            }
            for z in left..=right {
                w.set(wall + 1, y, z, "smooth_stone_slab[type=top]");
                w.set(wall + 2, y, z, "waxed_weathered_cut_copper_slab[type=top]");
                let link = match z {
                    z if z == left => "west=true,south=true",
                    z if z == right => "west=true,north=true",
                    _ => "north=true,south=true",
                };
                w.set(wall + 2, y + 1, z, &format!("iron_bars[{link}]"));
                if z == left || z == right {
                    w.set(wall + 1, y + 1, z, "iron_bars[west=true,east=true]");
                }
                if z == door {
                    for (h, half) in [(1, "lower"), (2, "upper")] {
                        w.set(
                            wall,
                            y + h,
                            z,
                            &format!("spruce_door[facing=east,half={half}]"),
                        );
                    }
                } else if (first..=last).contains(&z) {
                    w.set(wall, y + 1, z, "light_gray_stained_glass");
                    w.set(wall, y + 2, z, "light_gray_stained_glass");
                }
            }
            if last - first >= 2 && (first + y) % 3 == 0 {
                w.set(wall + 2, y + 1, left, "spruce_planks");
                w.set(
                    wall + 2,
                    y + 2,
                    left,
                    if y == 66 {
                        "potted_red_tulip"
                    } else {
                        "potted_fern"
                    },
                );
            }
        }
        // Divide deep glass at sidewalk level with a timber frame. Clear
        // glazing and warm soffit lights let the furnished rooms read.
        for z in first..=last {
            if !(63..=65).all(|h| w.get(wall, h, z).ends_with("glass")) {
                continue;
            }
            w.set(
                wall,
                65,
                z,
                if z == first {
                    "stripped_dark_oak_wood"
                } else {
                    "light_gray_stained_glass"
                },
            );
            for h in 63..=64 {
                w.set(
                    wall,
                    h,
                    z,
                    if z == first && last - first >= 2 {
                        "stripped_dark_oak_wood"
                    } else {
                        "glass"
                    },
                );
            }
            if z == last && w.get(wall - 2, 66, z) == "oak_planks" {
                w.set(wall - 2, 66, z, LIGHT);
            }
        }
    }
}

// Foundation along the narrow planting bed south of the covered drive.
// Keep the full through walk. Add a limestone base, deep piers and a
// low run of evergreens on the existing strip of grass.
fn garden_wall(w: &mut World) {
    for z in 704..=725 {
        let Some(x) = (-664..=-657)
            .rev()
            .find(|&x| w.get(x, 63, z) == "stone_bricks")
        else {
            continue;
        };
        for y in 61..=65 {
            if w.get(x, y, z) != "stone_bricks" {
                continue;
            }
            let b = if (z - 704) % 6 == 0 || y == 65 {
                "polished_andesite"
            } else if y == 61 {
                "smooth_sandstone"
            } else {
                "light_gray_concrete"
            };
            w.set(x, y, z, b);
        }
        let y = w.ground(x + 1, z);
        if w.get(x + 1, y, z) == "grass_block"
            && matches!(w.get(x + 1, y + 1, z), AIR | "short_grass")
            && z % 6 != 2
        {
            w.set(
                x + 1,
                y + 1,
                z,
                if z % 7 == 0 {
                    "flowering_azalea"
                } else {
                    "azalea"
                },
            );
        }
    }
}
