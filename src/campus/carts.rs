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
        // An open end gives the vendor a two-block-high working aisle behind
        // the counter. The sign hangs from the centre panel below the hatch.
        for i in -1..=1 {
            w.set(
                x + i,
                y + 1,
                z,
                if i == 0 { body } else { "polished_blackstone" },
            );
            w.set(x + i, y + 3, z - 1, body);
            w.set(x + i, y + 3, z, trim);
            if i != 0 && !matches!(self, Self::Fresh) {
                w.set(x + i, y + 2, z, "iron_bars");
            }
        }
        w.sign(x, y + 1, z + 1, "south", menu, "birch", "black");
        match self {
            Self::Surco => {
                // Orange and white Surco branding with a vent over the grill.
                w.set(x - 1, y + 4, z, "andesite_wall");
                w.set(x - 1, y + 1, z, "smoker[facing=south]");
                w.set(x, y + 2, z, "heavy_weighted_pressure_plate");
                for i in -1..=1 {
                    w.set(
                        x + i,
                        y + 3,
                        z + 1,
                        if i == 0 { "white_wool" } else { "orange_wool" },
                    );
                }
            }
            Self::Fresh => {
                // Fruit display, juice tap and a fruit-colored fascia with a red lip.
                w.set(x - 1, y + 1, z, "melon");
                w.set(x + 1, y + 1, z, "barrel[facing=south]");
                w.set(x, y + 2, z, "light_weighted_pressure_plate");
                w.set(x - 1, y + 2, z, "potted_jungle_sapling");
                w.set(x + 1, y + 2, z, "tripwire_hook[facing=south]");
                // Back the tap with the end panel of the cooler.
                w.set(x + 1, y + 1, z - 1, "iron_block");
                w.set(x + 1, y + 2, z - 1, "iron_block");
                for i in -1..=1 {
                    w.set(x + i, y + 3, z + 1, "green_wool");
                    w.set(
                        x + i,
                        y + 4,
                        z + 1,
                        if i == 0 {
                            "yellow_carpet"
                        } else {
                            "red_carpet"
                        },
                    );
                }
            }
            Self::Caracas => {
                // Blue hatch, yellow counter stripe and white rooftop nameboard.
                w.set(x, y + 1, z, "smoker[facing=north]");
                w.set(x, y + 2, z, "iron_trapdoor[half=bottom]");
                w.set(x - 1, y + 4, z - 1, "andesite_wall");
                w.set(x, y + 4, z + 1, "smooth_quartz_slab");
                w.set(x, y + 3, z + 1, body);
                for i in [-1, 1] {
                    w.set(x + i, y + 3, z + 1, body);
                    w.set(x + i, y + 1, z, "yellow_concrete");
                }
            }
        }
    }
}
