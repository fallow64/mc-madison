// The halls follow the diagonal blocks, while both ticket lobbies face State.
// Dimensions from ways.jsonl (216 and 201 State), heights from the roof steps.
// Photo references: madisonorpheum.com/plan-your-visit/ and
// pipedreams.org/profile/madison-overture-hall-klais.
use crate::World;
mod foyer;

const LIGHT: &str = "ochre_froglight";
const GOLD: &str = "gold_block";
const CREAM: &str = "smooth_sandstone";
const DARK: &str = "dark_oak_planks";
const MAPLE: &str = "birch_planks";
const WHITE: &str = "smooth_quartz";
const VELVET: &str = "red_wool";

struct Hall {
    modern: bool,
    rear: (i32, i32),
    width: i32,
    stage: i32,
    end: i32,
    balcony: i32,
}

impl Hall {
    // Sample every world column. Simply rotating a grid of blocks would
    // leave holes. Both coordinates here run in half-diagonal steps.
    fn local(&self, x: i32, z: i32) -> (i32, i32) {
        let (i, j) = (x - self.rear.0, z - self.rear.1);
        (if self.modern { i + j } else { -i - j }, i - j)
    }

    fn room(&self, x: i32, z: i32) -> bool {
        let (d, u) = self.local(x, z);
        (0..=self.end).contains(&d) && u.abs() <= self.width
    }

    fn lobby(&self, x: i32, z: i32) -> bool {
        if self.modern {
            let (d, u) = self.local(x, z);
            ((381..=390).contains(&x) && (-204..=-180).contains(&z))
                || ((-50..=0).contains(&d) && u.abs() <= 6)
        } else {
            let east = match z {
                ..=-251 => 384,
                -250..=-242 => 382,
                _ => 381,
            };
            (375..=east).contains(&x) && (-256..=-225).contains(&z)
        }
    }

    fn build(&self, w: &mut World, y: i32) {
        let modern = self.modern;
        let b = self.balcony;
        let trim = if modern { MAPLE } else { GOLD };
        let plaster = if modern { WHITE } else { CREAM };
        for x in self.rear.0 - 50..=self.rear.0 + 50 {
            for z in self.rear.1 - 50..=self.rear.1 + 50 {
                let hall = self.room(x, z);
                if !hall && !self.lobby(x, z) {
                    continue;
                }
                let (d, u) = self.local(x, z);
                let a = u.abs();
                let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|&(i, j)| !self.room(x + i, z + j) && !self.lobby(x + i, z + j));
                let mut put = |h: i32, block: &str| w.set(x, y + h, z, block);
                if !hall {
                    let (step, stairs, door, axis) = if modern {
                        (
                            z + 198,
                            (387..=388).contains(&x),
                            z == -204 && (385..=386).contains(&x),
                            385,
                        )
                    } else {
                        (
                            -242 - z,
                            (380..=381).contains(&x),
                            z == -225 && (377..=379).contains(&x),
                            378,
                        )
                    };
                    let top = if modern { 11 } else { 8 };
                    let bay = z.rem_euclid(5);
                    let runner = (x - axis).abs() <= 1;
                    put(
                        0,
                        if runner {
                            if modern { "cyan_terracotta" } else { VELVET }
                        } else if (x + z) % 2 == 0 {
                            WHITE
                        } else {
                            "polished_andesite"
                        },
                    );
                    for h in 1..top {
                        let block = if edge && !(door && h <= 3) {
                            match (bay, h) {
                                (_, 1) => DARK,
                                (0, 3 | 7) => LIGHT,
                                (0, _) => "quartz_pillar",
                                (_, 2 | 3) if modern => "light_blue_stained_glass",
                                (_, 4) => trim,
                                _ => plaster,
                            }
                        } else if stairs && (1..=b).contains(&step) && h <= step {
                            if h < step {
                                DARK
                            } else if modern {
                                "smooth_quartz_stairs[facing=south]"
                            } else {
                                "dark_oak_stairs[facing=north]"
                            }
                        } else if step > b && h == b {
                            if bay == 0 && runner {
                                LIGHT
                            } else {
                                trim_floor(modern)
                            }
                        } else if step == b + 1 && !stairs && h == b + 1 {
                            "glass_pane"
                        } else {
                            "air"
                        };
                        put(h, block);
                    }
                    put(top, if bay == 0 && runner { LIGHT } else { plaster });
                    // Ticket counter, register and pendant lamps, opposite the stairs.
                    let counter = if modern { 382 } else { 376 };
                    let step = if modern { step - 8 } else { step };
                    if x == counter && (-13..=-6).contains(&step) {
                        put(1, trim_floor(modern));
                        match step {
                            -13 | -6 => put(2, "potted_fern"),
                            -10 => put(2, "polished_blackstone_slab"),
                            _ => (),
                        }
                        if step == -12 || step == -7 {
                            for h in 5..top {
                                put(h, "iron_chain")
                            }
                            put(4, "lantern[hanging=true]");
                        }
                    }
                    continue;
                }
                let top = if modern {
                    match d {
                        0..=20 => 15,
                        21..=35 => 18,
                        _ => 21,
                    }
                } else if d >= 36 {
                    15
                } else {
                    17
                };
                let apron = self.stage - 2 + (a / 6).min(3);
                let lip = if modern {
                    20 + a * a / 75
                } else {
                    15 + a * a / 95
                };
                let aisle = a <= 1 || (a - self.width / 2).abs() <= 1 || a >= self.width - 4;
                let rib = d % 7 == 0;
                let mut ceiling = top - ((a - self.width + 5).max(0) / 2);
                if !modern && d >= 36 {
                    ceiling = 15;
                }
                put(
                    0,
                    if d >= apron {
                        DARK
                    } else if aisle {
                        if modern { "blue_terracotta" } else { VELVET }
                    } else {
                        DARK
                    },
                );
                for h in 1..=top {
                    let block = if edge {
                        if d == self.end && modern {
                            // Klais facade, silver flues in graduated towers.
                            let rank = match a {
                                0..=4 => 15 - a,
                                5..=10 => a + 5,
                                11..=16 => 27 - a,
                                _ => 0,
                            };
                            if a <= 16 && h >= 4 && h <= rank {
                                if h == 4 || h == rank {
                                    LIGHT
                                } else if h == 6 {
                                    "polished_deepslate"
                                } else {
                                    "iron_block"
                                }
                            } else if a % 6 == 0 {
                                "stripped_oak_log"
                            } else {
                                DARK
                            }
                        } else if d >= self.stage + 2 {
                            if modern { MAPLE } else { "black_concrete" }
                        } else if h == b || h == b + 4 || h == ceiling - 1 {
                            trim
                        } else if rib {
                            if h == 3 || h == b + 3 {
                                LIGHT
                            } else {
                                "quartz_pillar"
                            }
                        } else if h <= 2 {
                            DARK
                        } else if modern {
                            if d % 3 == 1 {
                                "stripped_birch_log"
                            } else {
                                MAPLE
                            }
                        } else if (2..=5).contains(&(d % 7)) && h > b + 4 && h < ceiling - 2 {
                            "red_terracotta"
                        } else {
                            plaster
                        }
                    } else if h >= ceiling {
                        if h == ceiling && (rib || a % 7 == 0) {
                            if rib && a % 7 <= 1 {
                                LIGHT
                            } else {
                                trim_floor(modern)
                            }
                        } else {
                            plaster
                        }
                    } else {
                        "air"
                    };
                    put(h, block)
                }
                // Seal the tall room above the two openings into the lower foyer.
                if !edge && (d == 0 || a == self.width) {
                    for h in (if modern { 11 } else { 8 })..ceiling {
                        put(h, plaster)
                    }
                }
                if edge {
                    continue;
                }
                if aisle && d < apron && d % 6 == 0 && (a == 0 || a == 10 || a == 14) {
                    put(0, LIGHT);
                    put(1, if modern { "cyan_carpet" } else { "red_carpet" });
                }
                // Close the risers between successively taller ceiling bays.
                if modern && (d == 21 || d == 36) {
                    for h in ceiling - 3..ceiling {
                        put(h, MAPLE)
                    }
                }
                if !modern && d == 35 {
                    put(15, CREAM);
                    put(16, CREAM)
                }
                if d >= apron {
                    put(
                        1,
                        if d == apron && a % 4 == 0 {
                            LIGHT
                        } else {
                            "oak_planks"
                        },
                    )
                } else if d == apron - 1 && aisle {
                    put(1, "oak_slab")
                }
                let chair = match (modern, u >= 0) {
                    (true, true) => "warped_stairs[facing=west]",
                    (true, false) => "warped_stairs[facing=north]",
                    (false, true) => "red_nether_brick_stairs[facing=south]",
                    (false, false) => "red_nether_brick_stairs[facing=east]",
                };
                if !aisle && d >= 10 && d < apron - 4 && d % 3 == 1 && d != 19 {
                    put(1, chair)
                }
                if d <= lip {
                    put(
                        b,
                        if d == lip {
                            trim
                        } else if rib && aisle {
                            LIGHT
                        } else {
                            trim_floor(modern)
                        },
                    );
                    if d == lip {
                        put(
                            b + 1,
                            if modern {
                                "birch_slab"
                            } else {
                                "chiseled_sandstone"
                            },
                        )
                    } else if d >= 7 && d < lip - 1 && d % 3 == 1 && !aisle {
                        put(b + 1, chair)
                    }
                    if d == lip - 1 {
                        put(b - 1, if a % 4 == 0 { LIGHT } else { plaster })
                    }
                }
                // Deep returns on both sides of the opening. The inner arch
                // curves above the valance.
                let span = if modern { 18 } else { 12 };
                let crown = if modern { 16 } else { 13 - a * a / 42 };
                let portal = d - self.stage;
                if (0..=2).contains(&portal) {
                    for h in 2..ceiling {
                        if a >= span || h >= crown {
                            let line = (a - span).max(h - crown);
                            put(
                                h,
                                match (portal, line) {
                                    (0, 0) if (a < span && a % 4 == 0) || h % 4 == 0 => LIGHT,
                                    (0, 0 | 2) => trim,
                                    (0, 1) => DARK,
                                    (2, _) if !modern => "nether_wart_block",
                                    _ => plaster,
                                },
                            )
                        }
                    }
                }
                if !modern && portal >= 3 {
                    for h in 2..ceiling {
                        if a >= 10 || h >= 11 - (a % 6 - 3).abs() / 2 || d == self.end - 1 {
                            put(
                                h,
                                if (d + a / 2) % 3 == 0 {
                                    "red_terracotta"
                                } else {
                                    VELVET
                                },
                            )
                        }
                    }
                }
                if matches!(portal, -2 | -1) && a < span {
                    let h = if modern { 14 } else { 10 };
                    put(h, "polished_blackstone");
                    if a % 4 == 0 {
                        for k in h + 1..ceiling {
                            put(k, "iron_chain")
                        }
                    }
                    if a % 4 == 0 {
                        put(h - 1, "pearlescent_froglight")
                    }
                }
                if modern {
                    // Staggered desks and conductor's podium below the organ.
                    if matches!(portal, 5 | 9) && a < 15 && a % 4 == 1 {
                        put(
                            2,
                            if u < 0 {
                                "dark_oak_stairs[facing=west]"
                            } else {
                                "dark_oak_stairs[facing=north]"
                            },
                        );
                    }
                    if portal == 1 && a == 1 {
                        put(2, "dark_oak_slab")
                    }
                    if portal == 3 && u == 1 {
                        put(2, "lectern[facing=north]")
                    }
                } else {
                    if portal == 4 && u == 2 {
                        put(2, "dark_oak_slab")
                    }
                    if portal == 2 && u == 0 {
                        put(2, "polished_blackstone_wall");
                        put(3, "polished_blackstone_slab");
                    }
                }
                if !modern {
                    let r = (d - 24).pow(2) + u * u;
                    if r <= 40 {
                        put(
                            ceiling,
                            if !(5..30).contains(&r) {
                                GOLD
                            } else {
                                "chiseled_sandstone"
                            },
                        )
                    }
                    if r == 0 {
                        for h in 12..ceiling {
                            put(h, "iron_chain")
                        }
                        put(11, LIGHT);
                        put(10, "lantern[hanging=true]")
                    }
                    if r <= 10 {
                        put(12, if r >= 8 { LIGHT } else { GOLD })
                    }
                }
            }
        }
    }
}

fn trim_floor(modern: bool) -> &'static str {
    if modern { MAPLE } else { DARK }
}

pub fn detail(w: &mut World) {
    let y = w.ground(378, -222);
    Hall {
        modern: false,
        rear: (395, -261),
        width: 20,
        stage: 36,
        end: 46,
        balcony: 5,
    }
    .build(w, y);
    foyer::orpheum(w, y);
    let y = w.ground(385, -205);
    Hall {
        modern: true,
        rear: (410, -160),
        width: 26,
        stage: 52,
        end: 68,
        balcony: 7,
    }
    .build(w, y);
}
