//! Tempest Oyster Bar, 120 E Wilson. The boat, mounted marlin, mosaic
//! counter and white seats come from https://tempestoysterbar.com/gallery-tempest
//! The projecting shield and bulbs follow the opening photo at
//! https://www.americanghostwalks.com/tempest-oyster-bar-in-madison-wisconsin
//! Interpret the layout around the existing stair and sloping sidewalk.
use crate::World;

fn frontage(x: i32) -> i32 {
    if x <= 1123 { 1023 - x } else { 1024 - x }
}

pub(super) fn detail(w: &mut World) {
    // The raised lip under the windows meets a descending sidewalk.
    // Return the stone plinth around the bend and widen the landing by
    // one half-step, leaving the existing tree well and street grade.
    for x in 1119..=1131 {
        for z in frontage(x) + 1..=frontage(x) + 3 {
            if w.get(x, 72, z) == "grass_block" {
                w.set(x, 72, z, "smooth_stone");
            }
            if matches!(w.get(x, 73, z), "grass_block" | "moss_block") {
                w.set(x, 73, z, "polished_andesite_slab");
            }
        }
    }
    for x in 1125..=1127 {
        if w.get(x, 73, -101) == "air" {
            w.set(x, 73, -101, "polished_andesite_slab");
        }
    }
    // The Wilson face changes diagonal at the third window. Keep the
    // surveyed door, landing, and the first floor above the shop intact.
    for x in 1121..=1129 {
        let z = frontage(x);
        if x != 1126 {
            for y in 74..=76 {
                let m = match x {
                    1125 | 1129 => "bricks",
                    1127 => "stripped_dark_oak_wood",
                    _ if y == 76 => "dark_oak_planks",
                    _ => "glass",
                };
                w.set(x, y, z, m);
            }
        }
        w.set(x, 77, z, "bricks");
        w.set(
            x,
            76,
            z + 1,
            if x % 3 == 1 {
                "ochre_froglight"
            } else {
                "smooth_quartz"
            },
        );
        w.set(x, 76, z + 2, "white_concrete_stairs[facing=north,half=top]");
        w.set(x, 77, z + 1, "dark_oak_slab");
    }
    w.sign(
        1125,
        75,
        -100,
        "south",
        ["Tempest", "OYSTER BAR", "", "120 E Wilson"],
        "dark_oak",
        "white",
    );
    // Warm timber shield on an iron arm, readable in both directions.
    for z in -99..=-98 {
        w.set(1124, 79, z, "iron_chain[axis=z]");
    }
    w.set(1124, 78, -98, "stripped_spruce_wood");
    w.set(1124, 77, -98, "spruce_slab[type=top]");
    for (x, face) in [(1123, "west"), (1125, "east")] {
        w.sign(
            x,
            78,
            -98,
            face,
            ["", "Tempest", "Oyster Bar", ""],
            "dark_oak",
            "white",
        );
    }
    w.set(1124, 79, -97, "polished_blackstone_slab");
    w.set(1124, 78, -97, "lantern[hanging=true]");

    // Open the partitions between the windows and the bar. The stair at
    // (1120,-106) has its own unobstructed aisle through the back bar.
    for z in -105..=-99 {
        for x in 1117..=1128 {
            if x - z <= 1217 || z >= frontage(x) {
                continue;
            }
            w.set(x, 73, z, "polished_andesite");
            for y in 74..=76 {
                w.set(x, y, z, "air");
            }
        }
    }
    bar(w);
    reception(w);
}

fn bar(w: &mut World) {
    for x in 1117..=1122 {
        // Green bottle-glass mosaic with a raised wooden lip.
        w.set(
            x,
            74,
            -102,
            if x % 2 == 0 {
                "prismarine_bricks"
            } else {
                "dark_prismarine"
            },
        );
        w.set(x, 75, -102, "spruce_trapdoor[half=bottom]");
        if x % 2 == 0 {
            w.set(x, 74, -101, "smooth_quartz_stairs[facing=south]");
            w.set(x, 76, -102, "lantern[hanging=true]");
        }
        if x == 1120 {
            continue;
        }
        w.set(x, 74, -104, "dark_oak_planks");
        w.shelf(
            [x, 75, -104],
            "south",
            "spruce",
            if x % 2 == 0 {
                ["honey_bottle", "glass_bottle", "glass_bottle"]
            } else {
                ["glass_bottle", "glass_bottle", "honey_bottle"]
            },
        );
        w.set(x, 76, -104, "prismarine_slab[type=top]");
    }
    // Window table for two and its candle.
    w.set(1121, 74, -100, "spruce_slab[type=top]");
    w.set(1121, 75, -100, "white_candle[candles=2,lit=true]");
    for (x, face) in [(1120, "west"), (1122, "east")] {
        w.set(x, 74, -100, &format!("dark_oak_stairs[facing={face}]"));
    }
}

fn reception(w: &mut World) {
    // White plaster behind the marlin. Leave the space to the west open
    // from the front door to the staircase.
    for x in 1122..=1128 {
        for y in 74..=76 {
            w.set(x, y, -108, "smooth_quartz");
        }
    }
    for (x, top, bottom) in [
        (
            1122,
            "cyan_concrete_stairs[facing=west]",
            "cyan_concrete_stairs[facing=west,half=top]",
        ),
        (1123, "blue_concrete_slab", "white_concrete_slab[type=top]"),
        (1124, "blue_concrete_slab", "smooth_quartz"),
        (1125, "blue_concrete_stairs[facing=east]", "smooth_quartz"),
        (1126, "cyan_concrete_slab", "white_concrete_slab[type=top]"),
        (1127, "air", "light_blue_concrete"),
        (1128, "air", "end_rod[facing=east]"),
    ] {
        w.set(x, 76, -107, top);
        w.set(x, 75, -107, bottom);
    }
    w.set(
        1127,
        75,
        -106,
        "polished_blackstone_button[face=wall,facing=south]",
    );
    // Broad transom of the varnished launch, turned bow and brass light.
    for x in 1124..=1127 {
        w.set(x, 74, -105, "stripped_spruce_wood");
        w.set(x, 74, -106, "dark_oak_planks");
    }
    w.set(1128, 74, -105, "spruce_stairs[facing=west,half=top]");
    w.set(1124, 75, -105, "lantern");
    w.sign(
        1126,
        74,
        -104,
        "south",
        ["", "Tempest", "Madison, WI", ""],
        "spruce",
        "white",
    );
}
