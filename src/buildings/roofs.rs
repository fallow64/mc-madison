//! Fit continuous roof planes before constructing the walls. LiDAR returns
//! set the eave and ridge heights; the block lattice only quantizes the last
//! step. Distinct flat roof terraces are preserved by component area.
use crate::World;
type Cell = (i32, i32);
const DIRS: [(i32, i32, &str); 4] = [
    (1, 0, "east"),
    (-1, 0, "west"),
    (0, 1, "south"),
    (0, -1, "north"),
];
pub struct Plan {
    pub heights: Vec<i32>,
    cells: Vec<Cell>,
    origin: Cell,
    width: usize,
    half: Vec<i32>,
    pub pitched: bool,
    overhang: bool,
    attic: bool,
    coping: bool,
}
fn quantile(a: &mut [f64], p: f64) -> f64 {
    *a.select_nth_unstable_by(((a.len() - 1) as f64 * p).round() as usize, f64::total_cmp)
        .1
}
fn idx(p: Cell, origin: Cell, width: usize) -> usize {
    (p.1 - origin.1) as usize * width + (p.0 - origin.0) as usize
}
// Merge small terraces into their nearest substantial neighbor. Seed from
// modes shared by whole wings instead of averaging a low wing into a tower.
fn terraces(cells: &[Cell], h: &[i32], origin: Cell, width: usize, low: i32) -> Vec<i32> {
    let mut count = [0usize; 192];
    for &p in cells {
        count[h[idx(p, origin, width)] as usize] += 1;
    }
    let mut modes = vec![];
    let mut mapped = [0; 192];
    loop {
        let (n, peak) = (1..191)
            .map(|y| (count[y - 1] + 2 * count[y] + count[y + 1], y))
            .max()
            .unwrap();
        if n < ((cells.len() / 100).clamp(12, 70)) && !modes.is_empty() {
            break;
        }
        if n == 0 {
            break;
        }
        let top = peak;
        modes.push(top as i32);
        count[top.saturating_sub(1)..=(top + 1).min(191)].fill(0);
    }
    for (y, m) in mapped.iter_mut().enumerate() {
        *m = (*modes.iter().min_by_key(|&&p| (p - y as i32).abs()).unwrap()).max(low);
    }
    let mut roof = vec![0; h.len()];
    for &p in cells {
        let i = idx(p, origin, width);
        roof[i] = mapped[h[i] as usize];
    }
    // Discard isolated blobs from wires, leaves and mechanical equipment.
    let mut seen = vec![false; h.len()];
    let mut stack = vec![];
    let mut part = vec![];
    let mut border = vec![];
    for &p in cells {
        let i = idx(p, origin, width);
        if seen[i] {
            continue;
        }
        let y = roof[i];
        seen[i] = true;
        stack.push(i);
        part.clear();
        border.clear();
        while let Some(k) = stack.pop() {
            part.push(k);
            for j in [k - 1, k + 1, k - width, k + width] {
                if roof[j] == 0 {
                    continue;
                }
                if roof[j] != y {
                    border.push(roof[j]);
                    continue;
                }
                if !seen[j] {
                    stack.push(j);
                    seen[j] = true;
                }
            }
        }
        if !border.is_empty()
            && (part.len() < (cells.len() / 40).clamp(9, 34)
                || (part.len() < 110 && border.len() > part.len()))
        {
            let mid = border.len() / 2;
            let to = *border.select_nth_unstable(mid).1;
            for &k in &part {
                roof[k] = to
            }
        }
    }
    // A majority filter with empty space masked rounds off single jagged
    // corners but never enlarges the building outline.
    for _ in 0..2 {
        let prev = roof.clone();
        for &p in cells {
            let i = idx(p, origin, width);
            let mut n = [0; 9];
            let mut c = 0;
            for j in [i - width, i, i + width] {
                for &val in &prev[j - 1..=j + 1] {
                    if val != 0 {
                        n[c] = val;
                        c += 1
                    }
                }
            }
            n[..c].sort_unstable();
            roof[i] = n[c / 2];
        }
    }
    roof
}
#[allow(clippy::too_many_arguments)]
pub fn fit(
    cells: &[Cell],
    h: &[i32],
    raw: &[i32],
    origin: Cell,
    width: usize,
    base: i32,
    house: bool,
    shape: &str,
    special: bool,
    angle: f64,
) -> Plan {
    let mut heights = vec![0; h.len()];
    let mut half = vec![0; h.len()];
    // A five metre median can erase a bungalow's ridge, especially when
    // one flank is under trees. Give nearby returns their pitch back, but
    // never let an isolated high return pull the plane up into the canopy.
    // With too little coverage keep the caller's estimated profile intact.
    let measured = house
        && cells.len() <= 5200
        && cells
            .iter()
            .filter(|&&p| {
                let i = idx(p, origin, width);
                raw[i] > 0 && (raw[i] - h[i]).abs() <= 2
            })
            .count()
            * 3
            >= cells.len();
    let samples: Vec<_> = cells
        .iter()
        .enumerate()
        .filter_map(|(j, &p)| {
            let i = idx(p, origin, width);
            if measured && (raw[i] <= 0 || (raw[i] - h[i]).abs() > 2) {
                return None;
            }
            let delta = if measured {
                (raw[i] - h[i]) as f64 * 0.75
            } else {
                0.
            };
            Some((j, h[i] as f64 + delta))
        })
        .collect();
    let mut values: Vec<_> = samples.iter().map(|s| s.1).collect();
    let mid = quantile(&mut values, 0.5);
    let spread = quantile(&mut values, 0.9) - quantile(&mut values, 0.1);
    let named = matches!(
        shape,
        "gabled"
            | "hipped"
            | "pyramidal"
            | "gambrel"
            | "mansard"
            | "double_saltbox"
            | "quadruple_saltbox"
    );
    let mut pitched = false;
    if !special
        && shape != "flat"
        && cells.len() >= 20
        && (named || house || (spread >= 2. && cells.len() < 5200 && mid - (base as f64) < 30.))
    {
        // The projected distances follow the actual street grid, including
        // Madison's diagonals. Fit both ridge directions and a hipped roof.
        let (sin, cos) = angle.sin_cos();
        let uv: Vec<_> = cells
            .iter()
            .map(|&(x, z)| {
                (
                    x as f64 * cos + z as f64 * sin,
                    z as f64 * cos - x as f64 * sin,
                )
            })
            .collect();
        let mut a: Vec<_> = uv.iter().map(|p| p.0).collect();
        let mut b: Vec<_> = uv.iter().map(|p| p.1).collect();
        let (l, r, t, d) = (
            quantile(&mut a, 0.02),
            quantile(&mut a, 0.98),
            quantile(&mut b, 0.02),
            quantile(&mut b, 0.98),
        );
        let stride = (samples.len() / 260).max(1);
        let loss = |rise: &[f64], slope: f64, y: f64| -> f64 {
            samples
                .iter()
                .step_by(stride)
                .map(|&(j, reading)| (reading - y - rise[j] * slope).abs().min(3.))
                .sum::<f64>()
                / samples.len().div_ceil(stride) as f64
        };
        let flat_error = loss(&vec![0.; cells.len()], 0., mid);
        let mut best = f64::INFINITY;
        let mut best_curve = Vec::new();
        for style in 0..3 {
            if (shape == "gabled" && style == 2)
                || (matches!(shape, "hipped" | "pyramidal" | "mansard") && style != 2)
            {
                continue;
            }
            let u = (r - l) / 2.;
            let v = (d - t) / 2.;
            let span = match style {
                0 => v,
                1 => u,
                _ => u.min(v),
            };
            if !(1.0..=38.0).contains(&span) {
                continue;
            }
            let rise: Vec<_> = uv
                .iter()
                .map(|&(x, z)| {
                    let da = (x - l).min(r - x);
                    let db = (z - t).min(d - z);
                    let m = match style {
                        0 => db,
                        1 => da,
                        _ => da.min(db),
                    }
                    .max(0.);
                    if shape == "mansard" || shape == "gambrel" {
                        m.min(2.) + (m - 2.).max(0.) * 0.32
                    } else {
                        m
                    }
                })
                .collect();
            for slope in [0.25, 1. / 3., 0.5, 2. / 3., 0.8, 1.] {
                if !named && slope * span > spread + 2.5 || house && slope * span < 1.4 {
                    continue;
                }
                let mut offsets: Vec<_> = samples
                    .iter()
                    .step_by(stride)
                    .map(|&(j, reading)| reading - slope * rise[j])
                    .collect();
                let min = (base + 3) as f64;
                let y = (quantile(&mut offsets, 0.5) * 2.).round() / 2.;
                let y = y.max(min);
                let score = loss(&rise, slope, y)
                    + if style == 2 { 0.018 } else { 0. }
                    + if span > u.min(v) + 0.5 { 0.06 } else { 0. };
                if score < best {
                    best = score;
                    best_curve = rise
                        .iter()
                        .map(|&v| ((y + slope * v) * 2.).round() as i32)
                        .collect();
                }
            }
        }
        pitched = !best_curve.is_empty()
            && (named
                || (house && spread >= 1. && best < flat_error + 0.12 && best < 1.25)
                || (best < flat_error * 0.66 && best < 1.15));
        if pitched {
            for (&p, v) in cells.iter().zip(best_curve) {
                let i = idx(p, origin, width);
                half[i] = v.clamp(0, 376);
                heights[i] = half[i] / 2;
            }
        }
    }
    if !pitched {
        heights = terraces(cells, h, origin, width, base + 2);
        for (v, &y) in half.iter_mut().zip(&heights) {
            *v = 2 * y;
        }
    }
    Plan {
        heights,
        cells: cells.to_vec(),
        origin,
        width,
        half,
        pitched,
        overhang: pitched && (house || named),
        attic: pitched && house && (95..=470).contains(&cells.len()) && mid - base as f64 >= 4.,
        coping: !special && !pitched && cells.len() > 48,
    }
}

fn tiles(roof: &str) -> (&'static str, &'static str) {
    match roof {
        "bricks" | "terracotta" | "red_terracotta" | "brown_terracotta" => ("bricks", "brick"),
        "deepslate_bricks" => ("deepslate_bricks", "deepslate_brick"),
        "polished_tuff" | "gray_terracotta" => ("polished_tuff", "polished_tuff"),
        "oxidized_copper" | "green_terracotta" => {
            ("waxed_oxidized_cut_copper", "waxed_oxidized_cut_copper")
        }
        "smooth_sandstone" | "sandstone" => ("smooth_sandstone", "smooth_sandstone"),
        "smooth_stone" | "light_gray_concrete" | "stone" | "stone_bricks" => {
            ("stone_bricks", "stone_brick")
        }
        "white_concrete" | "calcite" => ("smooth_quartz", "smooth_quartz"),
        "spruce_planks" => ("spruce_planks", "spruce"),
        _ => ("deepslate_tiles", "deepslate_tile"),
    }
}
/// A window bay is only suitable where a straight run of eave has a
/// continuous plane behind it. Offsets are in blocks along and up the roof.
#[derive(Clone, Copy)]
struct Bay {
    front: Cell,
    uphill: usize,
    sill: i32,
    shed: bool,
}
impl Bay {
    fn at(self, side: i32, depth: i32) -> Cell {
        let (a, b, _) = DIRS[self.uphill];
        (
            self.front.0 + a * depth + b * side,
            self.front.1 + b * depth + a * side,
        )
    }
    fn fits(self, p: &Plan, chimney: Option<(i32, i32, i32)>) -> bool {
        let h = p.level(self.front);
        let extra = i32::from(self.shed);
        // Leave a tile beyond each cheek. Avoid valleys, corners, the
        // ridge itself, chimney flashing and skewed or ragged eaves.
        for side in -2..=2 + extra {
            let mut prev = p.level(self.at(side, -1));
            if prev == 0 || prev > h || p.level(self.at(side, 0)) / 2 != self.sill {
                return false;
            }
            for depth in 0..=4 {
                let (x, z) = self.at(side, depth);
                let n = p.level((x, z));
                if n < prev
                    || n > prev + 2
                    || chimney.is_some_and(|(u, _, v)| (u - x).abs() <= 1 && (v - z).abs() <= 1)
                {
                    return false;
                }
                prev = n;
            }
            if prev < 2 * self.sill + 4 {
                return false;
            }
        }
        true
    }
    fn build(self, w: &mut World, p: &Plan, roof: &str, trim: &str) {
        let (block, material) = tiles(roof);
        let slab = format!("{material}_slab");
        let extra = i32::from(self.shed);
        let y = self.sill;
        for side in -1..=1 + extra {
            let cheek = side < 0 || side > extra;
            let dir = (self.uphill ^ 2) ^ usize::from(side > 0);
            let stair = format!("{material}_stairs[facing={}]", DIRS[dir].2);
            for depth in 0..4 {
                let (x, z) = self.at(side, depth);
                let floor = p.level((x, z)) / 2;
                if floor > y + 1 {
                    break;
                }
                if floor == y {
                    w.set(
                        x,
                        y + 1,
                        z,
                        if cheek {
                            trim
                        } else if depth == 0 {
                            "black_stained_glass"
                        } else {
                            block
                        },
                    );
                }
                if self.shed {
                    if floor == y || w.get(x, y + 2, z) == "air" {
                        w.set(x, y + 2, z, &slab);
                    }
                } else if cheek {
                    w.set(x, y + 2, z, &stair);
                } else {
                    w.set(x, y + 2, z, block);
                    w.set(x, y + 3, z, &slab);
                }
            }
        }
    }
}
impl Plan {
    // A pair of flush roof lights on occasional contemporary houses. Use
    // full courses only, keeping the surrounding courses as the flashing.
    fn skylight(&self, w: &mut World, block: &str, chimney: Option<(i32, i32, i32)>) {
        if !self.attic || (self.origin.0 + 3 * self.origin.1).rem_euclid(4) != 0 {
            return;
        }
        for &(x, z) in &self.cells {
            let h = self.level((x, z));
            let y = h / 2;
            if h % 2 != 0 {
                continue;
            }
            for (a, b) in [(1, 0), (0, 1)] {
                if self.level((x + a, z + b)) != h {
                    continue;
                }
                let up = self.level((x + b, z + a)) - h;
                let down = self.level((x - b, z - a)) - h;
                if up.abs() > 1 || down.abs() > 1 || up == down {
                    continue;
                }
                if (-1..=2).all(|s| {
                    (-1..=1).all(|d| {
                        let (u, v) = (x + s * a + d * b, z + s * b + d * a);
                        (self.level((u, v)) - h).abs() <= 1
                            && !chimney.is_some_and(|(cx, _, cz)| {
                                (cx - u).abs() <= 1 && (cz - v).abs() <= 1
                            })
                    })
                }) && [(x, z), (x + a, z + b)]
                    .iter()
                    .all(|&(u, v)| w.get(u, y, v) == block && w.get(u, y + 1, v) == "air")
                {
                    w.set(x, y, z, "gray_stained_glass");
                    w.set(x + a, y, z + b, "gray_stained_glass");
                    return;
                }
            }
        }
    }
    fn dormer(
        &self,
        toward: Option<Cell>,
        style: &str,
        chimney: Option<(i32, i32, i32)>,
        occupied_attic: bool,
    ) -> Option<Bay> {
        if !self.attic {
            return None;
        }
        let (x, z) = self.origin;
        let seed = (x * 14731 + z * 8527).unsigned_abs();
        let shed = matches!(style, "Bungalow" | "Craftsman");
        if matches!(style, "Ranch" | "Contemporary" | "Bi-Level")
            || (!shed && !occupied_attic && style != "Cape Cod" && seed % 3 != 0)
        {
            return None;
        }
        let (sx, sz) = self
            .cells
            .iter()
            .fold((0, 0), |(sx, sz), &(x, z)| (sx + x, sz + z));
        let center = (sx / self.cells.len() as i32, sz / self.cells.len() as i32);
        let target = toward.unwrap_or(center);
        let mut best = None;
        let mut score = i32::MAX;
        for &front in &self.cells {
            for (uphill, (a, b, _)) in DIRS.into_iter().enumerate() {
                let bay = Bay {
                    front,
                    uphill,
                    sill: self.level(front) / 2,
                    shed,
                };
                if self.level(bay.at(0, -2)) != 0 || self.level(bay.at(0, 4)) < 2 * bay.sill + 4 {
                    continue;
                }
                let offset = (front.0 - center.0) * b + (front.1 - center.1) * a;
                let facing = (target.0 - center.0) * a + (target.1 - center.1) * b;
                let cost = offset.abs() * 3 + facing;
                if cost < score && bay.fits(self, chimney) {
                    best = Some(bay);
                    score = cost;
                }
            }
        }
        best
    }
    fn level(&self, (x, z): Cell) -> i32 {
        let (u, v) = (x - self.origin.0, z - self.origin.1);
        if u < 0 || u as usize >= self.width || v < 0 {
            return 0;
        }
        self.half
            .get(v as usize * self.width + u as usize)
            .copied()
            .unwrap_or(0)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn finish(
        &self,
        w: &mut World,
        roof: &str,
        trim: &str,
        toward: Option<Cell>,
        style: &str,
        chimney: Option<(i32, i32, i32)>,
        occupied_attic: bool,
    ) {
        let dormer = self
            .dormer(toward, style, chimney, occupied_attic)
            .filter(|bay| {
                (-1..=1 + i32::from(bay.shed)).all(|side| {
                    (0..4).all(|depth| {
                        let (x, z) = bay.at(side, depth);
                        (self.level((x, z)) / 2 + 1..=bay.sill + 3).all(|y| w.get(x, y, z) == "air")
                    })
                })
            });
        let (block, material) = tiles(roof);
        let coping = match trim {
            "smooth_sandstone" => "smooth_sandstone_slab",
            "smooth_quartz" => "smooth_quartz_slab",
            _ => "smooth_stone_slab",
        };
        let slab = format!("{material}_slab");
        let stairs = DIRS.map(|(_, _, face)| format!("{material}_stairs[facing={face}]"));
        for &(x, z) in &self.cells {
            let i = idx((x, z), self.origin, self.width);
            let h = self.half[i];
            let y = h / 2;
            let ring = [i + 1, i - 1, i + self.width, i - self.width].map(|j| self.half[j]);
            if !self.pitched {
                if self.coping && ring.iter().any(|&n| h - n >= 4) && w.get(x, y + 1, z) == "air" {
                    w.set(x, y + 1, z, coping)
                }
                continue;
            }
            let mut best = 0;
            for k in 1..4 {
                if ring[k] > ring[best] {
                    best = k
                }
            }
            let rise = ring[best] - h;
            w.set(x, y, z, block);
            // Half-block courses on shallow slopes. Only use a stair when
            // it has one clear uphill direction, never along diagonal ties.
            let cap = if rise >= 2 && ring.iter().filter(|&&n| n == h + rise).count() == 1 {
                Some(&stairs[best])
            } else if h % 2 == 1
                || (rise == 0 && (0..4).any(|k| ring[k] == h - 2 && ring[k ^ 1] < h))
            {
                Some(&slab)
            } else {
                None
            };
            if let Some(tile) = cap
                && w.get(x, y + 1, z) == "air"
            {
                w.set(x, y + 1, z, tile)
            }
            if self.overhang {
                for (j, (a, b, _)) in DIRS.into_iter().enumerate() {
                    // Two walls may share a diagonal eave. Always
                    // extend the higher one, regardless of scan order.
                    if ring[j] != 0
                        || DIRS.iter().any(|&(dx, dz, _)| {
                            let other = (x + a + dx, z + b + dz);
                            (self.level(other), other) > (h, (x, z))
                        })
                        || w.get(x + a, y, z + b) != "air"
                        || w.get(x + a, y + 1, z + b) != "air"
                        || y <= w.ground(x + a, z + b) + 2
                    {
                        continue;
                    }
                    if ring[j ^ 1] >= h + 2 {
                        w.set(x + a, y, z + b, &stairs[j ^ 1]);
                    } else if ring[j ^ 1] > h {
                        w.set(x + a, y, z + b, if h % 2 == 0 { &slab } else { block });
                    } else {
                        w.set(x + a, y, z + b, block);
                        if let Some(tile) = cap {
                            w.set(x + a, y + 1, z + b, tile)
                        }
                    }
                }
            }
        }
        if let Some(bay) = dormer {
            bay.build(w, self, roof, trim)
        } else if matches!(style, "Contemporary" | "Ranch" | "Bi-Level") {
            self.skylight(w, block, chimney)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn mock(n: i32, f: impl Fn(i32, i32) -> i32, house: bool, tag: &str) -> Plan {
        let width = (n + 6) as usize;
        let mut heights = vec![0; width * width];
        let mut cells = vec![];
        for z in 3..n + 3 {
            for x in 3..n + 3 {
                heights[idx((x, z), (0, 0), width)] = f(x - 3, z - 3);
                cells.push((x, z));
            }
        }
        fit(
            &cells,
            &heights,
            &heights,
            (0, 0),
            width,
            61,
            house,
            tag,
            false,
            0.,
        )
    }
    #[test]
    fn flat_roof_rejects_meter_noise() {
        let p = mock(22, |x, z| 80 + (x * 3 + z * 5) % 3 - 1, false, "flat");
        assert!(!p.pitched);
        assert!(p.heights.iter().all(|&y| y == 0 || y == 80));
    }
    #[test]
    fn two_wings_stay_separate() {
        let p = mock(22, |x, _| if x < 9 { 74 } else { 82 }, false, "flat");
        assert!(p.heights.contains(&74) && p.heights.contains(&82));
    }
    #[test]
    fn fits_a_gable() {
        let p = mock(15, |x, _| 70 + x.min(14 - x) / 2, true, "gabled");
        assert!(p.pitched);
        assert!(p.half.iter().any(|h| h % 2 == 1));
    }
    #[test]
    fn obscured_flank_is_not_a_flat_wing() {
        let p = mock(15, |_, _| 70, true, "flat");
        let mut raw = vec![-1; p.half.len()];
        for &(x, z) in &p.cells {
            if x <= 11 {
                raw[idx((x, z), p.origin, p.width)] = 68 + (x - 3).min(17 - x) / 2;
            }
        }
        raw[idx((4, 5), p.origin, p.width)] = 112;
        let g = fit(
            &p.cells, &p.heights, &raw, p.origin, p.width, 61, true, "", false, 0.,
        );
        assert!(g.pitched);
        assert_eq!(g.level((3, 10)), g.level((17, 10)));
        assert!(g.level((10, 10)) >= g.level((3, 10)) + 4);
        assert!(g.level((4, 5)) < 144);
    }
    #[test]
    fn dormer_centers_on_street_side_and_avoids_flue() {
        let p = mock(15, |x, _| 67 + x.min(14 - x), true, "gabled");
        let west = Some((-20, 10));
        let bay = p.dormer(west, "Cape Cod", None, false).unwrap();
        assert_eq!(bay.front, (4, 10));
        let flue = Some((6, 70, 10));
        assert!(!bay.fits(&p, flue));
        assert!(p.dormer(west, "Bungalow", None, false).unwrap().shed);
        assert!(p.dormer(west, "Ranch", None, false).is_none());
        let shallow = mock(15, |x, _| 67 + x.min(14 - x) / 4, true, "gabled");
        assert!(shallow.dormer(west, "Cape Cod", None, false).is_none());
    }
    #[test]
    fn diagonal_gable_stays_level_along_ridge() {
        let mut h = vec![0; 31 * 31];
        let mut cells = vec![];
        for x in 3..28i32 {
            for z in 3..28i32 {
                if (x - z).abs() <= 8 && (x + z - 30).abs() <= 12 {
                    h[idx((x, z), (0, 0), 31)] = 71 - (x - z).abs() / 2;
                    cells.push((x, z));
                }
            }
        }
        let p = fit(
            &cells,
            &h,
            &h,
            (0, 0),
            31,
            61,
            true,
            "",
            false,
            std::f64::consts::FRAC_PI_4,
        );
        assert!(p.pitched);
        assert!((10..=20).all(|x| p.level((x, x)) == p.level((15, 15))));
        assert!(p.level((15, 15)) > p.level((11, 19)) + 4);
        assert!(p.dormer(None, "Cape Cod", None, false).is_none());
        for &(x, z) in &cells {
            for (a, b, _) in DIRS {
                let n = p.level((x + a, z + b));
                assert!(n == 0 || (p.level((x, z)) - n).abs() <= 2);
            }
        }
    }
}
