//! South Park and West Washington. OSM BP and BP Shop footprints,
//! WROC 2024 forecourt. Pump spacing inferred under the oblique roof.
use crate::World;

const GREEN: &str = "green_concrete";
const WHITE: &str = "smooth_quartz";
const LIGHT: &str = "sea_lantern";

pub(crate) fn detail(w: &mut World) {
    // Pave the narrow grass remnants between the lot and the survey
    // outlines. Both service drives and the Park walk stay at grade.
    for x in -679..=-652 {
        for z in 990..=1020 {
            if (x >= -672 || z >= 1011)
                && w.get(x, 60, z) == "grass_block"
                && w.get(x, 61, z) == "air"
            {
                w.set(
                    x,
                    60,
                    z,
                    if x == -672 {
                        "smooth_stone"
                    } else {
                        "andesite"
                    },
                );
            }
        }
    }
    // Pale service pad and flush inspection covers south of the shop,
    // clear of the north-south drive. No raised kerb across the apron.
    for x in -677..=-673 {
        for z in 1016..=1020 {
            if w.get(x, 60, z) == "andesite" {
                w.set(
                    x,
                    60,
                    z,
                    if x == -675 && z % 2 == 0 {
                        "polished_deepslate"
                    } else {
                        "smooth_stone"
                    },
                );
            }
        }
    }
    // Ends along Park run north/south, with the long faces stepping
    // diagonally. Keep the rasterised roof and its narrow south tip.
    let spans = [
        (-667, -666),
        (-667, -665),
        (-667, -663),
        (-667, -661),
        (-667, -660),
        (-667, -658),
        (-667, -656),
        (-667, -655),
        (-667, -653),
        (-667, -653),
        (-667, -653),
        (-666, -653),
        (-664, -653),
        (-662, -653),
        (-661, -653),
        (-659, -653),
        (-657, -653),
        (-656, -653),
        (-654, -653),
        (-653, -653),
    ];
    for (row, &(a, b)) in spans.iter().enumerate() {
        let z = 1000 + row as i32;
        for x in a..=b {
            let edge = x == a
                || x == b
                || row == 0
                || row + 1 == spans.len()
                || x > spans[row - 1].1
                || x < spans[row + 1].0;
            w.set(x, 60, z, "smooth_stone");
            for y in 61..=63 {
                w.set(x, y, z, "air");
            }
            w.set(x, 64, z, if edge { GREEN } else { WHITE });
            w.set(
                x,
                65,
                z,
                if edge {
                    "lime_concrete"
                } else {
                    "light_gray_concrete"
                },
            );
        }
    }
    // A white face toward Park carries the small green wordmark.
    for z in 1011..=1015 {
        w.set(-653, 65, z, WHITE);
    }
    w.inscription(
        [-651.98, 65.17, 1013.5],
        [-90., 0.],
        [3.4, 2.6],
        "bp",
        "#36812B",
        false,
    );
    for (x, z, n) in [(-665, 1006, 1), (-660, 1009, 3), (-655, 1012, 5)] {
        island(w, x, z, n);
    }
    shop(w);
}

fn island(w: &mut World, x: i32, z: i32, n: i32) {
    for y in 61..=63 {
        w.set(x, y, z, WHITE);
    }
    for d in [-1, 1] {
        // Shared spine, opposed dispensers and narrow hanging hoses.
        let p = z + d;
        w.set(x, 61, p, GREEN);
        w.set(x, 62, p, "polished_blackstone");
        w.set(x, 63, p, "lime_concrete");
        w.set(x, 61, z + 2 * d, "smooth_stone_slab");
        w.set(x, 62, z + 2 * d, "iron_chain");
        w.set(x, 63, z + 2 * d, "smooth_quartz_slab[type=top]");
        w.set(x, 61, z + 3 * d, "yellow_concrete");
        for (dx, face) in [(-1, "west"), (1, "east")] {
            w.set(x + dx, 64, p, LIGHT);
            let number = if d < 0 { n } else { n + 1 };
            w.sign(
                x + dx,
                62,
                p,
                face,
                ["", "Pump", &number.to_string(), ""],
                "warped",
                "white",
            );
        }
    }
}

fn shop(w: &mut World) {
    // Keep the mapped shop's glass, door, name plaque and counter.
    for (y, half) in [(61, "lower"), (62, "upper")] {
        w.set(
            -673,
            y,
            1000,
            &format!("birch_door[facing=west,hinge=right,half={half},open=true]"),
        );
    }
    for z in 990..=1010 {
        w.set(-673, 64, z, GREEN);
        if (997..=1003).contains(&z) {
            w.set(-672, 64, z, GREEN);
            w.set(
                -672,
                63,
                z,
                if matches!(z, 998 | 1002) {
                    LIGHT
                } else {
                    "smooth_quartz_slab[type=top]"
                },
            );
        }
    }
    w.inscription(
        [-670.98, 64.17, 1000.5],
        [-90., 0.],
        [2.7, 2.4],
        "BP SHOP",
        "#FFFEF0",
        false,
    );
    for z in [992, 996, 1000, 1004, 1008] {
        for x in [-678, -675] {
            w.set(x, 64, z, LIGHT);
        }
    }
    for (z, stock) in [
        (995, ["bread", "bread", "cookie"]),
        (996, ["apple", "apple", "carrot"]),
        (997, ["honey_bottle"; 3]),
        (1001, ["cookie"; 3]),
        (1002, ["pumpkin_pie", "bread", "bread"]),
        (1003, ["milk_bucket"; 3]),
    ] {
        w.set(-679, 61, z, "birch_planks");
        w.shelf([-679, 62, z], "east", "birch", stock);
    }
    // OSM marks compressed air as available. Keep it on the shop apron.
    w.set(-672, 61, 1008, "light_gray_concrete");
    w.set(-672, 62, 1008, "polished_deepslate");
    w.sign(
        -672,
        62,
        1007,
        "north",
        ["", "AIR", "", ""],
        "birch",
        "black",
    );
    w.set(-672, 61, 1009, "iron_chain");
    w.set(-672, 62, 1009, "iron_chain");
    w.set(-672, 63, 1009, "polished_andesite_slab");
}
