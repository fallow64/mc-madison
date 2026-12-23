//! Straight streets usually have a crown and drain to either gutter. Rounding
//! those centimetre differences independently can make a metre-high kerb cut
//! diagonally across the driving lanes. Quantize whole cross-sections instead.
//! Keep the original lidar observations for the buildings and the atlas.
use super::{BIKE_EDGE, Cell, W};
use crate::World;

fn normal(c: Cell) -> Option<usize> {
    // Treat State Street's brick edges and concrete centre as one surface.
    // Only rank 6 belongs to the carriageway.
    if c.rank != 6 || c.junction || !matches!(c.block, 3..=6 | 10 | 12 | 13 | BIKE_EDGE) {
        return None;
    }
    Some(match c.angle {
        0..=10 | 170..=179 => W as usize,
        35..=55 => W as usize - 1,
        80..=100 => 1,
        125..=145 => W as usize + 1,
        _ => return None,
    })
}

fn grade(row: &[u8]) -> Option<u8> {
    let lo = *row.iter().min()?;
    let hi = *row.iter().max()?;
    if lo == 0 || hi - lo != 1 {
        return None;
    }
    let upper = row.iter().filter(|&&h| h == hi).count();
    Some(if 2 * upper > row.len() { hi } else { lo })
}

pub(super) fn crown(w: &mut World, map: &[Cell]) -> Vec<u8> {
    let [asphalt, water, soil] = ["gray_concrete", "water", "dirt"].map(|b| w.id(b));
    let stride = W as usize;
    let margin = stride + 1;
    let mut changes = Vec::new();
    let top = |i: usize| w.blocks[i][w.ground[i] as usize];
    for i in margin..map.len() - margin {
        let Some(step) = normal(map[i]) else { continue };
        if normal(map[i - step]) == Some(step) {
            continue;
        }
        let mut count = 1;
        while count <= 24
            && i + count * step < map.len() - margin
            && normal(map[i + count * step]) == Some(step)
        {
            count += 1;
        }
        let diagonal = step == stride - 1 || step == stride + 1;
        if !(if diagonal { 4 } else { 5 }..=24).contains(&count) {
            continue;
        }
        // Corners, crossings and rails keep their surveyed grade. Do not
        // join two different carriageways across a median or level a bridge.
        let mut ends = [i - step, i + count * step];
        if ends
            .iter()
            .any(|&k| map[k].rank >= 6 || k < margin || k >= map.len() - margin)
        {
            continue;
        }
        let mut row = [0u8; 24];
        for (j, h) in row[..count].iter_mut().enumerate() {
            *h = w.ground[i + j * step];
        }
        let Some(y) = grade(&row[..count]) else {
            continue;
        };
        // Extend the same crown across a surveyed parking shoulder or curb
        // if present. A driveway or separate path stops the strip.
        for (side, k) in ends.iter_mut().enumerate() {
            for _ in 0..3 {
                if !(map[*k].rank == 0 && top(*k) == asphalt
                    || map[*k].rank == 4 && map[*k].block == 4)
                {
                    break;
                }
                let next = if side == 0 { *k - step } else { *k + step };
                if next < margin || next >= map.len() - margin {
                    break;
                }
                *k = next;
            }
        }
        let strip = (ends[0] + step..ends[1]).step_by(step);
        if !strip.clone().all(|k| {
            w.ground[k].abs_diff(y) <= 1
                && top(k) != water
                && (w.ground[k] == y
                    || [k - 1, k + 1, k - stride, k + stride]
                        .into_iter()
                        .all(|j| w.ground[j].abs_diff(y) <= 1 && top(j) != water))
        }) {
            continue;
        }
        for k in strip {
            if y != w.ground[k] {
                changes.push((k, y))
            }
        }
    }
    // Commit after sampling. Where bands overlap at a bend, keep the
    // measured surface rather than making the result depend on scan order.
    changes.sort_unstable();
    let mut moved = 0;
    for group in changes.chunk_by(|a, b| a.0 == b.0) {
        let (k, y) = group[0];
        if group.last() != group.first() {
            continue;
        }
        let old = w.ground[k] as usize;
        let mat = w.blocks[k][old];
        w.blocks[k][old] = if old < y as usize { soil } else { 0 };
        w.blocks[k][y as usize] = mat;
        w.ground[k] = y;
        moved += 1;
    }
    eprintln!("Aligned {moved} street cells across shallow slopes");
    approaches(w, map, asphalt, soil, water)
}

mod datum;
mod levels;

fn approaches(w: &mut World, map: &[Cell], asphalt: u16, soil: u16, water: u16) -> Vec<u8> {
    use levels::{CROSSING, DRIVE, ROAD, SHOULDER};
    let s = W as usize;
    let mut kind = vec![0u8; map.len()];
    let mut angle = vec![180; map.len()];
    let smooth = w.id("smooth_stone");
    for (i, &c) in map.iter().enumerate() {
        let y = w.ground[i] as usize;
        let b = w.blocks[i][y];
        if y == 0 || b == water {
            continue;
        }
        kind[i] = match c.rank {
            8 => CROSSING,
            6 if c.junction => CROSSING,
            5 | 6 => {
                angle[i] = c.angle;
                if c.rank == 6 { ROAD } else { DRIVE }
            }
            0 if b == asphalt => ROAD,
            4 if c.block == 4 => SHOULDER,
            0 if b == smooth => SHOULDER,
            2 | 3 if c.block == 1 => SHOULDER,
            _ => 0,
        };
    }
    for i in s..map.len() - s {
        if kind[i] == SHOULDER
            && ![i - 1, i + 1, i - s, i + s]
                .iter()
                .any(|&j| matches!(kind[j], ROAD | DRIVE | CROSSING))
        {
            kind[i] = 0;
        }
    }
    let levels = levels::fit(s, &w.ground, &kind, &angle, datum::apply);
    let mut count = 0;
    for (i, &step) in levels.iter().enumerate() {
        let old = usize::from(w.ground[i]);
        let y = usize::from(step / 2);
        if y == 0 || old == y {
            continue;
        }
        let top = w.blocks[i][old];
        w.blocks[i][old] = if old < y { soil } else { 0 };
        w.blocks[i][y] = top;
        w.ground[i] = y as u8;
        count += 1;
    }
    eprintln!("Regraded {count} road and shoulder cells");
    levels
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pavement_bands_follow_the_street() {
        let mut c = Cell {
            rank: 6,
            block: 3,
            angle: 91,
            ..Default::default()
        };
        assert_eq!(normal(c), Some(1));
        assert_eq!(
            normal(Cell {
                block: BIKE_EDGE,
                ..c
            }),
            Some(1)
        );
        c.angle = 45;
        assert_eq!(normal(c), Some(W as usize - 1));
        c.junction = true;
        assert_eq!(normal(c), None);
    }
    #[test]
    fn state_street_across_from_anthology() {
        // Surveyed section at X=337, from the north brick edge to the south.
        let mall = |block| Cell {
            rank: 6,
            block,
            angle: 2,
            ..Default::default()
        };
        for block in [10, 12] {
            let c = mall(block);
            assert_eq!(normal(c), Some(W as usize));
            assert_eq!(
                normal(Cell {
                    junction: true,
                    ..c
                }),
                None
            );
            assert_eq!(normal(Cell { rank: 4, ..c }), None);
        }
        assert_eq!(grade(&[67, 67, 67, 67, 66, 66, 66]), Some(67));
    }
    #[test]
    fn brooks_stays_level_between_curbs() {
        assert_eq!(grade(&[63, 63, 63, 63, 63, 62, 62, 62, 62]), Some(63));
        assert_eq!(grade(&[63, 63, 63, 63, 62, 62, 62, 62, 62]), Some(62));
        assert_eq!(grade(&[62, 63, 64, 64, 64]), None);
        assert_eq!(grade(&[63; 9]), None);
    }
}
