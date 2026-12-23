//! Summer 2026. Footprints follow the construction parcels in ways.jsonl.
//! Work in progress, equipment positions and temporary finishes are inferred.
use crate::World;

const MESH: &str = "iron_bars[east=true,south=true,north=true,west=true]";
const SLAB: &str = "smooth_stone";
const CAST: &str = "light_gray_concrete";
const IRON: &str = "polished_deepslate";
const NET: &str = "orange_stained_glass_pane[east=true,south=true,north=true,west=true]";

fn column(w: &mut World, x: i32, z: i32, lo: i32, hi: i32, material: &str) {
    for y in lo..=hi {
        w.set(x, y, z, material);
    }
}

// Across the isthmus, then down the hill to Lake Monona.
fn local(x: i32, z: i32) -> (i32, i32) {
    (
        (740 * x - 673 * z + 500).div_euclid(1000),
        (673 * x + 740 * z + 500).div_euclid(1000),
    )
}

// Bundles on sleepers, banded for the next lift.
fn bundle(w: &mut World, x: i32, y: i32, z: i32, a: i32, b: i32, timber: bool) {
    if a == 1 || a == 5 {
        w.set(x, y + 1, z, "spruce_planks");
    } else {
        w.set(x, y + 1, z, "spruce_slab");
    }
    w.set(
        x,
        y + 2,
        z,
        if a == 1 || a == 5 {
            "gray_concrete"
        } else if timber {
            "stripped_birch_wood"
        } else {
            "smooth_quartz"
        },
    );
    if b == 1 {
        w.set(
            x,
            y + 3,
            z,
            if timber {
                "birch_slab"
            } else {
                "smooth_quartz_slab"
            },
        );
    }
}

// https://www.realcrg.com/project/chapter-mifflin
// LNDUSE-2024-00087 removes nine old roofs along Washington and two
// along Mifflin. Preserve the next house and its party line at u=16.
fn chapter(w: &mut World, x: i32, z: i32, u: i32, v: i32) {
    if !((-65..=34).contains(&u) && (-12..=42).contains(&v)
        || (17..=35).contains(&u) && (-66..=-13).contains(&v)
        || u == 36
            && (-62..=-43).contains(&v)
            && (65..78).any(|y| w.get(x, y, z).starts_with("deepslate_tile")))
    {
        return;
    }
    // A few eaves from the surviving house cross the parcel line.
    if u == 17 && v < -38 && (65..78).any(|y| w.get(x, y, z).starts_with("deepslate_brick")) {
        return;
    }
    column(w, x, z, 62, 81, "air");
    // Keep the walk on the east side of the building open to both streets.
    let walk = (29..=32).contains(&u);
    let ground = if walk {
        if v.rem_euclid(10) == 1 {
            "andesite"
        } else {
            SLAB
        }
    } else if matches!(u, 24 | 27) || matches!(v, -6 | -3 | 38 | 41) {
        "andesite"
    } else if (x * 31 + z * 57).rem_euclid(11) < 2 {
        "tuff"
    } else {
        "gravel"
    };
    w.set(x, 61, z, ground);
    if walk {
        return;
    }
    if u == 28 && !(-9..=0).contains(&v) || u < 28 && (v == 42 || u == -65 || v == -12 && u < 17) {
        w.set(
            x,
            62,
            z,
            if u.rem_euclid(9) == 0 && v == 42 {
                "orange_concrete"
            } else {
                "gray_concrete"
            },
        );
        w.set(x, 63, z, MESH);
        return;
    }
    if v < -12 {
        // Site trailer at Mifflin, with a bank of high windows, roof
        // coolers and a short stair facing the delivery lane.
        if (18..=22).contains(&u) && (-55..=-43).contains(&v) {
            w.set(x, 62, z, IRON);
            column(w, x, z, 63, 65, "white_concrete");
            if u == 22 && (-45..=-44).contains(&v) {
                column(w, x, z, 63, 64, IRON);
            } else if u == 22 && (-53..=-48).contains(&v) && v != -50 {
                w.set(x, 64, z, "cyan_stained_glass");
            }
            w.set(x, 66, z, "smooth_stone_slab");
            if u == 20 && matches!(v, -46 | -52) {
                w.set(x, 66, z, "chiseled_stone_bricks");
            }
        } else if u == 23 && (-45..=-44).contains(&v) {
            w.set(x, 62, z, "stone_slab");
        } else if (18..=20).contains(&u) && (-38..=-18).contains(&v) && (v + 38) % 9 < 7 {
            bundle(w, x, 61, z, (v + 38) % 9, u - 18, v < -28);
        }
        return;
    }
    // Two wings embrace an open delivery court.
    let wing = u <= -42 || u >= -9;
    let back = if wing { -7 } else { 10 };
    if !(-58..=21).contains(&u) || !(back..=34).contains(&v) {
        for (a, b) in [
            (-39, -10),
            (-28, -10),
            (-23, 4),
            (-17, -6),
            (-55, 36),
            (4, 36),
        ] {
            if (a..=a + 6).contains(&u) && (b..=b + 2).contains(&v) {
                bundle(w, x, 61, z, u - a, v - b, true);
            }
        }
        return;
    }

    let du = (u + 58) % 8;
    let dv = (v + 7) % 8;
    let edge = u == -58 || u == 21 || v == back || v == 34 || v < 10 && matches!(u, -42 | -9);
    let core = ((-53..=-48).contains(&u) || (9..=14).contains(&u)) && (17..=23).contains(&v);
    w.set(x, 61, z, SLAB);
    if core {
        column(
            w,
            x,
            z,
            62,
            82,
            if v == 17 || v == 23 {
                "polished_andesite"
            } else {
                CAST
            },
        );
        if du == 0 {
            column(w, x, z, 83, 84, "iron_bars");
        }
        return;
    }
    if (u == 21 || du <= 1) && dv <= 1 {
        column(w, x, z, 62, 65, CAST);
    } else if du == 4 && dv == 3 {
        w.set(x, 65, z, "lantern[hanging=true]");
    }
    w.set(x, 66, z, if edge { CAST } else { SLAB });
    // Wood framing advances from the west. The first bays are already
    // wrapped, the next are plywood, the last still have open stud walls.
    let lifts = match u {
        ..=-35 => 3,
        -34..=-11 => 2,
        -10..=5 => 1,
        _ => 0,
    };
    for i in 0..lifts {
        let y = 67 + i * 4;
        let jamb = if matches!(v, 34 | -7 | 10) { du } else { dv };
        if edge {
            let skin = if u < -44 - i * 6 {
                "white_terracotta"
            } else {
                "stripped_birch_wood"
            };
            if jamb % 4 < 2 {
                column(
                    w,
                    x,
                    z,
                    y,
                    y + 2,
                    if i + 1 == lifts {
                        "stripped_oak_log"
                    } else {
                        skin
                    },
                );
            } else if i + 1 < lifts {
                w.set(x, y, z, skin);
            }
        } else if du == 1 && !(20..=22).contains(&v) || dv == 2 && du > 3 {
            column(w, x, z, y, y + 2, "stripped_oak_log");
        }
        w.set(
            x,
            y + 3,
            z,
            if edge {
                "spruce_planks"
            } else {
                "birch_planks"
            },
        );
    }
    let deck = 66 + 4 * lifts;
    if edge || matches!(u, -35 | -11 | 5) {
        w.set(x, deck + 1, z, NET);
    } else if du <= 1 && dv <= 1 {
        column(w, x, z, deck + 1, deck + 2, "stripped_spruce_log");
    } else if (12..=18).contains(&v) && (3..=5).contains(&du) && u < -11 {
        bundle(w, x, deck, z, v - 12, du - 3, true);
    }
}

// https://mycnr.com/project/wisconsin-history-center-in-madison-on-track-for-late-2027-finish/
// Keep the Mifflin street and sidewalk and the adjoining Churchill
// Building. The corner atrium faces Carroll across the square.
fn history(w: &mut World, x: i32, z: i32, u: i32, v: i32) {
    // Continue the brick paving at the Top of State into the closed
    // end of Mifflin. Leave the trees, street fixtures and grades alone.
    if (7..=34).contains(&u) && (-25..=-12).contains(&v) {
        let y = w.ground(x, z);
        if w.get(x, y, z) == "smooth_stone" && w.get(x, y + 1, z) == "air" {
            if matches!(v, -14 | -23) || matches!(u, 9 | 32) {
                w.set(x, y, z, "polished_andesite");
            } else if (10..32).contains(&u) && (-22..=-15).contains(&v) {
                w.set(
                    x,
                    y,
                    z,
                    if u % 7 == 0 {
                        "polished_granite"
                    } else {
                        "bricks"
                    },
                );
            }
            if v == -13 && matches!(u,12..=15|24..=27) {
                w.set(x, y + 1, z, "spruce_slab");
            }
        }
        return;
    }
    if !(-4..=36).contains(&u) || !(-11..=30).contains(&v) {
        return;
    }
    let g = w.ground(x, z);
    if !matches!(w.get(x, g, z), "grass_block" | "gravel" | "dirt") {
        return;
    }
    let edge = matches!(u, -4 | 36) || matches!(v, -11 | 30);
    if edge {
        if !(v == -11 && (3..=9).contains(&u) || u == 36 && (1..=5).contains(&v)) {
            w.set(x, g + 1, z, "cyan_terracotta");
            w.set(
                x,
                g + 2,
                z,
                if (u + v).rem_euclid(11) < 3 {
                    "light_blue_concrete"
                } else {
                    MESH
                },
            );
        }
        return;
    }
    let ax = u - 1;
    let az = v + 6;
    if !(0..=32).contains(&ax) || !(0..=32).contains(&az) {
        w.set(
            x,
            g,
            z,
            if v > 26 || u < 1 {
                "andesite"
            } else {
                "gravel"
            },
        );
        return;
    }
    column(w, x, z, g, 74, "polished_andesite");
    w.set(x, 74, z, SLAB);
    if (4..=10).contains(&ax) && (17..=25).contains(&az) {
        column(w, x, z, 75, 102, CAST);
        if ax == 4 || az == 25 {
            column(w, x, z, 75, 102, "andesite");
        }
        if az == 17 && (6..=7).contains(&ax) {
            for y in [75, 81, 87, 93] {
                column(w, x, z, y, y + 2, IRON);
            }
        }
        return;
    }
    for floor in 0..4 {
        let y = 75 + 6 * floor;
        let cut = match floor {
            0 | 1 => 32,
            2 => 24 + az / 4,
            _ => 16 + az / 4,
        };
        let side = ax == 0 || ax == cut || az == 0 || az == 32;
        if ax > cut {
            if floor == 2 && ax == 32 {
                w.set(x, y, z, MESH);
            }
            continue;
        }
        // Leave an opening in the upper decks for a lift.
        if floor >= 2 && (16..=20).contains(&ax) && (13..=18).contains(&az) {
            continue;
        }
        let atrium = ax > 16 && az < 16 && floor == 0;
        let pier = (ax % 8 >= 6 || ax == 0 || ax == cut) && (az % 8 <= 1 || az == 32);
        if pier {
            column(w, x, z, y, y + 4, IRON);
        } else if side && ax < 16 && floor < 2 {
            column(
                w,
                x,
                z,
                y,
                y + 4,
                if (if ax == 0 { az } else { ax }) % 8 < 2 {
                    "smooth_sandstone"
                } else {
                    "gray_stained_glass"
                },
            );
        }
        if atrium {
            if pier {
                w.set(x, y + 5, z, IRON);
            }
            continue;
        }
        if side || ax == 1 || az == 31 || ax % 8 >= 6 || az % 8 <= 1 || ax == cut - 1 {
            w.set(
                x,
                y + 4,
                z,
                if pier {
                    "polished_blackstone"
                } else {
                    "deepslate_tiles"
                },
            );
        }
        if floor < 3 || az >= 16 {
            w.set(x, y + 5, z, if side { "polished_andesite" } else { SLAB });
            if side && (floor == 3 || floor == 2 && ax == cut) {
                w.set(x, y + 6, z, NET);
            } else if ax % 8 == 3 && az % 8 == 3 {
                w.set(x, y + 4, z, "lantern[hanging=true]");
            }
        }
    }
    if (23..=28).contains(&ax) && (26..=28).contains(&az) {
        bundle(w, x, 74, z, ax - 23, az - 26, false);
    }
}

// Mast beside the west wall, with a counterjib over the service court.
fn crane(w: &mut World) {
    let gold = "yellow_concrete";
    for dx in -1i32..=1 {
        for dz in -1i32..=1 {
            let (x, z) = (553 + dx, -154 + dz);
            column(w, x, z, 71, 74, CAST);
            if dx.abs() + dz.abs() == 2 {
                column(w, x, z, 75, 117, gold);
            } else if dx != 0 || dz != 0 {
                for y in (75..=115).step_by(2) {
                    w.set(x, y, z, if y % 4 == 3 { gold } else { MESH });
                }
            } else {
                column(w, x, z, 75, 117, "iron_chain");
            }
            w.set(x, 110, z, IRON);
            w.set(x, 118, z, gold);
        }
    }
    w.set(553, 119, -154, "redstone_torch");
    for i in -12i32..=37 {
        let x = 553 + i;
        w.set(x, 111, -154, gold);
        w.set(x, 113, -154, gold);
        if i % 2 == 0 {
            w.set(x, 112, -154, MESH);
        }
        if (-12..=-9).contains(&i) {
            for z in -155..=-153 {
                column(w, x, z, 109, 110, CAST);
            }
        }
        if (2..=4).contains(&i) {
            w.set(x, 108, -154, gold);
            column(w, x, -154, 109, 110, "cyan_stained_glass");
        }
    }
    column(w, 578, -154, 103, 110, "iron_chain");
    w.set(578, 102, -154, gold);
    w.set(578, 101, -154, IRON);
}

// City contract 8841, sheets EC1, EX1, S1, C1. Mown ground, gated
// chain link on the street ends and a shallow swale to the Wilson inlet.
// u increases from Doty to Wilson, v from Great Dane to Embassy Suites.
fn wilson(w: &mut World, x: i32, z: i32, u: i32, v: i32) {
    if !(-39..=37).contains(&u) || !(-15..=13).contains(&v) || u < -33 && v < -10 {
        return;
    }
    let y = w.ground(x, z);
    if w.get(x, y, z) != "grass_block" || w.get(x, y + 1, z) != "air" {
        return;
    }
    if v == -15 || (v == -14 && (-30..=-4).contains(&u)) || v == 13 {
        column(w, x, z, y - 2, y, if v == -14 { CAST } else { "andesite" });
        w.set(x, y + 1, z, "smooth_stone_slab");
    } else if matches!(u, -39 | 37) {
        if (-3..=2).contains(&v) {
            w.set(x, y, z, "andesite");
        } else {
            w.set(x, y, z, CAST);
            column(
                w,
                x,
                z,
                y + 1,
                y + 2,
                if matches!(v, -4 | 3 | 11 | -9) {
                    IRON
                } else {
                    MESH
                },
            );
        }
    } else if v == -9 && (32..=35).contains(&u) {
        w.set(x, y, z, "polished_deepslate");
        w.set(x, y + 1, z, "iron_trapdoor[half=bottom]");
    } else {
        let seed = (31 * x * x + 73 * z + 47 * x * z).rem_euclid(97);
        let swale = (v + 9 + (u / 9).rem_euclid(2)).abs() <= 1;
        if swale || v >= 11 || v <= -12 {
            if seed < 12 {
                w.set(x, y, z, if swale { "moss_block" } else { "coarse_dirt" });
            }
            if seed < 42 {
                w.set(
                    x,
                    y + 1,
                    z,
                    match seed {
                        16 => "oxeye_daisy",
                        17 => "dandelion",
                        _ => "short_grass",
                    },
                );
            }
        } else if seed < 3 {
            w.set(x, y + 1, z, "short_grass");
        }
    }
}

pub(crate) fn detail(w: &mut World) {
    for x in 190..=316 {
        for z in 104..=257 {
            let (u, v) = local(x - 256, z - 180);
            chapter(w, x, z, u, v);
        }
    }
    for x in 539..=600 {
        for z in -194..=-132 {
            let (u, v) = local(x - 551, z + 159);
            history(w, x, z, u, v);
        }
    }
    // Site boards facing Washington and Mifflin, on the public side.
    w.set(268, 63, 226, "cyan_terracotta");
    w.sign(
        268,
        63,
        227,
        "south",
        ["CHAPTER", "MIFFLIN", "414 W Wash", "2027"],
        "dark_oak",
        "white",
    );
    let y = w.ground(559, -181) + 2;
    w.set(559, y, -181, "cyan_terracotta");
    w.sign(
        559,
        y,
        -182,
        "north",
        ["WISCONSIN", "History Center", "30 N Carroll", "2027"],
        "dark_oak",
        "white",
    );
    crane(w);
    for x in 1042..=1120 {
        for z in -151..=-74 {
            let (a, b) = local(x - 1081, z + 113);
            wilson(w, x, z, b, -a);
        }
    }
}
