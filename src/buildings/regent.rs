//! Three small infill details west of campus. Uses and footprints are
//! mapped; the porch, laundry fittings and garden walk are illustrative.
use crate::World;

pub(crate) fn detail(w: &mut World) {
    adams_porch(w);
    orchard_laundry(w);
    charter_walk(w);
}

// The Adams house faces diagonally away from the paved court. Fit the
// porch into the strip of lawn, keeping the lane and front stoop clear.
fn adams_porch(w: &mut World) {
    for z in 680..=686 {
        let wall = if matches!(z, 684 | 685) { -1329 } else { -1328 };
        let end = z == 680 || z == 686;
        for y in [62, 63, 65, 66] {
            let panel = match z {
                681 | 682 | 684 | 685 => "light_gray_stained_glass",
                683 => "stripped_spruce_log",
                _ => "smooth_sandstone",
            };
            w.set(wall, y, z, panel);
        }
        w.set(wall, 64, z, "stripped_spruce_log[axis=z]");
        for x in wall + 1..=-1325 {
            w.set(
                x,
                61,
                z,
                if end || x == -1325 {
                    "bricks"
                } else {
                    "spruce_planks"
                },
            );
            let shade = match x {
                -1325 => "deepslate_tile_slab",
                -1326 => "deepslate_tile_stairs[facing=west]",
                _ => "deepslate_tiles",
            };
            w.set(x, 64, z, shade);
        }
    }
    // Let the sills follow the step in the upper wall.
    for z in [681, 682, 684, 685] {
        let x = if z < 683 { -1327 } else { -1328 };
        w.set(x, 65, z, "spruce_trapdoor[half=bottom]");
    }
    for z in [680, 686] {
        w.set(-1325, 62, z, "bricks");
        w.set(-1325, 63, z, "spruce_fence");
        w.set(-1325, 64, z, "stripped_spruce_log[axis=z]");
        w.set(-1326, 62, z, "spruce_fence");
        w.set(-1327, 62, z, "spruce_fence");
    }
    for x in -1327..=-1326 {
        w.set(x, 62, 685, "spruce_stairs[facing=south]");
    }
    for (h, half) in [(62, "lower"), (63, "upper")] {
        w.set(
            -1328,
            h,
            683,
            &format!("spruce_door[facing=east,half={half}]"),
        );
    }
    w.set(-1327, 64, 683, "ochre_froglight");
    for z in [680, 681, 685, 686] {
        w.set(-1324, 61, z, "grass_block");
        w.set(
            -1324,
            62,
            z,
            if z == 681 || z == 685 {
                "flowering_azalea"
            } else {
                "azalea"
            },
        );
    }
    for z in 682..=684 {
        w.set(-1324, 61, z, "polished_granite");
    }
}

fn orchard_laundry(w: &mut World) {
    // Carry the pier rhythm over the jog in the glass. Blue transoms
    // sit under a folded copper canopy, bracketed at each joint.
    for z in 764..=779 {
        let x = if z < 770 { -1161 } else { -1162 };
        let pier = matches!(z, 764 | 767 | 771 | 775 | 779);
        if pier {
            for y in 62..=65 {
                w.set(x, y, z, "bricks");
            }
            w.set(x + 1, 64, z, "brick_stairs[half=top,facing=west]");
            w.set(x + 1, 65, z, "bricks");
        } else {
            w.set(x, 64, z, "light_blue_stained_glass");
            w.set(x, 65, z, "smooth_quartz");
            w.set(
                x + 1,
                65,
                z,
                "waxed_oxidized_cut_copper_stairs[facing=west]",
            );
        }
    }
    // Turn the trim toward the original south entrance and leave the
    // door, number plate, light and projecting entry hood in place.
    for x in -1169..=-1163 {
        if x == -1169 || x == -1165 {
            for y in 62..=65 {
                w.set(x, y, 779, "bricks");
            }
        } else {
            w.set(x, 64, 779, "light_blue_stained_glass");
            w.set(x, 65, 779, "smooth_quartz");
        }
        w.set(x, 65, 780, "waxed_oxidized_cut_copper_slab[type=top]");
    }
    for x in -1173..=-1170 {
        w.set(x, 61, 779, "smooth_stone");
        w.set(x, 65, 779, "waxed_oxidized_cut_copper_slab[type=top]");
    }
    for (h, half) in [(62, "lower"), (63, "upper")] {
        w.set(
            -1171,
            h,
            778,
            &format!("birch_door[facing=north,half={half},open=true]"),
        );
    }
    for z in 771..=775 {
        w.set(-1161, 65, z, "waxed_oxidized_cut_copper");
    }
    w.inscription(
        [-1159.98, 65.17, 773.5],
        [-90., 0.],
        [2.65, 2.35],
        "LAUNDRY",
        "#FFF8E7",
        false,
    );

    // Two-sided service spine. Glass doors over the wash drums face
    // Orchard; the heated bank faces the rear aisle.
    for z in [768, 769, 770, 772, 773, 774] {
        for (x, trim, drum, button) in [
            (
                -1171,
                "cyan_concrete",
                "blue_stained_glass",
                "stone_button[face=wall,facing=east]",
            ),
            (
                -1172,
                "orange_terracotta",
                "tinted_glass",
                "stone_button[face=wall,facing=west]",
            ),
        ] {
            let front = if x == -1171 { x + 1 } else { x - 1 };
            w.set(x, 62, z, drum);
            w.set(x, 63, z, "chiseled_quartz_block");
            w.set(x, 64, z, trim);
            w.set(front, 63, z, button);
        }
    }
    // Folding surfaces with open knees and a wash basin beside the
    // existing waiting seats. Keep a through aisle on both sides.
    for z in 769..=774 {
        let top = if matches!(z, 769 | 774) {
            "birch_planks"
        } else {
            "birch_slab[type=top]"
        };
        w.set(-1166, 62, z, top);
    }
    w.set(-1166, 63, 770, "white_carpet");
    w.set(-1166, 63, 773, "light_blue_carpet");
    w.set(-1166, 62, 768, "water_cauldron[level=2]");
    for x in [-1175, -1168, -1164] {
        for z in [769, 773] {
            w.set(x, 65, z, "sea_lantern");
            w.set(x, 65, z + 1, "sea_lantern");
        }
    }
}

// This is unpaved parking beside the Charter alley. Leave the gravel
// bays open to the alley, with a short walk along their southern edge.
fn charter_walk(w: &mut World) {
    for z in 979..=985 {
        for x in -1069..=-1057 {
            let y = w.ground(x, z);
            if w.get(x, y, z) != "gravel" {
                continue;
            }
            let surface = match (x, z) {
                (-1061..=-1060, 979..=982) | (_, 983..=984) => "smooth_stone",
                (-1059, 979..=982) | (_, 985) => "bricks",
                (-1058..=-1057, _) => "grass_block",
                _ => continue,
            };
            w.set(x, y, z, surface);
        }
    }
    // Align the two half-steps at the foot of the rise. The ground
    // grid rises a block earlier in the southern row.
    for z in 983..=984 {
        w.set(-1059, 64, z, "smooth_stone_slab");
        w.set(-1058, 64, z, "smooth_stone");
        w.set(-1056, 64, z, "smooth_stone");
    }
    for z in 980..=982 {
        w.set(
            -1057,
            65,
            z,
            if z == 981 {
                "flowering_azalea"
            } else {
                "azalea"
            },
        );
    }
}
