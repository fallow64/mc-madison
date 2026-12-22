//! Street wall proportions in metres. Use a single window rhythm on each
//! elevation; dimensions change with the age, material and use of the lot.
use super::Ring;
use super::survey::Site;

/// OSM often inserts extra survey vertices into a straight wall. Remove
/// these only for window layout. The full outline still defines every block.
pub(super) fn elevations(rings: &[Ring]) -> Vec<Ring> {
    rings
        .iter()
        .map(|r| {
            let mut v = r.clone();
            if v.len() < 5 {
                return v;
            }
            v.pop();
            loop {
                if v.len() <= 3 {
                    break;
                }
                let mut remove = None;
                for i in 0..v.len() {
                    let [x, z] = v[i];
                    let [x0, z0] = v[(i + v.len() - 1) % v.len()];
                    let [x1, z1] = v[(i + 1) % v.len()];
                    let (a, b) = (x1 - x0, z1 - z0);
                    let (u, t) = (x - x0, z - z0);
                    let len = a.hypot(b);
                    if len < 0.2 {
                        continue;
                    }
                    let along = (a * u + b * t) / len;
                    if (0.0..=len).contains(&along) && (a * t - b * u).abs() < 0.135 * len {
                        remove = Some(i);
                        break;
                    }
                }
                if let Some(i) = remove {
                    v.remove(i);
                } else {
                    break;
                }
            }
            v.push(v[0]);
            v
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Style {
    Cottage,
    Craftsman,
    Traditional,
    Row,
    Walkup,
    Modern,
    Block,
    Classic,
    Ribbon,
    Glass,
}
impl Style {
    pub(super) fn select(
        site: &Site,
        house: bool,
        row: bool,
        residential: bool,
        history: bool,
        curtain: bool,
        seed: usize,
    ) -> Self {
        use Style::*;
        let lot = &site.parcel;
        if house {
            if row {
                return Row;
            }
            return match lot.style.as_str() {
                "Bungalow" | "Craftsman" | "Ranch" | "Prairie" => Craftsman,
                "Colonial" | "Tudor" | "Cape Cod" | "Farmhouse" => Traditional,
                _ if lot.year > 1930 && lot.year < 1965 && !seed.is_multiple_of(3) => Craftsman,
                _ if history || seed.is_multiple_of(3) => Traditional,
                _ => Cottage,
            };
        }
        if site.photo.design == "ribbon" {
            Ribbon
        } else if curtain {
            Glass
        } else if history || site.photo.design == "heritage" {
            Classic
        } else if residential && (site.photo.design == "balconies" || lot.year >= 1990) {
            Modern
        } else if residential {
            Walkup
        } else {
            Block
        }
    }
    pub(super) fn spacing(self, seed: usize) -> f64 {
        use Style::*;
        let (lo, step) = match self {
            Traditional => (2.95, 0.2),
            Cottage => (3.5, 0.28),
            Craftsman => (4.1, 0.24),
            Row => (3.1, 0.2),
            Walkup => (3.45, 0.38),
            Modern => (4.5, 0.45),
            Block => (4., 0.45),
            Classic => (3.4, 0.4),
            Glass => (5.7, 0.5),
            Ribbon => (8.0, 0.7),
        };
        lo + step * ((seed / 11) % 4) as f64
    }
    pub(super) fn opening(self, bay: f64, step: f64, index: usize, seed: usize) -> f64 {
        use Style::*;
        let group = (index + seed / 5) % 3;
        let radius = match self {
            Traditional => 0.67,
            Cottage if group == 0 => 0.94,
            Cottage => 0.73,
            Craftsman if group != 1 => 1.19,
            Craftsman => 0.84,
            Row => 0.77,
            Walkup if group == 1 => 1.11,
            Walkup => 0.85,
            Modern if group == 0 => 1.5,
            Modern => 1.08,
            Classic => 0.82,
            Block if group == 1 => 1.35,
            Block => 1.04,
            Glass | Ribbon => return 0.5 * bay,
        };
        (radius * step).min((bay * 0.5 - 0.48 * step).max(step * 0.55))
    }
    pub(super) fn sash(self) -> bool {
        matches!(
            self,
            Self::Traditional | Self::Walkup | Self::Row | Self::Cottage | Self::Classic
        )
    }
    // Split longer elevations into groups. On a four-bay wall leave both
    // ends in the primary material. Keep all pieces vertically aligned.
    pub(super) fn panel(self, n: usize, unit: usize, seed: usize) -> bool {
        if n < 5 || unit == 0 || unit + 1 >= n {
            return false;
        }
        match self {
            Self::Modern => (unit + seed / 41) % 5 == 1,
            Self::Block if seed % 3 == 1 => (unit + seed / 41) % 6 == 1,
            Self::Walkup if n > 7 && seed.is_multiple_of(4) => unit == n / 2,
            _ => false,
        }
    }
}

/// Fit to the *cells* on each rasterized wall. Independently testing the
/// real-valued distance to the pier and bay center can lose a whole sash
/// to rounding, particularly on the diagonal streets across the isthmus.
pub(super) struct Sashes {
    pub window: Vec<Option<usize>>,
    eave: i32,
}

impl Sashes {
    pub(super) fn fit(
        rings: &[Ring],
        cells: &[(i32, i32)],
        depth: &[u8],
        heights: &[i32],
        idx: impl Fn(i32, i32) -> usize,
        style: Style,
        seed: usize,
    ) -> Self {
        let count = rings
            .iter()
            .map(|r| r.len().saturating_sub(1))
            .sum::<usize>();
        let mut segments = vec![Vec::new(); count.max(1)];
        let mut edge_heights = vec![];
        let mut window = vec![None; depth.len()];
        for &(x, z) in cells {
            let i = idx(x, z);
            if depth[i] != 1 {
                continue;
            }
            let (segment, (u, length, _, _)) = super::wall_sample(rings, x, z);
            segments[segment].push((u, i, u.min(length - u), x, z));
            edge_heights.push(heights[i]);
        }
        let mut returns = Vec::new();
        for edge in segments.iter_mut().filter(|v| v.len() >= 2) {
            edge.sort_by(|a, b| a.0.total_cmp(&b.0));
            // Respect holes and adjoining building parts. A single-cell
            // return on another wall must never become a sheet of glass.
            for run in edge.chunk_by(|a, b| b.0 - a.0 <= 1.85) {
                if run.len() < 3 {
                    // A staggered front often has a short two-cell bay
                    // between the main wall and a recessed entry. Its
                    // corners have already been assigned to the returns.
                    if let [a, b] = run {
                        let candidate = if a.2 >= b.2 { *a } else { *b };
                        if candidate.2 > 0.8 {
                            returns.push(candidate);
                        }
                    }
                    continue;
                }
                let step = ((run[run.len() - 1].0 - run[0].0) / (run.len() - 1) as f64)
                    .clamp(1., std::f64::consts::SQRT_2);
                Self::layout(run.len(), step, style, seed, |sample, unit| {
                    window[run[sample].1] = Some(unit);
                });
            }
        }
        for (_, i, _, x, z) in returns {
            let near = [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(a, b)| idx(x + a, z + b));
            if near.iter().any(|&j| depth[j] >= 2)
                && (-1..=1).all(|a| (-1..=1).all(|b| window[idx(x + a, z + b)].is_none()))
            {
                window[i] = Some(0);
            }
        }
        let quantile = edge_heights.len() / 4;
        let eave = if edge_heights.is_empty() {
            0
        } else {
            *edge_heights.select_nth_unstable(quantile).1
        };
        Self { window, eave }
    }

    /// Prefer the high parlor only when it fits a complete second story.
    /// At six and nine metres the regular three-metre grid fits exactly.
    pub(super) fn tall_parlor(&self, base: i32) -> bool {
        let h = self.eave - base;
        h >= 7 && h % 3 != 0
    }

    fn layout(n: usize, step: f64, style: Style, seed: usize, mut open: impl FnMut(usize, usize)) {
        if n < 3 {
            return;
        }
        let span = n - 1;
        // Divide an integer number of cells between two solid corners,
        // alternating odd remainders without letting them accumulate.
        let diagonal = step > 1.16;
        let minimum = if diagonal { span.div_ceil(3) } else { 1 };
        let count =
            ((span as f64 * step / style.spacing(seed)).round() as usize).clamp(minimum, span / 2);
        let pier = |j| (j * span + count / 2) / count;
        for j in 0..count {
            let (a, b) = (pier(j), pier(j + 1));
            let between = b - a - 1;
            let radius = style.opening((b - a) as f64 * step, step, j, seed);
            // On a diagonal one skipped sample already leaves almost a
            // metre and a half of opaque wall. On straight walls alternate
            // double casements and narrow single sashes within a group.
            let width = if diagonal {
                between
            } else if radius > 1. || (between == 2 && radius >= 0.8) {
                between.min(2)
            } else {
                between.saturating_sub(1).clamp(1, 2)
            };
            let start = a + 1 + (between - width + seed % 2) / 2;
            for i in start..start + width {
                open(i, j);
            }
        }
    }
}

/// A stable difference between neighboring rooms, shared by both panes
/// of the same window, without repeating a diagonal stripe on every floor.
pub(super) fn room_key(seed: usize, unit: usize, floor: i32) -> usize {
    let mut v = seed as u32
        ^ (unit as u32).wrapping_mul(0x51f15e5)
        ^ (floor as u32).wrapping_mul(0x9e3779b9);
    v = (v ^ (v >> 16)).wrapping_mul(0x7feb352d);
    v = (v ^ (v >> 15)).wrapping_mul(0x846ca68b);
    (v ^ (v >> 16)) as usize
}

pub(super) fn family_glass(window: &str, key: usize) -> &str {
    match (window, key % 17) {
        ("black_stained_glass", 0..=3) => "gray_stained_glass",
        ("gray_stained_glass", 0..=1) => "black_stained_glass",
        ("gray_stained_glass", 2) => "light_gray_stained_glass",
        ("light_blue_stained_glass", 0..=1) => "cyan_stained_glass",
        ("cyan_stained_glass", 0..=1) => "gray_stained_glass",
        _ => window,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn measured_rows_always_retain_their_piers() {
        for n in 3..=60 {
            for style in [
                Style::Traditional,
                Style::Craftsman,
                Style::Cottage,
                Style::Row,
            ] {
                for seed in [6, 17, 43, 91] {
                    for step in [1., 1.117, 1.25, std::f64::consts::SQRT_2] {
                        let mut glass = vec![None; n];
                        Sashes::layout(n, step, style, seed, |i, j| glass[i] = Some(j));
                        assert!(glass[0].is_none() && glass[n - 1].is_none());
                        assert!(glass.iter().any(Option::is_some));
                        assert!(
                            glass
                                .windows(2)
                                .all(|p| p[0].is_none() || p[1].is_none() || p[0] == p[1])
                        );
                        if step > 1.16 {
                            assert!(glass.windows(2).all(|p| p.iter().any(Option::is_some)));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn narrow_upper_storeys_stay_on_the_three_metre_grid() {
        for (h, tall) in [(6, false), (7, true), (8, true), (9, false), (10, true)] {
            assert_eq!(
                Sashes {
                    window: vec![],
                    eave: 61 + h
                }
                .tall_parlor(61),
                tall
            );
        }
    }

    #[test]
    fn keep_true_corners_and_lose_collinear_vertices() {
        let rings = vec![vec![
            [4., 0.02],
            [10., 0.],
            [10., 6.],
            [8., 6.],
            [8., 5.],
            [0., 5.],
            [0., 0.],
            [4., 0.02],
        ]];
        let f = elevations(&rings);
        assert_eq!(f[0].len(), 7);
        assert!(f[0].contains(&[8., 5.]));
        assert_eq!(rings[0].len(), 8);
    }
    #[test]
    fn both_window_rhythm_and_solid_masonry_survive_diagonals() {
        for kind in [
            Style::Cottage,
            Style::Craftsman,
            Style::Traditional,
            Style::Modern,
            Style::Classic,
        ] {
            for step in [1., std::f64::consts::SQRT_2] {
                for i in 0..12 {
                    let bay = kind.spacing(i * 11);
                    let aperture = kind.opening(bay, step, i, 81);
                    assert!(aperture >= 0.5 * step && aperture < bay * 0.5);
                }
            }
        }
    }
}
