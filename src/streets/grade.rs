//! Fill the bottom half of steps in pedestrian and vehicle routes. Work
//! from the finished street grid, never on top of a vehicle, platform,
//! planting bed or doorway. Materials carry across each crossing.
use crate::{N, R, WEST, World, buildings::frontage::face, ix};

const DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn finish_material(block: &str) -> Option<(&'static str, &'static str)> {
    Some(match block {
        // 26.3 concrete shapes share the exact road and paint textures.
        "gray_concrete" => ("gray_concrete_slab", "gray_concrete_stairs"),
        "gray_terracotta" => ("deepslate_brick_slab", "deepslate_brick_stairs"),
        "light_gray_concrete" => ("light_gray_concrete_slab", "light_gray_concrete_stairs"),
        "smooth_stone" => ("smooth_stone_slab", "polished_andesite_stairs"),
        "polished_andesite" => ("polished_andesite_slab", "polished_andesite_stairs"),
        "andesite" | "gravel" => ("andesite_slab", "andesite_stairs"),
        "stone" => ("stone_slab", "stone_stairs"),
        "cobblestone" => ("cobblestone_slab", "cobblestone_stairs"),
        "stone_bricks" => ("stone_brick_slab", "stone_brick_stairs"),
        "bricks" => ("brick_slab", "brick_stairs"),
        "cut_sandstone" | "smooth_sandstone" => {
            ("smooth_sandstone_slab", "smooth_sandstone_stairs")
        }
        "white_concrete" => ("white_concrete_slab", "white_concrete_stairs"),
        "yellow_concrete" => ("yellow_concrete_slab", "yellow_concrete_stairs"),
        "green_terracotta" => ("dark_prismarine_slab", "dark_prismarine_stairs"),
        "packed_mud" => ("mud_brick_slab", "mud_brick_stairs"),
        _ => return None,
    })
}

#[derive(Debug, PartialEq)]
enum Finish {
    Slab,
    Stair(usize),
}

fn transition(lane: &[u8], i: usize, width: usize) -> Option<Finish> {
    let y = lane[i];
    let neighbors = |j| [j + 1, j - 1, j + width, j - width];
    let ring = neighbors(i);
    let mut finish = None;
    for (dir, j) in ring.into_iter().enumerate() {
        if lane[j] != y + 1 {
            continue;
        }
        // A stair must meet the next half-step above the landing. Prefer
        // a straight flight to a second rise around the corner.
        let next = neighbors(j);
        if lane[next[dir]] == y + 2 {
            return Some(Finish::Stair(dir));
        }
        if next.into_iter().any(|k| lane[k] == y + 2) {
            if !matches!(finish, Some(Finish::Stair(_))) {
                finish = Some(Finish::Stair(dir));
            }
        } else {
            finish.get_or_insert(Finish::Slab);
        }
    }
    if finish.is_some() || ring.iter().any(|&j| lane[j] == y - 1) {
        return finish;
    }

    // Join two corner-touching half steps on the low terrace. Both
    // flanks must themselves be paved approaches to the same high cell.
    // Never extend a landing back over another rise.
    for a in [i - 1, i + 1] {
        if lane[a] == y
            && (lane[i - width] == y && lane[a - width] == y + 1
                || lane[i + width] == y && lane[a + width] == y + 1)
        {
            return Some(Finish::Slab);
        }
    }
    None
}

// Fill a one-cell dip where two diagonal cuts converge. Read only the
// original transitions so a patch cannot propagate down the street.
fn road_notch(lane: &[u8], i: usize, width: usize) -> bool {
    let ring = [i - 1, i + 1, i - width, i + width];
    ring.iter().all(|&j| lane[j] == lane[i])
        && ring
            .into_iter()
            .filter(|&j| transition(lane, j, width) == Some(Finish::Slab))
            .count()
            >= 3
}

// On this UW walk the surveyed tread drops below the approach
// before climbing east. Bring it flush with both adjoining foundations.
fn uw_landing(w: &mut World) {
    let (x, y, z) = (-1095, 73, -533);
    let stair = "polished_andesite_stairs[facing=east]";
    if w.get(x, y, z) == stair
        && w.get(x, y - 1, z) == "polished_andesite"
        && w.get(x - 1, y, z) == "polished_andesite"
        && w.get(x + 1, y, z) == "polished_andesite"
        && w.get(x + 1, y + 1, z) == stair
    {
        w.set(x, y, z, "polished_andesite");
    }
}

pub fn finish(w: &mut World) {
    uw_landing(w);
    let table: Vec<_> = w.palette.iter().map(|s| finish_material(s)).collect();
    let mut lane = vec![0u8; N];
    for (i, (&y, col)) in w.ground.iter().zip(&w.blocks).enumerate() {
        if y == 0 {
            continue;
        }
        let h = y as usize;
        if table[col[h] as usize].is_some() && col[h + 1..=h + 3] == [0; 3] {
            lane[i] = y;
        }
    }
    let width = 2 * R as usize;
    let mut steps = 0;
    let mut slabs = 0;
    for z in -1610..=1610 {
        for x in WEST..=1610 {
            let i = ix(x, z);
            let y = lane[i];
            if y == 0 {
                continue;
            }
            let (slab, stair) = table[w.blocks[i][y as usize] as usize].unwrap();
            let finish = match transition(&lane, i, width) {
                Some(finish) => finish,
                None if slab == "gray_concrete_slab" && road_notch(&lane, i, width) => Finish::Slab,
                None => continue,
            };
            if let Finish::Stair(dir) = finish {
                let (a, b) = DIRS[dir];
                w.set(
                    x,
                    i32::from(y) + 1,
                    z,
                    &format!("{stair}[facing={}]", face(a, b)),
                );
                steps += 1;
            } else {
                w.set(x, i32::from(y) + 1, z, slab);
                slabs += 1;
            }
        }
    }
    eprintln!("Paved grades: {slabs} half steps, {steps} stairs");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bassett_notch_keeps_the_lower_approach_clear() {
        // Centered at (273, 363). The three slabs meet around a dip.
        let mut lane = [61; 49];
        let i: usize = 24;
        for offset in [-5, 5, 12, 13, 14] {
            lane[i.checked_add_signed(offset).unwrap()] = 62;
        }
        assert_eq!(transition(&lane, i, 7), None);
        assert!(road_notch(&lane, i, 7));
        lane[i - 7] = 60;
        assert!(!road_notch(&lane, i, 7));
        lane[i - 7] = 61;
        lane[i - 5] = 61;
        assert!(!road_notch(&lane, i, 7));
    }

    #[test]
    fn grade_keeps_crossing_and_curb_distinct() {
        for block in [
            "gray_concrete",
            "white_concrete",
            "yellow_concrete",
            "light_gray_concrete",
        ] {
            let (slab, stair) = finish_material(block).unwrap();
            assert_eq!(slab, format!("{block}_slab"));
            assert_eq!(stair, format!("{block}_stairs"));
        }
        assert_ne!(
            finish_material("white_concrete"),
            finish_material("gray_concrete")
        );
        assert_ne!(
            finish_material("gray_concrete"),
            finish_material("smooth_stone")
        );
        for s in ["water", "oak_planks", "grass_block", "potted_fern", "air"] {
            assert!(finish_material(s).is_none());
        }
    }

    #[test]
    fn bridge_only_connected_low_corners() {
        let mut lane = [62; 25];
        assert_eq!(transition(&lane, 12, 5), None);
        lane[6] = 63;
        assert_eq!(transition(&lane, 12, 5), Some(Finish::Slab));
        lane[7] = 0;
        assert_eq!(transition(&lane, 12, 5), None);
        lane[7] = 62;
        lane[17] = 61;
        assert_eq!(transition(&lane, 12, 5), None);
    }

    #[test]
    fn prefer_continuous_flight_over_side_landing() {
        let mut lane = [72; 25];
        lane[13] = 73;
        lane[17] = 73;
        lane[22] = 74;
        assert_eq!(transition(&lane, 12, 5), Some(Finish::Stair(2)));
        lane[18] = 74;
        assert_eq!(transition(&lane, 12, 5), Some(Finish::Stair(2)));
    }
}
