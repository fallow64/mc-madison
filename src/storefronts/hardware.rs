//! Campus Hardware, 555 W Washington. Keep the upper floor, stair and
//! original entrance. Two small display windows stay lit after closing.
use crate::World;

const GREEN: &str = "dark_prismarine";
const CAP: &str = "dark_prismarine_slab[type=top]";
const OAK: &str = "stripped_oak_wood";

pub(super) fn detail(w: &mut World) {
    // Clear the generic desks along the two street walls. Stop short of
    // the handrails at x=94 and the two columns at z=450.
    for (z, left, right) in [
        (438, 87, 91),
        (439, 87, 91),
        (440, 87, 91),
        (441, 86, 91),
        (442, 85, 91),
        (443, 84, 91),
        (444, 84, 91),
        (445, 85, 91),
        (446, 86, 91),
        (447, 87, 91),
        (448, 88, 91),
        (449, 88, 91),
    ] {
        clear(w, z, left, right);
    }
    for z in 451..=457 {
        clear(w, z, z - 362, 99);
    }
    // Turn off the banks of fluorescent lighting around the stairs.
    // The landing and the service door at the rear still have light.
    for z in 435..=455 {
        for x in 93..=105 {
            if w.get(x, 66, z) == "sea_lantern" {
                w.set(x, 66, z, "smooth_stone");
            }
        }
    }
    for x in [94, 96] {
        for z in [439, 442] {
            w.set(x, 62, z, "polished_andesite");
        }
    }
    w.set(96, 66, 442, "ochre_froglight");
    entrance(w);
    corner(w);
    bedford(w);
    stock(w);
}

fn clear(w: &mut World, z: i32, left: i32, right: i32) {
    for x in left..=right {
        for y in 63..=65 {
            w.set(x, y, z, "air");
        }
    }
}

fn entrance(w: &mut World) {
    for (x, z) in [
        (87, 437),
        (88, 436),
        (89, 435),
        (90, 434),
        (91, 433),
        (92, 432),
        (93, 432),
        (94, 431),
    ] {
        w.set(x, 65, z, GREEN);
        w.set(x, 65, z - 1, CAP);
        if x == 90 {
            for (y, half) in [(63, "lower"), (64, "upper")] {
                w.set(
                    x,
                    y,
                    z,
                    &format!("oak_door[facing=south,half={half},hinge=right,open=false]"),
                );
            }
        } else {
            let block = if matches!(x, 89 | 91 | 94) {
                "bricks"
            } else {
                "gray_stained_glass"
            };
            for y in 63..=64 {
                w.set(x, y, z, block);
            }
        }
    }
    // Return the brick jamb to meet the closed door on this diagonal.
    for y in 63..=64 {
        w.set(89, y, 434, "bricks");
    }
    w.set(89, 65, 434, GREEN);
    // A single pendant over the landing lights the hours and door.
    w.set(89, 65, 433, CAP);
    w.set(90, 66, 433, GREEN);
    w.set(90, 65, 433, "lantern[hanging=true]");
    for z in 435..=436 {
        w.set(90, 62, z, "green_wool");
    }
    w.sign(
        88,
        64,
        434,
        "west",
        ["555 W Wash", "CAMPUS", "HARDWARE", "True Value"],
        "dark_oak",
        "white",
    );
    w.sign(
        91,
        64,
        432,
        "north",
        ["CLOSED", "M-F   8 - 6", "SAT   9 - 5", "SUN  10 - 4"],
        "birch",
        "black",
    );
    for (x, z) in [
        (89, 433),
        (90, 433),
        (90, 432),
        (91, 432),
        (89, 434),
        (88, 434),
        (88, 435),
    ] {
        w.set(x, 62, z, "polished_andesite");
    }
}

fn corner(w: &mut World) {
    // The stepped wall turns twice at the clipped corner. Flatten the
    // display faces and bring the stone base right out to the glass.
    for (x, first, last) in [(86, 437, 441), (83, 441, 445)] {
        for z in first..=last {
            let pier = z == first || z == last;
            w.set(x, 62, z, "polished_andesite");
            for y in 63..=64 {
                w.set(x, y, z, if pier { "bricks" } else { "glass" });
            }
            w.set(x, 65, z, GREEN);
            w.set(x, 66, z, "smooth_sandstone");
            w.set(x - 1, 65, z, CAP);
        }
    }
    for x in 84..=85 {
        w.set(x, 62, 441, "polished_andesite");
        for y in 63..=64 {
            w.set(x, y, 441, if x == 84 { "glass" } else { "bricks" });
        }
        w.set(x, 65, 441, GREEN);
        w.set(x, 66, 441, "smooth_sandstone");
    }
    clear(w, 442, 84, 84);
    for (x, z) in [
        (82, 442),
        (82, 443),
        (83, 440),
        (84, 440),
        (85, 440),
        (85, 439),
    ] {
        w.set(x, 62, z, "smooth_stone");
    }
    w.sign(
        82,
        64,
        441,
        "west",
        ["CAMPUS", "HARDWARE", "True Value", "555 W Wash"],
        "dark_oak",
        "white",
    );
    w.sign(
        85,
        64,
        437,
        "west",
        ["", "KEYS CUT", "HERE", ""],
        "birch",
        "black",
    );

    // Sample tools on a workbench, with the abrasive wheel seen in
    // profile. A second, lower display looks out along Washington.
    for (z, tool) in [
        (442, "grindstone[face=floor,facing=north]"),
        (443, "lantern"),
        (444, "anvil[facing=west]"),
    ] {
        w.set(84, 63, z, "spruce_slab[type=top]");
        w.set(84, 64, z, tool);
    }
    for (z, items) in [
        (438, ["iron_pickaxe", "iron_axe", "iron_shovel"]),
        (439, ["shears", "brush", "flint_and_steel"]),
        (440, ["bucket", "lantern", "iron_chain"]),
    ] {
        w.set(88, 63, z, "barrel[facing=west]");
        w.shelf([88, 64, z], "west", "oak", items);
        w.set(89, 64, z, OAK);
        w.set(89, 63, z, "spruce_planks");
    }
    w.set(87, 65, 439, "lantern[hanging=true]");
}

fn bedford(w: &mut World) {
    // Let the windows between the brick piers get darker down Bedford.
    for z in 445..=462 {
        let x = if z <= 448 {
            z - 361
        } else if z == 462 {
            99
        } else {
            z - 362
        };
        let pier = matches!(z, 447 | 450 | 453 | 457 | 460 | 462);
        for y in 63..=64 {
            w.set(x, y, z, if pier { "bricks" } else { "gray_stained_glass" });
        }
        w.set(x, 65, z, GREEN);
        if z > 445 {
            w.set(x - 1, 65, z, CAP);
        }
    }
    // Bench tools behind the first pair of windows.
    for (x, z, block) in [
        (86, 445, "stonecutter[facing=south]"),
        (87, 446, "smithing_table"),
        (88, 447, "barrel[facing=south]"),
    ] {
        w.set(x, 63, z, block);
    }
    w.set(88, 64, 447, "grindstone[face=floor,facing=west]");
    w.sign(
        86,
        64,
        448,
        "south",
        ["", "CAMPUS", "HARDWARE", ""],
        "dark_oak",
        "white",
    );
}

fn stock(w: &mut World) {
    // Key counter and till. The shop aisle runs all the way past the
    // counter to the stair and the lumber racks.
    for z in 436..=439 {
        w.set(92, 63, z, "spruce_planks");
    }
    w.set(92, 64, 437, "polished_blackstone_stairs[facing=east]");
    w.set(92, 64, 439, "grindstone[face=floor,facing=west]");
    for (x, z) in [(92, 444), (96, 444), (100, 444), (100, 451)] {
        for dz in 0..=4 {
            let end = dz == 0 || dz == 4;
            w.set(x, 63, z + dz, if end { OAK } else { "barrel[facing=west]" });
            w.set(x, 65, z + dz, "spruce_slab[type=bottom]");
            if end {
                w.set(x, 64, z + dz, OAK);
            } else {
                let item = match (x, z) {
                    (92, _) => ["iron_axe", "iron_shovel", "iron_hoe"],
                    (96, _) => ["bucket", "cauldron", "hopper"],
                    (100, 444) => ["lantern", "torch", "redstone_torch"],
                    _ => ["flower_pot", "bone_meal", "shears"],
                };
                w.shelf(
                    [x, 64, z + dz],
                    "west",
                    "spruce",
                    [item[dz as usize - 1]; 3],
                );
            }
        }
    }
    for x in 94..=98 {
        for (y, wood) in [(63, "spruce"), (64, "oak")] {
            w.set(x, y, 453, &format!("stripped_{wood}_log[axis=x]"));
        }
    }
}
