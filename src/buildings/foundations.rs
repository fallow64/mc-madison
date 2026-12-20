//! Houses on the slopes of the isthmus often expose part of their basement.
//! Never excavate for a below-grade entrance on flat ground. We need both
//! a recorded basement and locally low classified ground returns.
use crate::{World, buildings::frontage::face, inside, ix};
type P = (i32, i32);
const DIRS: [P; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const AIR: &str = "air";
const STONE: &str = "stone_bricks";

#[derive(Copy, Clone)]
struct Landing {
    x: i32,
    z: i32,
    a: i32,
    b: i32,
}
impl Landing {
    fn at(self, u: i32, d: i32) -> P {
        (
            self.x + u * self.b + d * self.a,
            self.z - u * self.a + d * self.b,
        )
    }
    fn outside(self, w: &World, u: i32, d: i32) -> Option<i32> {
        let (x, z) = self.at(u, d);
        if !inside(x, z) {
            return None;
        }
        let g = w.ground(x, z);
        let surface = w.get(x, g, z);
        if !matches!(
            surface,
            "grass_block"
                | "moss_block"
                | "gravel"
                | "andesite"
                | "stone"
                | "dirt_path"
                | "polished_andesite"
                | "smooth_stone"
                | "stone_bricks"
        ) {
            return None;
        }
        if (1..=2).any(|i| w.get(x, g + i, z) != AIR) {
            return None;
        }
        Some(g)
    }
    fn depression(self, w: &World, base: i32) -> Option<i32> {
        // Use a pair of observations so one return in a grate cannot
        // turn a flower bed into an entrance. The grid is centimetres.
        let mut count = 0;
        let mut deepest = 0;
        for (u, d) in [(0, 1), (0, 2), (1, 1), (-1, 1)] {
            let (x, z) = self.at(u, d);
            if !inside(x, z) {
                return None;
            }
            let m = i32::from(w.measured[ix(x, z)]);
            if m == 0 {
                continue;
            }
            let drop = 100 * base - m;
            if drop >= 130 {
                count += 1;
            }
            if u == 0 {
                deepest = deepest.max(drop);
            }
        }
        (count >= 2 && (165..=370).contains(&deepest)).then_some(deepest)
    }
    fn build(self, w: &mut World, base: i32, exit: i32) {
        let floor = base - 3;
        let set = |w: &mut World, u, d, y, block: &str| {
            let (x, z) = self.at(u, d);
            w.set(x, y, z, block);
        };
        // A small real room behind the door instead of a hollow facade.
        // Stop at the underside of the ground floor.
        for u in -2i32..=2 {
            for d in -4..=0 {
                set(w, u, d, floor, "smooth_stone");
                let wall = u.abs() == 2 || d == -4 || d == 0;
                for y in floor + 1..base {
                    set(w, u, d, y, if wall { STONE } else { AIR });
                }
                if d == -3 && u.abs() == 1 {
                    set(w, u, d, floor + 1, "barrel[facing=up]");
                }
            }
        }
        set(w, 0, -4, floor + 2, "ochre_froglight");
        for (h, half) in [(1, "lower"), (2, "upper")] {
            set(
                w,
                0,
                0,
                floor + h,
                &format!("spruce_door[facing={},half={half}]", face(-self.a, -self.b)),
            );
        }
        let rise = exit - floor;
        let stair = format!("stone_brick_stairs[facing={}]", face(self.a, self.b));
        for d in 1..=rise + 1 {
            let (x, z) = self.at(0, d);
            let g = w.ground(x, z);
            let h = floor + (d - 1).max(0);
            for y in g.min(floor)..h {
                w.set(x, y, z, STONE);
            }
            for y in h + 1..=g.max(h) + 2 {
                w.set(x, y, z, AIR);
            }
            w.set(x, h, z, if d == 1 { "polished_andesite" } else { &stair });
            w.ground[ix(x, z)] = h as u8;
            for u in [-1, 1] {
                let (x, z) = self.at(u, d);
                let side = w.ground(x, z);
                for y in floor..=side {
                    w.set(
                        x,
                        y,
                        z,
                        if y == side {
                            "polished_andesite"
                        } else {
                            STONE
                        },
                    );
                }
                if d == 1 && side >= floor + 1 {
                    w.set(
                        x,
                        side + 1,
                        z,
                        if u < 0 { "lantern" } else { "potted_fern" },
                    );
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn build(
    w: &mut World,
    cells: &[P],
    depth: &[u8],
    width: usize,
    origin: P,
    base: i32,
    doors: &[(i32, i32, i32, i32)],
    mapped: &[P],
) {
    if cells.len() < 65 || cells.len() > 2600 {
        return;
    }
    let inside_depth = |(x, z): P| {
        let (u, v) = (x - origin.0, z - origin.1);
        if u < 0 || u >= width as i32 || v < 0 {
            return 0;
        }
        depth
            .get(v as usize * width + u as usize)
            .copied()
            .unwrap_or(0)
    };
    let mut best = None;
    let mut wells: Vec<P> = vec![];
    for &(x, z) in cells {
        if inside_depth((x, z)) != 1
            || doors
                .iter()
                .any(|&(a, b, _, _)| (a - x).abs() + (b - z).abs() < 4)
        {
            continue;
        }
        for (a, b) in DIRS {
            let p = Landing { x, z, a, b };
            if inside_depth(p.at(0, 1)) != 0 || inside_depth(p.at(0, -1)) < 2 {
                continue;
            }
            let Some(g) = p.outside(w, 0, 1) else {
                continue;
            };
            if g >= base {
                continue;
            }
            if g <= base - 2
                && w.get(x, base + 2, z).contains("glass")
                && wells
                    .iter()
                    .all(|&(u, v)| (u - x).abs() + (v - z).abs() >= 3)
            {
                wells.push((x, z));
            }
            let Some(drop) = p.depression(w, base) else {
                continue;
            };
            if !(-2..=2).all(|u| (-4..=0).all(|d| inside_depth(p.at(u, d)) >= 1)) {
                continue;
            }
            // Select the shortest staircase which comes out precisely
            // flush with the existing path. Intersections are untouched.
            let Some(rise) = (0..=3).find(|&r| {
                let target = base - 3 + r;
                p.outside(w, 0, r + 2) == Some(target)
                    && (1..=r + 1).all(|d| {
                        (-1..=1).all(|u| {
                            p.outside(w, u, d).is_some_and(|h| {
                                h >= base - 3
                                    && h <= base
                                    && (h - (base - 3 + d - 1)).abs() <= 2
                                    && inside_depth(p.at(u, d)) == 0
                            })
                        })
                    })
            }) else {
                continue;
            };
            let bonus = i32::from(
                mapped
                    .iter()
                    .any(|&(u, v)| (x - u).abs() + (z - v).abs() <= 2),
            ) * 500;
            let score = drop + bonus - 10 * rise;
            if best.is_none_or(|(s, _, _)| s < score) {
                best = Some((score, p, base - 3 + rise));
            }
        }
    }
    for (x, z) in wells {
        if best.is_some_and(|(_, p, _)| (p.x - x).abs() + (p.z - z).abs() <= 4) {
            continue;
        }
        w.set(x, base - 1, z, "gray_stained_glass");
        for (a, b) in DIRS {
            if inside_depth((x + a, z + b)) >= 2 {
                w.set(x + a, base - 1, z, AIR);
                w.set(x + a, base - 2, z, STONE);
                break;
            }
        }
    }
    if let Some((_, p, h)) = best {
        p.build(w, base, h);
        if std::env::var_os("MADISON_PROBES").is_some() {
            eprintln!("WALKOUT {} {} {} {} {}", p.x, base - 3, p.z, p.a, p.b);
        }
    }
}
