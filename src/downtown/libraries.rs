//! Library Mall and West Mifflin. Heights below are world elevations from
//! 304771/304772 and 305771. Work in metres along each building's own bays,
//! but rasterize the OSM outlines exactly like the underlying building pass.
use crate::{World, buildings::raster};
// The fine taupe texture reads as the weathered piers around Library Mall.
const STONE: &str = "stripped_poplar_wood";
const METAL: &str = "polished_deepslate";
const LIGHT: &str = "ochre_froglight";
const GLASS: &str = "light_gray_stained_glass";
const BRICK: &str = "packed_mud";

pub fn detail(w: &mut World) {
    build(w, true, MEMORIAL);
    build(w, false, CENTRAL);
}

fn plan(m: bool, x: i32, z: i32) -> (i32, i32) {
    let (a, b, c, s) = if m {
        (x + 407, z + 342, 0.999, 0.046)
    } else {
        (x - 436, z + 72, 0.743, -0.669)
    };
    let (a, b) = (a as f64, b as f64);
    (
        (a * c + b * s).round() as i32,
        (b * c - a * s).round() as i32,
    )
}

// Preserve the stepped L of the original reading rooms around the higher
// stacks. The pale T on the aerial is the plant on top of the stack wing.
fn roof(m: bool, u: i32, v: i32) -> i32 {
    if m {
        if u < 13 || v < 12 || (v >= 65 && (36..47).contains(&u)) {
            82
        } else if v >= 39 && (u >= 32 || (u >= 25 && v >= 58)) {
            if (46..56).contains(&u) && v < 51 || (36..46).contains(&u) && (45..50).contains(&v) {
                104
            } else {
                99
            }
        } else if (20..32).contains(&u) && v >= 22 {
            94
        } else if u >= 32 && v >= 21 {
            88
        } else if v >= 16 || u % 22 < 5 {
            86
        } else {
            82
        }
    } else if u < 38 && v < 33 {
        79
    } else if u < 38 {
        89
    } else if v < 9 || u >= 60 && v < 33 {
        85
    } else {
        83
    }
}

fn build(w: &mut World, m: bool, outline: &[[f64; 2]]) {
    let rings = [outline.to_vec()];
    let mut cuts = vec![];
    let (x0, z0, floor) = if m { (-417, -347, 63) } else { (430, -134, 68) };
    let mut heights = [[0; 104]; 104];
    let mut cells = Vec::new();
    for z in z0..z0 + 104 {
        raster(&rings, z, &mut cuts);
        for pair in cuts.chunks_exact(2) {
            for x in pair[0]..pair[1] {
                let (u, v) = plan(m, x, z);
                heights[(z - z0) as usize][(x - x0) as usize] = roof(m, u, v);
                cells.push((x, z, u, v));
            }
        }
    }
    let height = |x: i32, z: i32| heights[(z - z0) as usize][(x - x0) as usize];
    for (x, z, u, v) in cells {
        let top = height(x, z);
        let near = [
            height(x - 1, z),
            height(x + 1, z),
            height(x, z - 1),
            height(x, z + 1),
        ];
        let low = *near.iter().min().unwrap();
        let edge = low == 0;
        let start = w.ground(x, z).min(floor);
        // Clear generic rooftop equipment and pitched caps as well.
        for y in start..=if m { 116 } else { 102 } {
            let h = y - floor;
            let block = if y > top {
                if y == top + 1 && low < top {
                    if m {
                        "smooth_stone_slab"
                    } else {
                        "polished_deepslate_slab"
                    }
                } else if !m && top == 79 && y == 80 && (x * 37 + z * 11).rem_euclid(31) == 0 {
                    "flowering_azalea"
                } else {
                    "air"
                }
            } else if y == top {
                if !m && top == 79 && !edge {
                    if (u + v / 3) % 7 < 2 {
                        "lime_terracotta"
                    } else {
                        "moss_block"
                    }
                } else if low < top {
                    if m { "smooth_stone" } else { METAL }
                } else if m && top <= 86 {
                    "smooth_quartz"
                } else {
                    "light_gray_concrete"
                }
            } else if h < 0 {
                "stone_bricks"
            } else if h == 0 {
                if edge {
                    "polished_andesite"
                } else if m && (v - 35).abs() <= 2 {
                    "red_terracotta"
                } else if !m && (v - 10).abs() <= 1 {
                    "cyan_terracotta"
                } else if m {
                    "birch_planks"
                } else {
                    "smooth_stone"
                }
            } else if y > low {
                if m {
                    memorial_wall(u, v, y, top)
                } else {
                    central_wall(u, v, y, top)
                }
            } else if h >= 6 && (h - 6) % 5 == 0 {
                if x.rem_euclid(6) == 0 && z.rem_euclid(6) <= 1 {
                    LIGHT
                } else if m {
                    "smooth_sandstone"
                } else {
                    "birch_planks"
                }
            } else if u.rem_euclid(10) == 4
                && v.rem_euclid(10) == 6
                && (m && (v - 35).abs() > 5 || !m && v > 14)
            {
                if m { STONE } else { "stripped_oak_log" }
            } else {
                "air"
            };
            w.set(x, y, z, block);
        }
        // Keep furniture back from the curtain wall. Square furniture on
        // the diagonal lot forms short staggered runs with cross aisles.
        if edge || u < 4 || v < 4 {
            continue;
        }
        let stacks = if m {
            (25..71).contains(&u) && (6..62).contains(&v) && (v - 35).abs() > 5
        } else {
            (6..59).contains(&u) && (17..37).contains(&v)
        };
        if stacks
            && (m || !((466..=486).contains(&x) && (-102..=-86).contains(&z)))
            && x.rem_euclid(4) == 0
            && z.rem_euclid(10) < 7
        {
            for base in (floor..top - 5).step_by(5) {
                let base = base + i32::from(base != floor);
                for n in 1..=3 {
                    w.set(
                        x,
                        base + n,
                        z,
                        if z.rem_euclid(10) % 6 == 0 {
                            "stripped_spruce_log"
                        } else {
                            "bookshelf"
                        },
                    );
                }
                w.set(x, base + 4, z, "spruce_slab");
            }
        }
    }
    if m { mall(w) } else { mifflin(w, height) }
}

// Nine broad lights with narrow pairs at the ends, a raised water table,
// and darker transoms that continue through all three upper storeys.
fn memorial_wall(u: i32, v: i32, y: i32, top: i32) -> &'static str {
    let west = u < 5;
    let bay = if west || u > 72 { v } else { u };
    let slot = if west && !(11..60).contains(&v) {
        matches!(v, 4 | 7 | 63 | 66)
    } else if top >= 94 {
        bay.rem_euclid(6) == 2
    } else {
        (bay - 11).rem_euclid(5) < 3
    };
    if y == top - 1 || y == 69 || y == 64 {
        "smooth_stone"
    } else if top == 104 {
        if y == 101 {
            "polished_basalt"
        } else {
            "light_gray_concrete"
        }
    } else if slot {
        if y == 68 || y >= 70 && (y - 70) % 5 == 4 {
            "polished_tuff"
        } else if y >= 70 && (y - 70) % 5 == 0 {
            "cyan_terracotta"
        } else {
            "gray_stained_glass"
        }
    } else {
        STONE
    }
}

fn central_wall(u: i32, v: i32, y: i32, top: i32) -> &'static str {
    let front = v < 6;
    let bay = if front || v > 36 { u } else { v };
    if y >= top - 1 {
        return METAL;
    }
    if top == 89 || v >= 38 {
        return if bay % 8 < 2 && y % 5 > 1 {
            "gray_stained_glass"
        } else {
            BRICK
        };
    }
    if front && u < 40 {
        if u % 7 < 2 {
            BRICK
        } else if y == 74 {
            METAL
        } else {
            GLASS
        }
    } else if u >= 74 && v > 11 && (74..79).contains(&y) {
        BRICK
    } else if y == 74 || y == 79 || bay.rem_euclid(9) == 0 && y > 74 {
        METAL
    } else if bay.rem_euclid(3) == 0 {
        "gray_stained_glass"
    } else {
        GLASS
    }
}
const MEMORIAL: &[[f64; 2]] = &[
    [-410.7845350864809, -271.1447534430772],
    [-410.6812427000841, -273.3314008349553],
    [-410.3067935050931, -281.57893516495824],
    [-409.76977991790045, -281.5524584176019],
    [-409.2231381732854, -293.5407318137586],
    [-408.98617396398913, -298.6911889510229],
    [-410.0442334008403, -298.7325710160658],
    [-409.87458117783535, -302.3844648618251],
    [-410.2650486745988, -302.4067495306954],
    [-410.1418599621393, -305.0040729576722],
    [-409.9946451577125, -308.1564457276836],
    [-409.8865870909067, -310.5096778916195],
    [-409.48766101547517, -310.4982659770176],
    [-409.3189618953038, -314.116842946969],
    [-408.11467834503856, -314.0601631710306],
    [-407.9308492973796, -317.9228314552456],
    [-407.2999773909105, -331.4314143061638],
    [-407.7392911610659, -331.4550962522626],
    [-407.4271905873902, -338.0927784917876],
    [-407.2635750225745, -341.5336652789265],
    [-393.5202066224301, -340.8848904585466],
    [-393.47723960643634, -341.81729887705296],
    [-389.88882767624455, -341.6479667155072],
    [-386.45478292828193, -341.49416661355644],
    [-386.5166907319799, -340.1843991279602],
    [-343.0975160112139, -338.1423383085057],
    [-343.08016461407533, -338.46416918281466],
    [-331.484828149667, -337.9214064050466],
    [-331.5268339595059, -337.0223148111254],
    [-325.09837167710066, -336.7273462507874],
    [-325.19623899040744, -334.72949423920363],
    [-325.7438913359074, -322.98577527329326],
    [-328.9011396768037, -323.1316292844713],
    [-332.0417877417058, -323.2881247950718],
    [-332.1280223277863, -321.41220213193446],
    [-332.2331956140697, -319.15892037563026],
    [-332.7864888329059, -319.18585672415793],
    [-333.31140350329224, -307.95276498794556],
    [-333.5662969130208, -302.4582648649812],
    [-336.30020435905317, -302.59201613627374],
    [-336.34792694076896, -301.49302299972624],
    [-333.6299841959262, -301.3708429764956],
    [-332.5233948624227, -301.3169702840969],
    [-330.95306577021256, -301.23872240353376],
    [-328.4712222988601, -301.12329570017755],
    [-326.95756510715, -301.0577839789912],
    [-328.63851571292616, -264.782931544818],
    [-329.5171517789713, -264.8302850406617],
    [-329.57555486250203, -263.64267959445715],
    [-329.6431671757018, -262.1330104935914],
    [-362.55080323002767, -263.6409162124619],
    [-362.4844540731283, -265.106162651442],
    [-362.311334350612, -268.88021878153086],
    [-381.0110514665139, -269.7373699666932],
    [-382.1221275955904, -268.7799381883815],
    [-383.40012674825266, -268.53862363565713],
    [-384.8951675359276, -268.97040102723986],
    [-386.10375354543794, -270.01641020644456],
    [-410.7845350864809, -271.1447534430772],
];
const CENTRAL: &[[f64; 2]] = &[
    [463.6259950947715, -42.76689997687936],
    [519.9844222659012, -93.61221726518124],
    [518.7231882979395, -95.10414020717144],
    [499.47165528696496, -117.80370838847011],
    [496.96966698451433, -115.49641211517155],
    [495.8646328629693, -116.75048512686044],
    [498.769430664368, -119.46866851951927],
    [501.18715585570317, -121.67833269480616],
    [494.57355267368257, -126.92379618342966],
    [493.3948511470808, -127.87987199611962],
    [492.2756634140387, -126.63355487026274],
    [484.4381759071257, -117.79828345682472],
    [475.2030808114796, -107.66906007751822],
    [458.65047090203734, -92.94670318719],
    [435.5552040921757, -72.23097694758326],
    [438.03765408252366, -69.5594488484785],
    [438.42488984641386, -69.13717844802886],
    [438.8756770360051, -68.65752489771694],
    [439.5450338476803, -69.27199621032923],
    [440.666982436087, -68.03966161422431],
    [444.13709019019734, -64.28411656338722],
    [441.8565507811727, -62.31508556380868],
    [443.27649613143876, -60.67413751222193],
    [445.5570356071694, -62.64316898677498],
    [448.717532743176, -59.17431013099849],
    [463.6259950947715, -42.76689997687936],
];

// A full block of clear space either side of each pair, even where the
// Mifflin wall steps diagonally across the grid.
fn doors(w: &mut World, x: i32, y: i32, z: i32, face: &str) {
    for i in 0..2 {
        let hinge = if (i == 0) == (face == "north") {
            "left"
        } else {
            "right"
        };
        for (h, half) in [(1, "lower"), (2, "upper")] {
            w.set(
                x + if face == "west" { 0 } else { i },
                y + h,
                z + if face == "west" { i } else { 0 },
                &format!("birch_door[facing={face},half={half},hinge={hinge}]"),
            );
        }
    }
}

fn mall(w: &mut World) {
    // Library Mall portico and the low, inset bronze lettering.
    for z in -312..=-301 {
        let jamb = z == -312 || z == -301;
        for x in -410..=-406 {
            w.set(x, 63, z, "polished_andesite");
            for y in 64..=69 {
                let b = if jamb || y == 69 {
                    STONE
                } else if y == 68 && x <= -408 {
                    if x == -409 && z % 3 == 0 {
                        LIGHT
                    } else {
                        METAL
                    }
                } else if x == -407 {
                    if z == -310 || z == -303 { METAL } else { GLASS }
                } else {
                    "air"
                };
                w.set(x, y, z, b);
            }
        }
    }
    for z in [-309, -306] {
        doors(w, -407, 63, z, "west")
    }
    w.inscription(
        [-410.025, 69.06, -306.0],
        [90., 0.],
        [4.2, 3.4],
        "MEMORIAL LIBRARY",
        "#473931",
        false,
    );
    // State Street entrance, directly below the stepped stack wing.
    for x in -386..=-381 {
        for z in -272..=-269 {
            w.set(x, 63, z, "polished_andesite");
            for y in 64..=68 {
                w.set(
                    x,
                    y,
                    z,
                    if y == 68 {
                        METAL
                    } else if x == -386 || x == -381 {
                        STONE
                    } else if z == -271 {
                        GLASS
                    } else {
                        "air"
                    },
                );
            }
        }
    }
    doors(w, -384, 63, -271, "south");
    w.inscription(
        [-383., 68.04, -267.98],
        [0., 0.],
        [2.4, 3.],
        "728  STATE",
        "#FFF2D6",
        true,
    );
    for y in [63, 69] {
        for z in [-330, -320, -294, -284] {
            for x in [-404, -394] {
                table(w, x, y, z, true)
            }
        }
    }
    stairs(w, -399, 63, -314);
    // A card catalogue with a playable octave and a tiny rare-books room.
    for x in -389..=-382 {
        w.set(x, 64, -311, "chiseled_bookshelf[facing=south]");
        w.set(
            x,
            65,
            -311,
            &format!(
                "note_block[instrument=harp,note={}]",
                [6, 8, 10, 11, 13, 15, 17, 18][(x + 389) as usize]
            ),
        );
    }
    w.inscription(
        [-385., 66.1, -309.97],
        [0., 0.],
        [1.9, 2.],
        "THE SOUND OF THE STACKS",
        "#E8BC70",
        true,
    );
    for x in -405..=-393 {
        for y in 70..=73 {
            w.set(
                x,
                y,
                -335,
                if x % 4 == 0 {
                    "dark_oak_log"
                } else {
                    "bookshelf"
                },
            )
        }
    }
    w.set(-399, 70, -332, "enchanting_table");
    w.set(-399, 73, -332, "lantern[hanging=true]");
    w.sign(
        -399,
        72,
        -334,
        "south",
        ["Special", "Collections", "✦", "Rare Books"],
        "dark_oak",
        "yellow",
    );
}

fn mifflin(w: &mut World, height: impl Fn(i32, i32) -> i32) {
    // Recess both doors into the sawtooth glass line, keeping the public
    // pavement beyond the original facade free. Lit green entry beacon.
    for (cx, cz) in [(490, -116), (459, -89)] {
        for x in cx - 4..=cx + 3 {
            for z in cz - 10..=cz + 1 {
                if height(x, z) == 0 {
                    continue;
                }
                // West Mifflin falls toward the secondary entrance.
                if cx == 459 && (457..=460).contains(&x) && height(x, z - 1) == 0 {
                    w.set(x, 68, z, "polished_andesite_stairs[facing=south]");
                }
                for y in 69..=73 {
                    let b = if y == 73 {
                        if z == cz - 1 && x % 3 == 0 {
                            LIGHT
                        } else {
                            METAL
                        }
                    } else if z > cz {
                        "air"
                    } else if x == cx - 4 {
                        "verdant_froglight"
                    } else if x == cx + 3 {
                        BRICK
                    } else if z == cz {
                        GLASS
                    } else {
                        "air"
                    };
                    w.set(x, y, z, b);
                }
            }
        }
        doors(w, cx - 1, 68, cz, "north");
    }
    w.inscription(
        // Centre the line on the fascia west of the projecting bookmark.
        // The diagonal advances in metre steps, so clear its outer corners.
        [486.6, 73.18, -121.85],
        [138., 0.],
        [2.46, 2.52],
        "MADISON PUBLIC LIBRARY",
        "#FFFDF3",
        true,
    );
    // Graphic bookmark down the street corner return.
    for y in 70..=83 {
        for x in 492..=494 {
            let z = if x == 492 { -126 } else { -127 };
            w.set(
                x,
                y,
                z,
                match y {
                    72 => "cyan_concrete",
                    74 => "magenta_concrete",
                    76 => "lime_concrete",
                    78 => "yellow_concrete",
                    _ => "orange_terracotta",
                },
            );
        }
    }
    for y in [68, 74] {
        for (x, z) in [(453, -78), (463, -86), (473, -95), (483, -104), (493, -110)] {
            table(w, x, y, z, false)
        }
    }
    stairs(w, 468, 68, -90);
    // Bubbler makerspace. Coloured pendant mobile above a crafting bench.
    for (i, c) in ["red", "orange", "yellow", "lime", "cyan", "blue", "purple"]
        .iter()
        .enumerate()
    {
        let x = 479 + i as i32;
        let z = -100;
        let drop = 1 + (i as i32 - 3).abs() % 3;
        for n in 1..drop {
            w.set(x, 74 - n, z, "end_rod[facing=down]")
        }
        w.set(x, 74 - drop, z, &format!("{c}_stained_glass"));
        w.set(
            x,
            69,
            z,
            if i == 3 {
                "crafting_table"
            } else {
                "stripped_birch_wood"
            },
        );
    }
    w.sign(
        482,
        69,
        -101,
        "north",
        ["The Bubbler", "Make & Take", "✦", "201 W Mifflin"],
        "birch",
        "black",
    );
}

fn table(w: &mut World, x: i32, y: i32, z: i32, m: bool) {
    for dx in -2..=2 {
        w.set(
            x + dx,
            y + 1,
            z,
            if m {
                "dark_oak_slab[type=top]"
            } else {
                "oak_slab[type=top]"
            },
        );
        if dx % 2 == 0 {
            for (off, face) in [(-1, "north"), (1, "south")] {
                w.set(
                    x + dx,
                    y + 1,
                    z + off,
                    &format!(
                        "{}_stairs[facing={face}]",
                        if m { "spruce" } else { "warped" }
                    ),
                );
            }
        }
    }
    w.set(
        x,
        y + 2,
        z,
        if m {
            "verdant_froglight"
        } else {
            "sea_lantern"
        },
    );
    w.set(x, y + 3, z, if m { "green_carpet" } else { "white_carpet" });
    w.set(x - 2, y + 2, z, "potted_fern");
}

fn stairs(w: &mut World, x: i32, y: i32, z: i32) {
    for dx in -1..=6 {
        for dz in 0..=2 {
            for h in 1..=9 {
                let b = if dx == -1 || dx == 6 {
                    if h == 6 { "birch_planks" } else { "air" }
                } else if h == dx + 1 {
                    "oak_stairs[facing=east]"
                } else if h <= dx {
                    "oak_planks"
                } else {
                    "air"
                };
                w.set(x + dx, y + h, z + dz, b);
            }
        }
    }
}
