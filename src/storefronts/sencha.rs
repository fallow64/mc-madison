//! Sencha Tea Bar on State. Keep the stepped storefront, its sign and the
//! outdoor cafe table. The open door looks down x=358 to the tea shelves.
use crate::World;

pub(super) fn detail(w: &mut World) {
    for (y, half) in [(68, "lower"), (69, "upper")] {
        w.set(
            358,
            y,
            -226,
            &format!("dark_oak_door[facing=south,half={half},hinge=left,open=true]"),
        );
    }
    // Clear glazing beneath the green awning. Keep the cake and azalea
    // either side of the door, with bottled drinks on the eastern sill.
    for (x, z) in [(356, -227), (357, -226), (359, -226), (360, -226)] {
        for y in 68..=69 {
            w.set(x, y, z, "glass");
        }
    }
    w.set(359, 69, -227, "potted_azalea_bush");
    w.shelf([360, 69, -227], "south", "birch", ["honey_bottle"; 3]);
    for x in [357, 359] {
        w.set(x, 70, -227, "stripped_spruce_log[axis=x]");
    }

    for z in -234..=-228 {
        for x in 356..=361 {
            let tile = match (x, z) {
                (357..=359, -229..=-228) => "green_wool",
                (_, -234..=-232) => "polished_diorite",
                _ => "birch_planks",
            };
            w.set(x, 67, z, tile);
        }
    }
    // Timber and translucent panels behind the existing two-seat table.
    // Stop at the end of the booth to leave access around the rear post.
    for z in -232..=-228 {
        for y in 68..=70 {
            let panel = match (z, y) {
                (-232 | -228, _) => "stripped_spruce_log",
                (_, 69) => "white_stained_glass",
                (_, 68) => "dark_prismarine",
                _ => "spruce_planks",
            };
            w.set(355, y, z, panel);
        }
    }
    w.set(356, 69, -228, "potted_bamboo");
    // A tea tray and a slatted screen on the return. Staff can still
    // pass at the end of the bar, behind the seats.
    w.shelf(
        [356, 69, -231],
        "east",
        "dark_oak",
        ["flower_pot", "cookie", "flower_pot"],
    );
    w.set(356, 70, -231, "lantern[hanging=true]");
    for y in 68..=70 {
        w.set(355, y, -233, "spruce_planks");
        w.set(355, y, -234, "stripped_spruce_log");
        w.set(356, y, -235, "stripped_spruce_log");
    }
    w.set(356, 71, -233, "ochre_froglight");
    w.banner(
        357,
        70,
        -233,
        "south",
        "green",
        &[
            ("rhombus", "lime"),
            ("stripe_center", "green"),
            ("border", "white"),
        ],
    );

    // Pull the register forward from the old cafe counter. Both ends
    // stay open so the barista can step out without crossing the queue.
    for x in [360, 361] {
        for y in 68..=69 {
            w.set(x, y, -231, "air");
        }
    }
    for (x, item) in [
        (359, "light_weighted_pressure_plate"),
        (360, "polished_blackstone_stairs[facing=south]"),
    ] {
        w.set(x, 68, -230, "stripped_spruce_wood");
        w.set(x, 69, -230, item);
    }
    w.set(359, 70, -230, "lantern[hanging=true]");

    // Brew station framed by shelves of tea ingredients and bottled drinks.
    for x in 358..=361 {
        w.set(x, 68, -234, "barrel[facing=south]");
        w.set(x, 70, -234, "dark_prismarine");
    }
    w.shelf(
        [358, 69, -234],
        "south",
        "spruce",
        ["bamboo", "sweet_berries", "cocoa_beans"],
    );
    w.set(359, 69, -234, "brewing_stand");
    w.set(360, 69, -234, "white_candle[candles=4]");
    w.shelf(
        [361, 69, -234],
        "south",
        "spruce",
        ["honey_bottle", "milk_bucket", "honey_bottle"],
    );
    for (x, lines) in [
        (359, ["", "Loose Leaf", "Sencha", "Jasmine"]),
        (360, ["", "Bubble Tea", "Milk Tea", "Taro"]),
    ] {
        w.sign(x, 70, -233, "south", lines, "dark_oak", "white");
    }
    for x in [358, 361] {
        w.set(x, 71, -233, "ochre_froglight");
    }
}
