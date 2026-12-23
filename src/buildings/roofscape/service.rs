//! Fill a long gap between surveyed features with a single low service bay.
//! Keep the new equipment below the height of a typical penthouse.
use super::{AIR, Cell, Pad, World, solar};

#[derive(Clone, Copy)]
struct Site {
    center: Cell,
    y: i32,
    span: i32,
}

// Largest clear square ending at each cell, in raster order. A change of
// level, solar cell, occupied block or missing column resets the run. This
// also gives a setback from stepped roof edges and interior courtyards.
fn sites(cells: &[(Cell, i32)]) -> Vec<Site> {
    if cells.len() < 400 {
        return vec![];
    }
    let left = cells.iter().map(|&((x, _), _)| x).min().unwrap();
    let right = cells.iter().map(|&((x, _), _)| x).max().unwrap();
    let width = (right - left + 2) as usize;
    let ((_, top), _) = cells[0];
    let &((_, bottom), _) = cells.last().unwrap();
    let rows = (bottom - top + 2) as usize;
    let mut grid = vec![(0, 0); width * rows];
    let mut choices = vec![];
    for &((x, z), y) in cells {
        let i = (z - top + 1) as usize * width + (x - left + 1) as usize;
        let span = 1 + [i - 1, i - width, i - width - 1]
            .into_iter()
            .map(|j| {
                let (level, n) = grid[j];
                if y == level { n } else { 0 }
            })
            .min()
            .unwrap();
        grid[i] = (y, span);
        if span >= 13 {
            choices.push(Site {
                center: (x - span / 2, z - span / 2),
                y,
                span,
            });
        }
    }
    choices
}

// Call after measured plant and glazing are in place. Bespoke buildings
// supply their own terrace levels in the same z-major order as raster().
pub(crate) fn service(w: &mut World, decks: &[(Cell, i32)], axis: Cell, limit: usize) {
    let panels = solar();
    let clear: Vec<_> = decks
        .iter()
        .copied()
        .filter(|&((x, z), y)| {
            y <= 187
                && matches!(
                    w.get(x, y, z),
                    "gray_concrete"
                        | "light_gray_concrete"
                        | "smooth_stone"
                        | "white_concrete"
                        | "stone"
                        | "gray_terracotta"
                        | "deepslate_tiles"
                )
                && !panels.contains(&(x, z))
                && (1..=4).all(|h| w.get(x, y + h, z) == AIR)
        })
        .collect();
    let choices = sites(&clear);
    let mut used: Vec<Cell> = vec![];
    for _ in 0..limit {
        // Prefer a residual return in a roomy patch. Cap the span bonus
        // so one broad blank wing doesn't monopolize the whole roof.
        let Some(&Site {
            center: (x, z),
            y,
            span,
        }) = choices
            .iter()
            .filter(|s| {
                used.iter()
                    .all(|&(a, b)| (s.center.0 - a).pow(2) + (s.center.1 - b).pow(2) >= 25 * 25)
            })
            .max_by_key(|s| {
                let (x, z) = s.center;
                let relief = w.roof(x, z) - s.y;
                s.span.min(24) + if (1..=3).contains(&relief) { 3 } else { 0 }
            })
        else {
            break;
        };
        let dark = matches!(
            w.get(x, y, z),
            "gray_concrete" | "gray_terracotta" | "deepslate_tiles"
        );
        let path = if dark { "stone" } else { "polished_andesite" };
        let pad = Pad {
            center: (x, z),
            y,
            axis: if used.len().is_multiple_of(2) {
                axis
            } else {
                (-axis.1, axis.0)
            },
        };
        if span >= 16 {
            pad.plenum(w, path);
            // A second coil behind the handler and a short supply elbow.
            for u in -2..=2 {
                pad.put(w, u, -4, 1, "polished_andesite");
                pad.put(
                    w,
                    u,
                    -4,
                    2,
                    if u % 2 == 0 {
                        "waxed_exposed_copper_grate"
                    } else {
                        "smooth_stone_slab"
                    },
                );
            }
            for v in -3..=-2 {
                pad.put(w, 2, v, 1, "smooth_stone_slab");
            }
        } else {
            pad.chiller(w, true, dark);
            // Insulated return to a low intake, beside the service aisle.
            for u in -4..=-3 {
                pad.put(w, u, 0, 1, "smooth_stone_slab");
            }
            pad.put(w, -4, -1, 1, "polished_andesite");
            pad.put(w, -4, -1, 2, "iron_trapdoor");
        }
        // Extend the walk across the equipment bay on broad terraces,
        // leaving the last two blocks at either end undisturbed.
        let half = ((span - 1) / 2 - 2).min(10);
        for u in -half..=half {
            pad.put(w, u, 2, 0, path);
        }
        used.push((x, z));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn service_aisle_keeps_two_blocks_clear_on_a_narrow_wing() {
        let wing = |width| {
            (0..40)
                .flat_map(|z| (0..width).map(move |x| ((x, z), 80)))
                .collect::<Vec<_>>()
        };
        assert!(sites(&wing(12)).is_empty());
        let choices = sites(&wing(13));
        assert_eq!(choices.len(), 28);
        for site in choices {
            let (x, z) = site.center;
            assert_eq!(x, 6);
            assert!((6..=33).contains(&z));
        }
    }

    #[test]
    fn same_level_square_cannot_bridge_a_step_or_obstruction() {
        let cells: Vec<_> = (0..21)
            .flat_map(|z| (-10..=10).map(move |x| ((x, z), 80)))
            .collect();
        let best = sites(&cells).into_iter().max_by_key(|s| s.span).unwrap();
        assert_eq!((best.center, best.span), ((0, 10), 21));
        let mut broken = cells;
        broken.retain(|p| p.0 != (0, 10));
        assert!(sites(&broken).is_empty());
        for ((x, _), y) in &mut broken {
            if *x >= 0 {
                *y += 1;
            }
        }
        broken.push(((0, 10), 81));
        broken.sort_by_key(|&((x, z), _)| (z, x));
        assert!(sites(&broken).is_empty());
    }
}
