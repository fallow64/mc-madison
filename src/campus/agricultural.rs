//! Agricultural Engineering, 460 Henry Mall. The east wall steps west
//! as the street falls south. Keep the traced offsets and floor lines.
use crate::World;

pub(crate) fn detail(w: &mut World) {
    for z in -288..=-246 {
        if z == -273 || (-270..=-268).contains(&z) {
            continue;
        }
        let x = if z < -263 { -1396 } else { -1397 };
        let base = if z < -271 { 73 } else { 72 };
        // Continue the pale water table beneath the brick piers.
        w.set(x, base, z, "cut_sandstone");
        if w.get(x + 1, base, z) == "air" {
            w.set(x + 1, base, z, "smooth_sandstone_slab");
        }
        // Pair the single lights with their neighbours. Set the upper
        // glass down to sill level within each four-block storey.
        if w.get(x, 78, z) == "gray_stained_glass" || matches!(z, -286 | -258) {
            for y in base + 1..=75 {
                w.set(x, y, z, "light_gray_stained_glass");
            }
            for y in [76, 80] {
                w.set(x, y, z, "cut_sandstone");
                if y == 76 {
                    w.set(x + 1, y, z, "smooth_sandstone_slab[type=top]");
                }
                for h in 1..=2 {
                    w.set(x, y + h, z, "gray_stained_glass");
                }
            }
        }
        // Shallow brick orders with a stone foot and flared capital.
        if matches!(z, -288 | -283 | -278 | -264 | -259 | -255 | -250 | -246) {
            w.set(x + 1, base, z, "smooth_sandstone");
            w.set(x + 1, base + 1, z, "cut_sandstone");
            for y in base + 2..=82 {
                w.set(x + 1, y, z, "bricks");
            }
            w.set(
                x + 1,
                83,
                z,
                "smooth_sandstone_stairs[half=top,facing=west]",
            );
        }
        w.set(x + 1, 84, z, "smooth_sandstone_slab");
    }

    // Keep the oak door and its light. A half-landing under the hood
    // takes the final drop from the mapped steps to the threshold.
    w.set(-1395, 73, -269, "polished_andesite_slab");
    for z in -270..=-268 {
        for y in 73..=74 {
            if z != -269 {
                w.set(-1396, y, z, "chiseled_sandstone");
            }
        }
        w.set(-1395, 76, z, "cut_sandstone");
        w.set(-1396, 77, z, "gray_stained_glass");
        w.set(-1396, 78, z, "gray_stained_glass");
        w.set(-1395, 84, z, "smooth_sandstone_slab");
    }
    for z in [-270, -268] {
        w.set(-1395, 75, z, "polished_blackstone");
        w.set(-1395, 74, z, "lantern[hanging=true]");
    }

    // Two reading benches in paved pockets off the concrete walk.
    // Keep the southern tree and the existing black lamp standard.
    for (x, y, z) in [(-1393, 73, -281), (-1394, 72, -262)] {
        for dz in -2..=2 {
            for dx in 0..=3 {
                if w.get(x + dx, y, z + dz) == "grass_block" {
                    w.set(
                        x + dx,
                        y,
                        z + dz,
                        if dz.abs() == 2 {
                            "bricks"
                        } else {
                            "smooth_stone"
                        },
                    );
                }
            }
            if dz.abs() == 2 {
                w.set(x, y + 1, z + dz, "smooth_sandstone");
                w.set(x, y + 2, z + dz, "potted_fern");
            } else {
                w.set(x, y + 1, z + dz, "dark_oak_stairs[facing=west]");
            }
        }
    }
}
