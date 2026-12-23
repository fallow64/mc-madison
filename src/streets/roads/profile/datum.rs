//! Short control sections for locations where a road crosses a rounding
//! threshold. Coordinates are endpoints of the level part of each street.
//! The sloping approaches beyond it remain free to follow the hill.
use super::levels::{CROSSING, DRIVE, ROAD};
use crate::ix;

pub(super) fn apply(kind: &[u8], h: &[u8], levels: &mut [u8]) {
    // Measure diagonal streets by x + sign*z and east-west streets
    // (sign zero) by their original coordinates. Each section has a level
    // landing on either side of a half-step about five metres long.
    // Limit the correction to the two surveyed heights of that rise.
    for (sign, along, across, middle, from, to) in [
        // North Henry climbs past a service entrance. Keep its mouth
        // level between the first and second rises.
        (1, 440..=457, 476..=494, 446..=452, 68, 69),
        (1, 458..=473, 476..=494, 463..=469, 69, 70),
        (1, 474..=490, 476..=494, 479..=485, 70, 71),
        // South Broom rises beside the bike path, then drops beyond
        // the driveway farther south. Carry the landing across the apron.
        (1, 544..=577, 184..=204, 551..=557, 63, 64),
        (1, 652..=691, 176..=199, 670..=677, 65, 64),
        // West Johnson and West Wilson run on the opposite diagonal.
        (-1, 68..=94, 34..=56, 73..=79, 61, 62),
        (-1, 6..=40, 976..=994, 21..=27, 64, 63),
        // Gilman and East Main. Clear the side streets before the turn
        // and carry each half-step from gutter to gutter.
        (-1, 595..=620, -225..=-205, 601..=607, 71, 72),
        (-1, 1469..=1499, 758..=778, 1477..=1483, 73, 72),
        // West Wilson climbs before the alley. Mifflin reaches the
        // crossing on a level landing.
        (-1, 345..=380, 989..=1014, 353..=359, 61, 62),
        (-1, 163..=193, 324..=347, 173..=179, 61, 62),
        // At St James the rise fits between a low entrance at x=-1091
        // and the first stripe at -1087. Keep both Vilas alleys level.
        (0, -1105..=-1081, 729..=736, -1090..=-1088, 61, 62),
        (0, -687..=-661, 1040..=1051, -674..=-669, 61, 60),
    ] {
        for a in along {
            let step = if a < *middle.start() {
                2 * from
            } else if middle.contains(&a) {
                from + to
            } else {
                2 * to
            };
            for b in across.clone() {
                let k = if sign == 0 {
                    ix(a, b)
                } else if (a + b) % 2 == 0 {
                    ix((a + b) / 2, sign * (a - b) / 2)
                } else {
                    continue;
                };
                if matches!(kind[k], ROAD | DRIVE | CROSSING) && (h[k] == from || h[k] == to) {
                    levels[k] = step;
                }
            }
        }
    }
    crate::streets::john_nolen::south_approach(|x, z, height| {
        let k = ix(x, z);
        if kind[k] == ROAD && h[k].abs_diff(height) <= 1 {
            levels[k] = 2 * height;
        }
    });
    // Both streets run diagonally. Hold the middle half-step for five
    // metres across the full pavement, including unmarked parking lanes.
    // x + z measures progress along the street, x - z across it.
    for (along, across, lower) in [
        (798..=804, 928..=950, 79),   // MLK toward the lake
        (313..=319, 1280..=1298, 70), // North Webster
        (329..=335, 1280..=1298, 71),
    ] {
        for a in along {
            for b in across.clone() {
                if (a + b) % 2 != 0 {
                    continue;
                }
                let k = ix((a + b) / 2, (a - b) / 2);
                if kind[k] == ROAD && (lower..=lower + 1).contains(&h[k]) {
                    levels[k] = 2 * lower + 1;
                }
            }
        }
    }
    for ((x0, z0), (x1, z1), width, height) in [
        // Johnson: join the raised intersection to the uphill approach.
        // The cross street still falls away beyond the traffic island.
        ((198, -139), (226, -167), 11, 66),
        // Keep the Gorham bike lanes on the same grade as the adjoining
        // junctions and move the rises to the straight approaches.
        ((862, -880), (874, -892), 11, 61),
        ((-34, -68), (-21, -81), 13, 62),
        // A short false crest between two level portions of Rodney Court.
        ((-42, 838), (6, 892), 7, 59),
        // The north end of the drive and the loading apron on S Park.
        ((-650, 1335), (-650, 1379), 12, 60),
        // Shoreline approaches. Hold each carriageway across its entire
        // bend, stopping short of the bridge and the parallel rail line.
        ((429, 706), (498, 669), 13, 60),
        ((617, 610), (660, 538), 17, 60),
        // Keep the crossing and both accessible curb cuts on one plane.
        ((770, -540), (770, -513), 10, 68),
        ((651, -421), (620, -394), 10, 72),
        // The carriageways agree north and south of Chandler. Carry
        // that grade through the crossing and both bike lanes.
        ((-659, 926), (-616, 926), 20, 60),
        // Match the four metres of clearance below the Brooks skywalk.
        ((-762, 651), (-762, 676), 6, 60),
        // The drive off Gilman loses a metre midway through its turn.
        ((-59, -282), (-42, -280), 4, 68),
        ((-85, -157), (-62, -178), 8, 63),
    ] {
        let (u, v) = (x1 - x0, z1 - z0);
        let len = u * u + v * v;
        for z in z0.min(z1) - width..=z0.max(z1) + width {
            for x in x0.min(x1) - width..=x0.max(x1) + width {
                let k = ix(x, z);
                if !matches!(kind[k], ROAD | DRIVE | CROSSING) || h[k].abs_diff(height) > 1 {
                    continue;
                }
                let (dx, dz) = (x - x0, z - z0);
                if (0..=len).contains(&(dx * u + dz * v))
                    && (dx * v - dz * u).pow(2) <= width * width * len
                {
                    levels[k] = 2 * height;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lane_surfaces_and_crossings_share_the_same_tread() {
        let mut kind = vec![0; crate::N];
        let mut h = vec![0; crate::N];
        let mut out = vec![0; crate::N];
        // Survey samples on either side of each rounding threshold.
        let samples = [
            (195, -412, ROAD, 71, 143),  // Gilman
            (1128, -353, ROAD, 73, 145), // East Main
            (677, 321, ROAD, 61, 123),   // Wilson
            (257, 76, ROAD, 61, 124),    // Mifflin landing
            (-1091, 736, ROAD, 61, 122), // approach under the St James awning
            (-1090, 729, ROAD, 61, 123),
            (-1090, 736, ROAD, 62, 123),
            (-1087, 730, CROSSING, 62, 124),
            (-681, 1051, DRIVE, 60, 122), // Vilas alley
            (-671, 1040, ROAD, 61, 121),
            (-671, 1051, ROAD, 60, 121),
            (-644, 927, ROAD, 59, 120), // Park and Chandler
            (-649, 925, CROSSING, 59, 120),
            (-640, 927, 0, 59, 0),    // fixed surface
            (-641, 927, ROAD, 62, 0), // outside the one-block tolerance
        ];
        for (x, z, surface, y, _) in samples {
            kind[ix(x, z)] = surface;
            h[ix(x, z)] = y;
        }
        apply(&kind, &h, &mut out);
        for (x, z, _, _, expected) in samples {
            assert_eq!(out[ix(x, z)], expected, "at ({x}, {z})");
        }
    }
}
