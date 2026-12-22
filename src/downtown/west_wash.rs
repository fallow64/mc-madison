//! Metropolitan Place, 360 W Washington. Street elevation and terrace:
//! https://assets.site-static.com/userFiles/580/image/communities/Metro_Place.jpg
//! https://photos.zillowstatic.com/fp/8ebf7bc402529a453421e434f08ec034-cc_ft_1536.jpg
//! Dane 2024 ortho gives the five regular stacks. 305771 last returns
//! put the terrace at 111 and the inset upper roof at 114.
use crate::{World, buildings::raster};

// OSM Washington frontage closed along an interior chord. Keep the
// shared boundary with the office and stop short of the round corner.
const FRONT: [[f64; 2]; 7] = [
    [438.47747696144506, 56.048536661081016],
    [422.89300135168014, 38.766002741642296],
    [421.4145903114695, 40.03542302176356],
    [378.3192997785518, 79.17625495605171],
    [390.1147153521888, 103.89780082553625],
    [430.5377407663036, 66.74810821842402],
    [440.1945819997927, 57.842436716891825],
];

const RAIL: &str = "iron_bars[north=true,south=true,east=true,west=true]";
const BAND: &str = "smooth_quartz";
const BUFF: &str = "smooth_sandstone";
const GLASS: &str = "gray_stained_glass";

// Along Washington from the office end, then inward in centimetres.
fn local(x: i32, z: i32) -> (i32, i32) {
    let (a, b) = (440 - x, z - 58);
    (
        (74 * a + 67 * b + 75).div_euclid(100),
        ((674 * a - 739 * b + 14).div_euclid(10)).max(0),
    )
}
fn bay(u: i32) -> i32 {
    [10, 22, 33, 45, 57]
        .into_iter()
        .map(|c: i32| (u - c).abs())
        .min()
        .unwrap()
}
fn recess(u: i32, y: i32) -> i32 {
    match y {
        112.. => 470,
        109..=111 => 245,
        106..=108 if u >= 5 => 205,
        73..=105 if bay(u) <= 2 => 205,
        _ => 0,
    }
}
fn facade(u: i32, d: i32, y: i32) -> &'static str {
    let inset = recess(u, y);
    let course = y.rem_euclid(3);
    if d < inset {
        return match y {
            112 if d < 125 => RAIL,
            _ if course == 0 && y <= 108 => "smooth_stone",
            _ if course == 1 && y <= 109 && (d < 120 || (y < 106 && bay(u) == 2)) => RAIL,
            _ => "air",
        };
    }

    if y == 108 || (y == 105 && u >= 5) {
        return BAND;
    }
    let brick = if !(78..109).contains(&y) {
        BUFF
    } else {
        "bricks"
    };
    let window = matches!(bay(u), 3..=4) || (2..=3).contains(&u) || bay(u) <= 1;
    if window && course != 0 {
        GLASS
    } else if window && y < 109 && d < inset + 75 {
        "polished_diorite"
    } else {
        brick
    }
}
pub fn detail(w: &mut World) {
    let mut ring = FRONT.to_vec();
    ring.push(FRONT[0]);
    let rings = [ring];
    let mut cuts = vec![];
    for z in 50..=100 {
        raster(&rings, z, &mut cuts);
        for pair in cuts.chunks_exact(2) {
            for x in pair[0]..pair[1] {
                let (u, d) = local(x, z);
                if !(1..=62).contains(&u) || d > 1750 {
                    continue;
                }
                // The higher flat roof is a solid cap, with no extra storey.
                if d >= 470 {
                    for y in 112..=114 {
                        w.set(
                            x,
                            y,
                            z,
                            if y == 114 {
                                "light_gray_concrete"
                            } else if d < 550 || u == 1 || u == 62 || d >= 1670 {
                                BUFF
                            } else {
                                "stone"
                            },
                        );
                    }
                    continue;
                }
                for y in 66..=113 {
                    let back = recess(u, y);
                    let jamb = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dz)| {
                        let (v, t) = local(x + dx, z + dz);
                        t < recess(v, y)
                    });
                    if y == 111 {
                        w.set(x, y, z, BAND);
                        continue;
                    }
                    if d >= back + 80 && !jamb {
                        continue;
                    }
                    if y < 70 && matches!(w.get(x, y, z), "dirt" | "stone" | "smooth_sandstone") {
                        continue;
                    }
                    let material = if (106..=110).contains(&y) && (u <= 2 || u >= 61) && d < back {
                        BUFF
                    } else if jamb && d >= back + 80 {
                        if !(78..109).contains(&y) {
                            BUFF
                        } else {
                            "bricks"
                        }
                    } else if y == 72 && bay(u) <= 2 {
                        "smooth_stone"
                    } else {
                        facade(u, d, y)
                    };
                    w.set(x, y, z, material);
                }
            }
        }
    }
}
