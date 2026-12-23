//! Anthology, State Street. A paper shop with room to make something
//! (https://www.anthologymadison.com/service/about/). The lake prints
//! and their playable loom station are our own design for the shop.
use crate::World;

fn window(w: &mut World) {
    // Keep the existing miniature card stands at 336 and 338 and the
    // actual glass. The shelf ends face out over the oak window cases.
    w.shelf(
        [335, 69, -229],
        "south",
        "birch",
        ["paper", "feather", "ink_sac"],
    );
    w.shelf(
        [340, 69, -229],
        "south",
        "birch",
        ["map", "compass", "writable_book"],
    );
    w.set(339, 69, -229, "potted_pink_tulip");
    for (y, half) in [(68, "lower"), (69, "upper")] {
        w.set(
            337,
            y,
            -228,
            &format!("oak_door[facing=south,half={half},hinge=left,open=true]"),
        );
    }

    // Two flower prints above the west wrapping bench. The east side
    // retains its bookcase and lamp with a low work surface beside it.
    for (x, paper, flower) in [(335, "cyan", "white"), (336, "pink", "red")] {
        w.banner(
            x,
            70,
            -231,
            "south",
            paper,
            &[
                ("gradient_up", "blue"),
                ("flower", flower),
                ("circle", "yellow"),
                ("border", "white"),
            ],
        );
        w.set(x, 68, -231, "barrel[facing=south]");
    }
    w.set(339, 69, -232, "white_carpet");
    w.sign(
        337,
        69,
        -232,
        "south",
        ["Anthology", "Paper & Ink", "", "Prints   >"],
        "dark_oak",
        "white",
    );
}

fn colors(w: &mut World) {
    // Fit the original partition with drawers and recessed swatches.
    // Both aisle blocks (338 and 339) stay open beyond the bookcase.
    for (z, paper, inks) in [
        (-234, "red", ["red_dye", "orange_dye", "yellow_dye"]),
        (-235, "lime", ["lime_dye", "green_dye", "cyan_dye"]),
        (-236, "blue", ["light_blue_dye", "blue_dye", "purple_dye"]),
        (-237, "pink", ["magenta_dye", "pink_dye", "white_dye"]),
        (-238, "gray", ["brown_dye", "gray_dye", "black_dye"]),
    ] {
        w.set(337, 68, z, "barrel[facing=east]");
        w.shelf([337, 69, z], "east", "birch", inks);
        w.set(337, 70, z, &format!("{paper}_wool"));
    }
    for (z, items) in [
        (-235, ["paper", "map", "compass"]),
        (-239, ["book", "writable_book", "feather"]),
    ] {
        w.set(340, 68, z, "cartography_table");
        w.shelf([340, 69, z], "west", "oak", items);
        w.set(340, 70, z, "lantern[hanging=true]");
    }
}

fn studio(w: &mut World) {
    // Frame the prints with a timber return and a lit doorway through
    // to the back room. Leave both approaches to the looms clear.
    for y in 68..=70 {
        for x in 334..=340 {
            if x != 339 || y == 70 {
                w.set(x, y, -244, "stripped_spruce_wood");
            }
        }
        for z in -243..=-240 {
            w.set(
                334,
                y,
                z,
                if y == 69 {
                    "birch_planks"
                } else {
                    "white_terracotta"
                },
            );
        }
    }
    w.set(339, 70, -244, "ochre_froglight");
    w.set(339, 71, -246, "ochre_froglight");
    w.set(335, 70, -242, "lantern[hanging=true]");
    // Sunset over Mendota in three passes. The middle print uses exactly
    // the blank and dyes on the shelves. Try the pattern at either loom.
    for (x, sky, sun) in [
        (336, "pink", "orange"),
        (337, "orange", "yellow"),
        (338, "purple", "pink"),
    ] {
        w.banner(
            x,
            70,
            -243,
            "south",
            sky,
            &[
                ("circle", sun),
                ("half_horizontal_bottom", "cyan"),
                ("stripe_bottom", "blue"),
            ],
        );
        w.set(
            x,
            68,
            -243,
            if x == 337 {
                "crafting_table"
            } else {
                "loom[facing=south]"
            },
        );
    }
    w.sign(
        337,
        68,
        -242,
        "south",
        [
            "Lake Mendota",
            "Yellow disc",
            "Cyan lower half",
            "Blue base",
        ],
        "birch",
        "black",
    );
    for (z, items) in [
        (-243, ["pink_banner", "orange_banner", "purple_banner"]),
        (-242, ["yellow_dye", "cyan_dye", "blue_dye"]),
    ] {
        w.set(340, 68, z, "barrel[facing=west]");
        w.shelf([340, 69, z], "west", "birch", items);
    }
    for x in [336, 338] {
        w.set(x, 68, -240, "cherry_stairs[facing=south]");
    }
}

pub(super) fn detail(w: &mut World) {
    for z in -243..=-230 {
        for x in 335..=340 {
            let floor = match (x, z) {
                (336..=338, -231..=-230) => "cyan_wool",
                (336..=338, -242..=-241) => "yellow_wool",
                (338, -239..=-233) => "bamboo_mosaic",
                _ => "birch_planks",
            };
            w.set(x, 67, z, floor);
        }
    }
    for (x, z) in [
        (336, -231),
        (339, -231),
        (339, -235),
        (339, -238),
        (336, -242),
        (338, -242),
    ] {
        w.set(x, 71, z, "ochre_froglight");
    }
    window(w);
    colors(w);
    studio(w);
}
