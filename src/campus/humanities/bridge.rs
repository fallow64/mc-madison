//! Bascom Mall to the Humanities upper concourse. See Bryce Richter's
//! Park_Street_Bridge15_6172 (UW News, Oct 2017) for the lettered concrete
//! fascia, open rail and flared bearings either side of the traffic lanes.
use super::{CAST, RIB, TRIM, World};

const RAIL: &str = "iron_bars[east=true,west=true]";

fn remove_old_span(w: &mut World) {
    // The OSM way descends to street height on the Humanities side. Remove
    // its rails, piles and soffit, leaving paths and the bus stop intact.
    for x in -613..=-564 {
        let center = -245 + ((x + 613) * 9 + 25) / 50;
        for z in center - 3..=center + 3 {
            let floor = w.ground(x, z);
            for y in floor + 1..=71 {
                let b = w.get(x, y, z);
                if b.starts_with("iron_bars")
                    || (x >= -602 || y >= 70)
                        && matches!(b, TRIM | RIB | "chiseled_stone_bricks" | "stone_bricks")
                {
                    w.set(x, y, z, "air");
                }
            }
            if floor == 65 && w.get(x, floor, z) == "stone_bricks" {
                let surface = match x {
                    -592 => "green_terracotta",
                    -591 => "white_concrete",
                    _ => RIB,
                };
                w.set(x, floor, z, surface);
            }
        }
    }
}

pub(super) fn detail(w: &mut World) {
    remove_old_span(w);
    // Straight over the street. Meet the upper walk just north of the
    // stair cutout, with two separated half-step pairs at each approach.
    for x in -613..=-563 {
        let center = match x {
            ..=-609 => -244,
            -608..=-603 => -243,
            -602..=-598 => -242,
            _ => -241,
        };
        let top = match x {
            -600..=-572 => 71,
            -605..=-601 | -571..=-568 => 70,
            _ => 69,
        };
        for dz in -2_i32..=2 {
            let z = center + dz;
            if x == -563 && z == -239 {
                continue;
            }
            let edge = dz.abs() == 2;
            let surface = match (edge, x) {
                (true, _) => RIB,
                (_, -605 | -600) => "polished_andesite_stairs[facing=east]",
                (_, -572 | -568) => "polished_andesite_stairs[facing=west]",
                _ => TRIM,
            };
            w.set(x, top, z, surface);
            for y in top + 1..=top + 3 {
                w.set(x, y, z, "air");
            }
            if edge {
                let post = matches!(
                    x,
                    -609 | -608 | -605 | -603 | -602 | -600 | -598 | -597 | -572 | -568
                );
                w.set(x, top + 1, z, if post { RIB } else { RAIL });
            }

            // Taper from the pier heads to a thin deck. No supports in
            // either cycle lane. Tie the west abutment into the hillside.
            let span = (x + 598).abs().min((x + 574).abs());
            let bottom = if x <= -603 || (span == 0 && !edge) {
                w.ground(x, z) + 1
            } else if span <= 3 {
                top - (4 - span).min(2)
            } else if !(-593..=-579).contains(&x) {
                top - 1
            } else {
                top
            };
            for y in bottom..top {
                w.set(x, y, z, if edge { CAST } else { RIB });
            }
        }
    }
    for x in -563..=-560 {
        w.set(x, 70, -240, RAIL);
    }
    for (z, yaw) in [(-237.97, 0.), (-243.03, 180.)] {
        w.inscription(
            [-585.5, 71.09, z],
            [yaw, 0.],
            [3.35, 2.65],
            "UNIVERSITY OF WISCONSIN–MADISON",
            "#4A362D",
            false,
        );
    }
}
