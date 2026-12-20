//! Langdon Street. Local +u is right as seen from the sidewalk, +v is
//! toward the street. Rounded outlines from ways.jsonl, Y from 305772.grid.
//! Only the exterior and open porches are modelled.
use crate::World;

const WHITE: &str = "smooth_quartz";
const CAP: &str = "smooth_quartz_slab";
const GLASS: &str = "gray_stained_glass";
const STONE: &str = "smooth_sandstone";
const SLATE: &str = "deepslate_tiles";
const TILE: &str = "deepslate_tile_slab";
const WOOD: &str = "dark_oak_planks";

struct Column<'a> {
    world: &'a mut World,
    x: i32,
    z: i32,
    g: i32,
}
impl Column<'_> {
    fn put(&mut self, y: i32, m: &str) {
        self.world.set(self.x, y, self.z, m)
    }
    fn fill(&mut self, a: i32, b: i32, m: &str) {
        for y in a..=b {
            self.put(y, m)
        }
    }
    fn base(&mut self, y: i32) {
        self.fill(self.g.min(y), y, "stone_bricks");
        self.fill(y + 1, 97, "air");
    }
    fn sash(&mut self, y: i32, height: i32, trim: &str) {
        self.put(y - 1, trim);
        self.fill(y, y + height - 1, GLASS);
        self.put(y + height, trim);
    }
    fn garden(&mut self, u: i32, v: i32) {
        if !matches!(
            self.world.get(self.x, self.g, self.z),
            "grass_block" | "dirt" | "coarse_dirt"
        ) {
            return;
        }
        if !matches!(
            self.world.get(self.x, self.g + 1, self.z),
            "air" | "short_grass" | "tall_grass"
        ) {
            return;
        }
        if self.world.get(self.x, self.g + 2, self.z) == "tall_grass" {
            self.put(self.g + 2, "air")
        }
        self.put(
            self.g + 1,
            match (u + v * 3).rem_euclid(9) {
                0 => "oxeye_daisy",
                1 => "allium",
                2 => "flowering_azalea_leaves[persistent=true]",
                _ => "azalea_leaves[persistent=true]",
            },
        );
    }
}

pub fn detail(w: &mut World) {
    // Half-cell alignment across the street and a small depth correction
    // keep one-block doors and porch posts on the diagonal sampling grid.
    for (cx, cz, side, shift, draw) in [
        (
            156,
            -554,
            1,
            -0.1,
            tri_delta as fn(&mut Column<'_>, i32, i32),
        ),
        (226, -539, -1, 0.1, delta_gamma),
        (241, -659, 1, 0.0, phi_gamma_delta),
    ] {
        for x in cx - 28..=cx + 28 {
            for z in cz - 28..=cz + 28 {
                let (dx, dz) = (((x - cx) * side) as f64, ((z - cz) * side) as f64);
                let u = (0.740 * dx - 0.673 * dz).floor() as i32;
                let v = (0.673 * dx + 0.740 * dz + shift).round() as i32;
                let g = w.ground(x, z);
                draw(&mut Column { world: w, x, z, g }, u, v);
            }
        }
    }
    // One sign per fascia, attached along a cardinal face of the diagonal.
    w.sign(
        167,
        84,
        -541,
        "south",
        ["", "Δ Δ Δ", "120", ""],
        "birch",
        "black",
    );
    w.sign(
        219,
        84,
        -547,
        "north",
        ["", "DELTA GAMMA", "", ""],
        "birch",
        "black",
    );
}

// 120. Painted masonry, shallow projecting center, dark shutters and a
// red door beneath a small iron balcony. The fourth bay stops well short
// of the street elevation.
fn tri_delta(c: &mut Column, u: i32, v: i32) {
    let d = u.abs();
    let front = if u > 6 { 5 } else { 14 };
    if (-6..=10).contains(&u) && (-13..=front).contains(&v) {
        c.base(79);
        c.fill(80, 89, "white_concrete");
        c.put(90, "smooth_stone");
        let edge = u == -6 || u == 10 || v == -13 || v == front || (u == 6 && v >= 5);
        if edge {
            c.put(89, WHITE);
            c.put(90, CAP);
            let bay = if v == front || v == -13 {
                u.rem_euclid(4)
            } else {
                (v - 2).rem_euclid(4)
            };
            if bay == 0 {
                for y in [81, 85, 88] {
                    c.sash(y, if y == 88 { 1 } else { 2 }, WHITE)
                }
            }
            if v == 14 && d == 0 {
                c.fill(80, 82, "red_concrete");
                c.put(83, GLASS);
            }
        }
    } else if (15..=18).contains(&v) && d <= 2 {
        let y = if v <= 16 { 79 } else { 78 };
        c.base(y);
        c.put(y, "smooth_stone");
        if v <= 16 {
            c.put(84, WHITE);
            if d == 2 {
                c.fill(80, 83, "quartz_pillar")
            }
            if v == 16 || d == 2 {
                c.put(85, "iron_bars")
            }
        } else if d == 2 {
            c.put(y + 1, "polished_blackstone_wall")
        }
    } else if v == 15 && d <= 6 {
        c.put(89, "smooth_quartz_slab[type=top]");
        if matches!(d, 3 | 5) {
            for y in [81, 85, 88] {
                c.fill(y, (y + 1).min(88), "blackstone")
            }
        }
        c.garden(u, v);
    } else if v == 16 && (3..=6).contains(&d) {
        c.garden(u, v)
    }
}

// 103. A lower cross wing shelters the return of the L-shaped porch.
// The white gabled dormers sit in the slates, above the eaves.
fn delta_gamma(c: &mut Column, u: i32, v: i32) {
    let wing = (-13..=-4).contains(&u) && (-7..=13).contains(&v);
    let main = (-13..=15).contains(&u) && (-5..=6).contains(&v);
    let rear = (7..=15).contains(&u) && (-11..=-6).contains(&v);
    if main || wing || rear {
        c.base(80);
        let cross = if wing { 92 - (u + 8).abs() } else { 0 };
        let ridge = if main { 93 - v.abs() * 4 / 5 } else { 0 };
        let back = if rear { 90 - (u - 11).abs() } else { 0 };
        let top = cross.max(ridge).max(back);
        c.fill(81, top - 1, "end_stone_bricks");
        c.put(top, SLATE);
        c.put(top + 1, TILE);
        let street = v == 6 && u > -4;
        let gable = v == 13;
        let side = (u == -4 && v > 6) || u == -13 || u == 15;
        if street || gable || side || v == -11 || (v == -5 && !wing && u < 7) {
            let axis = if side { v } else { u };
            if axis.rem_euclid(4) == 0 {
                c.sash(82, 2, WHITE);
                if top >= 88 {
                    c.sash(86, 2, WHITE)
                }
            }
            if street && u == 2 {
                c.fill(81, 83, WOOD);
                c.put(84, GLASS)
            }
            if street {
                c.put(88, WHITE)
            }
            if gable && (u + 8).abs() <= 1 {
                c.sash(89, 2, WHITE)
            }
        }
        if (3..=6).contains(&v) && u >= -2 {
            let offset = (u - 1).rem_euclid(4).min((1 - u).rem_euclid(4));
            if offset <= 1 {
                c.fill(top, 91 - offset, WHITE);
                if v == 6 && offset == 0 {
                    c.fill(89, 90, GLASS)
                }
                c.put(92 - offset, TILE);
            }
        }
        if wing && v >= 8 && (v - 10).abs() <= 1 && u >= -6 {
            let offset = (v - 10).abs();
            c.fill(top, 91 - offset, WHITE);
            if u == -4 && offset == 0 {
                c.fill(89, 90, GLASS)
            }
            c.put(92 - offset, TILE);
        }
        if u == -12 && (11..=12).contains(&v) {
            c.fill(87, 94, STONE);
            c.put(95, "sandstone_slab")
        }
    } else if (-3..=4).contains(&u) && (7..=10).contains(&v) {
        c.base(80);
        c.put(80, "smooth_stone");
        c.put(84, WHITE);
        c.put(85, if u >= 0 { CAP } else { TILE });
        if v == 10 && matches!(u, -3 | 0 | 4) {
            c.fill(81, 83, "quartz_pillar")
        }
        if v == 8 && u == 2 {
            c.put(83, "ochre_froglight")
        }
    } else if (u - 2).abs() <= 1 && v == 11 {
        c.base(79);
        c.put(79, "smooth_stone");
    } else if (v == 7 && (5..=14).contains(&u)) || (v == 14 && (-12..=-5).contains(&u)) {
        c.garden(u, v);
    }
}

// 16. Narrow lakeward spine and transverse end ranges. The street roof
// sweeps down behind a square stone portal and a pair of projecting bays.
fn phi_gamma_delta(c: &mut Column, u: i32, v: i32) {
    let end = v.abs() >= 11;
    let left = if v >= 11 {
        -7
    } else if v <= -11 {
        -8
    } else {
        -4
    };
    let right = if v >= 11 { 8 } else { 6 };
    if (left..=right).contains(&u) && v.abs() <= 20 {
        c.base(78);
        let spine = 87 - (u - 1).abs();
        let transverse = if end { 88 - (v.abs() - 14).abs() } else { 0 };
        let top = transverse.max(if v.abs() <= 15 { spine } else { 0 });
        c.fill(79, top - 1, STONE);
        c.put(top, WOOD);
        c.put(top + 1, "dark_oak_slab");
        if u == left || u == right || v.abs() == 20 {
            let axis = if v.abs() == 20 { u } else { v };
            if axis.rem_euclid(5) <= 1 {
                c.sash(79, 2, "sandstone");
                if top >= 85 {
                    c.sash(83, 2, "sandstone")
                }
            }
        }
        if v >= 17 {
            let bay = (u.abs() - 5).abs();
            if bay <= 1 {
                c.fill(79, 85, STONE);
                c.put(86 - bay, WOOD);
                if v == 20 && bay == 0 {
                    for y in [79, 83] {
                        c.sash(y, 2, "sandstone")
                    }
                }
            } else if (-3..=1).contains(&u) {
                c.fill(79, 86, STONE);
                c.put(87, "smooth_sandstone_slab");
                if v == 20 && matches!(u, -2 | 0) {
                    if u == -2 {
                        c.sash(79, 2, "sandstone")
                    } else {
                        c.fill(79, 81, WOOD);
                    }
                    c.sash(83, 2, "sandstone")
                }
            } else if (2..=3).contains(&u) && v <= 19 {
                c.fill(82, 84, WOOD);
                if v == 19 {
                    c.fill(83, 84, GLASS)
                }
                c.put(85, "dark_oak_slab");
            }
        }
        if u == 2 && (15..=16).contains(&v) {
            c.fill(85, 90, "sandstone");
            c.put(91, "sandstone_slab")
        }
    } else if v == 21 && u.abs() <= 1 {
        c.base(78);
        c.put(78, "smooth_stone");
        if u != 0 {
            c.fill(79, 81, "cut_sandstone")
        }
        c.put(82, "chiseled_sandstone");
    } else if (21..=22).contains(&v) && (2..=6).contains(&u.abs()) {
        c.garden(u, v)
    }
}
