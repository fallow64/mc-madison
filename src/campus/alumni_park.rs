//! Alumni Park, north lawn and the planted walk behind Goodspeed Pier.
//! Dane 2024 shows the curved lawn edge and two beds. The low limestone
//! seats and flower groupings approximate the scale of the park plantings.
use crate::World;

// The plaza, weathering steel and seven-foot lantern are on the park's
// current plan. https://www.alumnipark.com/map/
fn welcome(w: &mut World) {
    let (cx, cz) = (-453, -375);
    // A polished black granite ripple over a lit catch basin. The water
    // stays inside the stone lip, a level below the surrounding paving.
    for a in -3i32..=3 {
        for b in -3i32..=3 {
            let r = a * a + b * b;
            if r > 10 {
                continue;
            }
            let (x, z) = (cx + a, cz + b);
            let bed = if r == 4 {
                "sea_lantern"
            } else {
                "polished_blackstone"
            };
            w.set(x, 61, z, bed);
            w.set(
                x,
                62,
                z,
                match r {
                    0 => "polished_blackstone",
                    1 | 2 => "polished_deepslate",
                    4 | 5 => "water",
                    _ => "polished_blackstone",
                },
            );
            if r <= 2 {
                w.set(
                    x,
                    63,
                    z,
                    if r == 0 {
                        "red_concrete_slab"
                    } else {
                        "polished_blackstone_slab"
                    },
                );
            }
        }
    }
    w.inscription(
        [-452.5, 63.525, -374.13],
        [0., -90.],
        [4., 3.4],
        "W",
        "#FFF8DC",
        false,
    );

    // Langdon faces the south side of the limestone planter. Preserve the
    // central steps, turn up the two side cheeks and light the lowest risers.
    for x in -449..=-444 {
        w.set(x, 63, -380, "smooth_sandstone");
        w.set(x, 64, -380, "smooth_sandstone");
        w.set(x, 63, -381, "smooth_sandstone");
        w.set(x, 64, -381, "moss_block");
        w.set(
            x,
            65,
            -381,
            if x % 3 == 0 {
                "flowering_azalea"
            } else {
                "azalea_leaves[persistent=true]"
            },
        );
    }
    w.inscription(
        [-446., 64.05, -378.96],
        [0., 0.],
        [2.6, 3.1],
        "ALUMNI PARK",
        "#84271F",
        false,
    );
    for x in [-455, -450] {
        w.set(x, 62, -382, "ochre_froglight");
        w.set(x, 63, -382, "smooth_sandstone_slab");
    }
    for (x, z) in [(-442, -378), (-442, -381), (-442, -384), (-442, -387)] {
        if w.get(x, 63, z) == "smooth_stone" && w.get(x, 64, z) == "air" {
            w.set(x, 64, z, "smooth_sandstone_slab");
            if w.get(x + 1, 63, z) == "smooth_stone" && w.get(x + 1, 64, z) == "air" {
                w.set(x + 1, 64, z, "potted_red_tulip");
            }
        }
    }
}

fn steel(w: &mut World) {
    // Copper grilles and lit bulbs stand in for the punched, weathered
    // steel silhouettes. One metre wide, between the drive and the plaza.
    for z in -397..=-374 {
        let x = -438;
        let h = if z < -391 { 64 } else { 63 };
        w.set(x, h, z, "polished_deepslate");
        for y in 1..=2 {
            let metal = if z == -397 || z == -374 {
                "waxed_cut_copper"
            } else {
                match (z + 397 + 3 * y) % 7 {
                    0 | 5 => "waxed_chiseled_copper",
                    1 => "waxed_copper_bulb[lit=true]",
                    3 => "waxed_cut_copper",
                    _ => "waxed_copper_block",
                }
            };
            w.set(x, h + y, z, metal);
        }
        if (-388..=-375).contains(&z)
            && w.get(x - 1, h, z) == "smooth_stone"
            && w.get(x - 1, h + 1, z) == "air"
        {
            w.set(x - 1, h, z, "moss_block");
            w.set(
                x - 1,
                h + 1,
                z,
                match z.rem_euclid(5) {
                    0 => "allium",
                    1 => "fern",
                    3 => "azure_bluet",
                    _ => "short_grass",
                },
            );
        }
    }
    // A tapered base and warm core, screened by thin open metalwork.
    let (x, z) = (-432, -419);
    for a in -2i32..=2 {
        for b in -2i32..=2 {
            if a * a + b * b <= 5
                && matches!(w.get(x + a, 64, z + b), "smooth_stone" | "stone_bricks")
            {
                w.set(
                    x + a,
                    64,
                    z + b,
                    match a * a + b * b {
                        0 => "polished_blackstone",
                        2 => "polished_andesite",
                        _ => "polished_diorite",
                    },
                );
            }
        }
    }
    w.set(x, 65, z, "polished_blackstone_wall");
    w.set(x, 66, z, "ochre_froglight");
    w.set(x, 67, z, "polished_blackstone_slab");
    for (a, b, dir) in [
        (1, 0, "east"),
        (-1, 0, "west"),
        (0, 1, "south"),
        (0, -1, "north"),
    ] {
        if w.get(x + a, 66, z + b) == "air" {
            w.set(
                x + a,
                66,
                z + b,
                &format!("waxed_oxidized_copper_trapdoor[facing={dir},open=true,half=top]"),
            );
        }
    }
}

pub fn detail(w: &mut World) {
    welcome(w);
    steel(w);
    // Keep the seats on the grass side of the curved walk, clear of the
    // overlook railing to the west and the descent to the east.
    for (start, z) in [(-428, -463), (-422, -464)] {
        for x in start..start + 4 {
            if w.get(x, 61, z) == "grass_block"
                && matches!(w.get(x, 62, z), "air" | "short_grass")
                && w.get(x, 63, z) == "air"
            {
                w.set(x, 62, z, "smooth_sandstone_slab");
            }
        }
    }

    // Small drifts between the existing shrubs. Only plant exposed turf
    // in the restored beds, leaving both walks and the west steps intact.
    for (x, z, flower) in [
        (-408, -472, "allium"),
        (-402, -472, "oxeye_daisy"),
        (-396, -473, "allium"),
        (-390, -474, "oxeye_daisy"),
        (-395, -468, "azure_bluet"),
        (-390, -469, "allium"),
    ] {
        for (dx, dz) in [(-1, 0), (0, 0), (1, -1), (2, -1), (1, 0), (0, 1)] {
            let (x, z) = (x + dx, z + dz);
            if w.get(x, 60, z) == "grass_block" && w.get(x, 61, z) == "air" {
                w.set(
                    x,
                    61,
                    z,
                    if dx == 2 || dz == 1 {
                        "short_grass"
                    } else {
                        flower
                    },
                );
            }
        }
    }
}
