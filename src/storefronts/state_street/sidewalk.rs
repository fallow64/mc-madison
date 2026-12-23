//! One-block-deep displays in the window recesses. Leave the next row
//! free for pedestrians, including under the stepped glass canopy.
use super::{AIR, BLACK, World};

pub(super) fn display(w: &mut World, front: &[(i32, i32, i32)], entry: i32, d: i32, name: &str) {
    type Display = fn(&mut World, i32, i32, i32);
    let (offset, width, place): (_, _, Display) = match name {
        "Colectivo" => (-4, 3, coffee),
        "Royal Mart" => (2, 2, produce),
        "Anthology" => (-3, 2, prints),
        _ => return,
    };
    let x = entry + offset;
    let Some(&(_, y, wall)) = front.iter().find(|p| p.0 == x) else {
        return;
    };
    let z = wall + d;
    for u in x..x + width {
        if !front.contains(&(u, y, wall))
            || !(0..=1).all(|i| {
                let v = z + i * d;
                w.ground(u, v) == y
                    && matches!(w.get(u, y, v), "smooth_stone" | "stone_bricks")
                    && (1..=2).all(|h| w.get(u, y + h, v) == AIR)
            })
        {
            return;
        }
    }
    place(w, x, y + 1, z);
}

fn coffee(w: &mut World, left: i32, y: i32, z: i32) {
    let x = left + 1;
    // A shared newspaper and two takeaway cups on a pedestal table.
    w.set(x - 1, y, z, "warped_stairs[facing=west]");
    w.set(x + 1, y, z, "warped_stairs[facing=east]");
    w.set(x, y, z, "barrier");
    let mut m = w.model(x, y, z, 0., 0.68);
    m.put(BLACK, [0., 0.045, 0.], [0.54, 0.09, 0.54]);
    m.put(BLACK, [0., 0.4, 0.], [0.12, 0.8, 0.12]);
    m.put("spruce_planks", [0., 0.8, 0.], [0.94, 0.09, 0.77]);
    m.angled(
        "birch_planks",
        [0., 0.86, -0.1],
        [0.39, 0.03, 0.35],
        0.22,
        0.,
    );
    for u in [-0.3, 0.3] {
        m.put("smooth_quartz", [u, 0.955, 0.12], [0.145, 0.22, 0.145]);
        m.put("cyan_concrete", [u, 0.96, 0.12], [0.15, 0.09, 0.15]);
        m.put(BLACK, [u, 1.08, 0.12], [0.17, 0.03, 0.17]);
    }
}

fn produce(w: &mut World, x: i32, y: i32, z: i32) {
    // Slatted apple crates. Keep the top of the display below eye level.
    for (u, fruit) in [(x, "red_concrete"), (x + 1, "lime_terracotta")] {
        w.set(u, y, z, "barrel[facing=up]");
        let mut m = w.model(u, y, z, 0., 0.6);
        for side in [-0.42, 0.42] {
            m.put("oak_planks", [side, 1.1, 0.], [0.07, 0.2, 0.78]);
            m.put("oak_planks", [0., 1.1, side], [0.91, 0.2, 0.07]);
        }
        for a in [-0.22, 0., 0.22] {
            for b in [-0.19, 0.19] {
                m.angled(fruit, [a, 1.15, b], [0.215, 0.29, 0.265], a, 0.);
            }
        }
        m.angled(fruit, [0.04, 1.34, 0.], [0.23, 0.21, 0.21], -0.24, 0.12);
    }
}

fn prints(w: &mut World, x: i32, y: i32, z: i32) {
    // Two rows of small prints tucked behind the lips of a wooden rack.
    for u in x..=x + 1 {
        w.set(u, y, z, "barrier");
    }
    let mut m = w.model(x, y, z, 0., 0.65);
    for u in [-0.275, 1.275] {
        m.put(BLACK, [u, 0.71, 0.], [0.075, 1.42, 0.1]);
        m.put(BLACK, [u, 0.05, 0.], [0.15, 0.1, 0.64]);
    }
    m.put("spruce_planks", [0.5, 0.97, 0.], [1.72, 1.04, 0.115]);
    let colors = [
        "cyan_concrete",
        "pink_terracotta",
        "yellow_terracotta",
        "green_terracotta",
    ];
    for row in 0..2 {
        let h = 0.49 + row as f32 * 0.49;
        m.put("oak_planks", [0.5, h, 0.12], [1.72, 0.1, 0.2]);
        for col in 0..4 {
            let u = col as f32 * 0.41 - 0.115;
            m.put("smooth_quartz", [u, h + 0.235, 0.085], [0.355, 0.43, 0.055]);
            m.put(
                colors[(col + row * 2) % 4],
                [u, h + 0.26, 0.12],
                [0.27, 0.29, 0.025],
            );
        }
    }
}
