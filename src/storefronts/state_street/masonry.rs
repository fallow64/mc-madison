//! Use shallow sills over the surveyed openings and bracket the cornice.
use super::{AIR, World};

#[derive(Clone, Copy)]
struct Finish {
    sill: &'static str,
    coping: &'static str,
    bracket: &'static str,
}

const LIMESTONE: Finish = Finish {
    sill: "dark_oak_trapdoor",
    coping: "smooth_sandstone_slab",
    bracket: "smooth_sandstone_stairs",
};
const PAINTED: Finish = Finish {
    sill: "birch_trapdoor",
    coping: "smooth_quartz_slab",
    bracket: "smooth_quartz_stairs",
};
const COPPER: Finish = Finish {
    sill: "waxed_weathered_copper_trapdoor",
    coping: "waxed_weathered_cut_copper_slab",
    bracket: "waxed_weathered_cut_copper_stairs",
};
const IRON: Finish = Finish {
    sill: "iron_trapdoor",
    coping: "polished_blackstone_slab",
    bracket: "polished_blackstone_stairs",
};

fn finish(name: &str) -> Finish {
    match name {
        "Anthology" | "Little" | "The Soap" | "Red Square" | "Whisky Jack's" | "Mimosa"
        | "Botanist" | "Paul's Club" | "Goodman's" => COPPER,
        "LeC's" | "Chocolate" | "Michelangelos" | "Wisconsin" | "Little Sweet" | "Mackesey's"
        | "Parthenon" | "Mediterranean" | "El Aguila" => PAINTED,
        "Target" | "Walgreens" | "Colectivo" | "Rally House" | "MOOYAH" | "UW Credit"
        | "RAYGUN" | "CHIPOTLE" | "sweetgreen" | "The Guild" | "Popeyes" | "jamba"
        | "Puregreen" | "City Bar" => IRON,
        _ => LIMESTONE,
    }
}

// A roof edge can step at the join between lots. Group neighbouring
// openings by absolute elevation, independent of the sidewalk datum.
pub(super) fn dress(w: &mut World, d: i32, front: &[(i32, i32, i32)], name: &str) {
    if name == "STATE STREET" {
        return;
    }
    let f = finish(name);
    let back = if d > 0 { "north" } else { "south" };
    let bracket = format!("{}[facing={back},half=top]", f.bracket);
    let mut windows = Vec::new();
    for &(x, g, z) in front {
        if d > 0 && matches!(x, 193..=208 | 328..=372) {
            // The measured elevations in upper.rs span multiple tenants.
            continue;
        }
        let out = z + d;
        let top = (g + 4..=g + 20)
            .find(|&h| w.get(x, h, z) == AIR)
            .unwrap_or(g + 21)
            - 1;
        // No false cornice partway up a tower or on low porch roofs.
        if (g + 8..=g + 19).contains(&top)
            && w.get(x, top, out) == AIR
            && w.get(x, top - 1, out) == AIR
            && !w.get(x, top - 1, z).contains("glass")
            && w.get(x, top + 1, z - d) == AIR
            && w.get(x, top - 1, z - d) != AIR
        {
            w.set(x, top, out, f.coping);
            if (x - front[0].0) % 3 == 0 || x == front.last().unwrap().0 {
                w.set(x, top - 1, out, &bracket);
            }
        }
        for h in g + 5..top.min(g + 16) {
            let glass = |y| w.get(x, y, z).ends_with("glass");
            if !glass(h) || glass(h - 1) || !glass(h + 1) {
                continue;
            }
            let high = h + 2 + i32::from(glass(h + 2));
            if !glass(high) && (h..high).all(|y| w.get(x, y, out) == AIR) {
                windows.push((h, high, z, x));
            }
        }
    }
    windows.sort_unstable();
    for bay in windows.chunk_by(|a, b| a.0 == b.0 && a.1 == b.1 && a.2 == b.2 && a.3 + 1 == b.3) {
        if bay.len() > 3 {
            continue;
        }
        let (h, high, z, _) = bay[0];
        let out = z + d;
        // Leave clear glass between the sill and lintel. Omit the
        // entire lintel if a cornice bracket already occupies part of it.
        let clear = bay.iter().all(|&(_, _, _, u)| w.get(u, high, out) == AIR);
        for &(_, _, _, x) in bay {
            w.set(x, h, out, f.sill);
            if clear {
                w.set(x, high, out, f.coping);
            }
        }
    }
}
