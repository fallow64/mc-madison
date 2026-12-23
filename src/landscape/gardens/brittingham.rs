//! Brittingham Community Garden. The allotment and metre-high wire fence
//! share an OSM outline. The gates, individual plots and tools are imagined.
use super::{BTreeSet, World, soil};

const LEAF: &str = "azalea_leaves[persistent=true]";
const BLOOM: &str = "flowering_azalea_leaves[persistent=true]";
const BEAM: &str = "stripped_spruce_log[axis=x]";

fn perimeter(w: &mut World, y: i32) {
    // Walk each edge in unit steps so the mesh meets even on the diagonal
    // facing the cycleway. Include gateposts in the connection test.
    let outline = [
        (-273_i32, 847_i32),
        (-238, 854),
        (-239, 871),
        (-250, 883),
        (-274, 881),
        (-273, 847),
    ];
    let mut wire = BTreeSet::new();
    for edge in outline.windows(2) {
        let (x, z) = edge[0];
        let (dx, dz) = (edge[1].0 - x, edge[1].1 - z);
        let n = dx.abs().max(dz.abs());
        for i in 0..=n {
            let step = |j: i32, d: i32| ((j * d) as f32 / n as f32).round() as i32;
            let a = x + step(i, dx);
            let b = z + step(i, dz);
            wire.insert((a, b));
            if i > 0 {
                if dx.abs() <= dz.abs() {
                    wire.insert((x + step(i - 1, dx), b));
                } else {
                    wire.insert((a, z + step(i - 1, dz)));
                }
            }
        }
    }
    wire.retain(|&(x, z)| {
        !((z < 855 && (-258..=-256).contains(&x))
            || (z >= 880 && (-252..=-250).contains(&x))
            || (x >= -240 && (863..=865).contains(&z)))
    });
    for &(x, z) in &wire {
        let join = |dx, dz| wire.contains(&(x + dx, z + dz));
        let bars = format!(
            "iron_bars[north={},east={},south={},west={}]",
            join(0, -1),
            join(1, 0),
            join(0, 1),
            join(-1, 0)
        );
        w.set(x, y + 1, z, &bars);
    }
}

fn arbor(w: &mut World, y: i32, x: i32, z: i32, side: i32) {
    for dx in [-2, 2] {
        for h in 1..=3 {
            w.set(x + dx, y + h, z, "stripped_oak_log");
        }
        if !w.get(x + dx, y + 1, z - side).starts_with("iron_bars") {
            w.set(x + dx, y + 1, z - side, "flowering_azalea");
        }
        w.set(x + dx, y + 2, z - side, LEAF);
    }
    for dx in -3..=3 {
        w.set(x + dx, y + 4, z, BEAM);
        if dx % 2 == 0 {
            for dz in -1..=1 {
                w.set(x + dx, y + 5, z + dz, "spruce_slab");
            }
        } else {
            w.set(x + dx, y + 5, z, if dx < 0 { BLOOM } else { LEAF });
        }
    }
    for dx in [-1, 1] {
        w.set(x + dx, y + 3, z, "lantern[hanging=true]");
    }
    w.sign(
        x - 2 * side,
        y + 2,
        z + side,
        if side < 0 { "north" } else { "south" },
        ["Brittingham", "Community", "Garden", ""],
        "dark_oak",
        "white",
    );
}

// Shared footprint, individually planted rows. Water sits beneath a
// stepping stone within four blocks of even the longest row's ends.
fn plot(w: &mut World, y: i32, x: i32, z: i32, len: i32, rows: [&str; 3]) {
    for i in 0..len {
        for dx in [-2, 2] {
            let rail = match (i, dx) {
                (0, _) => "stripped_oak_log",
                (_, _) if i == len - 1 => "stripped_oak_log",
                (_, -2) => "spruce_trapdoor[open=true,facing=west]",
                _ => "spruce_trapdoor[open=true,facing=east]",
            };
            w.set(x + dx, y + 1, z + i, rail);
        }
        for (col, plant) in rows.into_iter().enumerate() {
            let a = x + col as i32 - 1;
            let b = z + i;
            if col == 1 && i == len / 2 {
                w.set(a, y, b, "smooth_stone_slab[type=top,waterlogged=true]");
                w.set(a, y + 1, b, "air");
                continue;
            }
            let crop = plant.contains("[age=");
            w.set(
                a,
                y,
                b,
                if crop {
                    "farmland[moisture=7]"
                } else {
                    "coarse_dirt"
                },
            );
            match plant {
                "sunflower" if i % 3 != 1 => {
                    w.set(a, y + 1, b, "sunflower[half=lower]");
                    w.set(a, y + 2, b, "sunflower[half=upper]");
                }
                "sunflower" => w.set(a, y + 1, b, "dandelion"),
                "pumpkin" | "melon" if i % 2 == 1 => w.set(a, y + 1, b, "azalea"),
                _ => w.set(a, y + 1, b, plant),
            }
        }
    }
}

fn trellis(w: &mut World, y: i32, x: i32, z: i32) {
    for dx in -2..=2 {
        let b = if dx == -2 || dx == 2 {
            "oak_fence"
        } else if dx == 0 {
            "oak_fence[east=true,west=true]"
        } else {
            LEAF
        };
        w.set(x + dx, y + 1, z, b);
        w.set(
            x + dx,
            y + 2,
            z,
            match dx {
                -2 => "oak_fence[east=true]",
                2 => "oak_fence[west=true]",
                -1 => BLOOM,
                _ => "oak_fence[east=true,west=true]",
            },
        );
        w.set(
            x + dx,
            y + 3,
            z,
            if dx == -1 {
                LEAF
            } else if dx == 0 {
                BLOOM
            } else {
                "oak_slab"
            },
        );
    }
}

fn potting_bench(w: &mut World, y: i32) {
    // An open-sided lean-to faces the cross aisle. Keep the bench one
    // block out from the backboard so the tools sit above the counter.
    for x in -272..=-266 {
        for z in 866..=870 {
            w.set(x, y, z, "packed_mud");
            w.set(x, y + 1, z, "air");
            let roof = match z {
                866 | 867 => "waxed_weathered_cut_copper_slab[type=top]",
                868 => "waxed_weathered_cut_copper",
                _ => "waxed_weathered_cut_copper_slab",
            };
            w.set(x, y + 4, z, roof);
        }
        w.set(x, y + 3, 867, BEAM);
        w.set(x, y + 3, 870, BEAM);
    }
    for x in [-271, -267] {
        for z in [867, 870] {
            for h in 1..=2 {
                w.set(x, y + h, z, "stripped_spruce_log");
            }
        }
    }
    for x in -270..=-268 {
        for h in 1..=2 {
            w.set(x, y + h, 870, "oak_planks");
        }
        w.set(
            x,
            y + 1,
            869,
            if x == -269 {
                "crafting_table"
            } else {
                "barrel[facing=north]"
            },
        );
    }
    w.shelf(
        [-269, y + 2, 869],
        "north",
        "spruce",
        ["iron_hoe", "shears", "iron_shovel"],
    );
    w.set(-270, y + 2, 869, "potted_fern");
    w.set(-268, y + 2, 869, "flower_pot");
    w.set(-269, y + 4, 866, BEAM);
    w.set(-269, y + 3, 866, "lantern[hanging=true]");
    w.set(-266, y + 1, 868, "water_cauldron[level=3]");
    for (z, bin) in [(869, "composter[level=6]"), (870, "composter[level=3]")] {
        w.set(-266, y + 1, z, bin);
    }
}

pub(super) fn detail(w: &mut World) {
    let y = w.ground(-257, 864);
    // Pale patches within the fenced vegetable beds belong to the
    // gardens. Retain the mapped beach surface outside the perimeter.
    for x in -272..=-240 {
        for z in 848..=880 {
            if z >= 848 + (x + 273) / 5 && x + z <= 632 && w.get(x, y, z) == "sand" {
                w.set(x, y, z, "grass_block");
            }
        }
    }
    // The north walk meets the concrete sidewalk. A dogleg to the south
    // brings walkers out beside Updraft, short of the andesite cycleway.
    for (left, right, top, bottom) in [
        (-258, -256, 844, 871),
        (-272, -235, 863, 865),
        (-236, -234, 866, 867),
        (-234, -232, 867, 869),
        (-258, -250, 869, 871),
        (-252, -250, 872, 885),
        (-249, -246, 884, 885),
        (-266, -266, 851, 862),
        (-260, -260, 851, 862),
        (-254, -254, 854, 862),
        (-247, -247, 855, 862),
        (-265, -265, 866, 880),
        (-259, -259, 866, 880),
        (-272, -253, 872, 872),
        (-272, -253, 880, 880),
        (-249, -245, 874, 874),
    ] {
        for x in left..=right {
            for z in top..=bottom {
                if soil(w, x, z) {
                    w.set(x, y + 1, z, "air");
                    // A packed strip down the well-used main aisle connects
                    // the sidewalk, both arbors and the bike path.
                    let main = x == -257 && z <= 870
                        || z == 870 && (-257..=-251).contains(&x)
                        || x == -251 && z >= 870
                        || z == 884 && x >= -251;
                    w.set(
                        x,
                        y,
                        z,
                        match (x * 3 + z * 7 + x * z).rem_euclid(13) {
                            _ if main => "packed_mud",
                            0 => "coarse_dirt",
                            1 | 2 => "packed_mud",
                            _ => "dirt_path",
                        },
                    );
                }
            }
        }
    }
    perimeter(w, y);
    arbor(w, y, -257, 850, -1);
    arbor(w, y, -251, 883, 1);

    let beet = "beetroots[age=3]";
    let carrot = "carrots[age=7]";
    let potato = "potatoes[age=6]";
    let wheat = "wheat[age=7]";
    for (x, z, len, rows) in [
        (-269, 852, 8, ["sunflower", wheat, "cornflower"]),
        (-263, 854, 8, [carrot, beet, "carrots[age=5]"]),
        (-251, 855, 7, ["allium", potato, "oxeye_daisy"]),
        (-262, 867, 5, ["orange_tulip", "pumpkin", "fern"]),
        (-269, 873, 6, [potato, "potatoes[age=4]", carrot]),
        (-262, 874, 6, ["melon", wheat, "poppy"]),
        (-256, 873, 7, ["pink_tulip", "allium", "sunflower"]),
        (-247, 867, 6, [beet, carrot, beet]),
        (-242, 867, 5, ["azure_bluet", "wheat[age=5]", wheat]),
    ] {
        plot(w, y, x, z, len, rows);
    }
    for (x, z) in [
        (-269, 860),
        (-263, 853),
        (-251, 862),
        (-262, 873),
        (-247, 873),
    ] {
        trellis(w, y, x, z);
    }
    potting_bench(w, y);
    // A produce swap facing the south gate. The shelf faces the path
    // and sits against the ends of the crates.
    for z in 876..=878 {
        w.set(-247, y + 1, z, "barrel[facing=up]");
    }
    w.set(-247, y + 2, 876, "lantern");
    w.set(-247, y + 2, 877, "spruce_planks");
    w.set(-247, y + 2, 878, "pumpkin");
    w.shelf(
        [-248, y + 1, 877],
        "west",
        "oak",
        ["carrot", "beetroot", "potato"],
    );
    w.sign(
        -248,
        y + 2,
        877,
        "west",
        ["", "Share table", "Take some!", ""],
        "birch",
        "black",
    );
    // Shade garden under the existing oak, and a seat looking back
    // towards the vegetable plots from the cycleway side.
    for z in 855..=862 {
        for x in -246..=-240 {
            if (x + 243) * (x + 243) + (z - 861) * (z - 861) <= 4 || !soil(w, x, z) {
                continue;
            }
            let plant = match (x * 3 + z * 5).rem_euclid(8) {
                0 => "flowering_azalea",
                1 | 2 => "fern",
                3 => "firefly_bush",
                4 => "azalea",
                _ => continue,
            };
            w.set(x, y + 1, z, plant);
        }
    }
    for x in -245..=-243 {
        w.set(x, y + 1, 862, "spruce_stairs[facing=north]");
    }
    for (x, z) in [
        (-271, 852),
        (-261, 861),
        (-249, 855),
        (-264, 867),
        (-254, 879),
        (-249, 872),
        (-240, 867),
    ] {
        w.set(x, y + 2, z, "lantern");
    }
}
