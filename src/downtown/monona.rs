// The circle around the rooftop fountain is the origin. u follows the shore,
// v runs down the Capitol axis toward the lake. All dimensions are metres.
use crate::World;
use std::collections::HashSet;
use std::f64::consts::FRAC_1_SQRT_2 as K;
use std::io::{BufRead, BufReader};
type Mask = HashSet<(i32, i32)>;
const IVORY: &str = "smooth_quartz";
const CAP: &str = "smooth_quartz_slab";
const BRONZE: &str = "waxed_exposed_cut_copper";
const BLUE: &str = "waxed_oxidized_cut_copper";

fn point(u: f64, v: f64) -> (i32, i32) {
    (
        (1059. + K * (u + v)).round() as i32,
        (137. + K * (v - u)).round() as i32,
    )
}
fn rim(m: &Mask, x: i32, z: i32) -> bool {
    [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter()
        .any(|(a, b)| !m.contains(&(x + a, z + b)))
}

// Use the mapped outline directly, including the asymmetrical end wings.
// Some beds below the overhang are at trail level. Clip those to the deck.
fn plan() -> (Mask, Mask) {
    let mut building = Mask::new();
    let mut garden = Mask::new();
    for line in BufReader::new(std::fs::File::open("data/ways.jsonl").unwrap()).lines() {
        let line = line.unwrap();
        if !line.contains("\"Monona Terrace\"")
            && !line.contains("\"garden\"")
            && !line.contains("\"flowerbed\"")
        {
            continue;
        }
        let d: serde_json::Value = serde_json::from_str(&line).unwrap();
        let tags = &d["tags"];
        let main = tags["name"] == "Monona Terrace" && tags["building"] == "civic";
        if !main && tags["leisure"] != "garden" && tags["landuse"] != "flowerbed" {
            continue;
        }
        let pts: Vec<[f64; 2]> = serde_json::from_value(d["points"].clone()).unwrap();
        if pts.len() < 3 {
            continue;
        }
        let [x, z] = pts[0];
        if (x - 1059.).hypot(z - 137.) > 100. {
            continue;
        }
        let mask = if main { &mut building } else { &mut garden };
        for z in 40..235 {
            let mut xs = vec![];
            for edge in pts.windows(2) {
                let [[a, b], [c, d]] = [edge[0], edge[1]];
                let h = z as f64;
                if (b > h) != (d > h) {
                    xs.push((a + (h - b) * (c - a) / (d - b)).ceil() as i32)
                }
            }
            xs.sort_unstable();
            for pair in xs.chunks_exact(2) {
                for x in pair[0]..pair[1] {
                    mask.insert((x, z));
                }
            }
        }
    }
    (building, garden)
}

pub fn detail(w: &mut World) {
    let (building, garden) = plan();
    for x in 980..=1170 {
        for z in 55..=248 {
            let u = (x - z - 922) as f64 * K;
            let v = (x + z - 1196) as f64 * K;
            let a = (u + 0.5).abs();
            let r = a.hypot(v);
            // The State Trail passes under the middle of the projecting gallery.
            let path = 57.7 - (a - 60.).max(0.) * 0.205;
            let offset = v - path;
            if a < 95. && (-5.0..=3.8).contains(&offset) {
                for y in 58..=60 {
                    w.set(x, y, z, "stone_bricks");
                }
                let paving = if !(-3.3..=2.7).contains(&offset) {
                    "smooth_stone"
                } else if (offset + 0.6).abs() < 0.4 && a % 7. < 3. {
                    "yellow_terracotta"
                } else if offset > 1.6 {
                    "white_concrete"
                } else {
                    "gray_concrete"
                };
                w.set(x, 60, z, paving);
                for y in 61..=64 {
                    w.set(x, y, z, "air")
                }
                if offset > 2.8 {
                    w.set(x, 61, z, "smooth_stone_slab");
                }
            }
            if !building.contains(&(x, z)) {
                // Remove the generic building pass's projecting cornice and
                // fins where the curved facade replaces them.
                if v > 12.
                    && (-1..=1).any(|dx| (-1..=1).any(|dz| building.contains(&(x + dx, z + dz))))
                {
                    for y in 65..=97 {
                        w.set(x, y, z, "air")
                    }
                }
                // Side stairs from Olin Terrace to the covered drop-off.
                if (6.0..10.).contains(&a) && (-54.0..-42.).contains(&v) {
                    let top = 70 + ((-42. - v) / 2.).floor().min(5.) as i32;
                    for y in 70..=78 {
                        w.set(x, y, z, if y <= top { "smooth_stone" } else { "air" });
                    }
                }
                if a < 4. && (-17.0..-10.).contains(&v) {
                    w.set(x, 70, z, "smooth_sandstone");
                    for y in 71..=73 {
                        w.set(x, y, z, "air")
                    }
                }
                // The axial bridge sits on the garage, three metres below the
                // circle. Bring its landward end to the surveyed pavement.
                if a < 6. && (-52.0..-10.).contains(&v) {
                    let rise = ((v + 23.) / 2.3).round().clamp(0., 3.) as i32;
                    for y in 74..=88 {
                        w.set(
                            x,
                            y,
                            z,
                            if y <= 75 + rise {
                                if a > 5. {
                                    IVORY
                                } else if a < 0.7 {
                                    "terracotta"
                                } else {
                                    "smooth_sandstone"
                                }
                            } else if a > 5. && y == 76 + rise {
                                CAP
                            } else {
                                "air"
                            },
                        );
                    }
                }
                continue;
            }
            for y in 61..=97 {
                w.set(x, y, z, "air")
            }
            let edge = rim(&building, x, z);
            let lake = a < 40.5 && v > 27.;
            // Radius 62m, center slightly behind the fountain. Nine equal bays.
            let radius = a.hypot(v + 1.5);
            let depth = 62.3 - radius;
            let arc = a.atan2(v + 1.5) * 62.3;
            let bay = ((arc + 4.9) % 9.8 - 4.9).abs();
            let pier = bay > 4.18;
            let wing = a.hypot(v) > 40. && !lake;
            let level = if v < 6. && r > 14. && a >= 6. { 75 } else { 78 };
            for y in 58..=level {
                let block = match y {
                    58..=60 if offset < -5. => "polished_andesite",
                    58..=60 => continue,
                    61..=64 if lake && depth < 9. => {
                        if pier && (6.1..8.).contains(&depth) {
                            IVORY
                        } else {
                            "air"
                        }
                    }
                    61..=64 if lake && depth < 10.5 => "gray_stained_glass",
                    61..=63 if wing && edge && v > 28. && (u + v * 0.45).rem_euclid(7.) < 5. => {
                        "cyan_terracotta"
                    }
                    61..=64 if edge => IVORY,
                    61..=64 if lake && depth < 12. => "cyan_terracotta",
                    61..=64 => "air",
                    65 if lake && (5.0..6.5).contains(&depth) && pier => "sea_lantern",
                    65 => IVORY,
                    66..=75 if lake && depth < 5. => {
                        // Recess glass behind the sprung arch and a planted balcony.
                        let arch = 75. - (4. - (16. - bay * bay).max(0.).sqrt());
                        if y == 66 && depth < 2. {
                            if edge {
                                IVORY
                            } else {
                                "azalea_leaves[persistent=true]"
                            }
                        } else if pier && depth > 0.65 || y as f64 > arch {
                            IVORY
                        } else if depth < 2.6 {
                            "air"
                        } else if depth < 3.9 {
                            if y == 70 || y == 73 {
                                "light_blue_stained_glass"
                            } else {
                                "cyan_stained_glass"
                            }
                        } else if (71..=74).contains(&y) {
                            "air"
                        } else if bay < 0.5 || (bay - 2.45).abs() < 0.4 {
                            "light_gray_concrete"
                        } else if y == 67 && (bay - 1.5).abs() < 0.6 {
                            "sea_lantern"
                        } else if y <= 69 {
                            BLUE
                        } else {
                            "cyan_terracotta"
                        }
                    }
                    _ if y == level => {
                        if edge {
                            IVORY
                        } else if lake && depth < 3.3 {
                            BLUE
                        } else if (r + 0.6) % 10. < 1.3 || (a + 0.6) % 10. < 1.3 {
                            "terracotta"
                        } else if (r + 1.6) % 10. < 3.3 || (a + 1.6) % 10. < 3.3 {
                            "white_terracotta"
                        } else {
                            "smooth_sandstone"
                        }
                    }
                    76..=77 if lake || (v < 7. && r > 12.5) => IVORY,
                    _ if edge => {
                        if v < 0. && (71..=73).contains(&y) && a % 6. > 1. {
                            "gray_stained_glass"
                        } else {
                            IVORY
                        }
                    }
                    _ if y == level - 1 => {
                        if x % 8 == 0 && z % 8 == 0 {
                            "sea_lantern"
                        } else {
                            "birch_planks"
                        }
                    }
                    _ => "air",
                };
                w.set(x, y, z, block);
            }
            if edge && level == 78 && !(a < 5. && v < -10.) {
                w.set(x, 79, z, CAP)
            }
            if level == 78 && lake && (3.3..4.4).contains(&depth) {
                w.set(x, 79, z, "light_gray_stained_glass");
            }
            if level == 78 && garden.contains(&(x, z)) && !edge && (!lake || depth > 5.) {
                if rim(&garden, x, z) {
                    w.set(x, 79, z, CAP)
                } else {
                    w.set(x, 79, z, "moss_block");
                    w.set(
                        x,
                        80,
                        z,
                        match (x * 29 + z * 17) % 13 {
                            0..=2 if a > 42. => "flowering_azalea_leaves[persistent=true]",
                            0 => "poppy",
                            1 => "white_tulip",
                            2 => "allium",
                            3 => "dandelion",
                            4..=6 => "short_grass",
                            7..=8 => "flowering_azalea",
                            9 => "pink_tulip",
                            10 => "azalea",
                            _ => "air",
                        },
                    );
                }
            }
            // Four circular service cores above the deck, with broad bronze copings.
            let drum = (a - 45.5).hypot(v - 41.3).min((a - 57.5).hypot(v - 20.3));
            if drum < 6.6 {
                for y in 79..=84 {
                    w.set(
                        x,
                        y,
                        z,
                        if y == 84 {
                            "waxed_exposed_cut_copper_slab"
                        } else if drum > 5.8 {
                            "air"
                        } else if y == 83 {
                            BRONZE
                        } else if drum < 4.8 && y < 82 {
                            "air"
                        } else {
                            IVORY
                        },
                    );
                }
            }
            promenade(w, x, z, a, v, depth, edge);
            if level == 78 {
                rooftop(w, x, z, u, v);
            }
            // Steps up from the low wing onto the main plaza.
            if (15.0..=42.).contains(&a) && (2.0..6.).contains(&v) {
                let top = 75 + (v - 2.).round() as i32;
                for y in 76..=top.min(78) {
                    w.set(x, y, z, IVORY)
                }
            }
        }
    }
    for i in -4..4 {
        let angle = (i as f64 + 0.5) * 9.8 / 62.3;
        let (x, z) = point(angle.sin() * 60. - 0.5, angle.cos() * 60. - 1.5);
        w.set(x, 79, z, IVORY);
        w.set(x, 80, z, "sea_lantern");
        w.set(x, 81, z, IVORY);
        for y in 82..=84 {
            w.set(x, y, z, "iron_bars");
        }
    }
    // Low seating on the inside of the lake walk, between the light standards.
    for i in [-3, -2, -1, 1, 2, 3] {
        for j in -2i32..=2 {
            let angle = (i as f64 * 9.8 + j as f64) / 62.3;
            let (x, z) = point(angle.sin() * 55.5 - 0.5, angle.cos() * 55.5 - 1.5);
            w.set(
                x,
                79,
                z,
                if j.abs() == 2 {
                    IVORY
                } else {
                    "smooth_quartz_slab"
                },
            );
        }
    }
    // Mapped tables, plus the eastern outdoor seating area.
    for (u, v) in [
        (-16, 41),
        (-34, 27),
        (-25, 35),
        (-21, 38),
        (-29, 31),
        (14, 41),
        (32, 29),
        (24, 35),
        (28, 32),
        (19, 38),
        (59, 35),
        (64, 31),
        (61, 42),
        (65, 37),
        (58, 45),
        (60, 30),
        (62, 47),
        (60, 38),
    ] {
        let (x, z) = point(u as f64, v as f64);
        for (dx, dz, face) in [
            (1, 0, "east"),
            (-1, 0, "west"),
            (0, 1, "south"),
            (0, -1, "north"),
        ] {
            w.set(
                x + dx,
                79,
                z + dz,
                &format!("smooth_quartz_stairs[facing={face}]"),
            );
        }
        w.set(x, 79, z, "iron_block");
        w.set(x, 80, z, CAP);
        if !(-20..=20).contains(&u) {
            w.set(x, 80, z, "dark_oak_slab[type=top]");
            w.set(x, 81, z, "iron_bars");
            for dx in -1..=1 {
                for dz in -1..=1 {
                    w.set(
                        x + dx,
                        82,
                        z + dz,
                        if (u + v) % 2 == 0 {
                            "yellow_wool"
                        } else {
                            "blue_wool"
                        },
                    );
                }
            }
        }
    }
    let (x, z) = point(-4., -11.);
    w.set(x, 79, z, IVORY);
    w.set(x, 80, z, BRONZE);
    w.sign(
        x,
        80,
        z - 1,
        "north",
        ["Monona Terrace", "Rooftop", "Gardens", "Lake Vista"],
        "dark_oak",
        "white",
    );
    let (x, z) = point(67., 38.);
    w.set(x, 79, z, "polished_blackstone");
    w.set(x, 80, z, BRONZE);
    w.sign(
        x,
        80,
        z + 1,
        "south",
        ["Otis Redding", "Memorial", "1941 – 1967", ""],
        "dark_oak",
        "white",
    );
}

// Level four. The Capitol Promenade passes between the ballroom and
// meeting rooms and opens onto the full width of the curved Grand Terrace.
fn promenade(w: &mut World, x: i32, z: i32, a: f64, v: f64, depth: f64, edge: bool) {
    if (edge && !(a < 4. && v < -10.)) || (a < 40.5 && v > 27. && depth < 5.) {
        return;
    }
    let split = (6.0..7.2).contains(&a) && (0.0..34.).contains(&v) && !(5.0..11.).contains(&v);
    let end = (33.0..34.2).contains(&v) && (6.0..39.).contains(&a);
    let post = (a - 5.).abs() < 0.85 && (v + 2.).rem_euclid(8.) < 1.5 && v < 34.;
    let cove = (a - 4.).abs() < 0.65 && v < 34. || (depth - 9.).abs() < 0.7 && v > 34.;
    let band =
        (a - 3.).abs() < 0.75 || (v - 8.).abs() < 0.65 || (depth - 10.).abs() < 0.75 && v > 34.;
    w.set(
        x,
        70,
        z,
        if band {
            "terracotta"
        } else if a < 6. || v > 34. || (5.0..11.).contains(&v) {
            "smooth_sandstone"
        } else {
            "red_terracotta"
        },
    );
    let ceiling = if v < 6. && a.hypot(v) > 14. { 74 } else { 76 };
    for y in 71..=ceiling {
        let b = if y == ceiling {
            if cove || (x % 7 == 0 && z % 7 == 0) {
                "sea_lantern"
            } else {
                "birch_planks"
            }
        } else if post {
            if y == ceiling - 1 { BRONZE } else { IVORY }
        } else if split || end {
            if y == 75 {
                "orange_stained_glass"
            } else if y == 71 || y == 74 {
                "dark_oak_planks"
            } else {
                "stripped_spruce_wood"
            }
        } else {
            "air"
        };
        w.set(x, y, z, b);
    }
    // Paired flights rise inside the inland drums. Keep the roof intact
    // above the first steps, opening the stairwell only inside each shell.
    if (a - 57.5).abs() < 1.9 && (10.0..27.).contains(&v) {
        let step = 70 + ((v - 10.) / 1.25).floor().min(8.) as i32;
        for y in 71..=step {
            w.set(x, y, z, IVORY)
        }
        for y in step + 1..=if v >= 15. { 81 } else { 77 } {
            w.set(x, y, z, "air")
        }
    }
}

// The base and the eight jets share the exact centre used by the data pack.
// The edge of the dish projects half a block below the rim. Recess the
// lights one course behind it so the wash falls on the foot and paving.
fn fountain(w: &mut World, x: i32, z: i32, radius2: i32) {
    let jet = matches!(radius2, 8 | 9);
    w.set(
        x,
        79,
        z,
        match radius2 {
            0..=4 => IVORY,
            5 => BLUE,
            _ => "air",
        },
    );
    w.set(
        x,
        80,
        z,
        match radius2 {
            8 | 9 => "soul_sand",
            0..=4 => "sea_lantern",
            5..=10 => BLUE,
            11..=17 => "ochre_froglight",
            _ => "smooth_quartz_slab[type=top]",
        },
    );
    w.set(
        x,
        81,
        z,
        if radius2 > 17 {
            IVORY
        } else if jet {
            "bubble_column[drag=false]"
        } else {
            "water"
        },
    );
}

fn rooftop(w: &mut World, x: i32, z: i32, u: f64, v: f64) {
    let radius2 = (x - 1059).pow(2) + (z - 137).pow(2);
    let r = (radius2 as f64).sqrt();
    let a = u.abs();
    if radius2 <= 29 {
        fountain(w, x, z, radius2);
    } else if r < 8. {
        // A second, finer paving ring follows the lip of the bowl.
        if r < 6.4 {
            w.set(x, 78, z, "terracotta");
        } else if r < 7.4 {
            w.set(x, 78, z, "white_terracotta");
        }
    }
    // Four curved seat walls flank the circle. Leave the middle of each
    // quadrant's approach open to the stairs and the two axial walks.
    if (9.7..13.6).contains(&r) && (2.5..9.5).contains(&v.abs()) && a > 6. {
        let seat = r < 10.9;
        if seat || r > 12.7 || v.abs() < 3.5 || v.abs() > 8.5 || a < 7. {
            w.set(x, 79, z, if seat { "spruce_slab" } else { CAP });
        } else {
            w.set(x, 79, z, "moss_block");
            w.set(
                x,
                80,
                z,
                match (x + 3 * z).rem_euclid(7) {
                    0 | 1 => "flowering_azalea",
                    2 => "allium",
                    3 => "white_tulip",
                    4 => "azalea_leaves[persistent=true]",
                    _ => "orange_tulip",
                },
            );
        }
    }
    // Paired bronze-capped lamps at the ends of the beds. Keep their
    // shades below the skyline and the centre of the promenade clear.
    if (a - 9.2).abs() < 0.2 && (v.abs() - 7.8).abs() < 0.2 {
        w.set(x, 79, z, IVORY);
        w.set(x, 80, z, "polished_blackstone_wall");
        w.set(x, 81, z, "ochre_froglight");
        w.set(x, 82, z, "waxed_exposed_cut_copper_slab");
    }
    // Lake Vista's crescent counter and open rafters wrap the eastern
    // lakeside drum. Leave the outside aisle clear for the lakeside tables.
    let d = (u - 45.).hypot(v - 41.3);
    if u > 45. && (v - 41.3).abs() < (u - 45.) * 0.81 && (5.6..13.).contains(&d) {
        let rib = (v - 41.3).atan2(u - 45.);
        if d < 8.5 {
            w.set(x, 79, z, "stripped_dark_oak_wood");
            w.set(x, 80, z, CAP);
        }
        if (11.0..12.3).contains(&d) && (rib.abs() - 0.58).abs() < 0.07 {
            for y in 79..=82 {
                w.set(x, y, z, IVORY)
            }
        }
        if d < 7. || (11.0..12.3).contains(&d) {
            w.set(
                x,
                82,
                z,
                if rib.abs() < 0.06 {
                    "sea_lantern"
                } else {
                    BRONZE
                },
            );
        }
        if (rib * 10.).round() as i32 % 2 == 0 {
            w.set(x, 83, z, "waxed_exposed_cut_copper_slab");
        }
    }
    // Mapped drinking fountains beside the two inland cores.
    if matches!((x, z), (1038, 190) | (1111, 116)) {
        w.set(x, 79, z, "water_cauldron[level=3]");
    }
}
