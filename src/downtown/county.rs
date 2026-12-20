//! City-County Building, 210 MLK Jr Blvd. Street elevations from the
//! Daily Cardinal (Sept 2024 deficit story), Isthmus (Nov 2023 elections
//! story) and Wikimedia Commons photo 52745551438. Roof steps from Dane
//! 2024 ortho 2-1 and LiDAR grids 305771 / 306771.
use crate::{World, buildings::raster};

// OSM government building, including both projecting bays and rear returns.
const RING: &[[f64; 2]] = &[
    [882.9397048176033, 119.59679708164185],
    [887.4643308775267, 115.50180969201028],
    [888.6269649426686, 114.44561300147325],
    [886.920084281126, 112.5743220159784],
    [889.1617245371453, 110.53735475800931],
    [890.0565625852905, 109.72918477002531],
    [889.0055729221785, 108.57674926519394],
    [900.0712394641596, 98.53234361018986],
    [920.5637837152462, 79.9085135506466],
    [922.5961806474952, 78.06565488595515],
    [932.231653425144, 69.31432441156358],
    [933.9711961676367, 67.74100847542286],
    [933.4179939089809, 67.13622054923326],
    [943.3202824774198, 58.17016357369721],
    [930.6057455579867, 44.22696067113429],
    [928.1922430359991, 41.70207438804209],
    [929.5471660332987, 40.473500716499984],
    [920.5676122516161, 30.726546108722687],
    [912.6982634896412, 22.05589094106108],
    [911.485535587708, 23.155125929042697],
    [906.1035350933671, 17.27820350881666],
    [904.8866314399056, 15.943222226575017],
    [899.820843730995, 10.408715987578034],
    [895.5455662388122, 5.730260763317347],
    [881.7780018267222, 18.24312228243798],
    [880.8496602754458, 19.083682456053793],
    [879.9632892167429, 19.880976708605886],
    [868.3455231190892, 30.432042843662202],
    [840.7349774462637, 55.52218669746071],
    [839.7472448982298, 54.438227890990674],
    [836.6276822857908, 57.261593650095165],
    [835.157507610973, 55.66376565024257],
    [830.6826818598201, 59.72678999789059],
    [830.0471804755507, 60.29780188202858],
    [829.2356520930189, 61.04164433386177],
    [834.4986581378616, 66.80410070158541],
    [848.5495635198313, 82.17479418497533],
    [851.6793380244635, 85.5870033884421],
    [852.0744336965727, 86.02058613765985],
    [853.5837501283968, 87.67509510740638],
    [851.283534989343, 89.76595937926322],
    [851.741871500446, 90.26802693121135],
    [856.0331466994248, 94.95807662513107],
    [858.4169888402685, 92.79178502224386],
    [859.0966685197782, 93.53354858141392],
    [859.8001425154507, 94.29821742605418],
    [861.8310411378043, 96.52327607572079],
    [870.516306844831, 106.01742296945304],
    [876.5855493643321, 112.65857568010688],
    [877.2336125324946, 113.36609501577914],
    [877.7871297656093, 113.95978186000139],
    [881.1614412487252, 117.65678884554654],
    [881.785711058008, 118.34140243567526],
    [882.9397048176033, 119.59679708164185],
];

const STONE: &str = "smooth_sandstone";
const CAP: &str = "smooth_quartz";
const BASE: &str = "polished_blackstone";
const GLASS: &str = "light_blue_stained_glass";
const AIR: &str = "air";

// u follows MLK toward Wilson, d runs back toward Carroll.
fn local(x: i32, z: i32) -> (f64, f64) {
    let (i, j) = (x as f64 - 895.546, z as f64 - 5.730);
    (0.673 * i + 0.740 * j, 0.673 * j - 0.740 * i)
}

fn roof(u: f64, d: f64) -> i32 {
    let a = (u - 36.).abs();
    if d < 6. {
        if (24.0..49.0).contains(&u) { 88 } else { 83 }
    } else if d >= 69. {
        if a < 22. && (73.0..84.0).contains(&d) {
            111
        } else {
            106
        }
    } else if (19.0..44.0).contains(&d) && (a < 8.5 || (a < 16. && d < 27.)) {
        111
    } else if d < 27. {
        106
    } else if a < 16. {
        if d < 41. { 102 } else { 106 }
    } else if a < 31. {
        87
    } else {
        83
    }
}

fn facade(u: f64, d: f64, y: i32) -> &'static str {
    // The ends of the MLK slab are nearly blind except for the narrow
    // stair light. Ten broad groups of sash run across its long face.
    if (6.0..27.0).contains(&d) && !(1.2..70.8).contains(&u) {
        return if (14.0..15.6).contains(&d) && (82..104).contains(&y) {
            GLASS
        } else {
            STONE
        };
    }
    let along = if (27.0..69.0).contains(&d) || (d >= 69. && !(1.0..71.0).contains(&u)) {
        d
    } else {
        u
    };
    let bay = (along - 1.).rem_euclid(7.);
    if y < 80 {
        return BASE;
    }
    if y > 105 {
        return if y == 109 { "polished_andesite" } else { STONE };
    }
    if (y - 83).rem_euclid(4) >= 2 || bay < 1.1 {
        STONE
    } else if (3.6..4.4).contains(&bay) {
        "gray_stained_glass"
    } else {
        GLASS
    }
}

// The projecting chamber has a continuous soffit. Count diagonal block
// rows for the blades so rounding never merges two adjacent fins.
fn frontage(u: f64, d: f64, row: i32, y: i32) -> &'static str {
    let center = (24.0..49.0).contains(&u);
    if y <= 79 {
        return "smooth_stone";
    }
    if y == 83 {
        return if center && d.abs() < 0.6 && row.rem_euclid(6) == 0 {
            "sea_lantern"
        } else {
            CAP
        };
    }
    if y < 83 {
        if center && d < 0. {
            return AIR;
        }
        if (28.0..45.0).contains(&u) {
            if d < 1.7 {
                return AIR;
            }
            if d < 2.8 {
                return if (u - 33.).abs() < 0.65 || (u - 40.).abs() < 0.65 {
                    CAP
                } else {
                    "gray_stained_glass"
                };
            }
        } else if d < 1.1 {
            let bay = (u - 1.).rem_euclid(5.);
            return if (2.0..21.0).contains(&u) || (52.0..70.0).contains(&u) {
                if bay < 2.4 && y >= 81 { GLASS } else { BASE }
            } else {
                BASE
            };
        }
        return AIR;
    }
    if y == 88 {
        return "light_gray_concrete";
    }
    if !(25.0..=48.0).contains(&u) || row % 2 == 0 && d < 0.7 {
        return STONE;
    }
    if d < -0.45 {
        return AIR;
    }
    if d < 0.7 {
        return if y == 84 {
            "cut_sandstone"
        } else {
            "gray_stained_glass"
        };
    }
    AIR
}

pub fn detail(w: &mut World) {
    let rings = [RING.to_vec()];
    let mut cuts = Vec::new();
    // Derive exposed walls from the stepped roof, including the two
    // side courts and both penthouses. Keep the original ground intact.
    let mut tops = [[0; 124]; 120];
    for z in 5..=120 {
        raster(&rings, z, &mut cuts);
        for span in cuts.chunks_exact(2) {
            for x in span[0]..span[1] {
                let (u, d) = local(x, z);
                tops[(z - 3) as usize][(x - 826) as usize] = roof(u, d);
            }
        }
    }
    for z in 5..=120 {
        for x in 829..=944 {
            let (i, j) = ((x - 826) as usize, (z - 3) as usize);
            let top = tops[j][i];
            if top == 0 {
                continue;
            }
            let sill = tops[j][i - 1]
                .min(tops[j][i + 1])
                .min(tops[j - 1][i])
                .min(tops[j + 1][i]);
            let (u, d) = local(x, z);
            let ground = w.ground(x, z);
            for y in ground + 1..=114 {
                let block = if y > top {
                    AIR
                } else if d < 6. && (1.0..70.5).contains(&u) {
                    frontage(u, d, x + z, y)
                } else if y == top {
                    if sill < top { CAP } else { "gray_concrete" }
                } else if y > sill {
                    facade(u, d, y)
                } else if y == 79 || y >= 83 && (y - 83) % 4 == 0 {
                    "smooth_stone"
                } else {
                    AIR
                };
                w.set(x, y, z, block);
            }
            // Paired rooftop plant visible behind the street parapet.
            if (12.0..18.0).contains(&d) && ((u - 33.).abs() < 2. || (u - 39.).abs() < 2.) {
                for y in 107..=109 {
                    w.set(
                        x,
                        y,
                        z,
                        if y == 109 {
                            "smooth_stone"
                        } else {
                            "polished_andesite"
                        },
                    );
                }
                if (d - 15.).abs() < 1.3 && (u - 33.).abs().min((u - 39.).abs()) < 1.3 {
                    w.set(x, 110, z, "chiseled_stone_bricks");
                }
            }
        }
    }
    // Ortho shows the mast on the T-shaped penthouse. The tight cluster
    // of high returns peaks at 142.41, well above the 111 roof deck.
    for y in 112..=142 {
        w.set(
            893,
            y,
            58,
            if y <= 132 { "iron_block" } else { "iron_bars" },
        );
        if y <= 132 {
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                w.set(
                    893 + dx,
                    y,
                    58 + dz,
                    if y % 5 == 2 {
                        "smooth_stone_slab"
                    } else {
                        "iron_bars"
                    },
                );
            }
        }
    }
    for (x, z) in [(915, 30), (918, 33), (922, 37)] {
        for (dz, hinge) in [(0, "left"), (1, "right")] {
            if w.ground(x, z + dz) < 79 {
                w.set(x, 79, z + dz, "smooth_stone");
            }
            for (y, half) in [(80, "lower"), (81, "upper")] {
                for dx in [-1, 1] {
                    w.set(x + dx, y, z + dz, AIR);
                }
                w.set(
                    x,
                    y,
                    z + dz,
                    &format!("iron_door[facing=east,half={half},hinge={hinge}]"),
                );
            }
            w.set(x, 82, z + dz, GLASS);
        }
    }
    w.inscription(
        [910.89, 81.94, 21.47],
        [-132.3, 0.],
        [2.25, 2.15],
        "MADISON CITY HALL",
        "#E6DCC2",
        false,
    );
}
