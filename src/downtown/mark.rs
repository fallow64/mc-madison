//! The Madison Mark, 221 King. Keep the scanned dogleg, stepped penthouse
//! and existing floor plates. Two glazed stacks turn the upper facade
//! towards the Square above a wider, three-storey brick base.
//! 306771 first returns and the King Street elevations on p. 2 of
//! https://static1.squarespace.com/static/5edd9aba7536f464a017dc30/t/61db6e65465d877dcadd7702/1641770606760/PrincipalMadison_Madison%2BMark_Brochure.pdf
use crate::World;

const LIMESTONE: &str = "smooth_sandstone";
const BUFF: &str = "yellow_terracotta";
const TRIM: &str = "smooth_quartz";
const SPANDREL: &str = "dark_prismarine";
const GLASS: &str = "light_blue_stained_glass";

// The two wings meet at an obtuse angle above the Wilson restaurants.
// The downstream corner and elevator overrun are already in the roof data.
fn wings(w: &mut World) {
    for z in -163..=-120 {
        for x in 1120..=1156 {
            for y in 84..=112 {
                let wall = w.get(x, y, z);
                if !matches!(
                    wall,
                    "bricks" | "smooth_sandstone" | "gray_stained_glass" | "black_stained_glass"
                ) {
                    continue;
                }
                if ![(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dz)| {
                    w.get(x + dx, y, z + dz) == "air" && w.get(x + dx * 2, y, z + dz * 2) == "air"
                }) {
                    continue;
                }
                let block = if wall.ends_with("glass") {
                    GLASS
                } else if matches!(y, 103 | 107 | 112) {
                    TRIM
                } else {
                    LIMESTONE
                };
                w.set(x, y, z, block);
            }
        }
    }
}

fn king_bays(w: &mut World) {
    // Bring the two projecting bays forward one metre. Leave the open
    // setback above the shops, including the entire pedestrian frontage.
    for x in 1124..=1147 {
        let u = x - 1124;
        let bay = matches!(u,4..=7 | 16..=19);
        let balcony = matches!(u,1..=3 | 9..=14 | 20..=22);
        let front = if bay { -164 } else { -162 };
        for y in 84..=107 {
            let floor = (y - 82) % 3 == 0;
            let trim = matches!(y, 103 | 107);
            let block = if bay {
                if floor || y == 107 { SPANDREL } else { GLASS }
            } else if trim {
                TRIM
            } else if floor || !balcony {
                LIMESTONE
            } else if matches!(u, 3 | 9 | 14 | 20) {
                BUFF
            } else {
                "light_gray_stained_glass"
            };
            w.set(x, y, front, block);
            // Seal the returns on both sides of each projecting stack.
            if bay && matches!(u, 4 | 7 | 16 | 19) {
                for z in [-163, -162] {
                    w.set(x, y, z, if floor || y == 107 { SPANDREL } else { GLASS });
                }
            } else if !bay {
                w.set(x, y, -163, "air");
            }
            for z in front + 1..=-161 {
                // Remove the previous staggered face behind the glass.
                if z < -161 && bay && matches!(u, 4 | 7 | 16 | 19) {
                    continue;
                }
                if z < -161
                    || matches!(
                        w.get(x, y, z),
                        "bricks" | "gray_stained_glass" | "smooth_sandstone"
                    )
                {
                    w.set(
                        x,
                        y,
                        z,
                        if floor || y == 107 {
                            "oak_planks"
                        } else {
                            "air"
                        },
                    );
                }
            }
            if bay && matches!(u, 4 | 7 | 16 | 19) && !floor && y != 107 {
                w.set(x, y, front, "cyan_stained_glass");
            }
        }
        w.set(x, 108, front, "smooth_quartz_slab");
    }
    for (i, x) in [1125, 1133, 1136, 1144].into_iter().enumerate() {
        for story in 0..7 {
            let y = 85 + 3 * story;
            // The door opens inward at the end opposite the return rail.
            let door = x + if i == 0 || i == 2 { 2 } else { 0 };
            for (h, half) in [(1, "lower"), (2, "upper")] {
                w.set(
                    door,
                    y + h,
                    -162,
                    &format!("birch_door[facing=south,half={half}]"),
                );
                w.set(door, y + h, -161, "air");
            }
            for dx in 0..3 {
                for z in -164..=-163 {
                    w.set(x + dx, y, z, "smooth_sandstone_slab[type=top]");
                }
                // Glass at the west and east balconies catches the sky.
                w.set(
                    x + dx,
                    y + 1,
                    -164,
                    "light_blue_stained_glass_pane[east=true,west=true]",
                );
            }
            if matches!(i, 0 | 3) {
                let edge = x + if i == 0 { 0 } else { 2 };
                w.set(
                    edge,
                    y + 1,
                    -163,
                    "light_blue_stained_glass_pane[north=true,south=true]",
                );
                w.set(
                    edge,
                    y + 1,
                    -164,
                    if i == 0 {
                        "light_blue_stained_glass_pane[east=true,south=true]"
                    } else {
                        "light_blue_stained_glass_pane[west=true,south=true]"
                    },
                );
            }
            let key = story * 11 + i as i32 * 5;
            if key % 4 == 1 {
                w.set(x + 1, y + 1, -163, "spruce_stairs[facing=south]");
            } else if key % 5 == 2 {
                w.set(x + 1, y + 1, -163, "potted_fern");
            }
            if matches!(key % 7, 0 | 2 | 5) {
                let cx = x + 1;
                // Soft light behind the actual room furnishings.
                if w.get(cx, y + 3, -159) == "oak_planks" {
                    w.set(cx, y + 3, -159, "ochre_froglight");
                }
            }
        }
    }
    // Each glazed projection is just large enough for a window seat or
    // a tiny desk. Alternate which side is lit, keeping some floors dark.
    for (i, x) in [1129, 1141].into_iter().enumerate() {
        for level in 0..7 {
            let y = 85 + level * 3;
            let key = (level * 3 + 5 * i as i32) % 7;
            let table = x + key % 2;
            w.set(
                table,
                y + 1,
                -163,
                if key < 3 {
                    "bookshelf"
                } else {
                    "spruce_slab[type=top]"
                },
            );
            w.set(
                x + 1 - key % 2,
                y + 1,
                -163,
                if key % 3 == 0 {
                    "warped_stairs[facing=north]"
                } else {
                    "mangrove_stairs[facing=north]"
                },
            );
            if key < 3 {
                w.set(table, y + 2, -163, "lantern");
            } else if key == 4 {
                w.set(table, y + 2, -163, "potted_fern");
            }
        }
    }
}

// The brick crown steps up at the central bay. Pick up the limestone
// spandrel at the ground-floor canopy, allowing for the change in grade.
fn cornice(w: &mut World) {
    for x in 1121..=1152 {
        let Some(z) =
            (-170..=-167).find(|&z| matches!(w.get(x, 79, z), "bricks" | "smooth_sandstone"))
        else {
            continue;
        };
        let mid = (1134..=1140).contains(&x);
        for y in [76, 83] {
            w.set(x, y, z, if mid && y == 76 { SPANDREL } else { LIMESTONE });
            if w.get(x, y, z - 1) == "air" {
                w.set(x, y, z - 1, "smooth_sandstone_slab[type=top]");
            }
        }
        if mid {
            w.set(x, 84, z, "bricks");
            w.set(x, 85, z, "smooth_quartz_slab");
        }
    }
}

pub(crate) fn detail(w: &mut World) {
    wings(w);
    king_bays(w);
    cornice(w);
}
