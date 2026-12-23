//! Local grades, parking courts and walks. Run before the canopy survey so
//! trees and ground cover respect the new margins and sign clearances.
use crate::{World, buildings::frontage::face, ix};

pub(crate) fn detail(w: &mut World) {
    spring(w);
    parking::courts(w);
    southwest(w);
    stations::walk(w);
}

fn spring(w: &mut World) {
    // Carry Spring's crown across the shallow L-shaped DEM depression.
    // End the concrete apron at a straight grade break inside the drive.
    for x in -744..=-701 {
        for z in 352..=369 {
            let y = w.ground(x, z);
            let drive = (-717..=-711).contains(&x) && (363..=369).contains(&z);
            if y == 59
                && (z <= 365 || drive)
                && matches!(
                    w.get(x, y, z),
                    "grass_block"
                        | "sand"
                        | "gray_concrete"
                        | "andesite"
                        | "smooth_stone"
                        | "gray_terracotta"
                )
                && w.get(x, 60, z) == "air"
            {
                let block = w.get(x, y, z).to_owned();
                w.set(x, y, z, "dirt");
                w.set(x, 60, z, &block);
                w.ground[ix(x, z)] = 60;
            }
            if drive
                && w.ground(x, z) == 60
                && matches!(
                    w.get(x, 60, z),
                    "andesite" | "gray_concrete" | "gray_terracotta" | "smooth_stone"
                )
            {
                w.set(
                    x,
                    60,
                    z,
                    if z == 366 || z == 367 {
                        "smooth_stone"
                    } else if z >= 364 {
                        "polished_andesite"
                    } else {
                        "gray_concrete"
                    },
                );
            }
        }
    }
}

mod parking {
    use super::*;
    type Pt = (f64, f64);

    // Survey row ends are the first and last paint lines. Project both
    // stripe and vehicle centres in the same frame, even at odd bearings.
    fn row(w: &mut World, start: Pt, end: Pt, count: i32, occupied: &[i32], surface: &str) {
        let (dx, dz) = (end.0 - start.0, end.1 - start.1);
        let len = dx.hypot(dz);
        let (a, b) = (dx / len, dz / len);
        let at = |s: f64, d: f64| {
            let x = start.0 + a * s - b * d;
            let z = start.1 + b * s + a * d;
            (x.round() as i32, z.round() as i32)
        };
        let pitch = len / count as f64;
        let paint = if surface == "light_gray_concrete" {
            "white_concrete"
        } else {
            "light_gray_concrete"
        };
        for i in 0..=count {
            for d in -2..=2 {
                let (x, z) = at(i as f64 * pitch, d as f64);
                let y = w.ground(x, z);
                if w.get(x, y, z) == surface && w.get(x, y + 1, z) == "air" {
                    w.set(x, y, z, paint);
                }
            }
        }
        for &i in occupied {
            let s = (i as f64 + 0.5) * pitch;
            let (cx, cz) = (start.0 + a * s, start.1 + b * s);
            let (x, z) = at(s, 0.);
            let y = w.ground(x, z);
            let mut cells = Vec::new();
            for u in x - 3..=x + 3 {
                for v in z - 3..=z + 3 {
                    let (p, q) = (u as f64 - cx, v as f64 - cz);
                    if (p * a + q * b).abs() < 1.0 && (q * a - p * b).abs() < 2.0 {
                        cells.push((u, v));
                    }
                }
            }
            if cells.len() >= 6
                && cells.iter().all(|&(u, v)| {
                    w.ground(u, v) == y
                        && w.get(u, y, v) == surface
                        && (1..=3).all(|h| w.get(u, y + h, v) == "air")
                })
            {
                let seed = (x * 4517 + z * 1093).unsigned_abs();
                let yaw = b.atan2(a) as f32
                    + if seed % 3 == 0 {
                        std::f32::consts::PI
                    } else {
                        0.
                    };
                w.park_car(cells, y + 1, yaw, seed);
            }
        }
    }

    fn mills(w: &mut World) {
        // 2024 Dane County orthophoto. Restore the rows that disappear
        // where the municipal pavement layer meets mapped surface lots.
        let asphalt = "cyan_terracotta";
        for (west, north, east, south) in [
            (-1740, 305, -1712, 360), // North Breese rear court
            (-1075, 344, -1028, 362), // south side of Southwest Path
            (-933, 213, -894, 268),   // utility plant
            (-956, 347, -894, 417),   // Mills and Spring
        ] {
            for x in west..=east {
                for z in north..=south {
                    let y = w.ground(x, z);
                    let floor = w.get(x, y, z);
                    if floor == "gray_terracotta"
                        || (west == -956 && floor == "light_gray_concrete")
                    {
                        w.set(x, y, z, asphalt);
                    }
                }
            }
        }
        // Half-cell offsets put the centre of the four-block vehicle
        // between its axles. The extra half metre is the bumper setback.
        let mut bank = |x: f64, z: f64, n: i32, vertical: bool, used: &[i32]| {
            let span = f64::from(3 * n);
            let end = if vertical {
                (x, z + span)
            } else {
                (x + span, z)
            };
            row(w, (x, z), end, n, used, asphalt);
        };
        bank(-1737., 311.5, 4, false, &[1, 2]);
        bank(-1735., 319.5, 3, false, &[0, 1]);
        bank(-1739., 334.5, 4, false, &[1, 3]);
        bank(-1718.5, 330., 4, true, &[0, 1, 3]);

        bank(-1054., 354.5, 4, false, &[0, 2, 3]);
        bank(-1030.5, 346., 5, true, &[1, 2, 4]);

        // Two banks between the islands, with short perimeter rows on
        // either side of the entrance off North Mills.
        bank(-927., 215.5, 9, false, &[0, 2, 3, 4, 6, 8]);
        bank(-918.5, 234., 6, true, &[0, 1, 3, 5]);
        bank(-912.5, 234., 6, true, &[0, 1, 2, 3, 5]);
        bank(-898.5, 220., 5, true, &[1, 3, 4]);
        bank(-899.5, 244., 5, true, &[4]);
        bank(-929.5, 220., 6, true, &[2, 5]);
        bank(-920., 265.5, 5, false, &[0, 1, 4]);

        // Leave the two short runs of existing survey paint at x=-909
        // and x=-914 intact, as well as the east-west service lane.
        bank(-922.5, 353., 10, true, &[0, 2, 4, 5, 6, 9]);
        bank(-897.5, 353., 10, true, &[4, 5, 6, 7, 8, 9]);
        bank(-952.5, 364., 6, true, &[1, 2, 4]);
        bank(-932.5, 358., 5, true, &[0, 2]);
        bank(-953.5, 389., 7, true, &[0, 2, 3, 6]);
        bank(-940.5, 388., 7, true, &[0, 1, 2, 4, 5, 6]);
        bank(-935.5, 388., 7, true, &[2, 3, 5, 6]);
        bank(-920.5, 389., 7, true, &[0, 1, 2, 4, 6]);
        bank(-896.5, 389., 7, true, &[1, 2, 3, 5, 6]);

        // Shrub beds at the shoulders of the south court. Keep a break
        // across the middle for pedestrian circulation.
        for (x, z) in [(-939, 386), (-934, 386), (-919, 387), (-951, 386)] {
            for u in x - 2..=x + 2 {
                let y = w.ground(u, z);
                if w.get(u, y, z) == asphalt && w.get(u, y + 1, z) == "air" {
                    let end = (u - x).abs() == 2;
                    w.set(u, y, z, if end { "stone_bricks" } else { "rooted_dirt" });
                    w.set(
                        u,
                        y + 1,
                        z,
                        if end {
                            "polished_andesite_slab"
                        } else if u == x {
                            "flowering_azalea"
                        } else {
                            "azalea"
                        },
                    );
                }
            }
        }
    }

    pub(super) fn courts(w: &mut World) {
        mills(w);
        // Back courts off W Mifflin. Leave the gravel seam and both
        // driveway throats clear through the middle of the block.
        let pale = "light_gray_concrete";
        row(w, (-9., 232.), (0., 224.), 4, &[0, 1, 3], pale);
        row(w, (-5., 252.), (17., 232.), 9, &[0, 2, 3, 6, 8], pale);
        row(
            w,
            (2., 260.),
            (34., 231.),
            13,
            &[0, 1, 4, 6, 7, 10, 11],
            pale,
        );
        row(w, (25., 226.), (34., 218.), 4, &[0, 2, 3], pale);
        // A pair of planted islands between the backs of houses.
        for (x, z) in [(-2, 240), (17, 247)] {
            for i in x - 2..=x + 2 {
                let j = z + x - i;
                let y = w.ground(i, j);
                if w.get(i, y, j) == pale && w.get(i, y + 1, j) == "air" {
                    w.set(i, y, j, "rooted_dirt");
                    w.set(
                        i,
                        y + 1,
                        j,
                        if i == x {
                            "flowering_azalea"
                        } else if (x - i).abs() == 2 {
                            "polished_andesite_slab"
                        } else {
                            "azalea"
                        },
                    );
                }
            }
        }
        // Precast wheel stops on the house side of the Mifflin court.
        for i in 0..13 {
            let f = (i as f64 + 0.5) / 13.;
            let x = (4. + 32. * f).round() as i32;
            let z = (262. - 29. * f).round() as i32;
            let y = w.ground(x, z);
            if w.get(x, y, z) == pale && w.get(x, y + 1, z) == "air" {
                w.set(x, y + 1, z, "smooth_stone_slab");
            }
        }
        // Southwest Path lot. The two diagonal banks share a spine
        // between the service roads. The tapering ends stay open.
        let dark = "cyan_terracotta";
        for x in -870..=-790 {
            for z in 214..=274 {
                if w.ground(x, z) == 63 && w.get(x, 63, z) == "gray_terracotta" {
                    w.set(x, 63, z, dark);
                }
            }
        }
        row(
            w,
            (-865.5, 223.),
            (-865.5, 255.),
            10,
            &[0, 1, 3, 4, 5, 7, 9],
            dark,
        );
        row(
            w,
            (-840., 221.),
            (-802., 240.),
            13,
            &[1, 2, 3, 4, 7, 8, 10, 12],
            dark,
        );
        row(
            w,
            (-845., 225.),
            (-807., 244.),
            13,
            &[0, 2, 5, 6, 9, 11],
            dark,
        );
        row(w, (-849., 236.), (-825., 248.), 8, &[0, 1, 3, 4, 7], dark);
        row(
            w,
            (-855., 268.),
            (-807., 258.),
            15,
            &[0, 1, 3, 6, 8, 9, 13],
            dark,
        );
    }
}

fn southwest(w: &mut World) {
    // Follow the surveyed curve. Keep the gravel shoulders and preserve
    // the gaps in the existing centre marking at the crossing.
    let points = [
        (-871, 286),
        (-865, 283),
        (-858, 279),
        (-850, 276),
        (-839, 273),
        (-809, 266),
        (-797, 264),
        (-783, 263),
        (-769, 262),
        (-758, 262),
        (-738, 264),
        (-724, 267),
        (-711, 270),
        (-698, 274),
        (-688, 278),
        (-675, 285),
        (-668, 288),
        (-654, 293),
        (-642, 298),
    ];
    for pair in points.windows(2) {
        let [(x0, z0), (x1, z1)] = [pair[0], pair[1]];
        for x in x0..x1 {
            let mid = z0 + (((x - x0) * (z1 - z0)) as f64 / (x1 - x0) as f64).round() as i32;
            for z in mid - 3..=mid + 3 {
                let y = w.ground(x, z);
                let mat = match w.get(x, y, z) {
                    "andesite" => "gray_concrete",
                    "yellow_concrete" => "yellow_terracotta",
                    "smooth_stone" if (z - mid).abs() <= 2 => "stone",
                    _ => continue,
                };
                w.set(x, y, z, mat);
            }
        }
    }
    // A low timber guard along the drop from the parking terrace.
    // Break the rail wherever the verge meets an access walk.
    for x in -859..=-802 {
        for z in 257..=274 {
            if w.get(x, 63, z) == "cyan_terracotta"
                && w.get(x, 64, z) == "air"
                && w.ground(x, z + 1) == 62
                && matches!(w.get(x, 62, z + 1), "grass_block" | "gray_terracotta")
            {
                w.set(x, 63, z, "stone_bricks");
                w.set(
                    x,
                    64,
                    z,
                    if x % 5 == 0 {
                        "stripped_spruce_log"
                    } else {
                        "spruce_slab"
                    },
                );
            }
        }
    }
    // Timber wayfinding post on the uphill verge, clear of the bike lane.
    let (x, z) = (-845, 270);
    let y = w.ground(x, z);
    if (1..=3).all(|h| w.get(x, y + h, z) == "air") && w.get(x, y + 2, z + 1) == "air" {
        w.set(x, y + 1, z, "spruce_fence");
        w.set(x, y + 2, z, "green_concrete");
        w.set(x, y + 3, z, "dark_oak_slab");
        w.sign(
            x,
            y + 2,
            z + 1,
            "south",
            ["Southwest", "Path", "", "Park St >"],
            "birch",
            "black",
        );
    }
}

mod stations {
    use super::*;

    // Surveyed man_made=cross points in walking order from the NW
    // entrance, with the side of the walk facing the little lawn.
    const STOPS: [(i32, i32, i32, i32, &str); 14] = [
        (540, 41, 1, 0, "I"),
        (551, 52, -1, 0, "II"),
        (554, 40, 1, 0, "III"),
        (572, 64, -1, 0, "IV"),
        (590, 90, -1, 0, "V"),
        (584, 67, 1, 0, "VI"),
        (601, 72, -1, 0, "VII"),
        (613, 71, 1, 0, "VIII"),
        (596, 56, -1, 0, "IX"),
        (626, 64, 1, 0, "X"),
        (609, 46, -1, 0, "XI"),
        (624, 51, -1, 0, "XII"),
        (620, 35, -1, 0, "XIII"),
        (642, 52, -1, 0, "XIV"),
    ];

    pub(super) fn walk(w: &mut World) {
        // Restrict the warm paving to the existing switchbacks. Never
        // extend it to the public sidewalks or the adjacent building.
        for line in std::fs::read_to_string("data/ways.jsonl").unwrap().lines() {
            if !line.contains("stations_of_the_cross") || !line.contains("footway") {
                continue;
            }
            let mut way: serde_json::Value = serde_json::from_str(line).unwrap();
            let points: Vec<[f64; 2]> = serde_json::from_value(way["points"].take()).unwrap();
            for pair in points.windows(2) {
                let [x, z] = pair[0];
                let (a, b) = (pair[1][0] - x, pair[1][1] - z);
                let n = (2. * a.hypot(b)).ceil() as i32;
                for i in 0..n {
                    let t = i as f64 / n as f64;
                    let (u, v) = ((x + t * a).round() as i32, (z + t * b).round() as i32);
                    if !(534..=646).contains(&u) || !(25..=96).contains(&v) {
                        continue;
                    }
                    for (p, q) in [(u, v), (u - 1, v), (u + 1, v), (u, v - 1), (u, v + 1)] {
                        let y = w.ground(p, q);
                        if w.get(p, y, q) == "smooth_stone" && w.get(p, y + 1, q) == "air" {
                            w.set(p, y, q, "packed_mud");
                        }
                    }
                }
            }
        }
        // Recessed seats on the long west and east returns.
        for (x, z, side) in [(572, 70, -1), (593, 74, 1)] {
            for v in z - 1..=z + 1 {
                let y = w.ground(x, v);
                if w.get(x, y, v) == "grass_block" && w.get(x, y + 1, v) == "air" {
                    w.set(x, y, v, "stone_bricks");
                    let back = face(side, 0);
                    w.set(x, y + 1, v, &format!("spruce_stairs[facing={back}]"));
                }
                for u in [x - side, x - 2 * side] {
                    if w.get(u, y, v) == "grass_block" && w.get(u, y + 1, v) == "air" {
                        w.set(u, y, v, "packed_mud");
                    }
                }
            }
        }
        for (x, z, dx, dz, number) in STOPS {
            // Pale cross inlays set flush in brick-bordered landings, as
            // seen from the air. Keep the marker and planting off the tread.
            for a in -2i32..=2 {
                for b in -2i32..=2 {
                    if a.abs() + b.abs() > 3 {
                        continue;
                    }
                    let (u, v) = (x + a, z + b);
                    let h = w.ground(u, v);
                    if matches!(
                        w.get(u, h, v),
                        "grass_block" | "packed_mud" | "smooth_stone"
                    ) && w.get(u, h + 1, v) == "air"
                    {
                        let mat = if a == 0 || b == 0 {
                            "smooth_sandstone"
                        } else if a.abs() + b.abs() == 3 {
                            "bricks"
                        } else {
                            "cut_sandstone"
                        };
                        w.set(u, h, v, mat);
                    }
                }
            }
            for (a, b) in [(dx, dz), (-dx, -dz), (dz, dx), (-dz, -dx)] {
                let (u, v) = (x + 3 * a, z + 3 * b);
                let h = w.ground(u, v);
                if w.get(u, h, v) != "grass_block"
                    || !(1..=4).all(|j| w.get(u, h + j, v) == "air")
                    || w.get(u - a, h + 1, v - b) != "air"
                {
                    continue;
                }
                w.set(u, h, v, "stone_bricks");
                w.set(u, h + 1, v, "chiseled_stone_bricks");
                w.sign(
                    u - a,
                    h + 1,
                    v - b,
                    face(-a, -b),
                    ["", "Station", number, ""],
                    "birch",
                    "black",
                );
                for j in 2..=4 {
                    w.set(u, h + j, v, "stripped_dark_oak_log");
                }
                for s in [-1, 1] {
                    let (p, q) = (u + s * b, v + s * a);
                    w.set(
                        p,
                        h + 3,
                        q,
                        if a == 0 {
                            "stripped_dark_oak_log[axis=x]"
                        } else {
                            "stripped_dark_oak_log[axis=z]"
                        },
                    );
                    let y = w.ground(p, q);
                    if w.get(p, y, q) == "grass_block" && w.get(p, y + 1, q) == "air" {
                        w.set(
                            p,
                            y + 1,
                            q,
                            if s == 1 { "azalea" } else { "flowering_azalea" },
                        );
                    }
                }
                break;
            }
        }
    }
}
