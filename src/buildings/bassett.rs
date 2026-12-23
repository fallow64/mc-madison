//! The end of the 501 W Main apartments overlooks the shared drive
//! from South Bassett. The window seats and garden are illustrative.
use crate::World;

pub(crate) fn detail(w: &mut World) {
    // Bring the narrow end out to the roof overhang. Cut through the
    // old wall into each apartment, keeping the existing floor levels.
    for floor in [64, 67, 70] {
        for x in 303..=306 {
            let jamb = x == 303 || x == 306;
            let skirt = match (floor, jamb) {
                (64, _) => "bricks",
                (_, true) => "smooth_quartz",
                _ => "stripped_spruce_log[axis=x]",
            };
            w.set(x, floor, 432, skirt);
            for y in floor + 1..=floor + 2 {
                if jamb {
                    w.set(x, y, 431, "smooth_quartz");
                    w.set(x, y, 432, "stripped_spruce_log");
                } else {
                    w.set(x, y, 431, "air");
                    w.set(x, y, 432, "light_gray_stained_glass");
                }
            }
            if !jamb {
                w.set(x, floor, 431, "oak_planks");
                w.set(x, floor + 1, 431, "birch_stairs[facing=south]");
            }
        }
        // A return window on the Bassett side and a narrow light facing
        // the space between the two Main Street apartment buildings.
        for (x, z) in [(309, 427), (301, 429)] {
            w.set(x, floor, z, "smooth_quartz");
            for h in 1..=2 {
                w.set(x, floor + h, z, "gray_stained_glass");
            }
        }
        if floor != 64 {
            for x in 304..=305 {
                w.set(x, floor, 433, "spruce_slab[type=top]");
            }
        }
    }
    for x in 303..=306 {
        w.set(x, 73, 432, "deepslate_tiles");
        w.set(x, 73, 433, "deepslate_tile_slab");
    }
    // Warm reading lights set into the ceilings behind the seats.
    for (x, y) in [(304, 67), (305, 70), (304, 73)] {
        w.set(x, y, 430, "ochre_froglight");
    }

    // Keep both the diagonal vehicle apron and its changing grade.
    // A brick border links the bay to a small flagstone seat recess.
    for x in 303..=310 {
        if matches!(w.get(x, 64, 433), "grass_block" | "andesite") {
            w.set(x, 64, 433, "bricks");
        }
    }
    for x in 307..=314 {
        for z in 430..=432 {
            if w.get(x, 64, z) == "grass_block" {
                w.set(x, 64, z, if z == 432 { "bricks" } else { "smooth_stone" });
            }
        }
    }
    for (x, z) in [(309, 432), (310, 432), (311, 431), (312, 430)] {
        w.set(x, 64, z, "bricks");
    }
    for x in 309..=310 {
        w.set(x, 65, 430, "spruce_stairs[facing=north]");
    }
    for (x, z) in [(308, 430), (311, 430), (303, 433), (307, 433)] {
        w.set(x, 64, z, "grass_block");
        w.set(
            x,
            65,
            z,
            if z == 430 {
                "flowering_azalea"
            } else {
                "azalea"
            },
        );
    }
}
