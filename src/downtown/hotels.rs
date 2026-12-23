//! South Carroll and West Dayton. Local u runs along the frontage, d inland.
//! Roof terraces and plant rooms follow data/305771.grid and 305772.grid.
//! Exterior references: Best Western 50061 photos 10388087 and 25932376,
//! UW ICEP Madison Concourse Hotel (2022-06), concoursehotel.com/gallery.
use crate::{World, buildings::raster};

const AIR: &str = "air";
const BRONZE: &str = "polished_blackstone";
const CREAM: &str = "smooth_sandstone";
const STONE: &str = "smooth_quartz";
const LIGHT: &str = "ochre_froglight";
const GLASS: &str = "gray_stained_glass";
const BRICK: &str = "bricks";

// Closed OSM rings from ways.jsonl. Use the generic builder's scan conversion
// so even the small entrance returns share exactly the same boundary.
const CONCOURSE: &[[f64; 2]] = &[
    [541.8151933125919, -251.10756759531796],
    [615.9396728507127, -318.7644235827029],
    [608.629251513863, -326.71935499459505],
    [609.1228612455307, -327.1721225902438],
    [607.6925857063616, -328.7355295177549],
    [606.2072181046242, -330.3671923959628],
    [605.7386643246282, -329.9359412295744],
    [589.5036085131578, -347.81461108569056],
    [578.5906670637778, -337.97754686232656],
    [553.8293262502411, -315.6528235543519],
    [529.896264514653, -294.09374010469764],
    [516.4073228390189, -281.92933937814087],
    [516.8023751281435, -281.4957356294617],
    [515.1714947742876, -280.01946235913783],
    [519.9597096045036, -274.7704049041495],
    [519.3492655102164, -274.2209377363324],
    [531.2897991624777, -261.1880811257288],
    [535.8573530879803, -256.20095505565405],
    [536.5517402029946, -256.8369511431083],
    [541.8151933125919, -251.10756759531796],
];
const PARK: &[[f64; 2]] = &[
    [686.7070419333177, 27.16870785690844],
    [662.6563692328054, 0.4208076996728778],
    [659.2521934595425, -3.3660850524902344],
    [682.0515683855629, -23.7241706289351],
    [703.3295508212759, -42.73626768216491],
    [710.7305285668699, -34.512140543200076],
    [730.8006947371177, -12.201188392937183],
    [686.7070419333177, 27.16870785690844],
];

pub fn detail(w: &mut World) {
    for park in [true, false] {
        let (ring, base, rows, door, yaw) = if park {
            (PARK, 82, -43..28, 21., -138.)
        } else {
            (CONCOURSE, 73, -348..-250, 48., 138.)
        };
        let rings = [ring.to_vec()];
        let mut cuts = Vec::new();
        let [ox, oz] = ring[if park { 4 } else { 7 }];
        let (ux, uz, dx, dz) = if park {
            (0.669, 0.743, -0.743, 0.669)
        } else {
            (-0.742, 0.671, 0.671, 0.742)
        };
        let mut decks = vec![];
        for z in rows {
            raster(&rings, z, &mut cuts);
            for pair in cuts.chunks_exact(2) {
                for x in pair[0]..pair[1] {
                    let (i, j) = (x as f64 - ox, z as f64 - oz);
                    let (u, d) = (i * ux + j * uz, i * dx + j * dz);
                    let g = w.ground(x, z);
                    let top = w.roof(x, z).max(base + 50).min(184);
                    for y in g.min(base)..=top {
                        let h = y - base;
                        let block = if h < 0 {
                            "polished_andesite"
                        } else if h <= 4 {
                            lobby(park, u - door, d, h)
                        } else if park {
                            carroll(u, d, h)
                        } else {
                            dayton(u, d, h)
                        };
                        if block == "light_gray_concrete"
                            && matches!((park, h), (true, 8 | 11 | 30) | (false, 41))
                        {
                            decks.push(((x, z), y));
                        }
                        w.set(x, y, z, block);
                    }
                }
            }
        }
        crate::buildings::roofscape::service(w, &decks, if park { (0, 1) } else { (1, 0) }, 2);
        // The fascia is set back within the parcel. Allow for half the
        // diagonal of a block between the lettering and the sawtooth face.
        let (name, size, color) = if park {
            ("P A R K   H O T E L", 3.1, "#FFE8B9")
        } else {
            ("THE MADISON CONCOURSE HOTEL", 2.25, "#FFF5DC")
        };
        w.inscription(
            [
                ox + 0.5 + ux * door + dx * 0.22,
                base as f64 + 4.16,
                oz + 0.5 + uz * door + dz * 0.22,
            ],
            [yaw, 0.],
            [size, 2.65],
            name,
            color,
            false,
        );
    }
}

// Recessed vestibule, brass door surrounds, stone floor with a dark border,
// illuminated coffers and a reception counter visible through the sidelights.
fn lobby(park: bool, t: f64, d: f64, h: i32) -> &'static str {
    let a = t.abs();
    let half = if park { 8.5 } else { 6. };
    let trim = if park { BRONZE } else { "polished_diorite" };
    let width = if park { 41.2 } else { 100. };
    let depth = if park { 59. } else { 41.5 };
    let u = t + if park { 21. } else { 48. };
    let side = u.min(width - u);
    let edge = d.min(side).min(depth - d);
    let coffer = (t + 1.5).rem_euclid(3.) < 1. && (d + 1.).rem_euclid(3.) < 1.;
    if h == 0 {
        return if a < half && (a > half - 1. || (7.5..8.5).contains(&d)) {
            BRONZE
        } else {
            STONE
        };
    }
    if h == 4 {
        return if d < 1. && a < half {
            AIR
        } else if d < 3.5 && a < half {
            trim
        } else if edge < 1.5 {
            if park { BRONZE } else { BRICK }
        } else if coffer && d < 12. {
            LIGHT
        } else {
            CREAM
        };
    }
    // Park's porte cochere lies to the right of the marquee from the Square.
    if park && (5.0..12.0).contains(&u) && d < 21. {
        return if d > 19.5 { "gray_concrete" } else { AIR };
    }
    if a < half && d < 12. {
        if d < 3.5 {
            return if a > half - 1. && d > 1.5 {
                trim
            } else if d > 2.4 && a > half - 2. && h == 1 {
                "polished_blackstone_bricks"
            } else if d > 2.4 && a > half - 2. && h == 2 {
                "azalea_leaves[persistent=true]"
            } else {
                AIR
            };
        }
        if d < 4.5 {
            return if a < 1.65 && h < 3 {
                AIR
            } else if (1.65..2.55).contains(&a) || a > half - 1. {
                "gold_block"
            } else {
                "glass"
            };
        }
        if d > 11. {
            return if h == 2 && a < 4. {
                LIGHT
            } else {
                "dark_oak_planks"
            };
        }
        if d > 9. && a < 4. && h == 1 {
            return "polished_granite";
        }
        if h == 3 && d < 6. && a < half - 1. {
            return LIGHT;
        }
        return AIR;
    }
    if edge < 1.6 {
        let bay = if edge == side { d } else { u };
        return if bay.rem_euclid(5.) < 1.2 || side < 1.2 {
            trim
        } else if edge < 0.65 {
            AIR
        } else {
            GLASS
        };
    }
    if edge < 2.6 && h == 3 {
        return LIGHT;
    }
    AIR
}

fn carroll(u: f64, d: f64, h: i32) -> &'static str {
    let side = 41.1 - u;
    // Lower ballroom and stepped service roof within the L.
    let podium = if d > 45. && u < 26. { 8 } else { 11 };
    let court = (d - 22.).min(26. - u);
    if court > 0. && h >= podium {
        return if h == podium {
            "light_gray_concrete"
        } else {
            AIR
        };
    }
    let outer = u.min(side).min(d).min(59. - d);
    if h > 30 {
        let plant = ((8.0..18.).contains(&u) && (8.0..15.).contains(&d) && h <= 33)
            || ((26.0..34.).contains(&u) && (25.0..46.).contains(&d) && h <= 34);
        return if plant {
            if h == 32 {
                "polished_basalt"
            } else {
                "smooth_stone"
            }
        } else {
            AIR
        };
    }
    let along = if side.min(u) < d.min(59. - d) { d } else { u };
    if h <= 10 {
        if outer > 1.9 {
            return if h == 7 || h == 10 {
                "smooth_stone"
            } else {
                AIR
            };
        }
        let bay = (along + 0.4).rem_euclid(5.);
        return if bay < 1.1 {
            if h == 8 && outer < 0.85 { LIGHT } else { CREAM }
        } else if h == 7 || h == 10 {
            BRONZE
        } else if outer < 0.95 {
            if h == 5 || h == 8 { "iron_bars" } else { AIR }
        } else {
            GLASS
        };
    }
    // Rounded Main Street corner, set back beneath the overhanging top
    // floor. The eighth-floor terrace wraps the curve on both elevations.
    let radius = if h >= 27 { 5. } else { 6. };
    let curve = radius - (radius - side).max(0.).hypot((radius - d).max(0.));
    let inset = if h >= 27 { 0. } else { 1. };
    let edge = outer.min(curve).min(-court) - inset;
    if edge < 0. {
        return AIR;
    }
    if h == 30 {
        return if edge < 1.6 {
            BRONZE
        } else {
            "light_gray_concrete"
        };
    }
    let terrace = side < 14. && d < 14. && (25..=26).contains(&h);
    if terrace && edge < 2.4 {
        return if h == 25 && edge < 1. {
            "black_stained_glass"
        } else {
            AIR
        };
    }
    let e = if terrace { edge - 2.4 } else { edge };
    let floor = h == 11 || h % 3 == 0;
    if e > 1.9 {
        return if floor {
            "smooth_stone"
        } else if e < 3. && (h == 26 || h % 3 == 2 && ((along / 4.5) as i32 + h) % 5 == 0) {
            LIGHT
        } else {
            AIR
        };
    }
    let bay = if -court < outer {
        if d > 22. { d } else { u }
    } else {
        along
    };
    let pier = (bay + 0.4).rem_euclid(4.5) < 1.25 && (side > 6. || d > 6.);
    if h >= 24 && pier && !terrace {
        return BRONZE;
    }
    if floor || pier {
        return CREAM;
    }
    if e < 0.85 {
        return AIR;
    }
    "light_blue_stained_glass"
}

fn dayton(u: f64, d: f64, h: i32) -> &'static str {
    let outer = u.min(100. - u).min(d).min(41.5 - d);
    let deck = if u < 4. {
        6
    } else if u > 92. {
        9
    } else {
        12
    };
    let core = (49.0..61.).contains(&u) && (3.0..24.).contains(&d);
    if core && h <= if d < 14. { 45 } else { 46 } {
        return if h == 44 {
            "polished_basalt"
        } else {
            "light_gray_concrete"
        };
    }
    let end = (u - 8.).min(92. - u);
    let face = d.min(22. - d);
    let e = end.min(face);
    if e < 0. {
        return if h > deck {
            AIR
        } else if h == deck {
            "smooth_stone"
        } else if outer < 1.6 {
            if h == 8 { BRONZE } else { BRICK }
        } else if h == 6 {
            "smooth_stone"
        } else {
            AIR
        };
    }
    if h > 41 {
        return AIR;
    }
    if h == 41 {
        return if e < 1.8 {
            CREAM
        } else {
            "light_gray_concrete"
        };
    }
    if end < face {
        return if end < 1.3 {
            if (9.0..12.).contains(&d) {
                if h % 3 == 2 { BRONZE } else { GLASS }
            } else {
                BRICK
            }
        } else if h % 3 == 2 {
            "smooth_stone"
        } else {
            AIR
        };
    }
    // Broad brick panels framed by paired, recessed vertical window strips.
    // The pale ribs join in shallow arches over the club level.
    let rib = ((u - 8. + 3.5).rem_euclid(7.) - 3.5).abs();
    if face < 1.05 {
        return if rib < 0.65 || h == 40 && rib < 1.4 {
            CREAM
        } else if rib > 2. && h < 38 {
            BRICK
        } else {
            AIR
        };
    }
    if face < 2.1 {
        return if h % 3 == 2 { "gray_terracotta" } else { GLASS };
    }
    if h % 3 == 2 {
        return "smooth_stone";
    }
    if face < 3.2 && h % 3 == 1 && ((u / 7.).floor() as i32 * 7 + h / 3 * 3) % 11 < 3 {
        return LIGHT;
    }
    AIR
}
