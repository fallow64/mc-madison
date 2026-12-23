//! Camp Randall. Dimensions in metres from midfield, positive v toward the Field House.
use crate::World;
use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader},
};

const WHITE: &str = "white_concrete";
const RED: &str = "red_concrete";
const LIT: &str = "sea_lantern";
const LED: &str = "redstone_block";
const FLOOR: &str = "smooth_stone";
const RAIL: &str = "iron_bars";
const DARK: &str = "polished_blackstone";
const STEEL: &str = "polished_andesite";
const GLASS: &str = "gray_stained_glass";
const PRECAST: &str = "white_concrete";
const SILVER: &str = "smooth_stone_slab";

fn shear(a: i32) -> i32 {
    (a as f64 * 0.0275).round() as i32
}
fn footprint() -> HashSet<(i32, i32)> {
    let line = BufReader::new(File::open("data/ways.jsonl").unwrap())
        .lines()
        .map(Result::unwrap)
        .find(|s| {
            s.contains("\"name\":\"Camp Randall Stadium\"") && s.contains("\"leisure\":\"stadium\"")
        })
        .unwrap();
    let poly: serde_json::Value = serde_json::from_str(&line).unwrap();
    let pts: Vec<[f64; 2]> = serde_json::from_value(poly["points"].clone()).unwrap();
    let mut cells = HashSet::new();
    for z in 125..375 {
        let mut cuts = vec![];
        for e in pts.windows(2) {
            let [[a, b], [c, d]] = [e[0], e[1]];
            let h = z as f64;
            if (b > h) != (d > h) {
                cuts.push((a + (h - b) * (c - a) / (d - b)).ceil() as i32);
            }
        }
        cuts.sort_unstable();
        for pair in cuts.chunks_exact(2) {
            cells.extend((pair[0]..pair[1]).map(|x| (x, z)));
        }
    }
    cells
}

// Every feature, including the overhangs, is clipped by the same scan lines.
struct Column<'a> {
    w: &'a mut World,
    x: i32,
    z: i32,
    u: i32,
    v: i32,
    edge: bool,
}
impl Column<'_> {
    fn put(&mut self, y: i32, b: &str) {
        self.w.set(self.x, y, self.z, b)
    }
    fn span(&mut self, lo: i32, hi: i32, b: &str) {
        if lo <= hi {
            let id = self.w.id(b);
            self.w.blocks[crate::ix(self.x, self.z)][lo as usize..=hi as usize].fill(id);
        }
    }
}

// Compact varsity lettering shared by the end zones and video display.
fn word(s: &str, x: i32, y: i32) -> bool {
    if !(0..7).contains(&y) {
        return false;
    }
    let mut left = 0;
    for ch in s.bytes() {
        let rows = match ch {
            b'W' => [17, 17, 17, 21, 21, 31, 10],
            b'I' => [7, 2, 2, 2, 2, 2, 7],
            b'S' => [15, 17, 16, 14, 1, 17, 30],
            b'C' => [15, 17, 16, 16, 16, 17, 15],
            b'O' => [14, 17, 17, 17, 17, 17, 14],
            b'N' => [17, 25, 25, 21, 19, 19, 17],
            b'B' => [30, 17, 17, 30, 17, 17, 30],
            b'A' => [14, 17, 17, 31, 17, 17, 17],
            b'D' => [30, 17, 17, 17, 17, 17, 30],
            b'G' => [15, 16, 16, 23, 17, 17, 14],
            b'E' => [31, 16, 16, 30, 16, 16, 31],
            b'R' => [30, 17, 17, 30, 20, 18, 17],
            _ => [0; 7],
        };
        let width = if ch == b'I' { 3 } else { 5 };
        if (left..left + width).contains(&x) {
            return rows[y as usize] & (1 << (width - 1 - x + left)) != 0;
        }
        left += width + 1;
    }
    false
}

const MOTION: [&str; 9] = [
    "    ###########",
    " ###RR#RRR#RRR#",
    " #RRR#RRR#RRR# ",
    "#RRRR#RRR#RR#  ",
    "##RRRRRRRRR#   ",
    " #RRRRRRRRR#   ",
    "  #RRRR#RR#    ",
    "  #RR## ###    ",
    "   ##          ",
];
fn logo(x: i32, y: i32) -> Option<&'static str> {
    match *MOTION.get(y as usize)?.as_bytes().get(x as usize)? {
        b'#' => Some(WHITE),
        b'R' => Some(RED),
        _ => None,
    }
}

// Opposite conference marks straddle the 25 yard lines.
fn conference(x: i32, y: i32) -> bool {
    const MARK: [&str; 5] = [
        "###  ## ###",
        "#  #  # #  ",
        "###   # # #",
        "#  #  # # #",
        "###  ## ###",
    ];
    MARK.get(y as usize)
        .and_then(|row| row.as_bytes().get(x as usize))
        == Some(&b'#')
}

const LINES: [i32; 10] = [0, 5, 9, 14, 18, 23, 27, 32, 37, 41];

// On vanilla wool the numerals and fine marks are flat text displays.
// A display starts at the centre of its baseline, facing up at pitch -90.
// Group the ticks between neighbouring stripes into one multiline display.
fn paint_marks(w: &mut World) {
    for side in [-1i32, 1] {
        for v in -45i32..=45 {
            let b = v.abs();
            if LINES.contains(&b) {
                continue;
            }
            let z = 264 + v;
            let x = -1583 - shear(v);
            if let Some(i) = [0, 9, 18, 27, 37]
                .iter()
                .position(|&d| (v - side).abs() == d)
            {
                for (offset, digit) in [(0, 5 - i), (-2 * side, 0)] {
                    let baseline = x + side * 17;
                    w.inscription(
                        [baseline as f64 + 0.5, 64.035, (z + offset) as f64 + 0.5],
                        [-90. * side as f32, -90.],
                        [5.3, 8.],
                        &digit.to_string(),
                        "#FFFFFF",
                        false,
                    );
                }
            }
            if v != 45 && !LINES.contains(&(v + 1).abs()) {
                continue;
            }
            let count = (0..4)
                .take_while(|d| !LINES.contains(&(v - d).abs()))
                .count();
            let ticks = vec!["-"; count].join("\n");
            for a in [6, 23] {
                let u = a * side;
                w.inscription(
                    [(x + u) as f64 + 0.5, 64.035, (z + shear(u)) as f64 + 1.],
                    [0., -90.],
                    [4.2, 4.],
                    &ticks,
                    "#FFFFFF",
                    false,
                );
            }
        }
    }
}

fn field(c: &mut Column, t: &[String]) {
    let (u, v) = (c.u, c.v);
    let (a, b) = (u.abs(), v.abs());
    let mut k = 12;
    if a <= 24 && b < 46 {
        if LINES.contains(&b) {
            k = 13
        } else if a == 6 || a == 23 {
            k = 14
        }
        for (i, line) in [0i32, 9, 18, 27, 37].into_iter().enumerate() {
            let offset = (v - line * v.signum()) * u.signum();
            if a == 16 && offset.abs() == 1 {
                k = if u > 0 { 6 } else { 0 } + if offset > 0 { 5 - i } else { 0 };
            }
        }
    }
    let paint = if (a == 25 && b <= 56) || (b == 56 && a <= 25) || (a <= 24 && b == 46) {
        WHITE
    } else if a <= 24 && (47..=55).contains(&b) {
        if word("WISCONSIN", 24 - u * v.signum(), 51 - b) {
            WHITE
        } else {
            RED
        }
    } else if let Some(color) = logo(v + 7, 4 - u) {
        color
    } else if (u * v > 0 && conference(28 - v * u.signum(), a - 10))
        || (matches!(a, 27 | 31) && b <= 30)
        || (b == 30 && (27..=31).contains(&a))
    {
        WHITE
    } else if (27..=31).contains(&a) && b <= 29 {
        "light_gray_concrete"
    } else if a >= 31 && b < 42 {
        RED
    } else {
        &t[k]
    };
    c.put(63, paint);
    // Offset alternate rows to soften the diamond pattern of block light.
    // Keep the wash below the crossbars and clear of the sideline equipment.
    if b <= 56 && v % 4 == 0 {
        if a <= 24 && (u + v / 2) % 4 == 0 {
            c.put(65, "light[level=15]");
        } else if a == 30 && b <= 40 {
            c.put(65, "light[level=12]");
        }
    }
    if b == 55 && a <= 3 {
        c.put(67, "yellow_concrete")
    }
    if b == 55 && a == 3 {
        c.span(68, 76, "yellow_concrete");
        c.put(77, "red_carpet")
    }
    if b == 57 && a == 0 {
        c.span(64, 65, RED);
        c.span(66, 67, "yellow_concrete")
    }
    if b == 56 && a == 0 {
        c.put(67, "yellow_concrete")
    }
    if a == 25 && (b == 46 || b == 55) {
        c.put(64, "orange_candle")
    }
    if a == 30 && (4..=24).contains(&b) && b % 8 != 0 {
        c.put(64, "quartz_slab")
    }
    if a == 28 && [8, 18, 27].contains(&b) {
        c.put(64, "orange_concrete");
        c.put(65, "white_carpet")
    }
}

// A radial aisle fans out with each row on the turns. There are six sections
// per quadrant, with a straight portion between the two 37 m tangent points.
fn geometry(u: i32, v: i32) -> (i32, i32, f64) {
    let (a, b) = (u.abs(), v.abs());
    let end = (b - 37).max(0) as f64;
    let r = end.hypot(a as f64);
    let angle = end.atan2(a as f64);
    let along = if b <= 37 {
        b as f64 + 7.5
    } else {
        45. + angle * 180. / std::f64::consts::PI
    };
    let gap = (along - (along / 15.).round() * 15.).abs();
    (r.round() as i32, gap.floor() as i32, angle)
}

fn benches(c: &mut Column, row: i32, top: i32, aisle: i32, red: i32) {
    let (u, v) = (c.u, c.v);
    let h = (u * 461 + v * 307 + u * v * 109 + row * 239).rem_euclid(101);
    let cluster = (u.div_euclid(4) * 13 + v.div_euclid(3) * 19).rem_euclid(33);
    c.put(
        top,
        if aisle == 0 {
            if row % 7 == 0 { LIT } else { "stone" }
        } else {
            FLOOR
        },
    );
    if aisle > 0 {
        let seat = if h + cluster < red {
            if row % 2 == 0 {
                "red_nether_brick_slab"
            } else {
                RED
            }
        } else if row % 2 == 0 {
            SILVER
        } else {
            "light_gray_concrete"
        };
        c.put(top + 1, seat);
    }
}

// Lower bowl, including walk-through vomitories at the main concourse level.
fn lower(c: &mut Column, r: i32, gap: i32, angle: f64) {
    let (u, v) = (c.u, c.v);
    let a = u.abs();
    let north = v < 0 && angle > 0.94;
    let west = u < 0 && !north;
    let rim = if north {
        86
    } else if west {
        76
    } else {
        79
    };
    let tunnel = v < 0 && a <= 3 || v.abs() <= 2 && u > 0;
    let deck = if west {
        71
    } else if north {
        65
    } else {
        63
    };
    // The main floor rises from the plaza. Leave the field-level service
    // routes open beneath it, through the centre of the north and east stands.
    let grade = (71 - (r - 74).max(0)).max(deck);
    if r >= 48 {
        c.span(62, if tunnel { 63 } else { grade - 1 }, "stone");
        c.put(if tunnel { 63 } else { grade }, FLOOR);
        if tunnel {
            c.put(grade.max(68), STEEL)
        }
    }
    if r <= rim {
        let row = r - 33;
        let top = 65 + (row * 2 + 2) / 5;
        let portal = gap <= 1 && (48..=59).contains(&r);
        let cross = row == 14 || row == 15 || r >= rim - 1;
        if r < 48 {
            c.span(63, top - 1, STEEL)
        } else if !portal {
            c.span(
                (top - 2).max(71),
                top - 1,
                if r % 8 == 0 && gap == 5 { LIT } else { STEEL },
            );
        }
        if r == 33 {
            c.span(64, 65, if gap <= 1 { STEEL } else { RED });
            c.put(66, RAIL);
        } else if portal {
            c.put(71, if r == 56 { LIT } else { FLOOR });
        } else {
            let density = if north {
                0
            } else if v > 52 {
                38
            } else if west {
                85
            } else {
                66
            };
            benches(c, row, top, if cross { 0 } else { gap }, density);
            if gap == 2 && (49..=59).contains(&r) {
                c.span(72, top, WHITE);
                c.put(top + 1, RAIL);
            }
            if r == rim {
                c.put(top + 1, RAIL)
            }
        }
        if tunnel {
            c.put(63, FLOOR);
            c.span(64, 68, "air");
            if r >= 40 {
                c.put(69, if r % 6 == 0 { LIT } else { STEEL })
            }
        }
        if (v < 0 && a == 4 || u > 0 && v.abs() == 3) && r >= 39 {
            c.span(64, 69, if r % 5 == 0 { WHITE } else { RED })
        }
        if r >= 62 && r % 9 <= 1 && gap >= 6 {
            c.span(72, top - 2, STEEL);
            c.put(74, RED);
        }
    }
    if r == 67 && v.abs() <= 32 && (v.abs() == 15 || v.abs() == 30) {
        let menu = if v < 0 {
            ["BADGER BITES", "Bratwurst", "Cheese curds", "Pretzels"]
        } else {
            ["ON, WISCONSIN!", "Popcorn", "Lemonade", "Hot chocolate"]
        };
        c.w.sign(
            c.x,
            75,
            c.z,
            if u < 0 { "east" } else { "west" },
            menu,
            "dark_oak",
            "white",
        );
    }
    if (68..=71).contains(&r) && gap >= 4 {
        c.put(76, DARK);
        if r == 68 {
            c.put(72, STEEL);
            c.put(75, RED);
            if gap == 4 {
                c.span(73, 74, WHITE)
            }
        } else if r == 71 {
            c.span(72, 75, "bricks")
        } else {
            c.put(75, if gap == 6 { LIT } else { WHITE })
        }
    }
}

// A double row of lamps under a shallow hood on each existing rim mast.
fn floodlights(c: &mut Column, base: i32, offset: i32) {
    if offset == 0 {
        c.span(base, base + 3, STEEL);
    }
    if offset.abs() <= 3 {
        c.span(
            base + 4,
            base + 5,
            if offset.abs() == 3 { DARK } else { LIT },
        );
        c.put(base + 6, "stone_slab");
    }
}

fn west(c: &mut Column, r: i32, gap: i32, angle: f64) {
    // Exposed triangular end trusses and the south-facing video panel.
    if (0.78..0.81).contains(&angle) && (58..=87).contains(&r) {
        let top = 84 + (r - 58) * 3 / 5;
        c.span(82, top, WHITE);
        c.put(top + 1, RAIL);
        if c.v > 0 && (69..=86).contains(&r) {
            for y in 83..=91 {
                c.put(
                    y,
                    logo(85 - r, 91 - y).unwrap_or(if r == 69 || r == 86 { DARK } else { RED }),
                );
            }
        }
        return;
    }
    if angle > 0.78 || r < 58 {
        return;
    }
    let v = c.v;
    let b = v.abs();
    let press = b <= 22;
    let top = 84 + (r - 58) * 3 / 5;
    // The steel cantilever projects well beyond the back columns.
    if r <= 87 {
        let rib = gap == 6;
        c.span(
            top - if rib { 4 } else { 2 },
            top - 1,
            if rib { STEEL } else { WHITE },
        );
        if r == 58 {
            c.span(82, 85, WHITE);
            c.put(83, if gap == 0 { LIT } else { LED });
            c.put(86, RAIL);
        } else if (75..=80).contains(&r) && gap <= 1 {
            c.span(91, 93, FLOOR);
            c.span(94, top + 1, "air");
        } else {
            benches(
                c,
                r,
                top,
                if angle > 0.755 || r == 87 { 0 } else { gap },
                if b < 50 { 43 } else { 14 },
            );
            if angle > 0.755 || r == 87 {
                c.put(top + 1, RAIL)
            }
        }
        if r >= 77 {
            c.put(93, FLOOR);
            if gap <= 1 {
                c.span(94, 95, "air")
            }
            if gap >= 6 && r % 8 < 2 {
                c.span(72, top - 2, STEEL)
            }
        }
        if (73..=75).contains(&r) && gap >= 5 {
            c.span(72, top - 2, STEEL)
        }
    }
    if r >= 81 {
        for y in [76, 82, 88, 93] {
            c.put(y, if gap == 3 && r == 84 { LIT } else { FLOOR });
            if c.edge {
                c.put(y + 1, SILVER)
            }
        }
        if gap >= 6 {
            c.span(72, 93, STEEL)
        }
        if c.edge && gap > 4 {
            c.span(72, 94, if gap == 5 { PRECAST } else { "bricks" })
        }
    }
    if press && r >= 79 {
        c.span(97, 98, WHITE);
        for y in 99..=106 {
            let wall = r == 79 || c.edge || b == 22;
            c.put(
                y,
                if y == 102 || y == 106 {
                    WHITE
                } else if wall {
                    if b % 6 == 4 || b == 22 { WHITE } else { GLASS }
                } else if y == 105 && r == 82 && b % 5 == 0 {
                    LIT
                } else {
                    "air"
                },
            );
        }
        c.put(
            107,
            if c.edge || r == 79 || b == 22 {
                SILVER
            } else {
                STEEL
            },
        );
        // Broadcast desks, chairs and monitors behind the front glass.
        if b < 21 && b % 7 > 1 {
            for y in [99, 103] {
                if r == 81 {
                    c.put(y, "dark_oak_slab[type=top]");
                    if b % 7 == 4 {
                        c.put(y + 1, "black_concrete")
                    }
                }
                if r == 83 && b % 2 == 0 {
                    c.put(y, "polished_blackstone_stairs[facing=west]")
                }
            }
        }
        if r == 86 && b % 8 <= 1 {
            c.put(108, "iron_block")
        }
    }
    if press && r == 78 {
        for y in [98, 102, 106] {
            c.put(y, "smooth_quartz_slab")
        }
        c.put(99, RAIL)
    }
    if r == if press { 80 } else { 86 } {
        let y = if press { 107 } else { 102 };
        floodlights(c, y, (b + 7) % 14 - 7);
    }
}

// Four glazed galleries following the east arc. Use a shallower curve at
// midfield and squared stair towers where the galleries end.
fn east(c: &mut Column, r: i32, angle: f64) {
    let (u, v) = (c.u, c.v);
    let b = v.abs();
    let limit = if v < 0 { 1.01 } else { 0.64 };
    if angle > limit || r < 78 {
        return;
    }
    let tower = angle > limit - 0.075 || u >= 96 && b <= 6;
    let bay = (b.min(37) + (angle * 80.).round() as i32) % 8;
    if r >= 80 {
        if r == 81 || c.edge || tower && r == 80 {
            if bay >= 6 || tower {
                c.span(64, 83, if tower { PRECAST } else { STEEL })
            } else if c.edge && bay != 0 {
                c.span(70, 81, GLASS)
            }
        }
        for y in [76, 81] {
            c.put(y, if r % 5 == 0 && bay == 3 { LIT } else { FLOOR })
        }
    }
    if r < 80 {
        for y in [84, 88, 92, 96, 100] {
            c.put(
                y,
                if r == 79 {
                    PRECAST
                } else {
                    "smooth_quartz_slab"
                },
            );
        }
        if r == 78 {
            c.put(83, if bay == 0 { LIT } else { LED });
            c.put(85, RAIL)
        }
        return;
    }
    c.span(82, 83, STEEL);
    for y in 84..=100 {
        let block = if y == 100 {
            if r == 80 || c.edge {
                PRECAST
            } else {
                "gray_concrete"
            }
        } else if y % 4 == 0 {
            if r > 81 && r % 5 == 0 && bay == 4 {
                LIT
            } else {
                PRECAST
            }
        } else if tower && (r <= 81 || c.edge || angle > limit - 0.02) {
            if bay == 3 && y % 4 == 2 {
                GLASS
            } else {
                PRECAST
            }
        } else if r == 80 {
            if bay == 0 {
                STEEL
            } else if y % 4 == 1 {
                DARK
            } else {
                "blue_stained_glass"
            }
        } else if c.edge {
            if y == 97 && bay <= 1 { GLASS } else { PRECAST }
        } else if bay == 0 && r < 86 {
            WHITE
        } else if r == 83 && y % 4 == 1 && bay > 1 {
            "red_nether_brick_slab"
        } else {
            "air"
        };
        c.put(y, block)
    }
    if b <= 2 && r >= 81 {
        c.span(64, 67, "air");
        c.put(68, if r % 5 == 0 { LIT } else { STEEL });
    }
    if tower {
        c.span(101, 103, if c.edge || r == 80 { PRECAST } else { STEEL });
        c.put(104, DARK)
    } else if r == 81 {
        let phase = (b.min(37) + (angle * 81.).round() as i32) % 12;
        floodlights(c, 100, phase - 6);
    }
}

fn north(c: &mut Column, r: i32) {
    let a = c.u.abs();
    // The brick arcade follows the outside perimeter rather than the
    // smaller radius of the bowl. Twin doors below each glazed fanlight.
    if a <= 3 && r >= 87 {
        // Bring the central tunnel up to the north plaza.
        c.span(64, 70, "air");
        // Four half-steps across the two-metre change in floor level. The
        // grade pass above the stadium cannot see beneath the grandstand.
        let rise = (r - 86).min(4);
        c.span(63, 63 + rise / 2, FLOOR);
        if rise % 2 != 0 {
            c.put(64 + rise / 2, SILVER);
        }
    }
    if (88..=90).contains(&r) && (4..=37).contains(&a) && a % 12 <= 1 {
        c.span(66, 84, STEEL);
    }
    if (86..=91).contains(&r) && a <= 37 {
        c.put(84, STEEL)
    }
    if r >= 91 {
        let bay = ((c.u + 5).rem_euclid(10) - 5).abs();
        let arch = match bay {
            0 | 1 => 81,
            2 => 80,
            3 => 79,
            4 => 77,
            _ => 65,
        };
        let front = c.edge || r >= 99;
        if front {
            for y in 66..=83 {
                let block = if y == 83 || y == arch + 1 || bay == 4 && y <= 77 {
                    PRECAST
                } else if y > arch || bay == 5 {
                    "bricks"
                } else if y == 71 || y == 76 || bay == 0 && y >= 71 {
                    DARK
                } else if y <= 70 && bay <= 2 {
                    "air"
                } else {
                    GLASS
                };
                c.put(y, block)
            }
        } else if bay == 5 && r == 93 {
            c.span(66, 83, "bricks")
        }
        c.put(84, if c.edge { SILVER } else { DARK });
        if r == 95 && bay == 0 {
            c.put(83, LIT)
        }
    }
    // The curved board faces south. Reverse horizontal coordinates on its
    // rear face so that the street-side wordmark reads from left to right.
    if a <= 37 && (86..=90).contains(&r) {
        c.span(85, 101, DARK);
        let panel = if a == 37 || a == 22 {
            STEEL
        } else if a > 22 {
            RED
        } else {
            "black_concrete"
        };
        for y in 87..=100 {
            let front = if a <= 21 && word("BADGERS", 20 + c.u, 97 - y) {
                LIT
            } else if a <= 21 && (y == 89 || y == 99) {
                if a % 7 == 0 { LIT } else { LED }
            } else if a > 22 {
                logo(if c.u < 0 { 37 - a } else { a - 23 }, 98 - y).unwrap_or(panel)
            } else {
                panel
            };
            let back = if word("WISCONSIN", 24 - c.u, 97 - y) {
                DARK
            } else {
                WHITE
            };
            c.put(
                y,
                if r <= 87 {
                    front
                } else if r >= 89 {
                    back
                } else {
                    DARK
                },
            );
        }
        if a <= 7 {
            c.span(102, 104, RED);
            c.put(103, if a % 3 == 0 { LIT } else { RED })
        }
    }
}

fn south(c: &mut Column) {
    let (u, v) = (c.u, c.v);
    let a = u.abs();
    let aisle = ((u + 5).rem_euclid(11) - 5).abs() == 5;
    let end = a >= 32;
    c.span(63, 68.min(63 + (v - 66) / 6), FLOOR);
    if v <= 69 {
        c.put(64, if v == 66 { RED } else { FLOOR });
        if v == 66 && !aisle {
            c.put(65, RAIL)
        }
    } else if v <= 80 {
        let h = 65 + (v - 70) / 2;
        c.span(64, h, STEEL);
        if !aisle {
            c.put(h + 1, "polished_blackstone_stairs[facing=south]")
        }
    } else {
        c.put(70, FLOOR);
        if v == 81 || end || c.edge {
            c.span(
                71,
                74,
                if end || a % 6 == 0 {
                    PRECAST
                } else if aisle {
                    "air"
                } else {
                    GLASS
                },
            )
        }
        c.put(75, if v % 6 == 0 && a % 5 == 0 { LIT } else { FLOOR });
        if v <= 93 {
            let h = 76 + (v - 81) / 2;
            c.span(76, h, FLOOR);
            if !aisle && (83..=92).contains(&v) {
                c.put(
                    h + 1,
                    if v % 2 == 0 {
                        RED
                    } else {
                        "red_nether_brick_stairs[facing=south]"
                    },
                )
            }
            if v == 81 {
                c.span(75, 76, if a % 11 == 0 { LIT } else { LED });
                c.put(77, RAIL)
            }
        }
        if v >= 94 {
            c.put(82, FLOOR);
            if v == 94 || end || c.edge {
                c.span(
                    83,
                    86,
                    if a % 6 == 0 || end {
                        PRECAST
                    } else if aisle {
                        "air"
                    } else {
                        GLASS
                    },
                )
            }
            if v >= 97 && !end && v < 104 && !aisle {
                c.span(83, 83 + (v - 97) / 2, STEEL);
                c.put(84 + (v - 97) / 2, "red_nether_brick_stairs[facing=south]")
            }
        }
        if v >= 91 {
            c.put(87, if a % 6 == 0 && v % 5 == 0 { LIT } else { DARK });
            c.put(
                88,
                if v == 91 {
                    if a % 11 == 0 { LIT } else { LED }
                } else {
                    FLOOR
                },
            );
            if v == 91 {
                c.put(87, LED);
                c.put(89, RAIL)
            }
            if (94..=99).contains(&v) && !aisle {
                c.span(89, 89 + (v - 94) / 2, FLOOR);
                c.put(90 + (v - 94) / 2, "red_nether_brick_slab")
            }
        }
        if end || c.edge {
            c.span(69, 88, if v % 6 == 0 { PRECAST } else { STEEL })
        }
    }
    if (82..=92).contains(&v) && aisle && a > 24 {
        let h = 71 + v - 82;
        c.span(h, h + 3, "air");
        c.put(h, FLOOR)
    }
    if (95..=102).contains(&v) && aisle && a > 24 {
        let h = 82 + (v - 95).min(6);
        c.span(h + 1, h + 3, "air");
        c.put(h, FLOOR)
    }
}

// Parallel grand stairs flank midfield. The landings intercept the gallery
// floors and the upper deck walkway under the last rows.
fn stairs(c: &mut Column) {
    let (u, v) = (c.u, c.v.abs());
    if (-85..=-83).contains(&u) && (5..=30).contains(&v) {
        let y = 71 + (v - 6).clamp(0, 22);
        c.span(y - 1, y, STEEL);
        c.span(y + 1, y + 3, "air");
        if v % 5 == 0 {
            c.put(y - 1, LIT)
        }
    }
    if (-89..=-88).contains(&u) && (6..=17).contains(&v) {
        let y = 93 + (v - 7).clamp(0, 9);
        c.span(y - 1, y, FLOOR);
        c.span(y + 1, y + 3, "air");
    }
    if (88..=90).contains(&u) && (3..=39).contains(&v) {
        let y = 63 + (v - 4).clamp(0, 33);
        c.span(y - 1, y, FLOOR);
        c.span(y + 1, y + 3, "air");
    }
}

pub fn detail(w: &mut World) {
    let cells = footprint();
    let mut textures: Vec<_> = (0..15).map(crate::sports::materials::turf).collect();
    if textures[0] == textures[12] {
        textures[14] = textures[12].clone();
        paint_marks(w);
    }
    // Club fascia and press-box identification on the flat central bays.
    for y in [75.5, 87.5] {
        let z = if y < 80. { 344.96 } else { 354.96 };
        w.inscription(
            [-1584.5, y, z],
            [180., 0.],
            [4., 4.],
            "WISCONSIN FOOTBALL",
            "#FFFFFF",
            false,
        );
    }
    w.inscription(
        [-1659.96, 102.04, 262.5],
        [-90., 0.],
        [4., 3.5],
        "CAMP RANDALL STADIUM",
        "#991326",
        false,
    );
    for &(x, z) in &cells {
        // Invert two integer shears, avoiding pinholes in the curved walls.
        let u = x + 1583 + shear(z - 264);
        let v = z - 264 - shear(u);
        let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .any(|(dx, dz)| !cells.contains(&(x + dx, z + dz)));
        let mut c = Column {
            w,
            x,
            z,
            u,
            v,
            edge,
        };
        c.span(54, 62, "stone");
        c.span(63, 191, "air");
        let (r, gap, angle) = geometry(u, v);
        if v >= 66 && u.abs() <= 33 {
            south(&mut c);
        } else if r < 33 {
            field(&mut c, &textures);
        } else {
            lower(&mut c, r, gap, angle);
            if u < 0 {
                west(&mut c, r, gap, angle)
            }
            if u > 0 {
                east(&mut c, r, angle)
            }
            if v < 0 && u.abs() <= 49 {
                north(&mut c, r)
            }
            stairs(&mut c)
        }
        // Let the paving pass see the concourse floor at the foot of
        // the north plaza, instead of the old lidar height of the stands.
        if z <= 143 && w.get(x, 65, z) == FLOOR && (66..=68).all(|y| w.get(x, y, z) == "air") {
            w.ground[crate::ix(x, z)] = 65;
        }
    }
}
