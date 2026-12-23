//! An imagined evening broadcast inside WORT. The control desk faces
//! Bedford, with a sightline through the glass to the guest microphones.
use crate::World;

const TRIM: &str = "stripped_dark_oak_wood";
const FELT: &str = "gray_wool";

pub(super) fn detail(w: &mut World) {
    // The unbroken stone ceiling marks the interior of this angled shell.
    // Leave both columns, the perimeter and the public threshold in place.
    for z in 592..=613 {
        for x in 176..=200.min(z - 405) {
            if w.get(x, 66, z) != "stone" || w.get(x, 62, z) != "smooth_stone" {
                continue;
            }
            if w.get(x, 63, z) != "smooth_quartz" {
                for y in 63..=65 {
                    w.set(x, y, z, "air");
                }
            }
            let floor = match (x, z) {
                (185..=191, 600..=606) => "gray_wool",
                (194..=197, 604..=607) => "blue_wool",
                (195..=196, 601..=602) => "red_wool",
                _ => "spruce_planks",
            };
            w.set(x, 62, z, floor);
        }
    }
    control(w);
    booth(w);
    records(w);
}

fn control(w: &mut World) {
    // Two decks flank the bank of faders. Leave both ends of the
    // console open so the operator can reach the lobby or the booth.
    for (x, base, top) in [
        (194, "jukebox", "polished_blackstone_pressure_plate"),
        (195, "polished_andesite", "repeater[facing=north,delay=3]"),
        (196, "polished_andesite", "lever[face=floor,facing=north]"),
        (197, "jukebox", "polished_blackstone_pressure_plate"),
    ] {
        w.set(x, 63, 605, base);
        w.set(x, 64, 605, top);
    }
    w.set(195, 63, 606, "dark_oak_stairs[facing=south]");
    w.set(197, 63, 606, "spruce_planks");
    w.set(197, 64, 606, "lantern");
    // A red light box hangs above the board, readable from the sidewalk.
    for x in 195..=197 {
        w.set(
            x,
            65,
            605,
            if x == 196 {
                "red_concrete"
            } else {
                "red_stained_glass"
            },
        );
    }
    w.set(196, 65, 606, "ochre_froglight");
    w.sign(
        196,
        65,
        604,
        "north",
        ["WORT", "89.9 FM", "ON AIR", ""],
        "crimson",
        "white",
    );
    // Near-field monitors on the high shelf behind the operator.
    for x in [194, 196] {
        w.set(x, 63, 608, TRIM);
        w.set(x, 64, 608, "note_block");
    }
    w.set(195, 63, 608, "bookshelf");
    w.set(195, 64, 608, "potted_fern");
}

fn booth(w: &mut World) {
    // Keep the existing pier in the mullion. Continuous glazing above
    // the sill lets the engineer see both guests from the console.
    for x in 184..=192 {
        for z in 599..=607 {
            if x != 184 && x != 192 && z != 599 && z != 607 {
                continue;
            }
            if (x, z) == (192, 603) {
                continue;
            }
            if (x, z) == (192, 605) {
                for (y, half) in [(63, "lower"), (64, "upper")] {
                    w.set(
                        x,
                        y,
                        z,
                        &format!("dark_oak_door[facing=west,open=true,hinge=left,half={half}]"),
                    );
                }
                w.set(x, 65, z, TRIM);
                continue;
            }
            let window =
                x == 192 && (600..=606).contains(&z) || z == 607 && (187..=190).contains(&x);
            let wood = if (x + z) % 3 == 0 { TRIM } else { FELT };
            w.set(x, 63, z, if window { "spruce_planks" } else { wood });
            w.set(x, 64, z, if window { "glass" } else { wood });
            w.set(x, 65, z, if window { TRIM } else { wood });
        }
    }
    // Guest microphones and a small cue light between the two pairs of seats.
    for z in 602..=604 {
        w.set(187, 63, z, "spruce_planks");
    }
    for (z, face) in [(602, "north"), (604, "south")] {
        w.set(187, 64, z, &format!("lever[face=floor,facing={face}]"));
        w.set(186, 63, z, "mangrove_stairs[facing=west]");
        w.set(188, 63, z, "mangrove_stairs[facing=east]");
    }
    w.set(187, 64, 603, "redstone_torch");
    w.set(189, 65, 603, "lantern[hanging=true]");
    // Alternating absorbers break up the dark rear wall.
    for x in [185, 187, 189, 191] {
        for y in 63..=65 {
            w.set(x, y, 600, "red_wool");
        }
    }
    w.sign(
        191,
        65,
        604,
        "west",
        ["", "STUDIO A", "WORT", ""],
        "dark_oak",
        "white",
    );
}

fn records(w: &mut World) {
    // Sleeve spines at eye level with labels facing the cross aisles.
    for (x, z, section) in [
        (180, 601, "Folk"),
        (182, 599, "Jazz"),
        (186, 596, "Blues"),
        (190, 596, "Rock"),
    ] {
        for dz in 0..=2 {
            w.set(x, 63, z + dz, "spruce_planks");
            w.set(x, 64, z + dz, "bookshelf");
            w.set(x, 65, z + dz, "spruce_slab[type=bottom]");
        }
        w.sign(
            if x == 182 { x } else { x + 1 },
            64,
            if x == 182 { z + 3 } else { z + 1 },
            if x == 182 { "south" } else { "east" },
            ["", "RECORDS", section, ""],
            "birch",
            "black",
        );
    }
    w.set(181, 65, 605, "lantern[hanging=true]");
    w.set(188, 65, 596, "lantern[hanging=true]");
    // Listening desk and an LP sleeve on the worktop near the south glass.
    for x in 188..=191 {
        w.set(
            x,
            63,
            610,
            if x == 188 { "jukebox" } else { "spruce_planks" },
        );
    }
    w.set(188, 64, 610, "polished_blackstone_pressure_plate");
    w.set(189, 64, 610, "white_carpet");
    w.set(191, 64, 610, "lantern");
    w.set(190, 63, 609, "dark_oak_stairs[facing=north]");
}
