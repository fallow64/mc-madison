//! Clover Commons, 1320 Bowen Court. East elevation off Regent Street.
//! MPM's tour_1_CloverCommons.jpg shows the opposite end and courtyard.
//! Adapt its stacked balconies, pale reveals and brick podium to this wing.
use crate::World;

const BRICK: &str = "bricks";
const FRAME: &str = "polished_deepslate";
const CAP: &str = "smooth_stone_slab";
const STONE: &str = "smooth_stone";

// Keep the glass behind the face. The upper half slab shades the opening
// without sacrificing a whole metre of daylight at each lintel.
fn window(w: &mut World, x: i32, floor: i32, z: i32, glass: &str) {
    w.set(x, floor + 1, z, "polished_deepslate_slab");
    w.set(x - 1, floor + 1, z, FRAME);
    w.set(x, floor + 2, z, "air");
    w.set(x, floor + 3, z, "polished_deepslate_slab[type=top]");
    w.set(x - 1, floor + 2, z, glass);
    w.set(x - 1, floor + 3, z, glass);
}

fn balcony(w: &mut World, z: i32, floor: i32) {
    // Four metres wide, with a clear landing inside the outer guard.
    w.set(-1200, floor, z, STONE);
    w.set(-1199, floor, z, FRAME);
    let rail = match z {
        540 | 550 => "nether_brick_fence[south=true,west=true]",
        543 | 553 => "nether_brick_fence[north=true,west=true]",
        _ => "nether_brick_fence[north=true,south=true]",
    };
    w.set(-1199, floor + 1, z, rail);
    if matches!(z, 540 | 543 | 550 | 553) {
        w.set(
            -1200,
            floor + 1,
            z,
            "nether_brick_fence[east=true,west=true]",
        );
    }
    if matches!(z, 541 | 551) {
        w.set(-1201, floor + 1, z, "dark_oak_door[facing=east,half=lower]");
        w.set(-1201, floor + 2, z, "dark_oak_door[facing=east,half=upper]");
    } else {
        for y in floor + 1..=floor + 2 {
            w.set(-1201, y, z, "gray_stained_glass");
        }
    }
    w.set(-1201, floor + 3, z, "black_stained_glass");
}

pub fn detail(w: &mut World) {
    // OSM (-1199.61,527.99) -> (-1200.25,547.24) -> (-1200.50,554.89).
    // 303771.grid steps up at z=532 and 535. Follow the roof and
    // floor planes under those returns rather than levelling the setbacks.
    for z in 528..=554 {
        let x = if z < 540 { -1200 } else { -1201 };
        let roof = match z {
            528..=531 => 66,
            532..=534 => 73,
            _ => 77,
        };
        let loggia = matches!(z, 540..=543 | 550..=553);
        // Retain the generated openings and the passage beside the shops.
        for y in 61..=63 {
            if matches!(w.get(x, y, z), "dark_oak_planks" | "light_gray_concrete") {
                w.set(x, y, z, BRICK);
            }
        }
        w.set(x, 64, z, BRICK);
        if z >= 532 {
            w.set(x + 1, 64, z, "polished_andesite_slab[type=top]");
        }
        for y in 65..=roof {
            let block = if y == roof {
                STONE
            } else if z <= 539 || z == 554 || (544..=549).contains(&z) && y <= 71 {
                BRICK
            } else if loggia {
                FRAME
            } else {
                "polished_andesite"
            };
            w.set(x, y, z, block);
        }
        w.set(x, roof + 1, z, CAP);
        for floor in [64, 68, 72] {
            if floor + 3 >= roof {
                break;
            }
            if loggia {
                balcony(w, z, floor);
            } else if matches!(z, 533 | 536..=538 | 545..=546 | 548) {
                let glass = match (z, floor) {
                    (533 | 548, _) | (_, 68) => "gray_stained_glass",
                    _ => "cyan_stained_glass",
                };
                window(w, x, floor, z, glass);
            }
        }
        if (544..=549).contains(&z) {
            w.set(x + 1, 72, z, CAP);
        }
    }
    // Thin planted roof visible in Dane 2024 tile (0,1). Leave the central
    // equipment and parapets alone, replacing only exposed membrane.
    for x in -1209..=-1202 {
        for z in 536..=553 {
            if w.get(x, 77, z) == "gray_terracotta" && w.get(x, 78, z) == "air" {
                w.set(x, 77, z, "moss_block");
            }
        }
    }
}
