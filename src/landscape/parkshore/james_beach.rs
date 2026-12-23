//! OSM James Madison Beach and swimming_area, City of Madison Parks
//! (cityofmadison.com/parks/find-a-park/water/beaches). No swim ropes.
//! The day's visitors' belongings and the passing boat are illustrative.
use crate::{World, ix, landscape::hash};

fn strand(w: &mut World) {
    // The mapped sand and lake masks diverge here. The interpolated land
    // dips below Mendota between them. Carry the beach across that trough
    // to the actual waterline, stopping at the existing diagonal walk.
    for z in -1007..=-967 {
        let Some(edge) = (850..=896).rev().find(|&x| w.get(x, 60, z) == "water") else {
            continue;
        };
        for d in 1..=12 {
            let x = edge + d;
            let y = w.ground(x, z);
            if !(59..=60).contains(&y)
                || !matches!(w.get(x, y, z), "grass_block" | "moss_block" | "sand")
                || !matches!(w.get(x, y + 1, z), "air" | "short_grass")
                || (y == 59 && w.get(x, 61, z) != "air")
                || w.get(x, 62, z) != "air"
            {
                break;
            }
            let h = hash(x, z);
            let end = (-997 - z).max(z + 974);
            let beach = end <= 0 || end * 2 + d <= 11 + (h % 3) as i32;
            if y == 59 {
                w.set(x, 59, z, "sand");
                w.ground[ix(x, z)] = 60;
            }
            if beach || y == 59 {
                // Broken buff band where waves have washed over the sand.
                let wet = d == 1 && !h.is_multiple_of(5) || d == 2 && h.is_multiple_of(4);
                w.set(x, 60, z, if wet { "sandstone" } else { "sand" });
                w.set(x, 61, z, "air");
            } else if d <= 2 && !h.is_multiple_of(5) {
                w.set(
                    x,
                    60,
                    z,
                    if h & 1 == 0 {
                        "andesite"
                    } else {
                        "cobblestone"
                    },
                );
                w.set(
                    x,
                    61,
                    z,
                    match h % 6 {
                        0 | 1 => "andesite_slab",
                        2 => "mossy_cobblestone_slab",
                        _ => "air",
                    },
                );
            } else if d <= 5 && w.get(x, 60, z) == "grass_block" {
                match h % 7 {
                    0 => w.set(x, 61, z, "firefly_bush"),
                    1 | 2 => w.set(x, 61, z, "short_grass"),
                    3 => w.set(x, 61, z, "azure_bluet"),
                    _ => (),
                }
            }
        }
    }
}

fn on_sand(w: &World, x: i32, z: i32) -> bool {
    matches!(w.get(x, 60, z), "sand" | "sandstone") && (61..=64).all(|y| w.get(x, y, z) == "air")
}

fn shade(w: &mut World) {
    // Two low chairs under a scalloped parasol. Keep its skirt two
    // blocks above the seats and out of the sightline down the walk.
    let (x, z) = (885, -991);
    if !(-2i32..=2).all(|i| (-2i32..=2).all(|j| i.abs() + j.abs() > 3 || on_sand(w, x + i, z + j)))
    {
        return;
    }
    for y in 61..=63 {
        w.set(x, y, z, "birch_fence");
    }
    for i in -2i32..=2 {
        for j in -2i32..=2 {
            let r = i.abs() + j.abs();
            if r > 3 {
                continue;
            }
            let outer = i.abs().max(j.abs()) == 2;
            let cloth = match (outer, r) {
                (true, 2) => "smooth_quartz_slab[type=top]",
                (true, _) => "red_wool",
                (false, 1) => "smooth_quartz_slab",
                _ => "red_wool",
            };
            w.set(x + i, if outer { 63 } else { 64 }, z + j, cloth);
        }
    }
    for j in [-1, 1] {
        w.set(x + 1, 61, z + j, "birch_stairs[facing=east]");
        w.set(x, 61, z + j, "birch_slab");
    }
    w.set(x + 1, 61, z, "cyan_concrete");
    w.set(x + 1, 62, z, "white_carpet");
}

fn towels(w: &mut World) {
    for (x, z, color) in [
        (878, -986, "cyan_carpet"),
        (880, -987, "yellow_carpet"),
        (869, -977, "red_carpet"),
    ] {
        if (0..3).all(|i| on_sand(w, x, z + i)) {
            for i in 0..3 {
                w.set(x, 61, z + i, if i == 1 { "white_carpet" } else { color });
            }
        }
    }
    // A half-finished sand fort, down at the wet edge.
    for (x, z, block) in [
        (875, -985, "sandstone_wall"),
        (875, -984, "sandstone_slab"),
        (876, -984, "sandstone_wall"),
        (876, -985, "sandstone_slab"),
        (876, -983, "flower_pot"),
    ] {
        if on_sand(w, x, z) {
            w.set(x, 61, z, block);
        }
    }
}

fn dinghy(w: &mut World) {
    // Beyond the mapped swimming area, well inside the rowing shell's
    // course. Low, single-handed lateen rig with a striped racing sail.
    let (x, z) = (870, -1042);
    if !(-4..=4).all(|i| {
        (-2..=2).all(|j| {
            w.get(x + i, 60, z + j) == "water" && (61..=69).all(|y| w.get(x + i, y, z + j) == "air")
        })
    }) {
        return;
    }
    for i in -2..=2 {
        w.set(x + i, 60, z, "red_concrete");
        w.set(
            x + i,
            61,
            z,
            match i {
                -1 => "spruce_trapdoor",
                0 => "smooth_quartz",
                _ => "smooth_quartz_slab",
            },
        );
    }
    for j in [-1, 1] {
        w.set(
            x,
            60,
            z + j,
            "smooth_quartz_slab[type=top,waterlogged=true]",
        );
    }
    for h in 2..=5 {
        w.set(x, 60 + h, z, "birch_fence");
    }
    // Forward tack, raked yard and a low boom projecting past the stern.
    for (i, top) in [4, 5, 7, 8, 7, 5, 4].into_iter().enumerate() {
        let u = x + 2 - i as i32;
        w.set(u, 62, z + 1, "iron_chain[axis=x]");
        for h in 3..=top {
            let cloth = match h {
                4 => "yellow_wool",
                5 => "orange_wool",
                6 => "red_wool",
                _ => "white_wool",
            };
            w.set(u, 60 + h, z + 1, cloth);
        }
    }
}

pub(super) fn detail(w: &mut World) {
    strand(w);
    shade(w);
    towels(w);
    dinghy(w);
}
