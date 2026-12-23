//! Smooth only connected pavement. Coordinates in the input are ground
//! block heights, output in half blocks. A zero mask cuts the stencil at
//! a building, median, railway, bridge approach or the water's edge.
//! The world has an empty perimeter around the mapped region.
use std::collections::VecDeque;

pub(super) const ROAD: u8 = 1;
pub(super) const CROSSING: u8 = 2;
pub(super) const SHOULDER: u8 = 3;
pub(super) const DRIVE: u8 = 4;

fn around(k: usize, s: usize) -> [usize; 4] {
    [k - 1, k + 1, k - s, k + s]
}

// Pin the contiguous turning area and its painted crossings to a
// common elevation. Include asphalt up to three metres past the paint.
// A long procession of touching intersections must still climb the hill.
fn crossings(s: usize, kind: &[u8], cells: &[usize], smooth: &mut [f32]) {
    let mut reach = vec![0u8; kind.len()];
    let mut q = VecDeque::new();
    for &k in cells {
        if kind[k] == CROSSING {
            reach[k] = 4;
            q.push_back(k);
        }
    }
    while let Some(k) = q.pop_front() {
        if reach[k] == 1 {
            continue;
        }
        for j in around(k, s) {
            if reach[j] == 0 && matches!(kind[j], CROSSING | ROAD) {
                reach[j] = reach[k] - 1;
                q.push_back(j);
            }
        }
    }
    let mut group = Vec::new();
    for &k in cells {
        if reach[k] == 0 {
            continue;
        }
        group.clear();
        q.push_back(k);
        reach[k] = 0;
        let (mut lo, mut hi) = (smooth[k], smooth[k]);
        let mut sum = 0.;
        while let Some(i) = q.pop_front() {
            group.push(i);
            sum += f64::from(smooth[i]);
            lo = lo.min(smooth[i]);
            hi = hi.max(smooth[i]);
            for j in around(i, s) {
                if reach[j] > 0 {
                    reach[j] = 0;
                    q.push_back(j);
                }
            }
        }
        if hi - lo < 1.5 && group.len() <= 1850 {
            let landing = (sum / group.len() as f64).round() as f32;
            for &i in &group {
                smooth[i] = landing;
            }
        }
    }
}

pub(super) fn fit(
    s: usize,
    h: &[u8],
    kind: &[u8],
    angle: &[u8],
    controls: impl FnOnce(&[u8], &[u8], &mut [u8]),
) -> Vec<u8> {
    let cells: Vec<usize> = kind
        .iter()
        .enumerate()
        .filter_map(|(i, &t)| (t != 0).then_some(i))
        .collect();
    let mut field = vec![0f32; h.len()];
    for &i in &cells {
        field[i] = f32::from(h[i]);
    }
    // Successive local averages diffuse one-metre rounding noise across
    // bends without mixing disconnected carriageways across a verge.
    let mut next = field.clone();
    for _ in 0..96 {
        for &i in &cells {
            let y = field[i];
            let mut sum = y;
            for j in around(i, s) {
                sum += if kind[j] != 0 && kind[j] != SHOULDER && h[j].abs_diff(h[i]) <= 1 {
                    field[j]
                } else {
                    y
                };
            }
            next[i] = sum * 0.2;
        }
        std::mem::swap(&mut field, &mut next);
    }
    // Sample from one edge of the road to the other, normal to the
    // actual mapped heading, including off-axis streets and turn pockets.
    let normals: Vec<_> = (0..180)
        .map(|a| {
            let (dz, dx) = (a as f32).to_radians().sin_cos();
            (1..=19)
                .map(|r| {
                    (dx * r as f32).round() as isize * s as isize - (dz * r as f32).round() as isize
                })
                .collect::<Vec<_>>()
        })
        .collect();
    for &i in &cells {
        if angle[i] >= 180 || !matches!(kind[i], ROAD | DRIVE) {
            next[i] = field[i];
            continue;
        }
        let mut sum = field[i];
        let mut n = 1;
        for sign in [-1, 1] {
            for &offset in &normals[angle[i] as usize] {
                let j = i.wrapping_add_signed(sign * offset);
                if !matches!(kind.get(j), Some(&ROAD | &DRIVE)) || h[i].abs_diff(h[j]) > 1 {
                    break;
                }
                sum += field[j];
                n += 1;
            }
        }
        next[i] = sum / n as f32;
    }
    crossings(s, kind, &cells, &mut next);
    let mut out = vec![0u8; h.len()];
    for &i in &cells {
        // Keep vehicles on full blocks on long flats. The half-step
        // between two runs is spread over the approach in a later pass.
        let y = next[i].round() as u8;
        out[i] = if h[i].abs_diff(y) <= 1 {
            2 * y
        } else {
            2 * h[i]
        };
    }
    controls(kind, h, &mut out);
    // Carry the curb elevation out from a road, stopping at a door apron.
    for &i in &cells {
        if kind[i] != SHOULDER {
            continue;
        }
        if let Some(j) = around(i, s)
            .into_iter()
            .find(|&j| matches!(kind[j], ROAD | CROSSING | DRIVE))
            && h[i].abs_diff(out[j] / 2) <= 1
        {
            out[i] = out[j];
        }
    }
    // Reject both sides of a proposed cliff. A rejection can expose
    // another conflict in the next row, so check again until stable.
    let mut rejected = Vec::new();
    loop {
        for &i in &cells {
            if out[i] == 2 * h[i] {
                continue;
            }
            if around(i, s).iter().any(|&j| {
                let adjacent = if kind[j] == 0 { h[j] } else { out[j] / 2 };
                (out[i] / 2).abs_diff(adjacent) > 1
            }) {
                rejected.push(i);
            }
        }
        if rejected.is_empty() {
            break;
        }
        for i in rejected.drain(..) {
            out[i] = 2 * h[i];
        }
    }
    // Give each change two independent half-rises. Dividing a full
    // rise with a single slab leaves a dark, near-vertical lip in play.
    let mut band = vec![0u8; kind.len()];
    for &i in &cells {
        if around(i, s).into_iter().any(|j| {
            out[j] == out[i] + 2
                && kind[j] != SHOULDER
                && (kind[i] != CROSSING || kind[j] == CROSSING)
        }) {
            band[i] = 1;
        }
    }
    for d in 1..=3 {
        for &i in &cells {
            if band[i] != 0 {
                continue;
            }
            if around(i, s).into_iter().any(|j| {
                band[j] == d
                    && out[j] == out[i]
                    && (kind[i] != CROSSING || kind[j] == CROSSING)
                    && (kind[i] == SHOULDER || kind[j] != SHOULDER)
            }) {
                band[i] = d + 1;
            }
        }
    }
    for i in cells {
        if band[i] != 0 {
            out[i] += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_diagonal_road_loses_a_single_meter_pothole() {
        let s = 37;
        let mut h = vec![63; s * s];
        let mut kind = vec![0; s * s];
        for i in 5..s - 5 {
            kind[i * s + i - 4..=i * s + i + 4].fill(ROAD);
        }
        h[18 * s + 18] -= 1;
        let levels = fit(s, &h, &kind, &vec![45; h.len()], |_, _, _| {});
        for (i, &level) in levels.iter().enumerate() {
            assert_eq!(level, if kind[i] == ROAD { 126 } else { 0 });
        }
    }

    #[test]
    fn a_shared_curb_cannot_level_two_different_carriageways() {
        let mut kind = [0; 25];
        kind[11..14].copy_from_slice(&[ROAD, SHOULDER, ROAD]);
        let mut h = [62; 25];
        h[12..14].fill(63);
        let out = fit(5, &h, &kind, &[180; 25], |_, _, _| {});
        assert_eq!((out[11], out[13]), (124, 126));
        h[11] = 65;
        h[13] = 65;
        let out = fit(5, &h, &kind, &[180; 25], |_, _, _| {});
        assert_eq!(out[12], 126);
    }

    #[test]
    fn crossing_stays_level_and_approach_rises_in_two_steps() {
        const S: usize = 61;
        let section = |reversed: bool| {
            let mut h = vec![62; S * 9];
            let mut kind = vec![0; h.len()];
            for z in 0..9 {
                for x in 0..S {
                    let k = z * S + if reversed { S - x - 1 } else { x };
                    h[k] += u8::from(x >= 32);
                    if z > 0 && z < 8 && x > 0 && x < S - 1 {
                        kind[k] = if (30..=32).contains(&x) {
                            CROSSING
                        } else {
                            ROAD
                        };
                    }
                }
            }
            let levels = fit(S, &h, &kind, &vec![0; h.len()], |_, _, _| {});
            let mut run = levels[4 * S + 1..5 * S - 1].to_vec();
            if reversed {
                run.reverse();
            }
            run
        };
        let run = section(false);
        assert_eq!(run, section(true));
        assert_eq!((run[0], run[S - 3]), (124, 126));
        assert!(run[29..=31].iter().all(|&h| h == run[29] && h % 2 == 0));
        assert!(run.windows(2).all(|w| w[0] <= w[1] && w[1] - w[0] <= 1));
        // This crossing has only three metres between the paint and
        // the uphill run. Do not extend the fourth slab into the paint.
        assert_eq!(run.iter().filter(|&&y| y == 125).count(), 3);
    }

    #[test]
    fn a_control_cannot_make_a_cliff_against_a_fixed_bank() {
        let mut h = [62; 25];
        h[10] = 61;
        let mut kind = [0; 25];
        kind[11..14].fill(ROAD);
        let out = fit(5, &h, &kind, &[0; 25], |_, _, y| y[11..14].fill(126));
        assert_eq!(out[11] / 2, 62);
    }
}
