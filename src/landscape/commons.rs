//! Small outdoor uses between Braxton Place and Brittingham Bay.
//! Lot outlines and uses follow the 2024 Dane ortho and mapped walks.
//! Planting, furniture, materials and the equipment details are interpretive.
use super::{World, hash};

fn soil(w: &World, x: i32, z: i32) -> bool {
    let y = w.ground(x, z);
    matches!(w.get(x, y, z), "grass_block" | "moss_block" | "sand")
        && matches!(w.get(x, y + 1, z), "air" | "short_grass" | "fern")
}

fn parkview(w: &mut World) {
    // Leave the broad Proudfit lawn open. Turn the mower along the
    // apartment wall and stop short of the mature trees and the walks.
    for x in -155..=-96 {
        for z in 663..=709 {
            let along = x + z - 532;
            let across: i32 = x - z + 811;
            if (0..76).contains(&along)
                && across.abs() <= 15
                && across.rem_euclid(16) < 7
                && soil(w, x, z)
            {
                w.set(x, w.ground(x, z), z, "moss_block");
            }
        }
    }

    // A short tenant cut-through from the Proudfit walk around the
    // apartment's north wall to the lower parking court.
    for i in 0_i32..=19 {
        for j in -1..=1 {
            let (x, z) = (-94 - i.min(18) + j, 699 + i);
            if !soil(w, x, z) {
                continue;
            }
            let y = w.ground(x, z);
            w.set(
                x,
                y + 1,
                z,
                if z == 715 || z == 718 {
                    "smooth_stone_slab"
                } else {
                    "air"
                },
            );
            w.set(
                x,
                y,
                z,
                if i % 4 == 2 {
                    "polished_andesite"
                } else {
                    "smooth_stone"
                },
            );
        }
    }
    for (x, z, r) in [
        (-113, 705, 3),
        (-109, 704, 2),
        (-105, 700, 2),
        (-146, 672, 3),
        (-142, 675, 2),
        (-134, 686, 2),
    ] {
        for a in x - r..=x + r {
            for b in z - r..=z + r {
                let d = (a - x) * (a - x) + (b - z) * (b - z);
                if d > r * r || !soil(w, a, b) {
                    continue;
                }
                let y = w.ground(a, b);
                w.set(a, y, b, "rooted_dirt");
                let plant = match hash(a, b) % 8 {
                    0 if d < r * r => "flowering_azalea",
                    1 | 2 if d < r * r => "azalea",
                    3 => "oxeye_daisy",
                    4 => "allium",
                    5 => "fern",
                    _ => "short_grass",
                };
                w.set(a, y + 1, b, plant);
            }
        }
    }
    for x in -111..=-109 {
        w.set(x, 63, 708, "spruce_stairs[facing=south]");
    }
}

fn brittingham(w: &mut World) {
    // The picnic area occupies only the narrow shoulder between the
    // south-east touchline and the path to the fishing pier.
    for (x, z) in [(-331, 949), (-344, 957)] {
        let y = w.ground(x, z);
        for dx in -1..=1 {
            w.set(x + dx, y + 1, z, "spruce_slab[type=top]");
            for dz in [-1, 1] {
                w.set(x + dx, y + 1, z + dz, "oak_slab");
            }
        }
        let a = x - 4;
        let g = w.ground(a, z);
        w.set(a, g, z, "andesite");
        w.set(a, g + 1, z, "nether_brick_fence");
        w.set(a, g + 2, z, "polished_blackstone_slab[type=top]");
        w.set(a, g + 3, z, "iron_trapdoor");
    }
    // A dropped picnic basket and a shared lunch.
    w.set(-330, 61, 949, "cake[bites=2]");
    w.set(-333, 60, 949, "barrel[facing=up]");
}

fn excavator(w: &mut World) {
    // On the level gravel apron, reaching east into the spoil bank.
    let y = w.ground(-455, 730);
    let mut part = |dx, h, dz, block: &str| w.set(-455 + dx, y + h, 730 + dz, block);
    for dx in -2..=2 {
        for dz in [-1, 1] {
            part(dx, 1, dz, "polished_blackstone_bricks");
            part(
                dx,
                1,
                2 * dz,
                if dz == 1 {
                    "stone_button[face=wall,facing=south]"
                } else {
                    "stone_button[face=wall,facing=north]"
                },
            );
        }
        part(dx, 1, 0, "gray_concrete");
        for dz in -1..=1 {
            part(
                dx,
                2,
                dz,
                if dx == -2 {
                    "orange_concrete"
                } else {
                    "yellow_concrete"
                },
            );
        }
    }
    for dx in -1..=0 {
        for h in 3..=4 {
            part(dx, h, -1, "black_stained_glass");
        }
        part(dx, 5, -1, "yellow_concrete");
    }
    part(-2, 3, 0, "polished_blackstone_slab");
    part(-2, 3, 1, "polished_blackstone_slab");
    part(-1, 3, 1, "yellow_concrete");
    part(-1, 4, 1, "lightning_rod[facing=up]");
    for (dx, h) in [
        (0, 3),
        (1, 3),
        (1, 4),
        (2, 4),
        (2, 5),
        (3, 5),
        (3, 6),
        (4, 6),
        (5, 6),
        (5, 5),
        (5, 4),
        (6, 4),
        (6, 3),
    ] {
        part(dx, h, 0, "yellow_concrete");
    }
    for dx in 2..=4 {
        part(dx, 3, 0, "end_rod[facing=east]");
    }
    part(5, 3, 0, "gray_concrete");
    for dz in 0..=1 {
        part(6, 2, dz, "polished_blackstone_stairs[facing=east]");
        part(5, 2, dz, "polished_blackstone_slab");
    }
}

fn braxton(w: &mut World) {
    // Only the western half of the mapped construction parcel is fenced
    // in the aerial. Keep the north-south public walk and both car aisles.
    for x in -469..=-433 {
        for z in 714..=748 {
            if !soil(w, x, z) {
                continue;
            }
            let y = w.ground(x, z);
            let material = match (y, hash(x, z) % 7) {
                (60, 0 | 1) => "tuff",
                (60, _) => "gravel",
                (61.., 0) => "packed_mud",
                (61.., 1 | 2) => "dirt",
                _ => "coarse_dirt",
            };
            w.set(x, y, z, material);
            w.set(x, y + 1, z, "air");
            let side = x == -469 || x == -433;
            let end = z == 714 || z == 748;
            if !(side || end) || (x == -469 && (733..=740).contains(&z)) {
                continue;
            }
            let post = side && (z % 6 == 0 || z == 741) || end && (x + 469) % 6 == 0;
            let panel = if post {
                "polished_andesite"
            } else if side {
                "iron_bars[north=true,south=true]"
            } else {
                "iron_bars[east=true,west=true]"
            };
            for h in 1..=2 {
                w.set(x, y + h, z, panel);
            }
            if post {
                w.set(x, y + 3, z, "orange_carpet");
            }
        }
    }
    // Pipe bundles on the street side. Timber dunnage separates the
    // lower courses from the gravel.
    for x in -461..=-456 {
        for z in 717..=719 {
            w.set(
                x,
                61,
                z,
                if x == -460 || x == -457 {
                    "stripped_spruce_log[axis=z]"
                } else {
                    "air"
                },
            );
            w.set(x, 62, z, "waxed_oxidized_copper");
            if z == 718 {
                w.set(x, 63, z, "waxed_oxidized_copper");
            }
        }
    }
    excavator(w);
}

pub(crate) fn detail(w: &mut World) {
    parkview(w);
    brittingham(w);
    braxton(w);
}
