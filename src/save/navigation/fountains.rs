//! Two local water effects in the save's vanilla data pack. Using normal
//! particles lets the client control density, with no persistent entities,
//! loaded chunks or fluid ticks above a basin.
use std::fmt::Write;

pub(super) const TRIGGERS: &str = "\
execute positioned -450.5 64.5 -308.5 if entity @a[distance=..32] if block ~ ~ ~ minecraft:polished_blackstone_slab run function madison:hagenah
execute positioned 1059.5 82 137.5 if entity @a[distance=..32] if block ~ ~-1 ~ minecraft:water run function madison:monona
";

pub(super) fn install(write: impl Fn(&str, &str)) {
    // The spray fans out above the nozzle, then falls around it in a ring.
    write(
        "hagenah",
        "\
particle minecraft:splash ~ ~0.08 ~ 0.035 0.1 0.035 0 3 normal @a[distance=..32]
particle minecraft:splash ~ ~0.82 ~ 0.15 0.23 0.15 0 3 normal @a[distance=..32]
particle minecraft:falling_water ~ ~1.9 ~ 0.46 0.21 0.46 0 4 normal @a[distance=..32]
",
    );
    // The eight rooftop jets are centred on the actual bubble columns.
    let mut ring = String::new();
    for (x, z) in [
        (-3, 0),
        (3, 0),
        (0, 3),
        (0, -3),
        (-2, 2),
        (-2, -2),
        (2, 2),
        (2, -2),
    ] {
        writeln!(ring, "execute if block ~{x} ~-1 ~{z} minecraft:bubble_column run particle minecraft:splash ~{x} ~0.05 ~{z} 0.06 0.08 0.06 0 2 normal @a[distance=..32]").unwrap();
    }
    write("monona", &ring);
}
