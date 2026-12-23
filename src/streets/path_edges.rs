//! Brittingham's wooded verge and the courtyard off South Broom.
use crate::World;

fn brittingham(w: &mut World) {
    // Stay on the inside of the trees, away from the sand along the water.
    for z in 997..=1031 {
        for x in z - 1499..=z - 1490 {
            if w.get(x, 59, z) == "sand" && w.get(x, 60, z) == "air" {
                w.set(x, 59, z, "grass_block");
            }
        }
    }
    // Carry the lighter park path up to the point where the two dark
    // lanes meet. Leave the original diagonal through path intact.
    for z in 1033..=1037 {
        let center = -456 + (z - 1033);
        for x in center - 1..=center + 1 {
            if w.get(x, 59, z) == "cyan_terracotta" && w.get(x, 60, z) == "air" {
                w.set(x, 59, z, "andesite");
            }
        }
    }
}

fn broom(w: &mut World) {
    // Follow the glass wall on a single grade. Fill the staggered half
    // steps over the existing pavement and widen into the lawn at the turn.
    for z in 395..=400 {
        for x in 919 - z..=922 - z {
            if (63..=64).any(|y| w.get(x, y, z) != "air") {
                continue;
            }
            if matches!(w.get(x, 62, z), "grass_block" | "stone_slab")
                || (w.get(x, 62, z) == "air" && w.get(x, 61, z) == "cyan_terracotta")
            {
                w.set(x, 62, z, "cyan_terracotta");
            }
        }
    }
    // A square landing faces the lower court. The remaining half step
    // runs across the route instead of splitting it down the middle.
    for z in 392..=394 {
        for x in 523..=526 {
            if matches!(w.get(x, 62, z), "grass_block" | "stone_slab") && w.get(x, 63, z) == "air" {
                w.set(x, 62, z, "cyan_terracotta");
            }
        }
    }
    for z in 391..=394 {
        if matches!(w.get(527, 61, z), "grass_block" | "cyan_terracotta")
            && matches!(w.get(527, 62, z), "air" | "stone_slab")
            && w.get(527, 63, z) == "air"
        {
            w.set(527, 61, z, "cyan_terracotta");
            w.set(527, 62, z, "stone_slab");
        }
    }
}

pub(crate) fn detail(w: &mut World) {
    brittingham(w);
    broom(w);
}
