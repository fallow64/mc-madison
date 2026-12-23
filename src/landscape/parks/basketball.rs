//! Courts within University Housing, Bayview and the Hillel roof terrace.
use super::{Court, POLE, WHITE, World};

pub(super) fn detail(w: &mut World) {
    // Sellery. Both pitches share the same slab. Stepping one end of the
    // asphalt up a metre to follow the DEM would cut through the east key.
    for x in -525..=-491 {
        for z in 134..=161 {
            let y = w.ground(x, z);
            if y == 66 && w.get(x, y, z) == "terracotta" {
                w.set(x, y, z, "air");
                w.ground[crate::ix(x, z)] = 65;
            }
            if w.ground(x, z) == 65
                && matches!(
                    w.get(x, 65, z),
                    "air" | "terracotta" | "dirt" | "grass_block"
                )
            {
                w.set(x, 65, z, "andesite");
            }
        }
    }
    for (x, z) in [(-517., 147.), (-499., 148.)] {
        Court::new(x, z, -1.25, 25.7).basketball(w, false);
    }
    for (x, z) in [(-526, 140), (-526, 155), (-490, 141), (-490, 156)] {
        let g = w.ground(x, z);
        for h in 1..=8 {
            w.set(
                x,
                g + h,
                z,
                if h <= 2 {
                    "andesite_wall"
                } else {
                    "nether_brick_fence"
                },
            );
        }
        for i in -1..=1 {
            w.set(x, g + 9, z + i, "polished_blackstone_slab");
            if i != 0 {
                w.set(x, g + 8, z + i, "sea_lantern");
            }
        }
    }
    for z in [143, 152] {
        for j in -1..=1 {
            w.set(
                -508,
                66,
                z + j,
                if z == 143 {
                    "spruce_stairs[facing=east]"
                } else {
                    "spruce_stairs[facing=west]"
                },
            );
        }
    }
    // Bayview. Bring the two arms of the old diagonal shortcut around
    // the outside, with flush entries onto the playing surface.
    for x in -355..=-333 {
        for z in 711..=727 {
            let g = w.ground(x, z);
            if !(60..=61).contains(&g) {
                continue;
            }
            if w.get(x, 61, z).starts_with("smooth_stone_slab") || g == 60 {
                w.ground[crate::ix(x, z)] = 61;
            }
            w.set(x, 61, z, "smooth_stone");
        }
    }
    Court::new(-344., 719., 22., 0.4).basketball(w, true);

    // Half court tucked against the higher wing at Hillel, not on the
    // ground-level path beneath it. Leave the roof rim and access intact.
    for x in -215..=-203 {
        for z in -314..=-302 {
            if w.get(x, 80, z) != "stone" || w.get(x, 81, z) != "air" {
                continue;
            }
            let u = (x + 209).abs();
            let v = z + 314;
            let arc = u * u + (v - 2) * (v - 2);
            let line = u == 6
                || v == 0
                || v == 12
                || (u == 2 && v <= 5)
                || (v == 5 && u < 2)
                || (44..=55).contains(&arc);
            w.set(
                x,
                80,
                z,
                if line {
                    WHITE
                } else if u < 2 && v < 5 {
                    "red_terracotta"
                } else {
                    "cyan_terracotta"
                },
            );
        }
    }
    for h in 81..=84 {
        w.set(-209, h, -314, POLE);
    }
    for x in -210..=-208 {
        for h in 83..=84 {
            w.set(x, h, -313, WHITE);
        }
    }
    w.set(-209, 83, -312, "acacia_trapdoor[half=top]");
    w.set(-209, 82, -312, "cobweb");
    for z in -314..=-302 {
        if matches!(w.get(-216, 81, z), "air" | "smooth_stone_slab") {
            w.set(-216, 81, z, "iron_bars[north=true,south=true]");
        }
    }
}
