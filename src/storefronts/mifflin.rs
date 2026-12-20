//! Ground-floor tenants of Tuscan Place and the Bassett Warehouse.
//! The outline follows data/ways.jsonl at block centres. Keep the apartments,
//! roof survey and the warehouse's narrow east corner above/around these bays.
use crate::World;

#[derive(Clone, Copy, PartialEq)]
enum Shop {
    Mart,
    Brasa,
    Flowers,
}
use Shop::*;

struct Bay {
    shop: Shop,
    start: i32,
    // First occupied block on each scanline, then depth to the back wall.
    rows: &'static [(i32, i32)],
    door: usize,
}
const BAYS: [Bay; 3] = [
    Bay {
        shop: Mart,
        start: 363,
        rows: &[
            (283, 7),
            (283, 7),
            (284, 7),
            (286, 7),
            (287, 7),
            (288, 7),
            (289, 7),
            (290, 7),
            (291, 7),
        ],
        door: 4,
    },
    Bay {
        shop: Brasa,
        start: 372,
        rows: &[
            (292, 7),
            (293, 7),
            (294, 7),
            (294, 7),
            (293, 7),
            (294, 7),
            (295, 6),
            (296, 5),
            (297, 2),
        ],
        door: 5,
    },
    Bay {
        shop: Flowers,
        start: 70,
        rows: &[
            (396, 7),
            (395, 7),
            (394, 7),
            (393, 7),
            (392, 7),
            (392, 7),
            (391, 6),
            (390, 4),
        ],
        door: 5,
    },
];

impl Bay {
    fn point(&self, i: usize, depth: i32) -> (i32, i32) {
        let along = self.start + i as i32;
        let front = self.rows[i].0;
        if self.shop == Flowers {
            (along, front - depth)
        } else {
            (front + depth, along)
        }
    }

    fn build(&self, w: &mut World) {
        let (x, z) = self.point(self.door, -1);
        let g = w.ground(x, z);
        let floral = self.shop == Flowers;
        let frame = if floral {
            "polished_blackstone"
        } else {
            "dark_oak_planks"
        };
        let pier = if floral { "mud_bricks" } else { "bricks" };
        let facing = if floral { "north" } else { "east" };
        let floor = match self.shop {
            Mart => "smooth_stone",
            Brasa => "terracotta",
            Flowers => "spruce_planks",
        };
        for (i, &(_, back)) in self.rows.iter().enumerate() {
            let end = i == 0 || i + 1 == self.rows.len();
            let entry = i == self.door;
            for d in 0..=back {
                let (x, z) = self.point(i, d);
                w.set(x, g, z, if entry && d == 0 { "bricks" } else { floor });
                // Close exposed steps along the rear of the diagonal rooms.
                let outside = end
                    || d == back
                    || [i - 1, i + 1].into_iter().any(|j| {
                        let (a, b) = self.point(j, self.rows[j].1);
                        if floral { z < b } else { x > a }
                    });
                // Return the glass around the recessed jamb and the two-block
                // step at the north end of the market.
                let reveal = !end
                    && [i - 1, i + 1].into_iter().any(|j| {
                        let (a, b) = self.point(j, i32::from(j == self.door));
                        if floral { z > b } else { x < a }
                    });
                for h in 1..=3 {
                    let material = if end {
                        pier
                    } else if outside {
                        "white_terracotta"
                    } else if entry && d <= 1 {
                        if h == 3 { frame } else { "air" }
                    } else if d == 0 || reveal {
                        if h == 3 && !floral {
                            frame
                        } else if h == 1 && floral {
                            "polished_andesite"
                        } else if i == 2 && !floral {
                            pier
                        } else {
                            "light_blue_stained_glass"
                        }
                    } else {
                        "air"
                    };
                    w.set(x, g + h, z, material);
                }
                w.set(
                    x,
                    g + 4,
                    z,
                    if d == 0 {
                        if floral { frame } else { "bricks" }
                    } else if d == 3 && i % 4 == 0 && !end {
                        "ochre_froglight"
                    } else {
                        "birch_planks"
                    },
                );
            }
            if !floral {
                let (x, z) = self.point(i, -1);
                w.set(x, g + 4, z, "brick_slab");
            }
            if entry {
                let (x, z) = self.point(i, 1);
                let (sx, sz) = self.point(i, -1);
                for h in 1..=3 {
                    w.set(sx, g + h, sz, "air");
                }
                let wood = if floral { "bamboo" } else { "spruce" };
                for (h, half) in [(1, "lower"), (2, "upper")] {
                    w.set(
                        x,
                        g + h,
                        z,
                        &format!("{wood}_door[facing={facing},half={half}]"),
                    );
                }
                w.set(x, g + 3, z, "ochre_froglight");
                continue;
            }
            if end {
                continue;
            }
            let mut furnish = |d, h, block: &str| {
                let (x, z) = self.point(i, d);
                w.set(x, g + h, z, block);
            };
            match self.shop {
                Mart => {
                    furnish(5, 1, "barrel[facing=west]");
                    furnish(5, 2, "bookshelf");
                    if i <= 2 {
                        furnish(2, 1, "polished_andesite");
                        furnish(2, 2, if i == 1 { "melon" } else { "pumpkin" });
                    }
                }
                Brasa => {
                    if i <= 3 {
                        furnish(
                            2,
                            1,
                            [
                                "",
                                "dark_oak_stairs[facing=north]",
                                "oak_fence",
                                "dark_oak_stairs[facing=south]",
                            ][i],
                        );
                        if i == 2 {
                            furnish(2, 2, "white_carpet");
                            furnish(2, 3, "lantern[hanging=true]");
                        }
                    } else if i == 6 {
                        furnish(4, 1, "smoker[facing=west]");
                    }
                }
                Flowers => {
                    furnish(1, 1, "spruce_planks");
                    furnish(
                        1,
                        2,
                        [
                            "",
                            "potted_fern",
                            "potted_white_tulip",
                            "potted_dandelion",
                            "potted_azalea_bush",
                            "",
                            "potted_red_tulip",
                        ][i],
                    );
                    if i == 1 || i == 4 {
                        furnish(2, 3, "hanging_roots");
                    }
                }
            }
        }
        // Align the text with the whole stepped window, clear of its outer corners.
        let y = g as f64;
        match self.shop {
            Mart => w.inscription(
                [286.25, y + 3.28, 368.35],
                [45., 0.],
                [1.88, 1.95],
                "BASSETT FOOD MART",
                "#FFF3D2",
                true,
            ),
            Brasa => w.inscription(
                [293.45, y + 3.24, 377.65],
                [45., 0.],
                [2.05, 2.2],
                "A LA BRASA",
                "#FFD68A",
                true,
            ),
            Flowers => {
                w.inscription(
                    [72.5, y + 2.28, 395.65],
                    [-45., 0.],
                    [1.32, 1.48],
                    "daffodil*parker",
                    "#FFFBF1",
                    true,
                );
                w.inscription(
                    [75.5, y + 3.23, 393.03],
                    [0., 0.],
                    [1.3, 1.4],
                    "544",
                    "#FFF4CB",
                    false,
                );
            }
        }
    }
}

pub fn detail(w: &mut World) {
    for bay in &BAYS {
        bay.build(w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entrances_and_interiors_fit_mapped_shells() {
        let mut used = std::collections::HashSet::new();
        for bay in &BAYS {
            let (x, z) = bay.point(bay.door, 1);
            assert_eq!(
                (x, z),
                match bay.shop {
                    Mart => (288, 367),
                    Brasa => (295, 377),
                    Flowers => (75, 391),
                }
            );
            for (i, &(_, depth)) in bay.rows.iter().enumerate() {
                for d in 0..=depth {
                    assert!(used.insert(bay.point(i, d)));
                }
            }
            for j in [bay.door - 1, bay.door + 1] {
                let (a, b) = bay.point(j, bay.rows[j].1);
                assert!(if bay.shop == Flowers {
                    b <= z - 2
                } else {
                    a >= x + 2
                });
            }
        }
    }
}
