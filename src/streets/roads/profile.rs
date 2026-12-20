//! Straight streets usually have a crown and drain to either gutter. Rounding
//! those centimetre differences independently can make a metre-high kerb cut
//! diagonally across the driving lanes. Quantize whole cross-sections instead.
//! Keep the original lidar observations for the buildings and the atlas.
use super::{Cell, W};
use crate::World;

fn normal(c: Cell) -> Option<usize> {
    if c.rank != 6 || c.junction || !matches!(c.block, 3 | 5 | 6 | 13) {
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

pub(super) fn crown(w: &mut World, map: &[Cell]) {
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
        c.angle = 45;
        assert_eq!(normal(c), Some(W as usize - 1));
        c.junction = true;
        assert_eq!(normal(c), None);
    }
    #[test]
    fn brooks_stays_level_between_curbs() {
        assert_eq!(grade(&[63, 63, 63, 63, 63, 62, 62, 62, 62]), Some(63));
        assert_eq!(grade(&[63, 63, 63, 63, 62, 62, 62, 62, 62]), Some(62));
        assert_eq!(grade(&[62, 63, 64, 64, 64]), None);
        assert_eq!(grade(&[63; 9]), None);
    }
}
