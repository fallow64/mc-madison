//! Local sidewalk landings, after grade has placed its half steps.
use crate::World;

fn replace(w: &mut World, x: i32, y: i32, z: i32, from: &str, to: &str) {
    if w.get(x, y, z) == from && (1..=2).all(|h| w.get(x, y + h, z) == "air") {
        w.set(x, y, z, to);
    }
}

fn franklin(w: &mut World) {
    // Keep a level strip on the house side of the tree pits. The outer
    // slabs still descend to the two gravel aprons.
    for z in -730..=-710 {
        for x in z + 1677..=z + 1680 {
            replace(w, x, 61, z, "grass_block", "smooth_stone");
            replace(w, x, 61, z, "andesite", "smooth_stone");
        }
    }
    replace(w, 960, 61, -716, "grass_block", "smooth_stone");
    for (x, z) in [(956, -725), (957, -724), (964, -716)] {
        replace(w, x, 61, z, "smooth_stone_slab", "smooth_stone");
    }
}

fn butler(w: &mut World) {
    // Carry the walk across the driveway at driveway grade. Keep the tree
    // and the fern in the bank, with two half steps between them.
    for z in -589..=-577 {
        for x in z + 1445..=z + 1448 {
            replace(w, x, 64, z, "grass_block", "smooth_stone");
            replace(w, x, 64, z, "gray_concrete", "andesite");
        }
    }
    for z in -576..=-574 {
        replace(w, 869, 64, z, "grass_block", "smooth_stone");
        for x in 870..=872 {
            replace(w, x, 65, z, "grass_block", "smooth_stone");
        }
    }
    replace(w, 870, 65, -576, "smooth_stone_slab", "smooth_stone");
    for z in -576..=-575 {
        if w.get(869, 64, z) == "smooth_stone" {
            replace(w, 869, 65, z, "air", "smooth_stone_slab");
        }
    }
}

fn main_street(w: &mut World) {
    // The corner is level at 77 on both sides of these ridges. Leave
    // the lower slabs at either end of the block for the actual descent.
    for z in -263..=-245 {
        for x in 1028..=1035 {
            if w.get(x, 77, z) == "smooth_stone" {
                replace(w, x, 78, z, "smooth_stone_slab", "air");
            }
        }
    }
    // Return the short paving spur to the lawn below the glass frontage.
    for x in 1036..=1037 {
        replace(w, x, 77, -259, "smooth_stone", "grass_block");
    }
    for (x, z, plant) in [
        (1039, -261, "fern"),
        (1039, -260, "azure_bluet"),
        (1038, -260, "fern"),
        (1038, -259, "azure_bluet"),
        (1037, -259, "fern"),
        (1037, -258, "azure_bluet"),
        (1036, -258, "fern"),
        (1036, -257, "fern"),
        (1035, -257, "azure_bluet"),
    ] {
        if w.get(x, 77, z) == "grass_block" {
            replace(w, x, 78, z, "air", plant);
        }
    }
}

fn railroad(w: &mut World) {
    // Three straight courses alongside the white crossing. Keep the
    // middle row of slabs at x=1440 and square both landings to it.
    replace(w, 1439, 61, -485, "smooth_stone_slab", "smooth_stone");
    replace(w, 1441, 61, -483, "smooth_stone_slab", "air");
    replace(w, 1441, 60, -485, "gray_concrete", "smooth_stone");
}

// The Mifflin service drive and the adjacent lot share one apron.
// The survey dips beneath both, including two rows at the building
// edge. Match the surrounding pavement before lotpaint lays its stripes.
fn mifflin(w: &mut World) {
    for z in -780..=-766 {
        for x in 1221_i32.max(445 - z)..=1239 {
            let y = w.ground(x, z);
            if !(58..=59).contains(&y) || (61..=63).any(|h| w.get(x, h, z) != "air") {
                continue;
            }
            let surface = match w.get(x, y, z) {
                "gray_terracotta" => "gray_terracotta",
                "gray_concrete" => "gray_concrete",
                _ => continue,
            };
            if !(y + 1..=60).all(|h| {
                let b = w.get(x, h, z);
                matches!(b, "air" | "gray_concrete_slab" | "deepslate_brick_slab")
                    || b.starts_with("deepslate_brick_stairs")
            }) {
                continue;
            }
            for h in y..60 {
                w.set(x, h, z, "dirt");
            }
            w.set(x, 60, z, surface);
            w.ground[crate::ix(x, z)] = 60;
        }
    }
}

// On Webster the road and walk run at different levels. Give the meters
// and lamps a stone footing, continuing the sidewalk out to the curb.
// Leave the tree at its original grade and the driveway flush.
fn webster(w: &mut World) {
    for x in 790..=810 {
        for z in x - 1280..=x - 1279 {
            let y = w.ground(x, z);
            if !(70..=72).contains(&y) || w.get(x, y, z) != "grass_block" {
                continue;
            }
            if (312..=316).contains(&(x + z)) {
                w.set(x, y, z, "coarse_dirt");
                continue;
            }
            w.set(x, y, z, "polished_andesite");
        }
    }
    // Remove the alternating raised blocks along the inside of the meters.
    for x in 790..=810 {
        for z in x - 1279..=x - 1277 {
            let y = w.ground(x, z);
            if w.get(x, y, z) == "smooth_stone"
                && w.get(x, y + 1, z) == "smooth_stone_slab"
                && !matches!(x+z, 311..=313 | 328..=329)
            {
                w.set(x, y + 1, z, "air");
            }
        }
    }
}

pub(crate) fn detail(w: &mut World) {
    mifflin(w);
    webster(w);
    franklin(w);
    butler(w);
    main_street(w);
    railroad(w);
}
