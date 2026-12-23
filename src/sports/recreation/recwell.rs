//! UW RecWell floor maps, rotated with Dayton along the north wall.
//! https://recwell.wisc.edu/wp-content/uploads/sites/659/2021/06/Nick-Floor-Maps.pdf
//! Y values refer to the walking surface block, from the pool deck up.
use super::{AIR, BLUE, DARK, LIGHT, RED, STEEL, TILE, WHITE, World};

const MAPLE: &str = "birch_planks";
const RUBBER: &str = "gray_concrete";
const STEPS: &str = "smooth_quartz_slab";
const RAIL: &str = "glass_pane";
const BENCH: &str = "polished_blackstone_slab";
const LAMP: &str = "ochre_froglight";

fn fill(w: &mut World, [x, y, z]: [i32; 3], [a, b, c]: [i32; 3], block: &str) {
    for u in x..=a {
        for v in z..=c {
            for h in y..=b {
                w.set(u, h, v, block);
            }
        }
    }
}

// Signs are flush with the north face of the counter or wall.
fn label(w: &mut World, [x, y, z]: [i32; 3], width: i32, text: &str) {
    w.inscription(
        [
            x as f64 + width as f64 / 2.,
            y as f64 + 0.5,
            z as f64 - 0.04,
        ],
        [180., 0.],
        [1.8, 2.],
        text,
        "#FFFFFF",
        true,
    );
}

fn lobby(w: &mut World) {
    fill(
        w,
        [-468, 65, 203],
        [-459, 65, 203],
        "polished_andesite_stairs[facing=north]",
    );
    for z in 204..=213 {
        for x in -469..=-452 {
            let mat = if x == -463 || z == 206 {
                RED
            } else if z < 207 || x < -463 {
                RUBBER
            } else {
                MAPLE
            };
            w.set(x, 64, z, mat);
        }
    }
    // Check-in lanes, open on the side toward the desk.
    for z in [204, 206, 208] {
        fill(w, [-460, 65, z], [-459, 65, z], STEEL);
        w.set(
            -460,
            66,
            z,
            "polished_blackstone_button[face=floor,facing=west]",
        );
        w.set(-459, 66, z, "light_weighted_pressure_plate");
    }
    fill(w, [-462, 65, 214], [-452, 68, 214], "stripped_oak_wood");
    fill(w, [-461, 67, 213], [-453, 67, 213], RED);
    label(w, [-461, 67, 213], 9, "MEMBER SERVICES");
    fill(w, [-461, 65, 211], [-453, 65, 211], TILE);
    for x in -461..=-453 {
        w.set(
            x,
            66,
            211,
            if matches!(x, -459 | -455) {
                "polished_blackstone_stairs[facing=north]"
            } else {
                "oak_slab"
            },
        );
        if x % 2 == 0 {
            w.set(x, 68, 211, LAMP);
        }
    }
    for x in [-461, -453] {
        w.set(x, 65, 212, TILE);
    }
    for x in [-468, -467, -466, -465] {
        w.set(x, 65, 212, "red_nether_brick_stairs[facing=south]");
    }
    for x in [-468, -464] {
        w.set(x, 65, 213, "smooth_stone");
        w.set(x, 66, 213, "azalea_leaves[persistent=true]");
    }
    // Slatted ceiling and an illuminated spine through the stair hall.
    for x in -469..=-452 {
        for z in [205, 210, 215] {
            w.set(x, 69, z, if x % 4 == 0 { LAMP } else { "oak_planks" });
        }
    }
    // The fitness balcony turns around the stair at its south landing.
    fill(w, [-451, 69, 216], [-443, 69, 218], "smooth_stone");
    fill(w, [-451, 70, 218], [-443, 70, 218], RAIL);
    for x in [-451, -443] {
        fill(w, [x, 70, 216], [x, 70, 217], RAIL);
    }
    for (i, (y, name)) in [
        (58, "POWER HOUSE"),
        (64, "COURTS 1 + 2"),
        (69, "FLEX DECK"),
        (75, "GYM SERVICES"),
        (81, "TRACK"),
    ]
    .into_iter()
    .enumerate()
    {
        // Keep the landings at z=208 and 215 connected. Guard only the long edges.
        for x in [-450, -445] {
            fill(w, [x, y + 1, 209], [x, y + 1, 214], RAIL);
            w.set(x, y + 1, 209, STEEL);
            w.set(x, y + 1, 214, STEEL);
        }
        fill(w, [-449, y + 1, 218], [-446, y + 3, 218], DARK);
        fill(w, [-449, y + 3, 218], [-446, y + 3, 218], RED);
        label(w, [-449, y + 3, 218], 4, name);
        label(w, [-449, y + 2, 218], 4, ["LL", "01", "02", "03", "04"][i]);
        fill(w, [-449, y, 217], [-446, y, 217], LIGHT);
    }
    // Under the lower courts, separate the locker lanes from free weights.
    for x in [-466, -462, -458, -454, -443, -439] {
        for z in 205..=212 {
            fill(w, [x, 59, z], [x, 60, z], "light_gray_concrete");
            w.set(x, 61, z, if z % 4 == 0 { RED } else { STEEL });
            w.set(x + 1, 60, z, "iron_trapdoor[facing=east,open=true]");
        }
        fill(
            w,
            [x, 62, 205],
            [x, 62, 212],
            if x % 3 == 0 { LAMP } else { WHITE },
        );
    }
}

fn power_rack(w: &mut World, x: i32, y: i32, z: i32) {
    fill(w, [x - 2, y, z - 1], [x + 2, y, z + 2], RUBBER);
    fill(w, [x - 1, y, z], [x + 1, y, z + 2], MAPLE);
    for dx in [-1, 1] {
        fill(w, [x + dx, y + 1, z], [x + dx, y + 3, z], DARK);
        w.set(x + dx * 2, y + 2, z, "black_concrete");
        w.set(x + dx, y + 3, z, RED);
    }
    w.set(x, y + 3, z, "iron_bars");
    w.set(x, y + 2, z, "end_rod[facing=east]");
    fill(w, [x, y + 1, z + 1], [x, y + 1, z + 2], BENCH);
}

fn studio(w: &mut World, [x, y, z]: [i32; 3], [a, c]: [i32; 2], name: &str) {
    // The stepped north glazing comes right up to the east studios.
    // Their doors open west onto the gym floor instead.
    let west_door = x >= -388;
    let mid = (x + a).div_euclid(2);
    fill(w, [x, y, z], [a, y, c], MAPLE);
    fill(w, [x, y + 1, c], [a, y + 4, c], "light_gray_concrete");
    fill(
        w,
        [x + 1, y + 2, c],
        [a - 1, y + 3, c],
        "light_blue_stained_glass",
    );
    for u in [x, a] {
        fill(w, [u, y + 1, z], [u, y + 4, c - 1], RAIL);
    }
    for u in x..=a {
        if west_door || !(mid..=mid + 1).contains(&u) {
            fill(w, [u, y + 1, z], [u, y + 3, z], "glass");
        }
        w.set(u, y + 4, z, RED);
        w.set(u, y + 4, c - 1, if u % 3 == 0 { LAMP } else { WHITE });
    }
    if west_door {
        let door = (z + c) / 2;
        fill(w, [x, y + 1, door - 1], [x, y + 3, door], AIR);
        fill(w, [x, y + 4, door - 3], [x, y + 4, door + 2], RED);
        w.inscription(
            [x as f64 - 0.04, y as f64 + 4.5, door as f64],
            [90., 0.],
            [1.8, 2.],
            name,
            "#FFFFFF",
            true,
        );
    } else {
        label(w, [x, y + 4, z], a - x + 1, name);
    }
    for u in (x + 2..a - 1).step_by(3) {
        for v in (z + 2..c - 3).step_by(4) {
            fill(
                w,
                [u, y + 1, v],
                [u, y + 1, v + 1],
                if u % 2 == 0 {
                    "cyan_carpet"
                } else {
                    "blue_carpet"
                },
            );
            w.set(u, y + 1, v + 2, "smooth_stone_slab");
        }
    }
}

fn fitness(w: &mut World) {
    // Rubbery lifting islands and shared central aisles in the Power House.
    for x in [-463, -456] {
        for z in [223, 230, 237, 244, 251] {
            power_rack(w, x, 58, z);
        }
    }
    fill(w, [-466, 59, 218], [-452, 63, 218], RUBBER);
    fill(w, [-466, 62, 217], [-452, 62, 217], RED);
    label(w, [-466, 62, 217], 15, "POWER HOUSE");
    for x in [-466, -458, -451] {
        fill(w, [x, 63, 220], [x, 63, 253], LAMP);
    }
    studio(w, [-449, 58, 222], [-437, 235], "REVOLUTION");
    // Wet classroom opens onto the pool deck.
    fill(w, [-449, 59, 239], [-437, 62, 239], WHITE);
    fill(w, [-448, 61, 238], [-438, 61, 238], BLUE);
    label(w, [-448, 61, 238], 11, "WET CLASSROOM");
    for z in [242, 246, 250] {
        for x in [-446, -441] {
            fill(
                w,
                [x, 59, z],
                [x + 2, 59, z],
                "smooth_quartz_slab[type=top]",
            );
            for dx in [0, 2] {
                w.set(x + dx, 59, z + 1, "oak_stairs[facing=south]");
            }
        }
    }
    studio(w, [-369, 69, 209], [-349, 215], "MOMENTUM");
    studio(w, [-388, 75, 206], [-376, 214], "BALANCE");
    studio(w, [-369, 75, 209], [-349, 220], "SPARK");
    studio(w, [-465, 81, 211], [-452, 221], "ELEVATION");

    // Banks of treadmills face out through the stepped Dayton glazing.
    // Keep a clear aisle along the inside of every bank.
    for (y, end) in [(64, -358), (69, -373), (75, -393)] {
        let z = if y == 64 { 210 } else { 209 };
        for x in -439..=end {
            w.set(x, y, z + 5, RED);
            if x % 2 != 0 || x.rem_euclid(16) < 4 {
                continue;
            }
            fill(w, [x, y + 1, z + 1], [x, y + 1, z + 2], BENCH);
            w.set(x, y + 1, z, STEEL);
            w.set(x, y + 2, z, "polished_blackstone_stairs[facing=north]");
        }
        for x in (-437..=end).step_by(8) {
            let pier = if x > -380 { 208 } else { 205 };
            fill(w, [x, y + 1, pier], [x, y + 4, pier], WHITE);
            w.set(x, y + 3, pier + 1, LAMP);
        }
    }
    for x in [-429, -420, -411, -402, -393] {
        power_rack(w, x, 64, 217);
        power_rack(w, x, 75, 217);
    }
    // Mirror wall, scarlet band and diagonal accent from the Level 1 gym.
    for x in -435i32..=-388 {
        for y in 65..=73 {
            let block = if x >= -397 {
                match (x + y).rem_euclid(10) {
                    0..=2 => RED,
                    3..=5 => DARK,
                    6 | 7 => "yellow_terracotta",
                    _ => RUBBER,
                }
            } else if y == 68 {
                RED
            } else if (x + 1) % 6 == 0 {
                WHITE
            } else {
                "light_gray_stained_glass"
            };
            w.set(x, y, 220, block);
        }
    }
    // Double-height opening over the weights. The running stripe
    // continues around the void, with glazing along all three edges.
    for x in -442..=-371 {
        let open = (-422..=-399).contains(&x);
        let edge = if open { 208 } else { 215 };
        if open {
            fill(w, [x, 68, 209], [x, 71, 215], AIR);
            w.set(x, 69, edge, RED);
            if x % 6 == 0 {
                fill(w, [x, 71, 213], [x, 74, 213], "iron_chain[axis=y]");
                w.set(x, 70, 213, LAMP);
            }
        }
        w.set(x, 70, edge, RAIL);
    }
    for x in [-423, -398] {
        fill(w, [x, 70, 209], [x, 71, 215], AIR);
        fill(w, [x, 70, 208], [x, 70, 215], RAIL);
        fill(w, [x, 69, 209], [x, 69, 215], RED);
    }
}

fn natatorium(w: &mut World) {
    // Entry to the spectator gallery at either end of the fitness hall.
    fill(w, [-385, 65, 220], [-375, 68, 220], WHITE);
    fill(w, [-385, 67, 219], [-375, 67, 219], BLUE);
    label(w, [-385, 67, 219], 11, "SPECTATOR SEATING");
    for x in [-433, -419, -405, -391, -377, -363] {
        fill(w, [x, 65, 221], [x + 1, 73, 221], WHITE);
        for z in 222..=228 {
            let y = 64 - (z - 222) * 6 / 7;
            if z > 222 {
                fill(
                    w,
                    [x, y + 1, z],
                    [x + 1, y + 1, z],
                    "smooth_quartz_stairs[facing=north]",
                );
            }
        }
    }
    // Continuous tile datum, pennants over the two approach zones and
    // starting blocks at both ends of the long pool.
    for x in -434..=-355 {
        for z in [231, 257] {
            w.set(x, 58, z, if x % 6 == 0 { LIGHT } else { TILE });
        }
        w.set(x, 58, 230, BLUE);
    }
    for x in [-434, -383] {
        for z in (233..=254).step_by(3) {
            w.set(x, 59, z, STEEL);
            w.set(x, 60, z, STEPS);
        }
    }
    for x in [-429, -388] {
        for z in 231..=257 {
            w.set(x, 65, z, "iron_bars");
            if z % 2 == 1 {
                w.set(x, 64, z, if z % 4 == 1 { "red_wool" } else { "white_wool" });
            }
        }
        for z in [231, 257] {
            fill(w, [x, 59, z], [x, 65, z], STEEL);
        }
    }
    // Keep the backstroke lines well clear of the high boards.
    for z in [237, 250] {
        fill(w, [-355, 59, z], [-355, 67, z], WHITE);
        fill(w, [-355, 68, z], [-353, 68, z], TILE);
    }
    fill(w, [-355, 68, 237], [-354, 68, 250], TILE);
    fill(w, [-355, 69, 237], [-355, 69, 240], "iron_bars");
    fill(w, [-355, 69, 244], [-355, 69, 250], "iron_bars");
    fill(w, [-355, 59, 248], [-353, 59, 248], TILE);
    // The scoreboard faces the grandstand and sits inside the south wall.
    fill(w, [-418, 65, 259], [-400, 71, 259], DARK);
    fill(w, [-418, 71, 258], [-400, 71, 258], RED);
    label(w, [-418, 71, 258], 19, "WISCONSIN   /   SWIM + DIVE");
    for i in 0..4 {
        label(
            w,
            [-418, 69 - i, 259],
            19,
            [
                "1     56.32          5     53.29",
                "2     55.61          6     54.87",
                "3     54.03          7     55.25",
                "4     52.90          8     56.70",
            ][i as usize],
        );
    }
    for x in [-417, -401] {
        fill(w, [x, 72, 259], [x, 74, 259], STEEL);
        w.set(x, 70, 258, LIGHT);
    }
}

fn upstairs(w: &mut World) {
    // The western gym has full-height space above courts 7 and 8. A
    // narrow gallery ties the track to the central switchback stair.
    for x in -466..=-433 {
        w.set(x, 82, 221, RAIL);
        w.set(x, 81, 221, DARK);
    }
    for x in [-465, -453, -441] {
        fill(w, [x, 74, 225], [x, 74, 253], LIGHT);
    }
    // Divider and service counter between the two banks of courts.
    for y in [64, 75] {
        fill(
            w,
            [-434, y + 1, 225],
            [-434, y + 8, 253],
            "light_gray_concrete",
        );
        fill(w, [-435, y + 5, 225], [-435, y + 5, 253], RED);
        fill(w, [-434, y + 9, 225], [-434, y + 10, 253], WHITE);
    }
    fill(w, [-432, 76, 226], [-427, 79, 226], DARK);
    fill(w, [-432, 79, 225], [-427, 79, 225], RED);
    label(w, [-432, 79, 225], 6, "GYM SERVICES");
    fill(w, [-432, 76, 224], [-427, 76, 224], TILE);
    for x in [-459, -443, -417, -401, -385, -369] {
        for z in [224, 254] {
            fill(w, [x - 2, 75, z], [x + 2, 75, z], RED);
        }
    }
    // Racquetball courts run across the strip north of the upper gym.
    fill(w, [-425, 81, 213], [-397, 81, 222], MAPLE);
    for x in [-425, -411, -397] {
        fill(w, [x, 82, 213], [x, 86, 222], WHITE);
    }
    // The glass court fronts take the place of the track railing here.
    fill(w, [-425, 82, 212], [-397, 82, 212], AIR);
    for x in -425..=-397 {
        fill(w, [x, 82, 222], [x, 86, 222], WHITE);
        if !matches!(x, -420 | -419 | -406 | -405) {
            fill(w, [x, 82, 213], [x, 85, 213], "glass");
        }
        w.set(x, 86, 213, DARK);
        if matches!(x, -422 | -416 | -408 | -402) {
            fill(w, [x, 81, 214], [x, 81, 221], RED);
        }
    }
    // Sprint ramp rises from the third floor to the west studio. Each
    // two-block run gains one metre using half steps.
    for x in -465..=-451 {
        let rise = (-451 - x).min(12);
        let y = 75 + rise / 2;
        for z in 204..=206 {
            fill(w, [x, 76, z], [x, 85, z], AIR);
            let edge = z == 204 || z == 206;
            w.set(x, y, z, if edge { RED } else { RUBBER });
            if rise % 2 == 1 {
                w.set(
                    x,
                    y + 1,
                    z,
                    if edge {
                        "red_nether_brick_slab"
                    } else {
                        "smooth_stone_slab"
                    },
                );
            }
        }
        if x >= -462 {
            for z in [203, 207] {
                w.set(x, 82, z, RAIL);
            }
        }
    }
    fill(w, [-450, 82, 203], [-450, 82, 207], RAIL);
    // Rails around the open side of the jogging oval, including the bends.
    for x in -432..=-352 {
        for z in 208..=256 {
            if matches!(w.get(x, 81, z), RED | WHITE)
                && [(-1, 0), (1, 0), (0, -1), (0, 1)]
                    .iter()
                    .any(|&(a, b)| w.get(x + a, 81, z + b) == AIR)
                && w.get(x, 82, z) == AIR
            {
                w.set(x, 82, z, RAIL);
            }
        }
    }
}

// The Dayton curtain wall has a projecting metal base and alternating
// high and low bands of glass. End the deep overhang at the first fold.
fn dayton(w: &mut World, p: &super::Plan) {
    for x in -470..=-346 {
        let Some(z) = (198..=210).find(|&z| p.contains(&(x, z))) else {
            continue;
        };
        let entry = x <= -458;
        let high = (-431..=-390).contains(&x);
        let brow = if high { 86 } else { 83 };
        for y in 70..=87 {
            let material = if y == 70 || y == brow || y == brow + 1 {
                if entry { STEEL } else { "smooth_stone" }
            } else if y > brow + 1 {
                "gray_stained_glass"
            } else if y == 76 {
                "red_stained_glass"
            } else if y >= 77 && x.rem_euclid(4) == 0 {
                "black_concrete"
            } else if y < 76 && x.rem_euclid(12) == 0 {
                RUBBER
            } else {
                super::GLASS
            };
            w.set(x, y, z, material);
        }
        let depth = if entry { 2 } else { 1 };
        for d in 1..=depth {
            let u = z - d;
            if !p.contains(&(x, u)) {
                w.set(x, 69, u, if entry { DARK } else { STEEL });
                w.set(x, 88, u, "smooth_stone_slab[type=top]");
                w.set(x, brow, u, "smooth_stone_slab[type=top]");
            }
        }
        if entry && x % 4 == 0 {
            w.set(x, 69, z - 1, LAMP);
        }
    }
}

pub(super) fn finish(w: &mut World, p: &super::Plan) {
    dayton(w, p);
    lobby(w);
    fitness(w);
    natatorium(w);
    upstairs(w);
}
