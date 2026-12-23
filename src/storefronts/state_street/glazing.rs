//! Shop details at walking height, in metres. Only the case behind the
//! glass is solid. Nothing projects into a doorway or takes sidewalk space.
use super::{AIR, BLACK, Front, LAMP, World};
use Front::*;

pub(super) fn window(
    w: &mut World,
    (x, y, z): (i32, i32, i32),
    d: i32,
    name: &str,
    style: Front,
    offset: i32,
) {
    let back = z - d;
    let side = d as f32;
    let rail = match name {
        "The Soap" | "LeC's" | "Clary's" | "Little Sweet" => "mangrove_planks",
        "Wisconsin" | "Chocolate" | "Parthenon" => "smooth_quartz",
        _ if matches!(style, Books | Cafe | Pub | Flowers) => "dark_oak_planks",
        _ => BLACK,
    };
    w.set(x, y, z, rail);
    // A line of concealed case lights. Avoid cutting through room dividers.
    if offset.abs() % 3 == 1 && matches!(w.get(x, y + 3, back), AIR | "smooth_stone") {
        w.set(x, y + 3, back, LAMP);
    }
    if w.get(x, y + 2, back) != AIR {
        return;
    }
    // Reserve miniature merchandise for a single case on each side.
    let showcase = offset.abs() == 1;
    let index = x.rem_euclid(3) as usize;
    match name {
        "Anthology" | "Mimosa" | "Little" if showcase => {
            // Upright cards in a grooved maple stand.
            let mut m = w.model(x, y + 2, back, 0., 0.6);
            m.put("oak_planks", [0., 0.045, 0.2 * side], [0.84, 0.09, 0.22]);
            let paper = ["pink_concrete", "yellow_terracotta", "cyan_terracotta"];
            for i in 0..3 {
                let u = (i as f32 - 1.) * 0.275;
                m.put(
                    paper[(index + i) % 3],
                    [u, 0.245, 0.2 * side],
                    [0.24, 0.35, 0.055],
                );
                m.put(
                    "smooth_quartz",
                    [u, 0.32, 0.235 * side],
                    [0.15, 0.11, 0.025],
                );
            }
        }
        "RAGSTOCK" | "SingleStitch" | "Jazzman" | "Rally House" | "RAYGUN" | "August"
        | "Freedom"
            if showcase =>
        {
            // Folded shirts, with the red and white stacks on the UW end.
            let cloth = if matches!(name, "Rally House" | "RAYGUN") {
                ["red_wool", "white_wool", "gray_wool"]
            } else {
                ["blue_wool", "orange_wool", "cyan_wool"]
            };
            let mut m = w.model(x, y + 2, back, 0., 0.6);
            for i in 0..=index + 1 {
                m.put(
                    cloth[(i + index) % 3],
                    [0., 0.058 + i as f32 * 0.116, 0.12 * side],
                    [0.55, 0.116, 0.47],
                );
            }
        }
        "Goodman's" | "Studs" if showcase => {
            let mut m = w.model(x, y + 2, back, 0., 0.6);
            m.put("black_wool", [0., 0.09, 0.15 * side], [0.58, 0.18, 0.43]);
            m.angled(
                ["gold_block", "diamond_block", "iron_block"][index],
                [0., 0.32, 0.15 * side],
                [0.22, 0.22, 0.15],
                0.,
                std::f32::consts::FRAC_PI_4,
            );
        }
        "J&P" | "Triangle" | "Pinkus Market" | "Royal Mart" => {
            w.set(
                x,
                y + 2,
                back,
                ["melon", "pumpkin", "potted_azalea_bush"][index],
            );
        }
        "Wisconsin" if showcase => {
            let mut m = w.model(x, y + 2, back, 0., 0.6);
            for (u, h) in [(-0.21, 0.11), (0.21, 0.11), (0., 0.33)] {
                m.put(
                    if h > 0.2 {
                        "orange_terracotta"
                    } else {
                        "yellow_concrete"
                    },
                    [u, h, 0.15 * side],
                    [0.4, 0.22, 0.43],
                );
            }
        }
        _ => {
            let item = match style {
                _ if name == "Parthenon" => "potted_fern",
                _ if name == "Badger Liquor" => "brewing_stand",
                Cafe | Stripe if offset.abs() % 3 == 1 => "cake",
                Cafe if offset * d == 2 => "potted_azalea_bush",
                Flowers => ["potted_poppy", "potted_azalea_bush", "potted_white_tulip"][index],
                Pub | Books if offset.abs() % 3 == 1 => "lantern",
                Pub if offset.abs() == 2 => "brewing_stand",
                _ if offset.abs() % 3 == 1 => "potted_fern",
                _ => return,
            };
            w.set(x, y + 2, back, item);
        }
    }
}
