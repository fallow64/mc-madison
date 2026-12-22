//! Summer lunch on the 700 block of State. ways.jsonl marks a rotating
//! street_vendor at (-396,-259), not individual annual pitch assignments.
//! These gaps in the north tree row face south. Leave the central brick
//! bike route, the walk behind the carts and Memorial's crosswalk open.
use crate::World;

pub fn detail(w: &mut World) {
    for (x, z, cart) in [
        (-409, -260, Cart::Surco),
        (-391, -259, Cart::Fresh),
        (-370, -258, Cart::Caracas),
    ] {
        cart.place(w, x, z);
    }
}

#[derive(Clone, Copy)]
enum Cart {
    Surco,
    Fresh,
    Caracas,
}

impl Cart {
    fn place(self, w: &mut World, x: i32, z: i32) {
        let y = w.ground(x, z);
        // Include the ordering space under the awning. Skip a whole cart
        // if a later survey moves a tree, lamp or curb into its footprint.
        for a in x - 1..=x + 1 {
            for b in z - 1..=z + 1 {
                if w.ground(a, b) != y
                    || w.get(a, y, b) != "smooth_stone"
                    || (1..=4).any(|h| w.get(a, y + h, b) != "air")
                {
                    return;
                }
            }
        }
        let (body, trim, menu) = match self {
            Self::Surco => (
                "orange_concrete",
                "white_concrete",
                ["SURCO", "Peruvian Food", "Arroz con", "Pollo"],
            ),
            Self::Fresh => (
                "green_concrete",
                "red_concrete",
                ["Fresh Cool", "Drinks", "Spring rolls", "Smoothies"],
            ),
            Self::Caracas => (
                "blue_concrete",
                "red_concrete",
                ["CARACAS", "EMPANADAS", "Venezuelan", "Street Food"],
            ),
        };
        // A transparent support keeps the sign attached without darkening
        // the display that samples light at the center of the counter.
        w.set(x, y + 1, z, "barrier");
        w.sign(x, y + 1, z + 1, "south", menu, "birch", "black");
        for i in [-1, 1] {
            w.set(x + i, y + 1, z, "barrier");
        }
        let mut m = w.model(x, y + 1, z, 0., 1.25);
        let white = "white_concrete";
        let dark = "black_concrete";
        m.put(body, [0., 0.65, -0.16], [2.84, 0.72, 1.36]);
        m.put(body, [0., 1.57, -0.81], [2.84, 1.16, 0.12]);
        m.put("smooth_stone", [0., 1.055, 0.23], [2.96, 0.09, 1.12]);
        m.put(trim, [0., 2.22, -0.17], [2.96, 0.2, 1.5]);
        for side in [-1., 1.] {
            m.put(dark, [side * 1.04, 0.3, 0.49], [0.59, 0.6, 0.22]);
            m.put("iron_block", [side * 1.04, 0.3, 0.61], [0.24, 0.24, 0.04]);
            m.put(trim, [side * 1.34, 1.62, 0.43], [0.1, 1.1, 0.1]);
        }
        for i in -2..=2 {
            let stripe = if i % 2 == 0 { body } else { white };
            m.angled(
                stripe,
                [i as f32 * 0.59, 2.18, 0.94],
                [0.59, 0.10, 1.04],
                std::f32::consts::FRAC_PI_2,
                -0.18,
            );
            m.put(stripe, [i as f32 * 0.59, 2.02, 1.44], [0.59, 0.18, 0.06]);
        }
        if matches!(self, Self::Fresh) {
            m.put("melon", [-0.94, 1.31, 0.22], [0.42, 0.42, 0.42]);
            m.put("orange_concrete", [0.97, 1.38, 0.2], [0.34, 0.56, 0.34]);
            m.put(white, [0.97, 1.68, 0.2], [0.38, 0.06, 0.38]);
        } else {
            m.put("polished_andesite", [-0.91, 1.21, 0.1], [0.68, 0.22, 0.58]);
            m.put("iron_block", [-0.91, 2.53, -0.44], [0.35, 0.46, 0.35]);
            m.put(
                "polished_andesite",
                [-0.91, 2.79, -0.44],
                [0.48, 0.09, 0.48],
            );
        }
    }
}
