//! Furnish a few small groups behind real stretches of glazing. No private
//! floor plans are assumed. Doorways, switchbacks and aisles take priority.
use super::{AIR, facade, frontage::face};
use crate::World;

type Cell = (i32, i32);
const DIRS: [Cell; 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
const POTS: [&str; 9] = [
    "potted_azalea_bush",
    "potted_fern",
    "potted_bamboo",
    "potted_cactus",
    "potted_blue_orchid",
    "potted_white_tulip",
    "potted_oak_sapling",
    "potted_allium",
    "potted_poppy",
];

struct Bay {
    x: i32,
    y: i32,
    z: i32,
    a: i32,
    b: i32,
}
impl Bay {
    // The origin is the window, u runs along it and v into the room.
    fn at(&self, u: i32, v: i32) -> Cell {
        (
            self.x + u * self.b - v * self.a,
            self.z - u * self.a - v * self.b,
        )
    }
    fn put(&self, w: &mut World, u: i32, v: i32, h: i32, block: &str) {
        let (x, z) = self.at(u, v);
        w.set(x, self.y + h, z, block);
    }
    fn clear(&self, w: &World, doors: &[(i32, i32, i32, i32)]) -> bool {
        // Check a clear aisle around each group on the finished floor.
        for v in 1..=4 {
            for u in -1..=1 {
                let (x, z) = self.at(u, v);
                if !matches!(
                    w.get(x, self.y, z),
                    "oak_planks" | "smooth_stone" | "ochre_froglight" | "sea_lantern"
                ) || (1..=2).any(|h| w.get(x, self.y + h, z) != AIR)
                    || doors
                        .iter()
                        .any(|&(xx, zz, _, _)| (xx - x).abs() + (zz - z).abs() <= 2)
                {
                    return false;
                }
            }
        }
        true
    }
    fn furnish(&self, w: &mut World, key: usize, home: bool) {
        let inside = face(-self.a, -self.b);
        let trim = if home {
            ["dark_oak", "spruce", "oak", "birch", "cherry"][(key / 23) % 5]
        } else {
            ["polished_andesite", "polished_blackstone", "smooth_quartz"][(key / 7) % 3]
        };
        let cushion = [
            "spruce",
            "dark_oak",
            "warped",
            "mangrove",
            "polished_deepslate",
        ][(key / 5) % 5];
        let planter = POTS[(key / 37) % POTS.len()];
        let rug = [
            "cyan_carpet",
            "light_gray_carpet",
            "brown_carpet",
            "red_carpet",
            "blue_carpet",
            "green_carpet",
        ][(key / 11) % 6];
        let mut put = |u, v, h, b: &str| self.put(w, u, v, h, b);
        match key % 9 {
            0 | 1 if home => {
                // Low settee, floor rug, lamp on a side table.
                for u in -1..=0 {
                    put(u, 3, 1, &format!("{cushion}_stairs[facing={inside}]"));
                    put(u, 2, 1, rug);
                }
                put(1, 3, 1, "stripped_spruce_wood");
                put(
                    1,
                    3,
                    2,
                    if key.is_multiple_of(2) {
                        "lantern"
                    } else {
                        planter
                    },
                );
            }
            2 | 3 => {
                // Dining nook. Stairs face away from the tabletop.
                for u in [-1, 1] {
                    let back = face(u * self.b, -u * self.a);
                    put(u, 2, 1, &format!("{trim}_stairs[facing={back}]"));
                }
                put(0, 2, 1, &format!("{trim}_slab[type=top]"));
                if key % 4 == 2 {
                    put(0, 2, 2, planter)
                }
            }
            4 if home => {
                // A reading corner, occasionally visible between the blinds.
                put(-1, 3, 1, "bookshelf");
                put(
                    -1,
                    3,
                    2,
                    if key.is_multiple_of(2) {
                        "bookshelf"
                    } else {
                        planter
                    },
                );
                put(0, 3, 1, &format!("{cushion}_stairs[facing={inside}]"));
                put(0, 2, 1, rug);
            }
            5 => {
                put(-1, 2, 1, "decorated_pot");
                put(1, 2, 1, "stripped_birch_wood");
                put(1, 2, 2, planter);
            }
            _ => {
                for u in -1..=0 {
                    put(u, 2, 1, &format!("{trim}_slab[type=top]"))
                }
                put(0, 3, 1, &format!("{cushion}_stairs[facing={inside}]"));
                put(-1, 2, 2, if key % 4 == 1 { "lantern" } else { planter });
                if !home || key.is_multiple_of(4) {
                    // Thin monitor on the worktop, no functional block entity.
                    put(
                        0,
                        2,
                        2,
                        &format!("dark_oak_trapdoor[facing={inside},open=true]"),
                    );
                } else if key % 3 == 1 {
                    put(0, 2, 2, "white_candle[candles=2]");
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn detail(
    w: &mut World,
    cells: &[Cell],
    depth: &[u8],
    heights: &[i32],
    idx: impl Fn(i32, i32) -> usize,
    doors: &[(i32, i32, i32, i32)],
    base: i32,
    lobby: i32,
    period: i32,
    home: bool,
    house: bool,
    seed: usize,
) {
    for &(x, z) in cells {
        let i = idx(x, z);
        if depth[i] != 1 {
            continue;
        }
        let Some((a, b)) = DIRS
            .into_iter()
            .find(|&(a, b)| depth[idx(x + a, z + b)] == 0 && depth[idx(x - a, z - b)] >= 2)
        else {
            continue;
        };
        let straight = [-1, 1].into_iter().all(|u| {
            depth[idx(x + b * u, z - a * u)] == 1 && depth[idx(x + b * u + a, z - a * u + b)] == 0
        });
        let mut y = base;
        while y + 3 <= heights[i] {
            let floor = y;
            y += if y == base { lobby } else { period };
            if floor < w.ground(x, z) {
                continue;
            }
            let glass = w.get(x, floor + 2, z);
            if !glass.ends_with("glass") {
                continue;
            }
            let bay = Bay {
                x,
                y: floor,
                z,
                a,
                b,
            };
            let (xx, zz) = bay.at(0, 1);
            let near = doors
                .iter()
                .any(|&(dx, dz, _, _)| (dx - x).abs() + (dz - z).abs() < 3);
            let key = facade::room_key(seed, (x * 17 + z * 13).unsigned_abs() as usize, floor);
            // A shallow sash inserts cleanly in a straight run. Whole glass
            // blocks keep the corners and diagonals sealed, even after edits.
            if house && straight && !near && w.get(x + a, floor + 2, z + b) == AIR {
                let joins = if a == 0 {
                    "east=true,west=true"
                } else {
                    "north=true,south=true"
                };
                for h in floor + 1..y.min(heights[i]) {
                    let block = w.get(x, h, z);
                    if block.ends_with("glass")
                        && [-1, 1]
                            .into_iter()
                            .all(|u| w.get(x + u * b, h, z - u * a) != AIR)
                    {
                        w.set(x, h, z, &format!("{block}_pane[{joins}]"));
                    }
                }
            }
            if near {
                continue;
            }
            if key % 5 < 2 && bay.clear(w, doors) {
                bay.furnish(w, key / 5, home);
            }
            // Partly drawn shades at the head of the window only. Keep the
            // threshold clear where a balcony may connect to an apartment.
            let head = (y - 1).min(heights[i] - 1);
            if straight
                && head > floor + 1
                && w.get(x, head, z).contains("glass")
                && w.get(xx, head, zz) == AIR
                && key.is_multiple_of(7)
                && (house || !home)
            {
                let slat = ["birch", "pale_oak", "spruce", "poplar"][key / 7 % 4];
                w.set(
                    xx,
                    head,
                    zz,
                    &format!(
                        "{slat}_trapdoor[facing={},open=true,half=top]",
                        face(-a, -b)
                    ),
                );
            }
        }
    }
}
