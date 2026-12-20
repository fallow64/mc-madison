//! Computer Sciences, 1210 W Dayton. OSM outer ring, roof breaks from
//! the local first returns and orthophoto. Coordinates are world metres.
use crate::{World, buildings::raster};
use std::collections::BTreeMap;

const TRIM: &str = "smooth_sandstone";
const GLASS: &str = "gray_stained_glass";
const FRAME: &str = "gray_concrete";
const LIGHT: &str = "ochre_froglight";

fn plan() -> BTreeMap<(i32, i32), i32> {
    let ring = vec![
        [-1133.7735, 57.79533],
        [-1041.75589, 103.07279],
        [-1037.82678, 105.00836],
        [-1038.0436, 110.29278],
        [-1042.0071, 110.12347],
        [-1043.13663, 138.41154],
        [-1043.31168, 142.80797],
        [-1082.65422, 141.42327],
        [-1082.0182, 128.3483],
        [-1088.09733, 128.07379],
        [-1093.3056, 127.83538],
        [-1093.42887, 130.71057],
        [-1093.87378, 141.10125],
        [-1120.92512, 138.75756],
        [-1134.87876, 138.30141],
        [-1132.28613, 107.59897],
        [-1131.63366, 99.91515],
        [-1134.55436, 99.7535],
        [-1134.48284, 95.84314],
        [-1133.91257, 65.19379],
        [-1133.7735, 57.79533],
    ];
    let mut heights = BTreeMap::new();
    let mut cuts = Vec::new();
    for z in 58..=142 {
        raster(std::slice::from_ref(&ring), z, &mut cuts);
        for pair in cuts.chunks_exact(2) {
            for x in pair[0]..pair[1] {
                let u = x + 1134;
                let depth = 2 * (z - 58) - u;
                let roof = match (x, z) {
                    // The railway elevation stops short of the east tip.
                    _ if u <= 54 && depth <= 34 && z <= 99 => 101,
                    _ if u <= 54 && depth <= 38 && z < 100 => 82,
                    // Lower roofs in the two light wells, above the podium.
                    (-1122..=-1103, 110..=129) | (-1071..=-1062, 119..=132) => 73,
                    (-1061..=-1048, 116..=134) => 82,
                    (..=-1094, 100..) | (..=-1079, 100..=105) => 83,
                    (-1093..=-1083, 119..) | (-1082.., 107..) => 78,
                    _ => 73,
                };
                heights.insert((x, z), roof);
            }
        }
    }
    heights
}

// Open portals at the endpoints of the Dayton, Orchard and rail-side walks.
// Carry the lower west grade up to the common lobby inside the building.
fn entry(x: i32, z: i32) -> bool {
    matches!(
        (x, z),
        (-1090..=-1087, 126..)
            | (-1122..=-1120, 137..)
            | (..=-1130, 95..=97 | 107..=109)
            | (-1045..=-1041, 137..=139)
            | (-1044..=-1041, 101..=105)
    )
}

fn wall(x: i32, y: i32, z: i32, roof: i32, along: i32) -> &'static str {
    // Full-height glazed link with narrow mullions and transoms.
    if (-1093..=-1083).contains(&x) && z >= 127 {
        return if y == 78 {
            TRIM
        } else if y == 72 || y == 77 || (x + 1093) % 3 == 0 {
            FRAME
        } else {
            GLASS
        };
    }
    if roof == 101 {
        let bay = (x + 1134) % 5;
        return if y >= 100 || x <= -1132 || x >= -1085 {
            "bricks"
        } else if y >= 74 && (y - 74) % 4 < 2 && bay < 3 {
            GLASS
        } else if y == 73 || y == 99 {
            FRAME
        } else {
            "bricks"
        };
    }
    let bay = along.rem_euclid(6);
    if y <= 68 || matches!(y, 73 | 78 | 83) || y == roof {
        TRIM
    } else if y == 72 || y == 77 || y == 82 {
        if bay < 2 {
            FRAME
        } else {
            "light_gray_terracotta"
        }
    } else if bay < 2 && (roof != 82 || z < 110) {
        GLASS
    } else {
        "light_gray_terracotta"
    }
}

pub fn detail(w: &mut World) {
    let heights = plan();
    for (&(x, z), &roof) in &heights {
        let ground = w.ground(x, z);
        if (ground..=108).any(|y| w.signs.contains_key(&(x, y, z))) {
            continue;
        }
        let height = |a, b| heights.get(&(a, b)).copied().unwrap_or(0);
        let east_west = height(x + 1, z).min(height(x - 1, z));
        let north_south = height(x, z + 1).min(height(x, z - 1));
        let edge = east_west.min(north_south);
        let along = if east_west < north_south { z } else { x };
        let portal = entry(x, z);
        // The Dayton frontage steps back beneath the east wing's concrete beam.
        let arcade = (-1082..=-1046).contains(&x) && z >= 138;
        let floor =
            if x <= -1130 && (95..=97).contains(&z) || x <= -1128 && (107..=109).contains(&z) {
                66 + (x + 1132).clamp(0, 2)
            } else if portal && z <= 105 {
                66 + (z - 103).clamp(0, 2)
            } else if portal && edge == 0 {
                ground.clamp(67, 68)
            } else {
                68
            };
        for y in ground.min(floor)..=108 {
            let block = if y > roof {
                "air"
            } else if y <= floor {
                "smooth_stone"
            } else if portal && y <= 71 {
                "air"
            } else if portal && y == 72 {
                if edge == 0 { FRAME } else { LIGHT }
            } else if arcade && y < 73 && height(x, z + 2) == 0 {
                if height(x, z + 1) == 0 && (x + 1082) % 6 == 0 {
                    TRIM
                } else {
                    "air"
                }
            } else if arcade && y < 73 && height(x, z + 3) == 0 {
                wall(x, y, z, roof, x)
            } else if y > edge {
                wall(x, y, z, roof, along)
            } else if y == roof {
                "smooth_stone"
            } else if (-1093..=-1083).contains(&x) && z >= 119 {
                "air"
            } else if x.rem_euclid(8) == 0 && z % 8 == 0 && !portal {
                TRIM
            } else if matches!(y, 73 | 78 | 83 | 87 | 91 | 95 | 99) {
                if x.rem_euclid(7) == 3 && z % 7 == 3 {
                    LIGHT
                } else {
                    "smooth_stone"
                }
            } else {
                "air"
            };
            w.set(x, y, z, block);
        }
        // Dark continuous equipment trench down the spine of the high bar.
        let u = x + 1134;
        if roof == 101 && (4..=50).contains(&u) && (12..=20).contains(&(2 * (z - 58) - u)) {
            w.set(x, 101, z, "polished_deepslate");
            if u % 5 <= 1 {
                w.set(x, 102, z, "polished_andesite");
            }
        }
    }
}
