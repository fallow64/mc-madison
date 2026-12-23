//! Small summer details. Use blocks for the planting and furniture where
//! possible, reserving displays for suspended benches.
use super::{AIR, Door, Entry, Porch, World, beside_window};
use crate::world::models::Model;

impl Door {
    // Align the model's X and Z axes with the frontage's u and d axes.
    fn yaw(self) -> f32 {
        (-self.a as f32).atan2(self.b as f32)
    }
}

fn swing(model: &mut Model, ceiling: f32, wood: &'static str, cloth: &'static str) {
    // Both ropes run through the arm rests to the bench. The underside
    // of the top slab sits half a metre above the beam's block origin.
    model.put(wood, [0.5, 0.39, 0.], [1.76, 0.1, 0.62]);
    model.put(wood, [0.5, 0.68, -0.27], [1.76, 0.48, 0.08]);
    for s in [-1., 1.] {
        model.put(wood, [0.5 + 0.82 * s, 0.67, 0.02], [0.12, 0.08, 0.56]);
        model.put(
            "stripped_oak_wood",
            [0.5 + 0.82 * s, (ceiling + 0.44) / 2., 0.18],
            [0.04, ceiling - 0.44, 0.04],
        );
        model.put(cloth, [0.5 + 0.38 * s, 0.5, 0.04], [0.74, 0.12, 0.54]);
    }
}

const FLOWERS: [&str; 5] = [
    "potted_fern",
    "potted_red_tulip",
    "potted_cornflower",
    "potted_oxeye_daisy",
    "potted_azalea_bush",
];

pub(super) fn porch(w: &mut World, e: &Entry, style: &Porch, side: i32, beam: i32) {
    let p = e.door;
    let seed = e.seed / 13;
    // A carpet under a solid lintel can reduce a two-block passage.
    // Keep the mat under a raised soffit with air above the threshold.
    if side >= 2 && seed % 5 < 3 && (1..=2).all(|h| p.get(w, 0, 1, h) == AIR) {
        let mat = ["brown_carpet", "gray_carpet", "green_carpet", "red_carpet"];
        p.set(w, 0, 1, 1, mat[(seed / 5) % mat.len()]);
    }
    if style.compact || side < 2 {
        return;
    }

    let free = |u| (1..beam).all(|h| p.get(w, u, 1, h) == AIR) && !beside_window(w, p, u, 1, 1);
    let wood = if style.deck == "oak_planks" {
        "spruce"
    } else {
        "oak"
    };
    if side == 3 && seed.is_multiple_of(9) && free(-2) && free(-1) {
        let (x, z) = p.at(-2, 1);
        let mut bench = w.model(x, p.y + 1, z, p.yaw(), 0.7);
        let fabric = ["red_wool", "cyan_wool", "green_wool", "blue_wool"];
        swing(
            &mut bench,
            beam as f32 - 0.5,
            style.cap(),
            fabric[(seed / 3) % fabric.len()],
        );
        if std::env::var_os("MADISON_PROBES").is_some() {
            eprintln!("SWING {x} {} {z} {} {}", p.y, p.a, p.b);
        }
    } else if free(-1) {
        p.set(w, -1, 1, 1, &format!("{wood}_stairs[facing={}]", p.back()));
        if side == 3 && !beside_window(w, p, -2, 1, 1) && (1..=2).all(|h| p.get(w, -2, 1, h) == AIR)
        {
            if seed.is_multiple_of(2) {
                p.set(w, -2, 1, 1, &format!("{wood}_stairs[facing={}]", p.back()));
            } else {
                p.set(
                    w,
                    -2,
                    1,
                    1,
                    &format!("{wood}_stairs[facing={},half=top]", p.back()),
                );
                p.set(w, -2, 1, 2, FLOWERS[(seed / 2) % FLOWERS.len()]);
            }
        }
    }
}

// Mix the apartment's location into the lot seed so stacks do not all
// have the same furnishings, even on buildings with a regular floor pitch.
fn apartment_seed(seed: usize, u: i32, floor: i32) -> usize {
    let k =
        seed as u32 ^ (u as u32).wrapping_mul(0x9e3779b9) ^ (floor as u32).wrapping_mul(0x85ebca6b);
    (k ^ (k >> 16)) as usize
}

pub(super) fn balcony(w: &mut World, e: &Entry, u: i32, d: i32, h: i32) {
    let p = e.door;
    let seed = apartment_seed(e.seed, u, p.y + h);
    let side = if (seed / 10).is_multiple_of(2) { -1 } else { 1 };
    match seed % 10 {
        0 | 1 => {
            // Replace a single front corner with a full-height planter.
            // The two adjacent panes already connect into its sides.
            let pot = ["terracotta", "smooth_quartz", "spruce_planks"];
            p.set(w, u + side, d, h + 1, pot[(seed / 20) % pot.len()]);
            p.set(w, u + side, d, h + 2, FLOWERS[(seed / 60) % FLOWERS.len()]);
        }
        2 => {
            // Lay a folded towel on the rail, leaving the landing free.
            let cloth = ["cyan_carpet", "yellow_carpet", "red_carpet", "blue_carpet"];
            p.set(w, u, d, h + 2, cloth[(seed / 20) % cloth.len()]);
            let (x, z) = p.at(u, d);
            if std::env::var_os("MADISON_PROBES").is_some() {
                eprintln!("TOWEL {x} {} {z} {} {}", p.y + h, p.a, p.b);
            }
        }
        _ => {}
    }
}
