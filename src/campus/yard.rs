//! East Campus utility yard behind Ogg Hall. Use the mapped enclosure and
//! leave the through walk, brick buildings and rail embankment in place.
//! The steelwork is illustrative, designed to read from the public path.
use crate::World;
const CAP: &str = "smooth_stone_slab";
const PAD: &str = "smooth_stone";
const STEEL: &str = "polished_andesite";
const DARK: &str = "polished_deepslate";
const TANK: &str = "light_gray_concrete";

fn clear(w: &World, x: i32, z: i32) -> bool {
    w.ground(x, z) == 63 && w.get(x, 63, z) == "stone" && (64..=66).all(|y| w.get(x, y, z) == "air")
}

fn fence(w: &mut World) {
    use crate::buildings::frontage::face;
    use std::collections::BTreeSet;
    let mut points = BTreeSet::new();
    let vertices = [
        (-567, 275),
        (-492, 282),
        (-494, 306),
        (-507, 306),
        (-507, 314),
        (-542, 314),
        (-567, 301),
        (-567, 275),
    ];
    for edge in vertices.windows(2) {
        let (mut x, mut z) = edge[0];
        let (a, b) = edge[1];
        let (dx, dz): (i32, i32) = (a - x, b - z);
        let mut err = 0;
        loop {
            if clear(w, x, z) {
                points.insert((x, z));
            }
            if (x, z) == (a, b) {
                break;
            }
            if z == b || x != a && err <= 0 {
                x += dx.signum();
                err += dz.abs();
            } else {
                z += dz.signum();
                err -= dx.abs();
            }
        }
    }
    for &(x, z) in &points {
        let mut links = vec![];
        for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            if points.contains(&(x + a, z + b)) {
                links.push(format!("{}=true", face(a, b)));
            }
        }
        let post =
            links.len() != 2 || (x + z).rem_euclid(8) == 0 || matches!((x, z), (-567, 285 | 290));
        let bars = format!("iron_bars[{}]", links.join(","));
        w.set(x, 63, z, STEEL);
        for y in 64..=65 {
            w.set(x, y, z, if post { DARK } else { &bars });
        }
        if post {
            w.set(x, 66, z, "polished_deepslate_slab");
        }
    }
}

fn frame(w: &mut World, x: i32, z: i32) {
    for end in [z - 4, z + 4] {
        w.set(x, 64, end, "stone_bricks");
        for y in 65..=70 {
            w.set(x, y, end, if y == 67 { STEEL } else { "iron_bars" });
        }
        w.set(x, 71, end, STEEL);
    }
    for dz in -3..=3 {
        w.set(x, 71, z + dz, "polished_andesite_slab[type=top]");
        if dz % 3 == 0 {
            w.set(x, 70, z + dz, "polished_blackstone_wall");
            w.set(x, 69, z + dz, "quartz_pillar");
            w.set(x, 68, z + dz, "stone_button[face=ceiling,facing=north]");
        }
    }
}

// Thin corrugated cooling fins, a narrow top cylinder and dull ceramic
// caps distinguish a cabinet bank from a shipping container.
fn bank(w: &mut World, cx: i32, cz: i32) {
    if !(-6..=6).all(|dx| (-5..=5).all(|dz| clear(w, cx + dx, cz + dz))) {
        return;
    }
    for dx in -5i32..=5 {
        for dz in -4i32..=4 {
            let (x, z) = (cx + dx, cz + dz);
            w.set(
                x,
                63,
                z,
                if dx.abs() == 5 || dz.abs() == 4 {
                    STEEL
                } else {
                    PAD
                },
            );
            if dx.abs() <= 2 && dz.abs() <= 1 {
                w.set(x, 64, z, DARK);
                for y in 65..=67 {
                    w.set(x, y, z, TANK);
                }
                w.set(x, 68, z, CAP);
            } else if dx.abs() <= 2 && dz.abs() == 2 {
                let face = if dz < 0 { "north" } else { "south" };
                for y in 65..=66 {
                    w.set(x, y, z, &format!("iron_trapdoor[facing={face},open=true]"));
                }
            }
        }
    }
    for dx in [-2, 0, 2] {
        w.set(cx + dx, 68, cz, "polished_blackstone_wall");
        w.set(cx + dx, 69, cz, CAP);
    }
    for dx in -2..=2 {
        w.set(cx + dx, 68, cz + 1, "smooth_basalt");
    }
    for x in [cx - 4, cx + 4] {
        frame(w, x, cz);
    }
}

pub(crate) fn detail(w: &mut World) {
    fence(w);
    for (x, z) in [(-558, 288), (-540, 290), (-522, 292)] {
        bank(w, x, z);
    }
    for (x, z) in [(-555, 298), (-540, 302), (-523, 304)] {
        for dx in 0..=5 {
            let u = x + dx;
            if clear(w, u, z) {
                w.set(u, 63, z, PAD);
                w.set(
                    u,
                    64,
                    z,
                    if dx % 3 == 0 {
                        "polished_tuff"
                    } else {
                        "cyan_terracotta"
                    },
                );
                w.set(
                    u,
                    65,
                    z,
                    if dx % 3 == 0 {
                        STEEL
                    } else {
                        "waxed_exposed_cut_copper"
                    },
                );
                w.set(u, 66, z, CAP);
            }
        }
    }
    // Leave a clear aisle between the shed and the boundary. Pads and
    // fence footings stay concrete. The rest is pale coarse aggregate.
    for z in 270..=315 {
        for x in -571..=-492 {
            if clear(w, x, z) && (z - 274) * 75 >= (x + 568) * 8 && (z - 302) * 25 <= (x + 568) * 13
            {
                w.set(
                    x,
                    63,
                    z,
                    if (z == 297 || z == 298) && x > -555 {
                        STEEL
                    } else {
                        "gravel"
                    },
                );
            }
        }
    }
}
