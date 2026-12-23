//! Local water effects in the save's vanilla data pack. Using normal
//! particles lets the client control density, with no persistent entities,
//! loaded chunks or fluid ticks above a basin.
use std::fmt::Write;

pub(super) const TRIGGERS: &str = "\
execute positioned -450.5 64.5 -308.5 if entity @a[distance=..32] if block ~ ~ ~ minecraft:polished_blackstone_slab run function madison:hagenah
execute positioned 1059.5 82 137.5 if entity @a[distance=..32] if block ~ ~-1 ~ minecraft:water run function madison:monona
execute positioned 58.5 68 -254.5 if entity @a[distance=..26] if block ~ ~-1 ~ minecraft:polished_tuff run function madison:peace_park
execute positioned 570.5 81 -642.5 if entity @a[distance=..20] if block ~ ~-1 ~ minecraft:water_cauldron run function madison:period_garden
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
    let mut ring = String::from(
        "particle minecraft:splash ~ ~0.9 ~ 0.09 0.38 0.09 0 4 normal @a[distance=..32]\n\
particle minecraft:falling_water ~ ~1.8 ~ 0.23 0.13 0.23 0 3 normal @a[distance=..32]\n",
    );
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
        writeln!(ring, "execute if block ~{x} ~-1 ~{z} minecraft:bubble_column run particle minecraft:splash ~{x} ~0.48 ~{z} 0.07 0.21 0.07 0 2 normal @a[distance=..32]").unwrap();
    }
    write("monona", &ring);

    // Keep the Peace Park spray pad flush so visitors can run across it.
    // Each nozzle stops if its recessed water source is removed.
    let mut spray = String::new();
    for (x, z) in [(2, 0), (-2, 0), (0, 2), (0, -2)] {
        writeln!(spray, "execute positioned ~{x} ~ ~{z} if block ~ ~-1 ~ minecraft:water run function madison:spray").unwrap();
    }
    write("peace_park", &spray);
    write(
        "spray",
        "\
particle minecraft:splash ~ ~0.48 ~ 0.025 0.28 0.025 0 3 normal @a[distance=..28]
particle minecraft:falling_water ~ ~1.1 ~ 0.14 0.12 0.14 0 1 normal @a[distance=..28]
",
    );
    write(
        "period_garden",
        "\
particle minecraft:splash ~ ~0.06 ~ 0.07 0.1 0.07 0 1 normal @a[distance=..20]
particle minecraft:falling_water ~ ~-0.12 ~ 0.35 0.03 0.35 0 2 normal @a[distance=..20]
",
    );
}
