//! South elevation of Memorial Union. The entrance to the Main Lounge
//! sits one floor above the Rathskeller. The east wing has its own set
//! of doors, alongside Alumni Park and level with the dining concourse.
//! See the Union directory and the Langdon Street views in SOURCES.txt.
use super::column;
use crate::World;

const STONE: &str = "smooth_sandstone";
const ASHLAR: &str = "cut_sandstone";
const SILL: &str = "smooth_sandstone_slab[type=top]";
const CAP: &str = "smooth_sandstone_slab";
const GLAZING: &str = "gray_stained_glass";
const RAIL: &str = "sandstone_wall[east=low,west=low,up=false]";
const SCROLL: &str = "chiseled_sandstone";
const TIMBER: &str = "dark_oak_planks";
const TILE: &str = "waxed_weathered_cut_copper";
const HALF_TILE: &str = "waxed_weathered_cut_copper_slab";
const PIERS: [i32; 6] = [-528, -524, -520, -516, -512, -508];

fn entry(w: &mut World, x: i32, y: i32, z: i32) {
    for (a, hinge) in [(x, "right"), (x + 1, "left")] {
        for (h, half) in [(y, "lower"), (y + 1, "upper")] {
            w.set(
                a,
                h,
                z,
                &format!("dark_oak_door[facing=south,half={half},hinge={hinge},open=true]"),
            );
        }
        w.set(a, y + 2, z, GLAZING);
    }
}

fn lantern(w: &mut World, x: i32, y: i32, z: i32) {
    w.set(x, y + 2, z, TIMBER);
    w.set(x, y + 1, z, "iron_chain[axis=y]");
    w.set(x, y, z, "lantern[hanging=true]");
}

// A shallow tiled hip centred on the measured ridge. Half courses preserve
// the pitch without a staircase of one-block jumps along the valley.
fn roof(w: &mut World, x: i32, z: i32, eave: i32, depth: i32) {
    let rise = depth.clamp(0, 10);
    let top = eave + rise / 2;
    w.set(
        x,
        eave - 1,
        z,
        if depth == 0 { ASHLAR } else { "birch_planks" },
    );
    column(w, x, z, eave, top - 1, TILE);
    w.set(x, top, z, if rise % 2 == 0 { HALF_TILE } else { TILE });
    column(w, x, z, top + 1, 93, "air");
    if depth == 0 {
        w.set(x, eave - 2, z, STONE);
    }
}

fn core(w: &mut World) {
    for x in -535i32..=-501 {
        let end = (x + 518).abs();
        let column_edge = end == 17 || end == 11;
        // Recessed middle bay, two projecting pavilions.
        let front = if end <= 10 {
            -395
        } else if x < -518 {
            -390
        } else {
            -389
        };
        for z in -422i32..=front {
            let facade = x == -535 || x == -501 || z == front || z == -422;
            let roof_depth = (17 - end).min(z + 422).min(-393 - z);
            if z >= -397 || !(-528..=-504).contains(&x) {
                column(w, x, z, 64, 69, if facade { STONE } else { "smooth_stone" });
                if !facade {
                    column(w, x, z, 65, 68, "air");
                }
                if z == front && end > 10 && !column_edge {
                    let u = (x + 517).rem_euclid(3);
                    if u == 0 {
                        column(w, x, z, 66, 67, GLAZING)
                    }
                }
            }
            let projecting = z > -393;
            let last = if projecting { 78 } else { 80 };
            for h in 70..=last {
                let b = if facade {
                    if matches!(h, 74 | 78) || column_edge && h % 2 == 0 {
                        ASHLAR
                    } else if (h == 75 || h == 76 || h == 79 || h == 80)
                        && (if end == 17 { z } else { x }).rem_euclid(4) < 2
                        && !column_edge
                    {
                        GLAZING
                    } else {
                        STONE
                    }
                } else if h == 75 {
                    "birch_planks"
                } else if h == 78 {
                    "oak_planks"
                } else {
                    "air"
                };
                w.set(x, h, z, b);
            }
            if projecting {
                w.set(x, 79, z, if facade { RAIL } else { "smooth_stone" });
                column(w, x, z, 80, 93, "air");
            } else {
                roof(w, x, z, 82, roof_depth);
            }
        }
        if end <= 10 {
            // Upper storeys set behind the balustrade. Close both sides
            // where the overhanging roof meets the recess.
            // Remove the displaced generic front and cornice before
            // installing the much shallower stone balustrade.
            for z in -392..=-389 {
                column(w, x, z, 77, 93, "air");
            }
            for z in -394..=-393 {
                column(w, x, z, 75, 81, STONE);
                roof(w, x, z, 82, -393 - z);
                if (x + 527).rem_euclid(4) < 2 {
                    column(w, x, z, 76, 77, GLAZING);
                    column(w, x, z, 79, 80, GLAZING);
                }
            }
            for y in [75, 78, 81] {
                w.set(x, y, -392, SILL);
            }
        } else {
            // Two tall windows grouped under a dressed stone arch.
            let side = if x < -518 { -532 } else { -504 };
            let u = (x - side).abs();
            if u == 1 || u == 2 {
                column(w, x, front, 70, 73, GLAZING);
                column(w, x, front, 76, 77, GLAZING);
                w.set(x, 69, front + 1, SILL);
                let dir = if (x < side) == (u == 1) {
                    "east"
                } else {
                    "west"
                };
                w.set(
                    x,
                    73,
                    front + 1,
                    &format!("smooth_sandstone_stairs[half=top,facing={dir}]"),
                );
            } else {
                column(w, x, front + 1, 70, 73, "bone_block");
                w.set(x, 74, front + 1, SCROLL);
            }
            for h in [69, 75, 78] {
                w.set(x, h, front, ASHLAR);
                w.set(x, h, front + 1, SILL);
            }
            // Tower walls continue back to the core on both sides.
            if column_edge {
                for z in -394..front {
                    column(w, x, z, 65, 78, STONE);
                    w.set(x, 79, z, "sandstone_wall[north=low,south=low,up=false]");
                }
            }
        }
    }
    for x in [-525, -511] {
        for z in [-413, -404] {
            column(w, x, z, 86, 88, ASHLAR);
            w.set(x, 89, z, "brick_slab");
        }
    }
}

fn portico(w: &mut World) {
    for x in -528i32..=-508 {
        let u = (x + 528) % 4;
        for z in -394..=-390 {
            column(w, x, z, 64, 69, if z == -390 { ASHLAR } else { STONE });
            column(w, x, z, 70, 74, "air");
            w.set(x, 75, z, if z == -390 { ASHLAR } else { "red_terracotta" });
            if z == -390 {
                w.set(x, 76, z, RAIL);
            } else if z >= -392 {
                w.set(x, 76, z, "smooth_stone");
            }
        }
        for h in 70..=74 {
            w.set(
                x,
                h,
                -395,
                if u == 0 {
                    TIMBER
                } else if h == 70 || h == 74 {
                    "spruce_planks"
                } else {
                    GLAZING
                },
            );
        }
        if u == 0 {
            w.set(x, 70, -391, ASHLAR);
            column(w, x, -391, 71, 73, "bone_block");
            w.set(x, 74, -391, SCROLL);
            w.set(x, 75, -389, SILL);
            w.set(x, 76, -390, ASHLAR);
            for z in -394..=-392 {
                w.set(x, 74, z, ASHLAR);
            }
        } else if u != 2 {
            let f = if u == 1 { "west" } else { "east" };
            w.set(
                x,
                74,
                -391,
                &format!("smooth_sandstone_stairs[half=top,facing={f}]"),
            );
        } else {
            lantern(w, x, 73, -393);
        }
    }
    for x in [-526, -522, -518, -514, -510] {
        entry(w, x, 70, -395);
    }
    // Ten half courses up from Langdon. Newel blocks flank the stairs
    // without obstructing the level walk between the lawn and the shops.
    for x in -528i32..=-508 {
        for z in -389i32..=-381 {
            let step = -380 - z;
            let h = 64 + step / 2;
            let side = (x + 518).abs() == 10;
            column(
                w,
                x,
                z,
                64,
                h,
                if side { ASHLAR } else { "polished_andesite" },
            );
            if step % 2 != 0 {
                w.set(
                    x,
                    h + 1,
                    z,
                    if side {
                        STONE
                    } else {
                        "polished_andesite_slab"
                    },
                );
            } else {
                w.set(x, h + 1, z, if side { CAP } else { "air" });
            }
            column(w, x, z, h + 2, 72, "air");
        }
    }
    for x in [PIERS[0], PIERS[5]] {
        for z in [-383, -389] {
            let h = 65 + (-380 - z) / 2;
            w.set(x, h, z, SCROLL);
            w.set(x, h + 1, z, "lantern");
        }
    }
    for x in -527..=-509 {
        for z in -378..=-375 {
            if w.get(x, 64, z) == "smooth_stone" && w.get(x, 65, z) == "air" {
                w.set(x, 64, z, "grass_block");
                if z == -378 && x % 2 == 0 {
                    w.set(x, 65, z, "azalea_leaves[persistent=true]");
                }
            }
        }
    }
}

// Divide the stairwells from the lounge with oak paneling. Land at the
// side doors beyond the hearths, preserving the Rathskeller's vaults.
fn stairwells(w: &mut World) {
    for (edge, inside) in [(-528, -1), (-504, 1)] {
        for z in -421i32..=-400 {
            let drop = (-400 - z).clamp(0, 10);
            let land = 69 - (drop + 1) / 2;
            for dx in 1..=2 {
                let x = edge + dx * inside;
                column(w, x, z, 64, land, "polished_granite");
                column(w, x, z, land + 1, 74, "air");
                if drop % 2 != 0 {
                    w.set(x, land + 1, z, "polished_granite_slab");
                }
                if z <= -412 {
                    w.set(x, 69, z, "birch_planks");
                }
            }
            if z > -412 {
                w.set(edge, 70, z, "dark_oak_fence[north=true,south=true]");
                if z % 5 == 0 {
                    column(w, edge, z, 70, 74, "stripped_dark_oak_log");
                    lantern(w, edge + inside, 73, z);
                }
                column(
                    w,
                    edge + inside * 3,
                    z,
                    65,
                    74,
                    if inside == -1 { TIMBER } else { STONE },
                );
            } else {
                column(w, edge, z, 70, 74, TIMBER);
                if z == -416 || z == -415 {
                    column(w, edge, z, 65, 67, "air");
                    w.set(edge, 64, z, "polished_granite");
                }
            }
        }
        // Low lights under the landing.
        for z in [-413, -420] {
            w.set(edge + inside, 69, z, "ochre_froglight");
        }
    }
}

fn library(w: &mut World) {
    // Hamel Family Browsing Library. A narrow decorated ceiling inset above
    // long study tables, opposite the books and reading chairs.
    for z in -421..=-412 {
        for x in -534i32..=-526 {
            w.set(x, 69, z, "birch_planks");
            column(w, x, z, 70, 74, "air");
            let b = match (x + 530).abs() {
                4 => "smooth_sandstone",
                3 => "ochre_froglight",
                2 => "stripped_spruce_wood",
                _ if (x + z) % 2 == 0 => "waxed_weathered_copper_grate",
                _ => "red_terracotta",
            };
            w.set(x, 75, z, b);
            if b.contains("grate") {
                w.set(x, 76, z, "terracotta");
            }
            if x == -534 || x == -526 {
                column(w, x, z, 70, 74, "stripped_spruce_log");
                if x == -534 && z % 4 != 0 {
                    column(w, x, z, 71, 73, "bookshelf");
                }
                if z % 4 == 0 {
                    column(
                        w,
                        if x == -534 { -533 } else { -527 },
                        z,
                        70,
                        74,
                        "dark_oak_log",
                    );
                }
            }
        }
        if z % 5 == 0 {
            lantern(w, -530, 73, z);
            w.set(-530, 73, z, "pearlescent_froglight");
        }
    }
    for x in [-533, -532, -529, -528] {
        column(w, x, -422, 71, 73, GLAZING);
    }
    for x in -534..=-526 {
        column(w, x, -412, 70, 74, TIMBER);
    }
    // Two-panel opening to the lounge, above the covered landing.
    for z in -416..=-415 {
        for x in -527..=-525 {
            column(w, x, z, 70, 72, "air");
        }
    }
    for z in [-418, -414] {
        w.set(-528, 70, z, "spruce_slab[type=top]");
        w.set(-528, 70, z - 1, "oak_stairs[facing=north]");
        w.set(-528, 70, z + 1, "oak_stairs[facing=south]");
        w.set(-532, 70, z, "spruce_slab[type=top]");
        w.set(-532, 70, z + 1, "red_concrete_stairs[facing=south]");
        w.set(-532, 70, z - 1, "orange_concrete_stairs[facing=north]");
        for a in z - 1..=z + 1 {
            w.set(-531, 70, a, "red_carpet");
        }
    }
}

fn lounge(w: &mut World) {
    // Break the tall ceremonial room into seating groups and leave the
    // north-south axis unobstructed all the way to the projecting bay.
    for x in -525i32..=-505 {
        for z in -421..=-397 {
            let u = (x + 516).abs();
            w.set(x, 69, z, if u <= 2 { "birch_planks" } else { "oak_planks" });
            let ceiling = if (x + 516) % 6 == 0 || z % 6 == 0 {
                "stripped_dark_oak_wood"
            } else {
                "smooth_sandstone"
            };
            w.set(x, 75, z, ceiling);
            if z % 6 == 0 && (x + 516) % 6 == 0 && z <= -402 {
                lantern(w, x, 73, z);
            }
            if z <= -402 && u <= 1 {
                w.set(x, 70, z, if u == 0 { "red_carpet" } else { "brown_carpet" });
            }
        }
    }
    // Glazed lake bay. Clear obsolete storey boundaries inside the outer
    // curved wall only, leaving both the lower doors and the piers intact.
    for x in -525i32..=-507 {
        let end = (x + 516).abs();
        let z0 = -428 + (end / 4).min(2);
        for z in z0..=-422 {
            w.set(x, 69, z, "oak_planks");
            column(w, x, z, 70, 73, "air");
            w.set(x, 74, z, if x % 4 == 0 { TIMBER } else { STONE });
        }
        if end % 4 == 0 && end > 2 {
            column(w, x, -422, 70, 74, "bone_block");
            w.set(x, 74, -422, SCROLL);
        }
    }
    for (x, tone) in [(-522, "red"), (-510, "cyan")] {
        for z in [-418, -412, -406] {
            for a in -1..=1 {
                w.set(
                    x + a,
                    70,
                    z - 2,
                    &format!("{tone}_concrete_stairs[facing=north]"),
                );
                w.set(
                    x + a,
                    70,
                    z + 2,
                    &format!("{tone}_concrete_stairs[facing=south]"),
                );
                w.set(x + a, 70, z, "dark_oak_slab");
                for d in [-1, 1] {
                    w.set(x + a, 70, z + d, "light_gray_carpet");
                }
            }
            for a in [-2, 2] {
                w.set(x + a, 70, z, "dark_oak_planks");
                w.set(
                    x + a,
                    71,
                    z,
                    if z == -418 { "potted_fern" } else { "lantern" },
                );
            }
        }
    }
    // Reading desk and threshold lamps, clear of the stair openings.
    for x in [-524, -510] {
        for a in 0..=2 {
            w.set(x + a, 70, -400, "spruce_slab[type=top]");
        }
        w.set(x + 2, 71, -400, "potted_azalea_bush");
    }
    stairwells(w);
    library(w);
}

// The east pavilion is one storey lower and stepped back from the
// portico. Its eastern flank faces the main diagonal across Alumni Park.
fn east(w: &mut World) {
    for x in -500i32..=-463 {
        let main = (-491..=-471).contains(&x);
        let front = if main {
            -392
        } else if x >= -470 {
            -393
        } else {
            -394
        };
        for z in -435i32..=front {
            let inset = x < -491;
            let low = x > -471;
            let side = x == -463 || x == -500 && z < -422;
            let edge = z == front || side || z == -435;
            let axis = if side { z + 434 } else { x + 490 };
            let top = if low {
                69
            } else if inset {
                78
            } else {
                79
            };
            column(
                w,
                x,
                z,
                63,
                64,
                if edge { ASHLAR } else { "polished_diorite" },
            );
            for h in 65..top {
                let block = if edge {
                    let bay = axis.rem_euclid(4);
                    if matches!(h, 68 | 69 | 73) {
                        ASHLAR
                    } else if (bay == 1 || bay == 2) && matches!(h,65..=67|70..=72|74..=76) {
                        GLAZING
                    } else {
                        STONE
                    }
                } else if h == 68 || h == 73 {
                    if (x + 1) % 5 == 0 && (z + 1) % 5 == 0 {
                        "sea_lantern"
                    } else {
                        "smooth_stone"
                    }
                } else {
                    "air"
                };
                w.set(x, h, z, block);
            }
            if main {
                let depth = (x + 491).min(-471 - x).min(z + 435).min(-392 - z);
                // Shallow clerestory and two crossing hips.
                let ridge = depth.min(7 - (z + 411).abs().min(6) / 3);
                roof(w, x, z, 79, ridge);
                if x == -471 || x == -491 {
                    column(w, x, z, 69, 77, STONE);
                    if (z + 435) % 4 < 2 {
                        column(w, x, z, 70, 72, GLAZING);
                        column(w, x, z, 74, 76, GLAZING);
                    }
                }
            } else {
                column(w, x, z, top + 1, 89, "air");
                w.set(x, top, z, if edge { STONE } else { "smooth_stone" });
                if edge {
                    w.set(x, top + 1, z, CAP);
                }
            }
        }
        for z in front + 1..=-390 {
            if w.get(x, 69, z).contains("slab") {
                w.set(x, 69, z, "air");
            }
        }
    }
    // Three arched entries support a flag balcony under a second railing.
    for x in -487i32..=-475 {
        let u = (x + 487) % 4;
        for z in -391..=-390 {
            w.set(x, 64, z, STONE);
            w.set(x, 68, z, ASHLAR);
            w.set(x, 69, z, if z == -390 { RAIL } else { "smooth_stone" });
            w.set(x, 77, z, STONE);
            w.set(x, 78, z, if z == -390 { RAIL } else { "smooth_stone" });
        }
        if u == 0 {
            column(w, x, -391, 65, 67, "bone_block");
            w.set(x, 67, -391, SCROLL);
            column(w, x, -391, 70, 76, "bone_block");
            w.set(x, 76, -391, SCROLL);
            let (cloth, border) = match x {
                -487 => ("red", "white"),
                -483 => ("red", "yellow"),
                -479 => ("blue", "yellow"),
                _ => ("white", "red"),
            };
            column(w, x, -390, 70, 72, "dark_oak_fence");
            w.set(x, 72, -390, TIMBER);
            w.banner(
                x,
                72,
                -389,
                "south",
                cloth,
                &[("border", border), ("rhombus", border)],
            );
        } else if u == 2 {
            entry(w, x, 65, -392);
        } else {
            let f = if u == 1 { "west" } else { "east" };
            w.set(
                x,
                67,
                -391,
                &format!("smooth_sandstone_stairs[half=top,facing={f}]"),
            );
        }
    }
    for x in -491..=-471 {
        w.set(x, 78, -391, SILL);
        if x < -487 || x > -475 {
            w.set(x, 68, -391, SILL);
        }
    }
    for z in -435..=-394 {
        w.set(-462, 68, z, SILL);
        if z % 4 != 0 {
            column(w, -463, z, 65, 67, GLAZING);
        }
    }
    // Narrow entrance beside the coffee counter. One half step above
    // the planted walk. The low overhang stops at the stone pier.
    for z in -405..=-404 {
        column(w, -463, z, 65, 67, "air");
        w.set(-463, 68, z, "cut_sandstone");
        w.set(-462, 63, z, "smooth_stone");
        w.set(-462, 64, z, "smooth_stone_slab");
    }
    for x in -469..=-465 {
        w.set(x, 63, -392, "smooth_stone");
        w.set(x, 64, -392, "smooth_stone_slab");
        w.set(x, 68, -392, SILL);
    }
    entry(w, -468, 65, -393);
    for x in -484..=-478 {
        // Continue to the lakeside arcade, stepping down to the deck.
        for z in -438..=-433 {
            column(w, x, z, 65, 67, "air");
            w.set(x, 63, z, "smooth_stone");
            w.set(
                x,
                64,
                z,
                match z {
                    -438 => "air",
                    -437 => "smooth_stone_slab",
                    _ => "smooth_stone",
                },
            );
            w.set(x, 68, z, STONE);
        }
    }
    for z in -416..=-415 {
        for x in -504..=-497 {
            column(w, x, z, 65, 67, "air");
            w.set(x, 64, z, "polished_andesite");
            w.set(x, 68, z, STONE);
        }
    }
    // A column beside each walk leaves a clear view through the concourse.
    for x in [-496, -486, -476, -469] {
        for z in [-430, -420, -410, -400] {
            // The sign column at the end of the case supports this bay.
            // Keep the middle of the Daily Scoop counter unobstructed.
            if (x, z) != (-469, -420) {
                column(w, x, z, 65, 67, "smooth_quartz");
            }
        }
    }
}

fn counter(w: &mut World) {
    // Aqua tiled ice cream case at the location of the Daily Scoop.
    for z in -425..=-418 {
        let bin = [
            "pink",
            "orange",
            "light_blue",
            "white",
            "brown",
            "lime",
            "yellow",
            "red",
        ][(z + 425) as usize];
        w.set(-467, 65, z, &format!("{bin}_concrete"));
        w.set(-464, 65, z, "light_gray_concrete");
        w.set(-464, 66, z, "black_concrete");
        w.set(-464, 67, z, "cyan_concrete");
    }
    column(w, -469, -418, 65, 67, "light_blue_concrete");
    w.inscription(
        [-469.02, 66.17, -417.5],
        [90., 0.],
        [1.08, 1.54],
        "Daily\nScoop",
        "#FFFFFF",
        false,
    );
    // Light wood trim, pale display glass and the wall menu.
    for z in -425..=-418 {
        w.set(-468, 65, z, "light_blue_concrete");
        w.set(
            -468,
            66,
            z,
            "light_blue_stained_glass_pane[north=true,south=true]",
        );
        w.set(-467, 66, z, "air");
        if z % 2 == 0 {
            w.set(-467, 67, z, "pearlescent_froglight");
        } else {
            w.set(-467, 67, z, "smooth_quartz_slab[type=top]");
        }
    }
    for (z, lines) in [
        (-424, ["", "Union Utopia", "Blue Moon", ""]),
        (-422, ["", "BABCOCK", "ICE CREAM", ""]),
        (-420, ["", "Vanilla", "Chocolate", ""]),
    ] {
        w.sign(-465, 66, z, "west", lines, "dark_oak", "white");
    }
    // End service counters and square tables next to the windows.
    for x in -469..=-465 {
        w.set(x, 65, -400, TIMBER);
        w.set(x, 66, -400, "smooth_quartz_slab");
    }
    w.set(-466, 66, -400, "brewing_stand");
    w.set(-468, 66, -400, "polished_blackstone_wall");
    column(w, -466, -401, 65, 67, "stripped_spruce_wood");
    w.inscription(
        [-465.5, 66.39, -399.95],
        [0., 0.],
        [2.05, 2.0],
        "Peet’s",
        "#F2E7CC",
        false,
    );
    for z in [-408, -413, -429, -433] {
        for x in [-466, -474, -488, -495] {
            w.set(x, 65, z, "oak_slab[type=top]");
            w.set(x, 65, z - 1, "birch_stairs[facing=north]");
            w.set(x, 65, z + 1, "birch_stairs[facing=south]");
            if z == -408 {
                w.set(x, 66, z, "potted_fern");
            }
        }
    }
    for z in [-401, -398, -395] {
        for x in -494..=-489 {
            w.set(x, 65, z, "barrel[facing=south]");
            w.set(
                x,
                66,
                z,
                if x % 3 == 0 {
                    "chiseled_bookshelf[facing=south,slot_0_occupied=true,slot_1_occupied=true]"
                } else {
                    "bookshelf"
                },
            );
        }
    }
    for x in -495..=-487 {
        w.set(x, 67, -402, "red_concrete");
    }
    w.inscription(
        [-490.5, 67.08, -402.03],
        [180., 0.],
        [3.5, 3.0],
        "BADGER MARKET",
        "#FFFFFF",
        false,
    );
    // Short service and wayfinding signs are part of the actual shops.
    for x in -486..=-477 {
        w.set(x, 65, -426, "polished_andesite");
        w.set(x, 66, -426, "brick_slab");
        if x % 3 == 0 {
            w.set(x, 66, -426, "flower_pot");
        }
    }
    for x in -485..=-478 {
        w.set(x, 67, -430, "stripped_spruce_wood");
    }
    w.inscription(
        [-481., 67.1, -428.96],
        [0., 0.],
        [3.1, 3.0],
        "STRADA",
        "#FFF5DD",
        false,
    );
}

// The stone box office and the smaller roof above the Play Circle.
fn west(w: &mut World) {
    for x in -563i32..=-536 {
        let box_office = x >= -547;
        let front = if box_office { -395 } else { -394 };
        for z in -413i32..=front {
            let side = x == -563 || x == -536;
            let edge = side || z == front || z == -413;
            let grid = if side { z + 414 } else { x + 562 };
            let top = if box_office { 78 } else { 79 };
            w.set(x, 65, z, if edge { ASHLAR } else { "polished_andesite" });
            for y in 66..top {
                let b = if edge {
                    if y == 69 || y == 74 {
                        ASHLAR
                    } else if (76..=77).contains(&y) && grid % 4 != 0 {
                        GLAZING
                    } else if (66..=68).contains(&y) && grid % 5 != 0 {
                        GLAZING
                    } else if box_office && grid % 4 < 2 && (71..=73).contains(&y) {
                        GLAZING
                    } else {
                        STONE
                    }
                } else if matches!(y, 69 | 74) {
                    "smooth_stone"
                } else {
                    "air"
                };
                w.set(x, y, z, b);
            }
            if !box_office {
                roof(
                    w,
                    x,
                    z,
                    top,
                    (x + 563).min(-548 - x).min(z + 413).min(front - z),
                );
            } else {
                w.set(x, 78, z, "smooth_stone");
                column(w, x, z, 79, 87, "air");
            }
        }
        for z in front + 1..=-392 {
            if w.get(x, 69, z).contains("slab") {
                w.set(x, 69, z, "air");
            }
        }
        w.set(x, 69, front + 1, SILL);
        w.set(x, 78, front + 1, SILL);
        if box_office {
            for z in -394..=-393 {
                w.set(
                    x,
                    69,
                    z,
                    if z == -393 {
                        "polished_blackstone"
                    } else {
                        "polished_blackstone_slab[type=top]"
                    },
                );
            }
        }
    }
    entry(w, -542, 66, -395);
    w.inscription(
        [-541.5, 69.14, -391.98],
        [0., 0.],
        [2.9, 2.46],
        "WISCONSIN UNION THEATER",
        "#FAF5CE",
        false,
    );
    for x in -559..=-553 {
        w.set(x, 66, -399, "spruce_planks");
        w.set(x, 67, -399, "smooth_quartz_slab");
    }
    for z in [-397, -403, -409] {
        for x in [-558, -552, -546, -540] {
            w.set(x, 69, z, "ochre_froglight");
        }
    }
}

// The shallow stone planting bed faces Langdon at the end of the bike
// racks. Leave the public pavement to its south and west uninterrupted.
fn park_street_corner(w: &mut World) {
    for x in -568..=-563 {
        column(w, x, -377, 66, 67, STONE);
        w.set(x, 68, -377, CAP);
    }
    for z in -380..=-378 {
        w.set(-569, 67, z, STONE);
        w.set(-569, 68, z, CAP);
    }
    for x in -568..=-564 {
        w.set(x, 67, -378, "moss_block");
        w.set(
            x,
            68,
            -378,
            if x % 3 == 0 {
                "flowering_azalea"
            } else {
                "azalea"
            },
        );
    }
    w.inscription(
        [-565., 67.37, -375.98],
        [0., 0.],
        [2.15, 2.05],
        "MEMORIAL UNION",
        "#674F41",
        false,
    );

    // The laser returns in the small rectangular well by the theatre
    // drop four metres. Cap it flush with the surrounding plaza.
    for x in -566..=-563 {
        for z in -392..=-387 {
            let floor = w.ground(x, z);
            if floor > 65 {
                continue;
            }
            let rim = x == -566 || x == -563 || z == -392 || z == -387;
            if rim {
                column(w, x, z, floor, 64, "stone_bricks");
            }
            w.set(
                x,
                65,
                z,
                if rim {
                    "polished_andesite"
                } else {
                    "waxed_exposed_copper_grate"
                },
            );
        }
    }
}

pub(super) fn detail(w: &mut World) {
    core(w);
    portico(w);
    east(w);
    west(w);
    park_street_corner(w);
    lounge(w);
    counter(w);
}
