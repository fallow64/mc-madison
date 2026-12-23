//! Royal Mart. The narrow State Street bay widens a block just past
//! the black pier. Keep x=195 clear from the oak door to the coolers.
use crate::World;

pub(super) fn detail(w: &mut World) {
    // Prop the shop door open into its jamb, leaving a clear sight line
    // down the centre aisle from the produce stand on State Street.
    for (y, half) in [(68, "lower"), (69, "upper")] {
        w.set(
            195,
            y,
            -235,
            &format!("oak_door[facing=south,half={half},hinge=left,open=true]"),
        );
    }
    // Keep the existing window cases, party walls and oak upper floor.
    for z in -249..=-237 {
        let east = if z < -239 { 198 } else { 197 };
        for x in 194..=east {
            let tile = match (x, z) {
                (195..=196, -238..=-237) => "red_wool",
                _ if (x + z) % 2 == 0 => "polished_diorite",
                _ => "smooth_quartz",
            };
            w.set(x, 67, z, tile);
        }
    }
    // Pairs of recessed strip lights leave the timber between them visible.
    for z in [-238, -242, -246] {
        for x in [195, 197] {
            for dz in 0..2 {
                w.set(x, 71, z - dz, "ochre_froglight");
            }
        }
    }

    // Coffee and bakery along the west window, visible from the mall.
    for (z, item) in [
        (-238, "cake"),
        (-239, "flower_pot"),
        (-240, "brewing_stand"),
        (-241, "light_gray_candle[candles=4]"),
    ] {
        w.set(194, 68, z, "stripped_spruce_wood");
        w.set(194, 69, z, item);
        w.set(194, 70, z, "dark_oak_planks");
    }
    w.inscription(
        [195.02, 70.31, -239.],
        [-90., 0.],
        [1.25, 1.45],
        "Coffee & Kringle",
        "#FFE9B4",
        false,
    );

    // Checkout with a bagging ledge, register and change tray. The clerk
    // can walk in behind it from the north, past the end of the counter.
    for (z, item) in [
        (-240, "red_carpet"),
        (-241, "polished_blackstone_stairs[facing=west]"),
        (-242, "heavy_weighted_pressure_plate"),
    ] {
        w.set(197, 68, z, "mangrove_planks");
        w.set(197, 69, z, item);
    }
    w.set(197, 70, -240, "lantern[hanging=true]");
    w.inscription(
        [196.98, 68.34, -240.5],
        [90., 0.],
        [1., 1.1],
        "Royal Mart",
        "#FFF7E6",
        false,
    );

    // Stock the eye-level shelves facing the aisle, opposite the produce crates.
    for (z, items) in [
        (-243, ["bread", "cookie", "pumpkin_pie"]),
        (-244, ["apple", "sweet_berries", "melon_slice"]),
        (-245, ["honey_bottle"; 3]),
    ] {
        w.set(194, 68, z, "barrel[facing=east]");
        w.shelf([194, 69, z], "east", "spruce", items);
        w.set(194, 70, z, "spruce_slab");
    }
    for (z, item) in [
        (-244, "melon"),
        (-245, "pumpkin"),
        (-246, "honeycomb_block"),
    ] {
        w.set(198, 68, z, "barrel[facing=up]");
        w.set(198, 69, z, item);
    }
    w.sign(
        197,
        68,
        -246,
        "west",
        ["", "Dane County", "Honey", ""],
        "birch",
        "black",
    );

    // Two lit glass cases. Leave the east end open to the stockroom
    // where the rear wall angles across the lot.
    for (x, stock, glass) in [
        (194, "white_candle[candles=4]", "glass"),
        (195, "cake", "glass"),
        (196, "yellow_candle[candles=4]", "light_blue_stained_glass"),
        (197, "orange_candle[candles=3]", "light_blue_stained_glass"),
    ] {
        for y in 68..=70 {
            w.set(x, y, -250, "cyan_terracotta");
        }
        w.set(x, 68, -249, "sea_lantern");
        w.set(x, 69, -249, stock);
        w.set(x, 70, -249, "smooth_quartz");
        w.set(x, 68, -248, "polished_blackstone");
        w.set(x, 69, -248, glass);
        w.set(x, 70, -248, "red_concrete");
    }
    w.inscription(
        [196.4, 70.29, -246.98],
        [0., 0.],
        [1.18, 1.55],
        "WISCONSIN DAIRY",
        "#FFF7E6",
        false,
    );
    for (x, name, price) in [
        (194, "Whole Milk", "$2.49"),
        (195, "Ice Cream", "$4.99"),
        (196, "Fresh Curds", "$5.49"),
        (197, "Cheddar", "$3.99"),
    ] {
        w.sign(
            x,
            68,
            -247,
            "south",
            ["", name, price, ""],
            "birch",
            "black",
        );
    }
}
