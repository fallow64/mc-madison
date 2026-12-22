//! A storey count describes the tallest occupied wing. Compare it with a
//! supported roof plane so a low podium does not invalidate an entire block.
use std::collections::VecDeque;

fn ring(i: usize, stride: usize) -> [usize; 4] {
    [i - 1, i + 1, i - stride, i + stride]
}

/// The raster has a three-cell border. Positive values are measured
/// elevations, -1 is in the footprint without a return and 0 is outside.
pub(super) fn tower(raw: &[i32], stride: usize, area: usize, threshold: i32) -> Option<i32> {
    let min_area = (area / 24).clamp(48, 180);
    let mut seen = vec![false; raw.len()];
    let mut pending = Vec::new();
    let mut patch = Vec::new();
    let mut highest = None;
    for (i, &height) in raw.iter().enumerate() {
        if height < threshold || seen[i] {
            continue;
        }
        seen[i] = true;
        pending.push(i);
        patch.clear();
        let mut broad = 0;
        while let Some(j) = pending.pop() {
            patch.push(raw[j]);
            let mut count = 0;
            for k in ring(j, stride) {
                if raw[k] >= threshold && (raw[k] - raw[j]).abs() <= 1 {
                    count += 1;
                    if !seen[k] {
                        pending.push(k);
                        seen[k] = true;
                    }
                }
            }
            if count == 4 {
                broad += 1
            }
        }
        // Wires, shadow edges and a strip from the building next door
        // cannot qualify. Require some interior, even on a diagonal.
        if patch.len() >= min_area && broad * 6 >= patch.len() {
            let y = super::median(&mut patch);
            highest = highest.max(Some(y));
        }
    }
    highest
}

/// Keep only contiguous open-air patches with their own measured ground
/// returns. A missing point alone is equally likely to be a shadow.
pub(super) fn courts(raw: &mut [i32], stride: usize, mut ground: Vec<bool>) -> usize {
    let mut queue = Vec::new();
    let mut patch = Vec::new();
    let mut open = 0;
    for i in 0..raw.len() {
        if !ground[i] {
            continue;
        }
        queue.push(i);
        ground[i] = false;
        patch.clear();
        let mut width = 0;
        while let Some(j) = queue.pop() {
            patch.push(j);
            let mut count = 0;
            for k in ring(j, stride) {
                if raw[k] < 0 {
                    count += 1
                }
                if ground[k] {
                    ground[k] = false;
                    queue.push(k);
                }
            }
            if count == 4 {
                width += 1
            }
        }
        if patch.len() >= 32 && width * 3 >= patch.len() {
            open += patch.len();
            for &k in &patch {
                raw[k] = 0;
            }
        }
    }
    open
}

/// In a gap between roof returns, propagate the nearest local estimate
/// instead of growing a copy of the tallest tower in that gap.
pub(super) fn fill(heights: &mut [i32], raw: &[i32], stride: usize, median: i32) {
    let mut queue: VecDeque<usize> = heights
        .iter()
        .enumerate()
        .filter_map(|(i, &y)| (y > 0).then_some(i))
        .collect();
    propagate(heights, raw, stride, &mut queue);

    // A courtyard can leave a fragment with too few returns for a local
    // median. Use its own readings only where no fitted height could reach.
    for (i, &r) in raw.iter().enumerate() {
        if r > 0 && heights[i] == 0 {
            heights[i] = r;
            queue.push_back(i);
        }
    }
    propagate(heights, raw, stride, &mut queue);
    for (h, &r) in heights.iter_mut().zip(raw) {
        if r != 0 && *h == 0 {
            *h = median;
        }
    }
}

fn propagate(heights: &mut [i32], raw: &[i32], stride: usize, queue: &mut VecDeque<usize>) {
    while let Some(i) = queue.pop_front() {
        for j in ring(i, stride) {
            if raw[j] != 0 && heights[j] == 0 {
                heights[j] = heights[i];
                queue.push_back(j);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SIDE: usize = 46;
    fn footprint() -> Vec<i32> {
        let mut r = vec![0; SIDE * SIDE];
        for z in 3..43 {
            r[z * SIDE + 3..z * SIDE + 43].fill(71)
        }
        r
    }
    #[test]
    fn low_podium_does_not_hide_high_wing() {
        let mut raw = footprint();
        for z in 6..24 {
            raw[z * SIDE + 3..z * SIDE + 16].fill(108);
        }
        assert_eq!(tower(&raw, SIDE, 1600, 94), Some(108));
    }
    #[test]
    fn facade_spill_and_scattered_returns_do_not_make_towers() {
        let mut raw = footprint();
        for z in 3..43 {
            raw[z * SIDE + 3..z * SIDE + 5].fill(104);
        }
        for z in (6..41).step_by(3) {
            for x in (8..43).step_by(3) {
                raw[z * SIDE + x] = 105;
            }
        }
        assert_eq!(tower(&raw, SIDE, 1600, 94), None);
    }
    #[test]
    fn van_vleck_courtyard_does_not_duplicate_the_tower() {
        let mut raw = vec![0; SIDE * SIDE];
        let mut h = vec![0; raw.len()];
        let i = 10 * SIDE + 10;
        raw[i] = 123;
        h[i] = 123;
        raw[i + 1] = 90;
        raw[i + 5] = 90;
        raw[i + 5 + SIDE] = 90;
        raw[i + 5 + 2 * SIDE] = -1;
        raw[i + 9] = -1;
        fill(&mut h, &raw, SIDE, 87);
        assert_eq!(h[i + 1], 123);
        assert_eq!(h[i + 4], 0);
        assert_eq!(h[i + 5], 90);
        assert_eq!(h[i + 5 + SIDE], 90);
        assert_eq!(h[i + 5 + 2 * SIDE], 90);
        assert_eq!(h[i + 9], 87);
    }
    #[test]
    fn preserve_ground_only_with_corresponding_samples() {
        let mut raw = footprint();
        let mut ground = vec![false; raw.len()];
        for z in 6..20 {
            raw[z * SIDE + 10..z * SIDE + 30].fill(-1);
            ground[z * SIDE + 10..z * SIDE + 20].fill(true);
        }
        assert_eq!(courts(&mut raw, SIDE, ground), 140);
        let mut h = raw.iter().map(|v| (*v).max(0)).collect::<Vec<_>>();
        fill(&mut h, &raw, SIDE, 108);
        assert_eq!(h[14 * SIDE + 13], 0);
        assert_eq!(h[14 * SIDE + 26], 71);
        assert!(!h.contains(&108));
    }
}
