//! Southeast campus. UW Housing's 2025 exterior photographs and first
//! floor plans, OSM ground outlines and USGS 304771 (April 2024).
//! The older ten-storey tags miss the glazed eleventh floors and the
//! new connections between the two arms of each Johnson Street hall.
use crate::World;
use std::collections::HashSet;

const AIR: &str = "air";
const PALE: &str = "smooth_quartz";
const STONE: &str = "polished_andesite";
const DARK: &str = "polished_deepslate";
const GLASS: &str = "gray_stained_glass";
const BLUE: &str = "light_blue_stained_glass";
const WHITE_LIP: &str = "smooth_quartz_slab";
const LIGHT: &str = "ochre_froglight";
const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

#[derive(Clone, Copy, PartialEq)]
enum Hall {
    Witte,
    Sellery,
    Ogg,
}
use Hall::*;
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Court,
    Podium,
    EastWest,
    NorthSouth,
    Stair,
    Glass,
    Spine,
    Link,
}
use Part::*;
impl Hall {
    fn site(self) -> (i32, i32, i32) {
        match self {
            Witte => (-291, 62, 124),
            Sellery => (-546, 66, 102),
            Ogg => (-549, 64, 225),
        }
    }
    // Two integer shears follow the street grid without duplicate or
    // omitted columns. Invert them for testing the actual four neighbors.
    fn pos(self, u: i32, v: i32) -> (i32, i32) {
        let (x, _, z) = self.site();
        let dz = v + (u + 11).div_euclid(22);
        (x + u - (dz + 11).div_euclid(22), z + dz)
    }
    fn local(self, x: i32, z: i32) -> (i32, i32) {
        let (cx, _, cz) = self.site();
        let u = x - cx + (z - cz + 11).div_euclid(22);
        (u, z - cz - (u + 11).div_euclid(22))
    }
    fn put(self, w: &mut World, u: i32, h: i32, v: i32, b: &str) {
        let (x, z) = self.pos(u, v);
        w.set(x, self.site().1 + h, z, b)
    }
    // Adjacent rectangles intentionally share their last column. The
    // projecting stair or curtain wall takes precedence at a junction.
    #[allow(overlapping_range_endpoints)]
    fn part(self, u: i32, v: i32) -> Part {
        match self {
            Witte => match (u, v) {
                (3..=4, -17..=3) => Spine,
                (5..=16, -16..=2) => Glass,
                (-3..=2, -16..=-4) => Spine,
                (-18..=-2, -9..=-4) | (0..=14, -24..=-15) => Stair,
                (-1..=14, -38..=-34) | (-33..=-31, -34..=-25) | (46..=47, -34..=-25) => Stair,
                (-31..=45, -36..=-23) => EastWest,
                (-22..=-13, 21..=35) | (-7..=0, 25..=35) | (-17..=-10, 53..=55) => Stair,
                (-20..=-7, -8..=52) => NorthSouth,
                (-24..=-4, -23..=20) | (-5..=3, -22..=6) | (-30..=-24, -23..=-20) => Podium,
                _ => Court,
            },
            Sellery => match (u, v) {
                (-12..=-3, 2..=13) | (-6..=-5, 12..=22) => Spine,
                (-4..=8, -10..=21) => Glass,
                (-32..=-5, 6..=19) | (-8..=10, -13..=-3) => Stair,
                (-36..=-33, 4..=19) | (-32..=-23, -28..=-26) | (-32..=-23, 44..=45) => Stair,
                (-34..=-21, -26..=43) => NorthSouth,
                (26..=37, -16..=6) | (63..=64, -12..=-3) => Stair,
                (-8..=62, -14..=-1) => EastWest,
                (-39..=-21, -21..=2)
                | (-21..=21, -20..=3)
                | (-21..=8, 3..=7)
                | (-7..=2, -25..=-19)
                | (9..=12, 3..=7)
                | (9..=10, 7..=9)
                | (9..=26, 0..=3)
                | (-21..=7, 19..=20) => Podium,
                _ => Court,
            },
            Ogg => {
                // The west half of the Dayton-side lounge wing is canted
                // relative to the rest of the hall.
                let tilt = (-u).max(0) / 9;
                match (u, v) {
                    (-44..=-40, -21..=-11) | (48..=52, 6..=18) | (-42..=-38, 12..=22) => Stair,
                    (12..=16, -18..=-8) => Stair,
                    (17..=19, -17..=-11) if (v + 14).abs() + u <= 19 => Stair,
                    (9..=17, -27..=-19) => Glass,
                    (-41..=16, -27..=-8) => EastWest,
                    (4..=7, -7..=4) => Link,
                    (-39..=49, _) if (5 + tilt..=24 + tilt).contains(&v) => EastWest,
                    _ => Court,
                }
            }
        }
    }
    fn height(self, p: Part) -> i32 {
        match p {
            Court => 0,
            Podium => 4,
            Stair if self == Ogg => 24,
            _ if self == Ogg => 20,
            Spine => 40,
            Glass => 37,
            // The wings measure 32 m above grade. Allow one extra block
            // for eleven playable floors with full headroom and a roof.
            _ => 33,
        }
    }
    fn wall(self, p: Part, u: i32, v: i32, h: i32, side: usize) -> &'static str {
        let along = if side < 2 { v } else { u };
        let pier = match self {
            Witte => "smooth_stone",
            Sellery => "light_gray_terracotta",
            Ogg => "polished_granite",
        };
        if h == 0 {
            return STONE;
        }
        if self == Ogg {
            let bay = along.rem_euclid(8);
            if p == Glass || p == Link {
                return if h == 4 || h > 4 && (h - 4) % 3 == 0 {
                    "cyan_terracotta"
                } else if along.rem_euclid(4) == 0 {
                    STONE
                } else {
                    BLUE
                };
            }
            if p == Stair {
                return if (along + 2).rem_euclid(9) == 0 && h % 3 != 1 {
                    GLASS
                } else if h > 20 {
                    "smooth_stone"
                } else {
                    pier
                };
            }
            if h < 4 {
                return if bay == 0 || bay == 5 {
                    "white_terracotta"
                } else {
                    GLASS
                };
            }
            if (h - 4) % 3 == 0 || bay == 0 {
                return pier;
            }
            return match bay {
                1 | 6 => "white_terracotta",
                4 if h % 3 != 2 => "polished_diorite",
                _ => GLASS,
            };
        }
        let band = if self == Witte { PALE } else { "quartz_bricks" };
        if p == Spine {
            return if h >= 36 || along.rem_euclid(12) == 0 {
                pier
            } else {
                "white_terracotta"
            };
        }
        if p == Glass {
            // Continuous glazed south and east faces under a cantilevered
            // cap. A pair of stone blades flanks the lift tower.
            let left = if self == Witte { 5 } else { -4 };
            let end = if self == Witte { 2 } else { 21 };
            // Follow the local faces across raster steps. The short return
            // at a step is still part of the south-facing curtain wall.
            let right = if self == Witte { 16 } else { 8 };
            let south = v == end && u >= left + 2;
            let east = u == right && v >= end - 6;
            if !south && !east {
                return pier;
            }
            if h == 3 {
                return PALE;
            }
            let inset = if south { right - u } else { end - v };
            if h == 36 || inset % 5 == 4 {
                return DARK;
            }
            return if h % 3 == 0 {
                "cyan_terracotta"
            } else if inset % 5 == 0 {
                BLUE
            } else {
                GLASS
            };
        }
        if p == Podium || h <= 2 {
            return if along.rem_euclid(5) == 0 {
                pier
            } else if h >= 3 {
                band
            } else {
                GLASS
            };
        }
        if p == Stair {
            let slit = match self {
                Witte => {
                    matches!(v,29..=30|-31..=-30) && side < 2
                        || matches!(u,6..=8|-14..=-13) && side >= 2
                }
                Sellery => {
                    matches!(u,31..=33|-29..=-27|-18..=-17) && side >= 2
                        || matches!(v,-8..=-7|10..=11) && side < 2
                }
                _ => false,
            };
            return if slit {
                if h % 3 == 2 { GLASS } else { band }
            } else if h >= 30 {
                "white_terracotta"
            } else {
                pier
            };
        }
        if (p == EastWest) == (side < 2) {
            return if h >= 30 { PALE } else { pier };
        }
        let pitch = if self == Witte { 5 } else { 6 };
        let b = along.rem_euclid(pitch);
        if h >= 30 {
            return if h == 30 || b == 0 { DARK } else { GLASS };
        }
        match h % 3 {
            0 | 1 => {
                if along.rem_euclid(2 * pitch) == 0 {
                    "white_terracotta"
                } else {
                    band
                }
            }
            _ if b == 0 => pier,
            _ if b == 1 => "black_stained_glass",
            _ => GLASS,
        }
    }

    fn build(self, w: &mut World, old: &HashSet<(i32, i32)>) {
        let (cx, y, cz) = self.site();
        // Strip the procedural shell and its thin projecting cornices.
        // Where the old outline was larger retain the ground paving.
        for z in cz - 43..=cz + 60 {
            for x in cx - 51..=cx + 69 {
                let (u, v) = self.local(x, z);
                let g = w.ground(x, z);
                if old.contains(&(x, z)) || self.part(u, v) != Court {
                    for h in g.min(y)..=y + 45 {
                        w.set(x, h, z, AIR)
                    }
                    if self.part(u, v) == Court {
                        w.set(x, g, z, "smooth_stone")
                    }
                } else if SIDES.iter().any(|&(a, b)| old.contains(&(x + a, z + b))) {
                    for h in y + 3..=y + 45 {
                        let b = w.get(x, h, z);
                        if b.contains("_slab")
                            || b == "smooth_stone"
                            || b == "polished_andesite"
                            || b == "smooth_sandstone"
                            || b == "white_terracotta"
                            || b == "iron_bars"
                        {
                            w.set(x, h, z, AIR)
                        }
                    }
                }
            }
        }
        for v in -38..=55 {
            for u in -44..=64 {
                let p = self.part(u, v);
                if p == Court {
                    continue;
                }
                let height = self.height(p);
                let (x, z) = self.pos(u, v);
                for h in w.ground(x, z).min(y)..y {
                    w.set(x, h, z, "stone_bricks")
                }
                let neighbor = SIDES.map(|(a, b)| {
                    let (s, t) = self.local(x + a, z + b);
                    self.height(self.part(s, t))
                });
                // At a one-metre raster jog keep the bay grid aligned with
                // the long face, while closing the return against daylight.
                let mut side = if p == EastWest { 2 } else { 0 };
                for k in 0..4 {
                    if neighbor[k] < neighbor[side]
                        || neighbor[k] == neighbor[side]
                            && self.part(u + SIDES[k].0, v + SIDES[k].1) == Court
                            && (p == EastWest && k >= 2 || p == NorthSouth && k < 2)
                    {
                        side = k
                    }
                }
                let lobby = if self == Ogg { 4 } else { 3 };
                for h in 0..height {
                    let floor = h >= lobby
                        && (h - lobby) % 3 == 0
                        && h <= if self == Ogg { 16 } else { 30 }
                        && h < height - 2;
                    let mat = if h == 0 {
                        if neighbor[side] == 0 {
                            STONE
                        } else {
                            "smooth_stone"
                        }
                    } else if h > neighbor[side] {
                        self.wall(p, u, v, h, side)
                    } else if floor || h == height - 1 && height == 4 {
                        if (u + 2).rem_euclid(6) == 0 && v.rem_euclid(6) == 0 {
                            LIGHT
                        } else if p == Glass || p == Link {
                            STONE
                        } else if h <= 4 {
                            "smooth_stone"
                        } else {
                            "oak_planks"
                        }
                    } else if (u + 1).rem_euclid(10) == 0 && v.rem_euclid(8) == 0 {
                        if h == 2 { LIGHT } else { "quartz_pillar" }
                    } else if h > lobby
                        && p != Glass
                        && p != Link
                        && u.rem_euclid(8) == 3
                        && (v + 5).rem_euclid(9) < 4
                    {
                        if (h - lobby) % 3 == 1 {
                            "bookshelf"
                        } else {
                            "white_terracotta"
                        }
                    } else {
                        continue;
                    };
                    w.set(x, y + h, z, mat)
                }
                let rim = neighbor[side] < height;
                w.set(
                    x,
                    y + height,
                    z,
                    if rim {
                        PALE
                    } else if self == Ogg {
                        "light_gray_concrete"
                    } else {
                        "smooth_stone"
                    },
                );
                if rim && p != Podium {
                    w.set(
                        x,
                        y + height + 1,
                        z,
                        if p == Spine {
                            "smooth_quartz_slab"
                        } else {
                            "smooth_stone_slab"
                        },
                    )
                }
            }
        }
        // Continuous shadow lines and recessed glazing. Only project into
        // clear space, so the jogs never bite into a neighboring wing.
        for v in -38..=55 {
            for u in -44..=64 {
                let p = self.part(u, v);
                if p == Court {
                    continue;
                }
                let (x, z) = self.pos(u, v);
                let roof = self.height(p);
                for (a, b) in SIDES {
                    let (s, t) = self.local(x + a, z + b);
                    let next = self.height(self.part(s, t));
                    if next >= roof {
                        continue;
                    }
                    let along = if a == 0 { u } else { v };
                    if p != Spine {
                        w.set(x + a, y + roof, z + b, WHITE_LIP);
                    }
                    if next > 0 {
                        continue;
                    }
                    // In each long wing the desk runs below the sill.
                    // A few drawn shades and reading lights sit behind
                    // the glass, leaving the external bay spacing intact.
                    if p == EastWest && b != 0 || p == NorthSouth && a != 0 {
                        let pitch = match self {
                            Ogg => 8,
                            Sellery => 6,
                            Witte => 5,
                        };
                        let bay = along.rem_euclid(pitch);
                        let (i, j) = (x - a, z - b);
                        let (s, t) = self.local(i, j);
                        if self.part(s, t) == p && (2..=3).contains(&bay) {
                            let (first, last) = if self == Ogg { (4, 16) } else { (3, 30) };
                            for level in (first..=last).step_by(3) {
                                if w.get(i, y + level + 1, j) != AIR
                                    || w.get(i, y + level + 2, j) != AIR
                                {
                                    continue;
                                }
                                let room = (along.div_euclid(pitch) * 7 + level + a * 4 + b)
                                    .rem_euclid(13);
                                if room == 3 {
                                    w.set(i, y + level + 1, j, "white_terracotta");
                                    w.set(i, y + level + 2, j, "white_terracotta");
                                } else {
                                    w.set(
                                        i,
                                        y + level + 1,
                                        j,
                                        if bay == 2 { "bookshelf" } else { "oak_planks" },
                                    );
                                    if bay == 2 && room == 1 {
                                        w.set(i, y + level + 2, j, "potted_fern")
                                    }
                                    if bay == 3 && room == 6 {
                                        w.set(i, y + level + 2, j, "lantern")
                                    }
                                }
                            }
                        }
                    }
                    if self == Ogg && p == EastWest {
                        if along.rem_euclid(8) == 0 {
                            for h in 4..20 {
                                w.set(x + a, y + h, z + b, "smooth_stone")
                            }
                        } else {
                            for h in [4, 7, 10, 13, 16, 19] {
                                w.set(x + a, y + h, z + b, "smooth_quartz_slab[type=top]")
                            }
                        }
                    } else if self != Ogg && (p == EastWest && b != 0 || p == NorthSouth && a != 0)
                    {
                        for h in [3, 30] {
                            w.set(x + a, y + h, z + b, "smooth_quartz_slab[type=top]")
                        }
                    } else if p == Glass && self != Ogg && w.get(x, y + 3, z) == PALE {
                        // The white brow wraps the base. Above it the
                        // spandrels sit flush with the tower glazing.
                        w.set(x + a, y + 3, z + b, "smooth_quartz_slab[type=top]");
                    }
                }
            }
        }
        self.details(w)
    }

    // The paved strip is limited to the landing. Keep the existing
    // sidewalk, trees and artwork beyond the canopy.
    fn doors(self, w: &mut World, u: i32, v: i32, a: i32, b: i32) {
        let face = match (a, b) {
            (1, 0) => "west",
            (-1, 0) => "east",
            (0, 1) => "north",
            _ => "south",
        };
        for s in -2..=3 {
            for d in -3..=3 {
                let i = u + a * d + b * s;
                let j = v + b * d - a * s;
                if d > 0 && self.part(i, j) != Court {
                    continue;
                }
                if d == 0 && self.part(i, j) == Court {
                    continue;
                }
                // Both east vestibules turn a corner inside this rectangle.
                // Keep the return wall and the court beyond it.
                if d < 0 {
                    let (x, z) = self.pos(i, j);
                    if self.part(i, j) == Court
                        || SIDES.iter().any(|&(dx, dz)| {
                            let (s, t) = self.local(x + dx, z + dz);
                            self.part(s, t) == Court
                        })
                    {
                        continue;
                    }
                }
                self.put(w, i, 0, j, if d == 0 { STONE } else { "smooth_stone" });
                for h in 1..=2 {
                    let block = if d == 0 {
                        if s == 0 || s == 1 {
                            AIR
                        } else if s == -2 || s == 3 {
                            DARK
                        } else {
                            BLUE
                        }
                    } else if d == 3 && (s == -2 || s == 3) {
                        STONE
                    } else {
                        AIR
                    };
                    self.put(w, i, h, j, block);
                }
                if d == 0 {
                    self.put(w, i, 3, j, if s == 0 || s == 1 { LIGHT } else { DARK });
                } else if d > 0 {
                    self.put(
                        w,
                        i,
                        3,
                        j,
                        if d == 3 {
                            PALE
                        } else {
                            "smooth_quartz_slab[type=top]"
                        },
                    )
                }
            }
        }
        for s in 0..=1 {
            for (h, half) in [(1, "lower"), (2, "upper")] {
                self.put(
                    w,
                    u + b * s,
                    h,
                    v - a * s,
                    &format!(
                        "dark_oak_door[half={half},hinge={},facing={face}]",
                        if s == 0 { "left" } else { "right" }
                    ),
                )
            }
        }
    }
    fn lounge(self, w: &mut World, u: i32, v: i32) {
        self.reading_nook(w, u, v);
        for a in -2..=2 {
            self.put(w, u + a, 1, v + 3, "stripped_oak_log");
            self.put(w, u + a, 2, v + 3, "smooth_stone_slab");
        }
    }
    fn reading_nook(self, w: &mut World, u: i32, v: i32) {
        for a in -4i32..=4 {
            for b in -3i32..=3 {
                for h in 1..=2 {
                    self.put(w, u + a, h, v + b, AIR)
                }
                if a.abs() < 4 && b.abs() < 3 {
                    self.put(
                        w,
                        u + a,
                        0,
                        v + b,
                        if a.abs() == 3 || b.abs() == 2 {
                            "red_terracotta"
                        } else {
                            "white_terracotta"
                        },
                    )
                }
            }
        }
        for a in -2..=2 {
            self.put(w, u + a, 1, v - 2, "dark_oak_stairs[facing=north]");
            self.put(w, u + a, 3, v + 1, if a % 2 == 0 { LIGHT } else { PALE });
        }
        for a in [-3, 3] {
            self.put(w, u + a, 1, v - 2, "bookshelf");
            self.put(w, u + a, 2, v - 2, "potted_fern")
        }
        for a in -1..=1 {
            self.put(w, u + a, 1, v, "spruce_slab[type=top]")
        }
    }
    fn machine(self, w: &mut World, u: i32, v: i32, base: i32, top: i32, [wide, deep]: [i32; 2]) {
        for a in 0..wide {
            for b in 0..deep {
                let edge = a == 0 || a == wide - 1 || b == 0 || b == deep - 1;
                for h in base + 1..=top {
                    let mat = if h == top {
                        if edge { PALE } else { "smooth_stone" }
                    } else if h == base + 2 && edge && a % 4 != 0 {
                        DARK
                    } else {
                        "light_gray_concrete"
                    };
                    self.put(w, u + a, h, v + b, mat)
                }
                if a % 4 == 2 && b == deep / 2 {
                    self.put(w, u + a, top + 1, v + b, "iron_trapdoor")
                }
            }
        }
    }
    // Run the shared switchback builder inside a reserved ten-metre bay.
    // Its inner landing faces the circulation space between the arms.
    fn flights(self, w: &mut World, u: i32, v: i32) {
        let (x, z) = self.pos(u, v);
        let mut depth = [0; 144];
        let mut heights = [0; 144];
        let mut cells = vec![];
        for j in 1..=10 {
            for i in 1..=10 {
                let p = (x + i - 6, z + j - 6);
                let (a, b) = self.local(p.0, p.1);
                let h = self.height(self.part(a, b));
                if h < 20 {
                    continue;
                }
                cells.push(p);
                let n = (j * 12 + i) as usize;
                depth[n] = i.min(11 - i).min(j.min(11 - j)) as u8;
                heights[n] = self.site().1 + h.min(33);
            }
        }
        crate::buildings::stairwells::fit(
            w,
            &cells,
            &depth,
            &heights,
            12,
            (x - 6, z - 6),
            self.site().1,
            if self == Ogg { 4 } else { 3 },
            3,
            false,
            &[(x, z - 5, 0, -1)],
        );
    }
    fn details(self, w: &mut World) {
        match self {
            Witte => {
                self.machine(w, -19, 22, 33, 34, [7, 12]);
                self.machine(w, -16, -8, 33, 35, [9, 4]);
                self.machine(w, 6, -23, 33, 35, [4, 6]);
                self.lounge(w, -16, -15);
                self.reading_nook(w, 8, -5);
                self.flights(w, -13, 12);
                self.flights(w, 7, -29);
                self.doors(w, -24, -16, -1, 0);
                self.doors(w, -1, 6, 0, 1);
                self.doors(w, 47, -27, 1, 0);
            }
            Sellery => {
                self.machine(w, -31, 7, 33, 36, [16, 11]);
                self.machine(w, -7, -12, 33, 36, [9, 6]);
                self.machine(w, 26, -13, 33, 34, [11, 6]);
                self.lounge(w, -14, -11);
                self.reading_nook(w, 2, 15);
                self.flights(w, -27, -10);
                self.flights(w, 32, -7);
                self.doors(w, -2, -25, 0, -1);
                self.doors(w, 12, 6, 1, 0);
            }
            Ogg => {
                self.machine(w, -39, -19, 20, 23, [5, 5]);
                self.machine(w, 3, -16, 20, 24, [9, 7]);
                self.machine(w, -37, 16, 20, 23, [5, 6]);
                self.machine(w, 43, 13, 20, 23, [5, 5]);
                self.lounge(w, 5, -22);
                self.lounge(w, 24, 14);
                self.flights(w, -25, -17);
                self.flights(w, 35, 14);
                self.doors(w, 17, -23, 1, 0);
                self.doors(w, -27, -27, 0, -1);
                self.doors(w, 37, 5, 0, -1);
            }
        }
    }
}

pub fn detail(w: &mut World) {
    let mut outlines = HashSet::new();
    let mut cuts = vec![];
    for line in std::fs::read_to_string("data/ways.jsonl")
        .unwrap()
        .lines()
        .filter(|line| {
            [
                "Witte Residence Hall",
                "Sellery Residence Hall",
                "Ogg Residence Hall",
            ]
            .iter()
            .any(|name| line.contains(name))
        })
    {
        let mut feature: serde_json::Value = serde_json::from_str(line).unwrap();
        if feature["tags"]["building"] != "dormitory" {
            continue;
        }
        let ring: Vec<[f64; 2]> = serde_json::from_value(feature["points"].take()).unwrap();
        let rings = [ring];
        for z in 65..=260 {
            crate::buildings::raster(&rings, z, &mut cuts);
            for pair in cuts.chunks_exact(2) {
                for x in pair[0]..pair[1] {
                    outlines.insert((x, z));
                }
            }
        }
    }
    for hall in [Witte, Sellery, Ogg] {
        hall.build(w, &outlines)
    }
}
