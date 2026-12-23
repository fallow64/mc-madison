//! Short parking rows measured in the Dane County 2024 orthophoto.
//! The downtown grid runs along x-z (toward the northeast) and x+z
//! (toward the lake). Four units along either axis give a 2.83 m bay.
use crate::World;
use std::f32::consts::FRAC_PI_4;

const DECK: &str = "light_gray_concrete";

fn clear(w: &World, x: i32, y: i32, z: i32) -> bool {
    matches!(w.get(x, y, z), DECK | "gray_terracotta" | "cyan_terracotta")
        && (1..=3).all(|h| w.get(x, y + h, z) == "air")
}

// Only like-parity pairs in this frame are actual block centres.
pub(super) fn cell(u: i32, v: i32) -> (i32, i32) {
    ((u + v) / 2, (v - u) / 2)
}

pub(super) fn bank(w: &mut World, y: i32, v: i32, start: i32, end: i32, cross: bool) {
    for u in (start..=end).step_by(4) {
        for q in v - 3..=v + 3 {
            if (u + q) % 2 != 0 {
                continue;
            }
            let (x, z) = if cross { cell(q, u) } else { cell(u, q) };
            if clear(w, x, y, z) {
                let paint = if w.get(x, y, z) == DECK {
                    "white_concrete"
                } else {
                    DECK
                };
                w.set(x, y, z, paint);
            }
        }
    }
}

// The long axis is x+z for shore-parallel rows, x-z for cross rows.
// Match collision cells to the rotated body and skip the entire vehicle
// on any grade change, stripe or furniture conflict.
pub(super) fn park(w: &mut World, y: i32, u: i32, v: i32, cross: bool) {
    let mut cells = Vec::with_capacity(8);
    for side in -1..=1 {
        for depth in -2..=2 {
            if (u + v + side + depth) % 2 != 0 {
                continue;
            }
            let (x, z) = if cross {
                cell(u + depth, v + side)
            } else {
                cell(u + side, v + depth)
            };
            if !clear(w, x, y, z) {
                return;
            }
            cells.push((x, z));
        }
    }
    let seed = (u * 4517 + v * 1093).unsigned_abs();
    let mut yaw = if cross { FRAC_PI_4 } else { -FRAC_PI_4 };
    if seed.is_multiple_of(3) {
        yaw += std::f32::consts::PI
    }
    w.park_car(cells, y + 1, yaw, seed);
}

fn terrace(w: &mut World) {
    // Monona Terrace east deck above the rail and highway tunnels.
    // Keep the turning loop at the northeast end, pedestrian bridge
    // and lake-side connection completely outside the parking banks.
    for (v, end) in [(1135, 1091), (1153, 1091), (1161, 1091), (1179, 1083)] {
        bank(w, 71, v, 1047, end, false);
    }
    for (u, v) in [
        (1077, 1153),
        (1053, 1179),
        (1057, 1179),
        (1065, 1179),
        (1069, 1179),
    ] {
        park(w, 71, u, v, false);
    }
    // Low central divider and the shorter curb behind the last row.
    for (v, end) in [(1157, 1091), (1183, 1083)] {
        for u in (1047..=end).step_by(2) {
            let (x, z) = cell(u, v);
            if w.get(x, 71, z) == DECK && clear(w, x, 71, z) {
                w.set(x, 72, z, "smooth_stone_slab");
            }
        }
    }
}

fn quisling(w: &mut World) {
    // The white-edged wings are apartment roofs. The lot runs beside
    // the tall wing, with two already striped rows flanking its drive.
    for (u, v) in [(875, -101), (875, -97), (891, -104), (891, -96)] {
        park(w, 73, u, v, true);
    }
    // Compact ventilators on the stepped service roofs. Keep the original
    // parapets, mechanical pad and the long open run of roof membrane.
    for (x, y, z) in [(388, 89, -522), (409, 86, -512), (405, 86, -499)] {
        if (-1..=1).all(|a| {
            (0..=1).all(|b| {
                matches!(w.get(x + a, y, z + b), DECK | "smooth_stone")
                    && (1..=2).all(|h| w.get(x + a, y + h, z + b) == "air")
            })
        }) {
            for a in -1..=1 {
                w.set(
                    x + a,
                    y + 1,
                    z,
                    if a == 0 {
                        "polished_deepslate"
                    } else {
                        "smooth_stone"
                    },
                );
                w.set(
                    x + a,
                    y + 2,
                    z,
                    if a == 0 {
                        "waxed_exposed_copper_grate"
                    } else {
                        "smooth_stone_slab"
                    },
                );
                w.set(x + a, y + 1, z + 1, "polished_andesite_slab");
            }
        }
    }
}

fn gerry(w: &mut World) {
    // A single short row along the house side of the rear drive. Leave
    // the throat, tree trunks and the crossing walk to the east open.
    for z in (398..=410).step_by(3) {
        for x in -814..=-810 {
            if clear(w, x, 60, z) {
                w.set(x, 60, z, DECK);
            }
        }
    }
    for z in [402, 405] {
        if (-814..=-811).all(|x| (z..=z + 1).all(|k| clear(w, x, 60, k))) {
            crate::streets::streetlife::parked(w, -812, z, 1, z as u32 * 73);
        }
    }
    // Continue the planted strip in the recess between trees.
    for z in 384..=387 {
        if clear(w, -802, 60, z) {
            w.set(-802, 60, z, "rooted_dirt");
            w.set(
                -802,
                61,
                z,
                if z == 385 {
                    "flowering_azalea"
                } else {
                    "azalea"
                },
            );
        }
    }
}

fn gilman(w: &mut World) {
    // Carry the paved shoulder around the bend, then step down uniformly
    // to the narrow lawn against the brick facade.
    for x in -53..=-50 {
        for z in [-279, -278] {
            if w.ground(x, z) != 67 || !clear(w, x, 67, z) {
                continue;
            }
            if z == -279 {
                w.set(x, 67, z, "dirt");
                w.set(x, 68, z, "cyan_terracotta");
                w.ground[crate::ix(x, z)] = 68;
            } else {
                w.set(x, 68, z, "polished_andesite_slab");
            }
        }
    }
}

fn west_main(w: &mut World) {
    // Follow the diagonal brick frontage around the loading corner.
    // Let grade::finish lay the half-step on the lower concrete apron.
    for z in 375..=379 {
        for x in 348..=353 {
            if w.ground(x, z) != 63 || !clear(w, x, 63, z) {
                continue;
            }
            if x + z < 727 || x < 349 {
                w.set(x, 63, z, "air");
                w.set(x, 62, z, DECK);
                w.ground[crate::ix(x, z)] = 62;
            } else {
                w.set(x, 63, z, DECK);
            }
        }
    }

    // Join the concrete bays across the asphalt seam without painting
    // over the stall dividers or the through lane.
    for z in 368..=374 {
        for x in 344..=354 {
            if w.ground(x, z) == 62 && w.get(x, 62, z) == "gray_terracotta" && clear(w, x, 62, z) {
                w.set(x, 62, z, DECK);
            }
        }
    }
}

pub(crate) fn detail(w: &mut World) {
    terrace(w);
    quisling(w);
    gerry(w);
    gilman(w);
    west_main(w);

    // Hancock residential court. Retain the service aisle between rows.
    bank(w, 62, 191, 1517, 1537, false);
    for (u, v) in [(1523, 191), (1531, 191), (1527, 208)] {
        park(w, 62, u, v, false);
    }

    // U-Haul yard off West Washington. The vehicle display and office
    // banks stop short of the fork in the driveway.
    // Finish the municipal paving here first so the late aerial pass
    // won't superimpose a second set of lines over the display row.
    for u in -454..=-430 {
        for v in 449..=460 {
            if (u + v) % 2 == 0 {
                let (x, z) = cell(u, v);
                if w.get(x, 62, z) == "gray_terracotta" {
                    w.set(x, 62, z, "cyan_terracotta");
                }
            }
        }
    }
    bank(w, 62, -468, 419, 443, true);
    for v in [437, 441] {
        park(w, 62, -468, v, true);
    }
    for v in [417, 455] {
        bank(w, 62, v, -452, -432, false);
    }
    for (u, v) in [(-446, 417), (-446, 455), (-438, 455)] {
        park(w, 62, u, v, false);
    }

    // The Masonic Center has surveyed paint on both sides of its drive.
    park(w, 70, 1087, -3, false);
    for u in [1091, 1100] {
        park(w, 70, u, 12, false);
    }

    // Capitol Heat and Power. Parking is on the warehouse side only.
    // Mark the edge of the clear service apron around the circular tank.
    bank(w, 60, 694, 1998, 2018, false);
    for u in [2000, 2004, 2012] {
        park(w, 60, u, 694, false);
    }
    for u in (1980..=2010).step_by(2) {
        let (x, z) = cell(u, 718);
        if w.get(x, 60, z) == DECK && clear(w, x, 60, z) {
            w.set(x, 60, z, "yellow_concrete");
        }
    }
}
