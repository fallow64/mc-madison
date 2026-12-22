//! Two small landmarks on the isthmus grid. OSM plan outlines, local
//! lidar tiles 306772 and 305772, photos in references/buildings.tsv.
//! Local u points northeast and v southeast.
use crate::World;

const WHITE: &str = "quartz_bricks";
const TRIM: &str = "smooth_quartz";
const GLASS: &str = "gray_stained_glass";
const BUFF: &str = "smooth_sandstone";
const SLATE: &str = "deepslate_tiles";
const LIGHT: &str = "ochre_froglight";
type Column = [&'static str; 16];

pub fn detail(w: &mut World) {
    for (cx, cz, base, cos, sin, build) in [
        (
            898.66,
            -446.85,
            78,
            0.724,
            0.690,
            lamp as fn(i32, i32) -> Option<Column>,
        ),
        (712.59, -781.50, 64, 0.740, 0.673, gates),
    ] {
        for x in cx as i32 - 13..=cx as i32 + 13 {
            for z in cz as i32 - 13..=cz as i32 + 13 {
                let (dx, dz) = (x as f64 - cx, z as f64 - cz);
                let u = (dx * cos - dz * sin).round() as i32;
                let v = (dx * sin + dz * cos).round() as i32;
                let g = w.ground(x, z);
                if let Some(column) = build(u, v) {
                    for y in g..base {
                        w.set(x, y, z, "tuff_bricks");
                    }
                    for (h, block) in column.into_iter().enumerate() {
                        w.set(x, base + h as i32, z, block);
                    }
                } else if (base == 64 && u.abs() == 6 && (-5..=5).contains(&v)
                    || base == 78 && u == 8 && (2..=4).contains(&v))
                    && matches!(w.get(x, g, z), "grass_block" | "moss_block")
                    && w.get(x, g + 1, z) == "air"
                {
                    w.set(
                        x,
                        g + 1,
                        z,
                        if base == 78 {
                            "flowering_azalea_leaves[persistent=true]"
                        } else {
                            "oak_leaves[persistent=true]"
                        },
                    );
                }
            }
        }
    }
}

// National Register nomination, section 7. Keep the later glazed penthouse.
// Terrace faces Butler, enclosed sun porch faces Mendota. Roof 87, stack 89.
fn lamp(u: i32, v: i32) -> Option<Column> {
    let (a, b) = (u.abs(), v.abs());
    let mut c = ["air"; 16];
    c[0] = "polished_andesite";
    if a <= 5 && b <= 4 {
        let front = u == 5;
        let pier = a == 5 && b == 4;
        let side = b == 4;
        let bay = if front {
            b == 0 || b == 3
        } else if side {
            matches!(a, 1 | 2 | 4)
        } else {
            b == 1 || b == 2
        };
        c[1..=7].fill(WHITE);
        if a < 5 && b < 4 {
            c[2..=3].fill("air");
            c[5..=6].fill("air");
            if u == 0 && b == 2 {
                c[3] = LIGHT;
                c[6] = LIGHT;
            }
        } else if !pier {
            if bay {
                c[1] = "red_terracotta";
                c[2..=3].fill(GLASS);
            } else if front && b == 2 {
                c[2] = "chiseled_quartz_block";
            }
            c[4] = TRIM;
            if (front && b != 2) || (!front && bay) {
                c[5..=6].fill(GLASS);
            }
        }
        if a <= 4 && (-3..=4).contains(&v) {
            c[8] = if a == 4 && v.abs() >= 3 {
                "red_terracotta"
            } else {
                GLASS
            };
            c[9] = "white_terracotta";
        } else {
            c[8] = "smooth_quartz_slab";
        }
        if u == 0 && (0..=1).contains(&v) {
            c[7..=10].fill("bricks");
            c[11] = "brick_slab";
        }
    } else if (-6..-4).contains(&v) && a <= 4 {
        c[1..=3].fill(if a == 4 { "dark_oak_planks" } else { GLASS });
        c[4] = "dark_oak_slab";
        if v == -5 && a <= 2 {
            c[5] = "iron_bars";
        }
    } else if (6..=7).contains(&u) && b <= 4 {
        if (-3..=-2).contains(&v) && u == 6 {
            c[1..=2].fill("dark_oak_planks");
            c[3] = if v == -3 { LIGHT } else { "dark_oak_planks" };
            c[4] = "dark_oak_slab";
        } else if b == 4 && u == 6 {
            c[1..=4].fill(WHITE);
            c[5] = "smooth_quartz_slab";
        } else if u == 6 {
            c[1] = TRIM;
            c[4] = "smooth_quartz_slab";
        } else if b >= 2 {
            c[1] = WHITE;
            c[2] = "smooth_stone_slab";
        } else {
            c[1] = "smooth_stone_slab";
        }
    } else if a == 6 && b <= 4 || b == 5 && a <= 5 {
        // Clear the generic eaves around the terrace.
    } else {
        return None;
    }
    Some(c)
}

// Gates of Heaven, Gorham entrance. Three nave bays between stone pilasters,
// paired oculi on separate gables. Eaves 69–70, ridge 72, front crest 73.
fn gates(u: i32, v: i32) -> Option<Column> {
    let a = u.abs();
    let mut c = ["air"; 16];
    c[0] = "cut_sandstone";
    if a <= 4 && v.abs() <= 6 {
        let top = 8 - (a as usize).div_ceil(2);
        if a == 4 || v.abs() == 6 {
            c[1..top].fill(BUFF);
            if a == 4 && matches!(v.abs(), 0 | 4) || v == 6 && a == 3 {
                c[1] = "cut_sandstone";
                c[2..=4].fill(GLASS);
                c[5] = "chiseled_sandstone";
            }
            if v == 6 {
                c[top] = "cut_sandstone";
                c[top + 1] = "cut_sandstone_slab";
                if a == 0 {
                    c[7] = "blue_stained_glass";
                }
                if a == 1 {
                    c[7] = "chiseled_sandstone";
                }
                if a == 4 {
                    c[6] = "chiseled_sandstone";
                    c[7] = "sandstone_wall";
                }
            } else {
                c[top] = SLATE;
            }
        } else {
            c[top] = SLATE;
            c[top - 1] = "spruce_planks";
            if a == 0 && matches!(v, -3 | 2) {
                c[6] = LIGHT;
            }
            if v == 5 && a == 0 {
                c[7] = LIGHT;
            }
        }
    } else if (7..=8).contains(&v) && a <= 2 {
        let top = 6 - a as usize;
        c[1..top].fill(BUFF);
        c[top] = SLATE;
        if a == 0 {
            c[1..=2].fill("quartz_pillar");
            c[3] = "chiseled_quartz_block";
            c[4] = if v == 7 {
                LIGHT
            } else {
                "light_blue_stained_glass"
            };
        } else if a == 1 {
            c[4] = "chiseled_sandstone";
        }
    } else if a == 5 && v.abs() <= 6 {
        if matches!(v.abs(), 2 | 6) {
            c[1..=4].fill("cut_sandstone");
            c[5] = "chiseled_sandstone";
            c[6] = "sandstone_slab";
        } else {
            c[5] = "deepslate_tile_slab";
        }
    } else if v == 7 && a <= 4 {
        if a == 4 {
            c[1..=5].fill("cut_sandstone");
            c[6] = "sandstone_slab";
        }
    } else {
        return None;
    }
    Some(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn butler_casements_and_stack() {
        let windows: Vec<_> = (-4..=4)
            .filter(|&v| lamp(5, v).unwrap()[5] == GLASS)
            .collect();
        assert_eq!(windows, [-3, -1, 0, 1, 3]);
        assert_eq!(lamp(0, 0).unwrap()[11], "brick_slab");
        assert_eq!(lamp(2, 2).unwrap()[9], "white_terracotta");
    }
    #[test]
    fn gorham_gables_and_side_bays() {
        assert_eq!(gates(0, 6).unwrap()[7], "blue_stained_glass");
        assert_eq!(gates(0, 8).unwrap()[4], "light_blue_stained_glass");
        for u in [-4, 4] {
            let bays: Vec<_> = (-6..=6)
                .filter(|&v| gates(u, v).unwrap()[3] == GLASS)
                .collect();
            assert_eq!(bays, [-4, 0, 4]);
        }
    }
}
