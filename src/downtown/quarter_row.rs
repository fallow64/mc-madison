//! The two street elevations of Quarter Row at the Yards, 601 W Doty.
//! https://uli.com/sites/default/files/2024-11/ULI-Quarter-Row-at-the-Yards-Bedford-Doty-Corner.jpg
//! Follow the actual stair steps of the diagonal masonry. The angled
//! interior partitions, roof and the other entrance on Doty stay in place.
use crate::World;

const METAL: &str = "polished_deepslate";
const FRAME: &str = "smooth_quartz";
const BRICK: &str = "granite";
const SMOKE: &str = "light_gray_stained_glass";

fn elevation(w: &mut World, x: i32, z: i32, from_corner: i32) {
    let corner = from_corner < 8;
    let pier = w.get(x, 67, z) == "bricks";
    let jamb = matches!(from_corner, 0 | 7);
    let entry = w.get(x, 63, z).contains("_door[");
    for y in 63..=76 {
        if entry && y <= 65 {
            continue;
        }
        let material = if corner {
            match y {
                63..=65 if from_corner < 6 => "glass",
                66 => METAL,
                _ if jamb || y == 76 => FRAME,
                _ if matches!(y, 70 | 74) => "polished_andesite",
                _ if from_corner == 4 => "stone_bricks",
                _ => SMOKE,
            }
        } else if y >= 74 {
            if y == 76 || pier { METAL } else { SMOKE }
        } else if pier || matches!(y, 66 | 70) {
            if pier && from_corner % 8 == 0 {
                "bricks"
            } else {
                BRICK
            }
        } else if y == 65 {
            METAL
        } else {
            SMOKE
        };
        w.set(x, y, z, material);
    }
}

// Vary the point of light and the view into the room. Several bays
// already contain a table lamp or a sofa from the ordinary furniture pass.
fn apartment(w: &mut World, x: i32, y: i32, z: i32, plant: Option<&str>) {
    if w.get(x, y + 4, z) != "oak_planks" || w.get(x, y + 3, z) != "air" {
        return;
    }
    w.set(x, y + 3, z, "lantern[hanging=true]");
    if let Some(pot) = plant
        && w.get(x, y, z) == "oak_planks"
        && (1..=2).all(|h| w.get(x, y + h, z) == "air")
    {
        w.set(x, y + 1, z, "bookshelf");
        w.set(x, y + 2, z, pot);
    }
}

fn lobby(w: &mut World) {
    // The lounge is visible from both streets under the existing oak canopy.
    w.set(215, 62, 622, "polished_andesite_stairs[facing=south]");
    w.set(215, 63, 623, "oak_door[facing=south,half=lower,open=true]");
    w.set(215, 64, 623, "oak_door[facing=south,half=upper,open=true]");
    w.set(215, 65, 623, "ochre_froglight");
    for z in 625..=627 {
        w.set(215, 63, z, "brown_carpet");
    }
    for (x, z) in [(216, 625), (213, 627), (217, 627), (219, 630), (211, 629)] {
        w.set(x, 65, z, "lantern[hanging=true]");
    }
    for x in 213..=215 {
        w.set(x, 63, 632, "birch_stairs[facing=south]");
    }
    for z in 630..=632 {
        w.set(218, 63, z, "bookshelf");
    }
    w.set(218, 64, 632, "potted_fern");
    w.set(218, 64, 631, "lantern");
    w.set(214, 63, 630, "spruce_slab");
    w.set(213, 63, 630, "spruce_slab");
    for (x, z) in [(212, 627), (217, 626), (220, 630)] {
        w.set(x, 63, z, "stripped_oak_wood");
        w.set(x, 64, z, "potted_bamboo");
    }
}

pub(super) fn detail(w: &mut World) {
    // The outermost masonry column skips a metre at each long tread.
    for z in 624..=670 {
        let step = [634, 644, 655, 665].iter().filter(|&&k| z >= k).count() as i32;
        elevation(w, z - 408 - step, z, z - 623);
    }
    for x in 169..=215 {
        let step = [172, 182, 191, 201, 211]
            .iter()
            .filter(|&&k| x >= k)
            .count() as i32;
        elevation(w, x, 833 + step - x, 215 - x);
    }
    elevation(w, 216, 623, 0);
    lobby(w);
    for (x, y, z, plant) in [
        (217, 70, 628, None),
        (221, 66, 634, Some("potted_fern")),
        (227, 70, 639, Some("potted_bamboo")),
        (230, 66, 642, None),
        (236, 66, 649, Some("potted_azalea_bush")),
        (241, 70, 655, None),
        (247, 66, 661, Some("potted_cactus")),
        (254, 70, 669, Some("potted_fern")),
        (207, 70, 632, Some("potted_blue_orchid")),
        (201, 66, 638, None),
        (195, 70, 644, Some("potted_bamboo")),
        (185, 66, 652, Some("potted_fern")),
        (177, 70, 659, None),
    ] {
        apartment(w, x, y, z, plant);
    }
}
