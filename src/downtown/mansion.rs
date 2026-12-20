//! Mansion Hill. Local u follows Gilman northeast, v follows Wisconsin southeast.
//! Inverse sampling keeps the diagonal facades closed, even on the narrow bays.
use crate::World;

const BUFF: &str = "smooth_sandstone";
const TRIM: &str = "smooth_quartz";
const IRON: &str = "polished_blackstone_wall";
const GLASS: &str = "gray_stained_glass";
const COPPER: &str = "waxed_weathered_cut_copper";
const BASE: &str = "tuff_bricks";
const LIGHT: &str = "ochre_froglight";

struct Column<'a> {
    w: &'a mut World,
    x: i32,
    z: i32,
    g: i32,
}
impl Column<'_> {
    fn put(&mut self, y: i32, m: &str) {
        self.w.set(self.x, y, self.z, m)
    }
    fn fill(&mut self, a: i32, b: i32, m: &str) {
        for y in a..=b {
            self.put(y, m)
        }
    }
    fn reset(&mut self, base: i32, top: i32) {
        self.fill(self.g.min(base), base, BASE);
        self.fill(base + 1, top, "air");
    }
}

// Signed distance to a rectangular footprint, positive inside.
fn inset(u: i32, v: i32, [l, r, b, f]: [i32; 4]) -> i32 {
    (u - l).min(r - u).min(v - b).min(f - v)
}

pub fn detail(w: &mut World) {
    for (cx, cz, r) in [(290, -715, 70), (455, -688, 23), (487, -647, 23)] {
        for x in cx - r..=cx + r {
            for z in cz - r..=cz + r {
                let (dx, dz) = ((x - cx) as f64, (z - cz) as f64);
                let u = (0.740 * dx - 0.673 * dz).round() as i32;
                let v = (0.673 * dx + 0.740 * dz).round() as i32;
                let g = w.ground(x, z);
                let mut c = Column { w, x, z, g };
                if cx == 290 {
                    edgewater(&mut c, u, v)
                } else {
                    house(&mut c, u, v, cx == 487)
                }
            }
        }
    }
}

// 305772 lidar. Grand Plaza 73, drive 77, Langdon crown 94,
// Wisconsin penthouses 106–111. Keep the Wisconsin Place loop open.
fn edgewater(c: &mut Column, u: i32, v: i32) {
    let west = inset(u, v, [-43, -23, -42, -3]);
    let east = inset(u, v, [15, 46, -19, 47]);
    let plaza = inset(u, v, [-22, 15, -36, 19]);
    let landing = inset(u, v, [15, 28, -33, -19]);
    let nose = (4 - (u + 28).abs().max((v + 40).abs())).max(3 - (u + 29).abs().max((v + 1).abs()));
    let canopy = inset(u, v, [12, 15, 21, 27]);
    if west.max(east).max(plaza).max(landing).max(nose).max(canopy) < -1 {
        return;
    }
    if c.w.get(c.x, 60, c.z) == "water" {
        return;
    }
    let old = west.max(nose) >= 0;
    let new = east >= 0;
    if canopy >= 0 && !new {
        c.reset(77, 125);
        c.put(77, "smooth_stone");
        c.put(81, "polished_deepslate");
        c.put(82, COPPER);
        if u == 12 && matches!(v, 21 | 27) {
            c.fill(78, 80, "quartz_pillar")
        }
        if u == 13 && matches!(v, 22 | 26) {
            c.put(80, LIGHT)
        }
        return;
    }
    if !old && !new && plaza.max(landing) < 0 {
        c.fill(c.g + 1, 125, "air");
        return;
    }
    let mut deck = 73 + ((v - 2).clamp(0, 8) + 1) / 2;
    // Stair along the west retaining wall meets the lakeside walk.
    let stair = (-22..=-18).contains(&u) && v < -12;
    if stair {
        deck = 73 - ((-12 - v) / 2).min(12)
    }
    c.reset(60, 125);
    let rim = plaza.max(landing).max(east).max(west).max(nose) <= 1;
    for y in 61..deck {
        let pane = rim && (y - 61) % 4 < 3 && (u + v * 2).rem_euclid(6) != 0 && !stair;
        c.put(
            y,
            if pane {
                GLASS
            } else if y == deck - 1 || y == 65 || y == 69 {
                "polished_tuff"
            } else {
                BASE
            },
        );
    }
    c.put(
        deck,
        if u % 8 == 0 || v % 8 == 0 {
            "polished_andesite"
        } else {
            "smooth_stone"
        },
    );
    if old || new {
        hotel(c, u, v, deck, old);
        return;
    }
    if stair {
        return;
    }
    if v == -36
        || (v == -33 && u >= 16)
        || (u == 28 && v < -19)
        || (u == -17 && v < -12)
        || (u == -22 && v >= -2)
    {
        c.put(deck + 1, IRON);
        if (u + v).rem_euclid(8) == 0 {
            c.put(deck + 1, "chiseled_tuff_bricks");
            c.fill(deck + 2, deck + 4, IRON);
            c.put(deck + 5, "lantern");
        }
    }
    // Stone-edged lawn, perennial beds and benches framing the open plaza.
    let lawn = inset(u, v, [-11, 4, -26, -5]);
    if lawn >= 0 {
        c.put(
            deck,
            if lawn == 0 {
                "polished_diorite"
            } else {
                "grass_block"
            },
        )
    }
    if matches!(u, -15 | 8) && (-27..=-4).contains(&v) && v.rem_euclid(8) < 5 {
        c.put(deck + 1, "spruce_slab");
    }
    if matches!(u, -17 | 10 | 11)
        && (-28..=15).contains(&v)
        && v.rem_euclid(10) < 6
        && !(u == -17 && v < -12)
    {
        c.put(deck + 1, "flowering_azalea_leaves[persistent=true]");
    }
    if matches!(u, -13 | 6) && matches!(v, -29 | -3 | 12) {
        c.put(deck + 1, "polished_tuff");
        c.fill(deck + 2, deck + 4, IRON);
        c.put(deck + 5, "lantern");
    }
}

fn hotel(c: &mut Column, u: i32, v: i32, deck: i32, old: bool) {
    // The Wisconsin tower steps back from a broad ballroom podium.
    let (l, r, b, f) = if old {
        (-42, -24, -38, -4)
    } else {
        (22, 42, -16, 43)
    };
    let side = (u - l).min(r - u);
    let end = (v - b).min(f - v);
    let d = side.min(end);
    let along = if side < end { v - b } else { u - l };
    let bay = along.rem_euclid(5);
    let pod = if old { deck } else { 84 };
    if !old {
        let depth = inset(u, v, [15, 46, -19, 47]);
        let mullion = if (u - 15).min(46 - u) < (v + 19).min(47 - v) {
            v % 5 == 0
        } else {
            u % 5 == 0
        };
        for y in deck + 1..=pod {
            c.put(
                y,
                if y == pod || y == 80 {
                    "polished_tuff"
                } else if depth >= 2 {
                    if depth == 2 && y % 4 == 3 && (u + v) % 5 == 0 {
                        LIGHT
                    } else {
                        "air"
                    }
                } else if u <= 16 && (22..=26).contains(&v) && y <= 79 {
                    if v == 24 { "dark_oak_planks" } else { GLASS }
                } else if mullion {
                    BUFF
                } else {
                    "light_blue_stained_glass"
                },
            );
        }
        if depth == 0 {
            c.put(85, IRON)
        }
    }
    if d < 0 {
        if old && ((u + 28).abs() <= 3 && v < -38 || (u + 29).abs() <= 3 && v > -4) {
            for y in deck + 1..=90 {
                c.put(y, if (y - 74) % 3 == 2 { BUFF } else { GLASS })
            }
            c.put(91, "polished_deepslate");
        } else if d == -1 || !old && d == -2 {
            let balconies = if old { 73..91 } else { 85..106 };
            for y in balconies.step_by(3) {
                if old || bay != 0 && side < end {
                    c.put(y, "polished_deepslate");
                    c.put(y + 1, IRON);
                }
            }
        }
        // Projecting canopy at the Statehouse entrance.
        if !old && u <= 21 && (20..=28).contains(&v) {
            c.put(81, "polished_deepslate");
            c.put(82, if (22..=26).contains(&v) { COPPER } else { BASE });
            if u == 15 && matches!(v, 20 | 28) {
                c.fill(78, 80, "quartz_pillar")
            }
            if u == 16 && matches!(v, 21 | 27) {
                c.put(80, LIGHT)
            }
        }
        return;
    }
    let top = if old { 94 } else { 106 };
    for y in pod + 1..=top {
        let level = (top - y) % 3;
        let crown = y > top - 4;
        let mat = if y == top {
            "polished_deepslate"
        } else if d >= 2 {
            if level == 0 {
                "smooth_stone"
            } else if d == 2 && bay == 2 && level == 1 && (along + y) % 7 == 0 {
                LIGHT
            } else {
                "air"
            }
        } else if side == end || bay == 0 {
            if crown { "polished_deepslate" } else { BUFF }
        } else if level == 0 {
            if old { TRIM } else { "cut_sandstone" }
        } else if crown || bay <= 2 || old && bay == 3 {
            if crown {
                "light_blue_stained_glass"
            } else {
                GLASS
            }
        } else {
            BUFF
        };
        c.put(y, mat);
    }
    if d == 0 {
        c.put(top + 1, if old { "polished_deepslate_slab" } else { BUFF })
    }
    let pent = if old {
        inset(u, v, [-39, -27, -28, -12])
    } else {
        inset(u, v, [27, 40, -3, 35])
    };
    if pent >= 0 {
        let cap = if old { 97 } else { 111 };
        c.fill(
            top + 1,
            cap - 1,
            if pent == 0 && along % 4 != 0 {
                GLASS
            } else {
                "polished_tuff"
            },
        );
        c.put(
            cap,
            if old {
                "waxed_exposed_cut_copper"
            } else {
                "smooth_stone"
            },
        );
    }
}

// Pierce House (Mansion Hill Inn) fronts Pinckney. Keenan's entrance
// projects toward Gilman. Rotate both into porch coordinates.
fn house(c: &mut Column, u: i32, v: i32, inn: bool) {
    let (a, b, base) = if inn { (v, u, 83) } else { (u, v, 84) };
    let (l, r, rear, front) = if inn {
        (-7, 8, -6, 8)
    } else {
        (-7, 6, -11, 11)
    };
    let side = (a - l).min(r - a);
    let end = (b - rear).min(front - b);
    let main = side.min(end);
    let wing = if inn {
        inset(a, b, [-4, 3, -11, -5])
    } else {
        inset(a, b, [6, 9, -9, -2])
    };
    let tower = if inn {
        -20
    } else {
        inset(a, b, [-2, 2, 8, 13])
    };
    let porch = if inn {
        inset(a, b, [-9, 8, 9, 11]).max(inset(a, b, [-10, -8, -3, 11]))
    } else {
        inset(a, b, [-5, 5, 12, 15])
    };
    let steps = a.abs() <= 2 && b > front && b <= front + 6;
    if main.max(wing).max(tower).max(porch) < -1 && !steps {
        return;
    }
    c.reset(c.g.min(base), 107);
    let stone = if inn { BUFF } else { "packed_mud" };
    let trim = if inn { "cut_sandstone" } else { "mud_bricks" };
    let roof = if inn { COPPER } else { "deepslate_tiles" };
    let facade = main.max(tower);
    let d = facade.max(wing);
    let along = if side < end { b - rear } else { a - l };
    let bay = along.rem_euclid(4);
    if d >= 0 {
        c.fill(c.g.min(base), base, "polished_tuff");
        let eave = if facade < 0 { base + 4 } else { base + 8 };
        let door = a.abs() <= 1 && b >= if inn { 7 } else { 12 };
        for y in base + 1..=eave {
            let h = (y - base - 1) % 4;
            let mat = if door && y <= base + 3 {
                if y == base + 3 {
                    LIGHT
                } else {
                    "dark_oak_planks"
                }
            } else if d >= 2 {
                if h == 3 {
                    "spruce_planks"
                } else if h == 2 && d == 2 && bay == 1 {
                    LIGHT
                } else {
                    "air"
                }
            } else if h == 3 {
                trim
            } else if side == end || bay == 0 {
                stone
            } else if bay == 3 || h == 2 && bay == 2 {
                trim
            } else {
                GLASS
            };
            c.put(y, mat);
        }
        c.put(eave + 1, trim);
        if facade < 0 {
            c.put(eave + 2, roof)
        }
    }
    if facade >= -1 {
        // Projecting bracketed cornice, shallow copper hip or steep mansard.
        if facade == -1 {
            if bay == 0 {
                c.put(base + 8, "sandstone_wall")
            }
            c.put(base + 9, stone);
        }
        let rise = if inn {
            ((facade + 2) / 3).min(2)
        } else {
            (facade + 1).min(3)
        };
        c.fill(base + 10, base + 10 + rise, roof);
        if !inn && (0..=1).contains(&facade) && matches!(bay, 1 | 2) {
            c.put(base + 11, GLASS);
            c.put(base + 12, "waxed_exposed_cut_copper");
        }
    }
    if porch >= 0 && d < 0 {
        c.fill(c.g.min(base), base, BASE);
        c.put(base, "spruce_planks");
        let outer = b == if inn { 11 } else { 15 };
        let post = outer && matches!(a.abs(), 3 | 5 | 8 | 9)
            || inn && a == -10 && matches!(b, -3 | 1 | 5 | 9 | 11);
        if post {
            c.put(base + 1, "chiseled_sandstone");
            c.fill(base + 2, base + 3, if inn { IRON } else { "quartz_pillar" });
        } else if outer && a.abs() > 2 || inn && a == -10 {
            c.put(base + 1, IRON)
        }
        c.put(base + 4, if inn { "dark_oak_planks" } else { stone });
        if outer || inn && a == -10 {
            c.put(base + 5, IRON)
        }
        if b == front + 1 && a.abs() == 2 {
            c.put(base + 3, "lantern[hanging=true]")
        }
    } else if steps && d < 0 {
        let step = (base - (b - front - if inn { 3 } else { 4 }).max(0)).max(c.g);
        c.fill(c.g, step, "polished_tuff");
    }
    // Glazed belvedere and the taller central bay on Gilman.
    let cap = if inn {
        a.abs().max((b - 1).abs())
    } else {
        a.abs().max((b - 10).abs())
    };
    if cap <= 2 {
        c.fill(
            base + 11,
            base + 13,
            if cap == 2 && (a + b) % 2 == 0 {
                stone
            } else {
                GLASS
            },
        );
        c.fill(
            base + 14,
            base + 15 - cap / 2,
            if inn { COPPER } else { "deepslate_tiles" },
        );
        if cap == 0 {
            c.put(base + 16, "lightning_rod")
        }
    }
    if matches!(a, -5 | 4) && matches!(b, -4 | -3) {
        c.fill(base + 9, base + 13, "bricks");
        c.put(base + 14, "brick_slab");
    }
}
