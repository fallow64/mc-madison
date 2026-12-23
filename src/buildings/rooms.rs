//! Furnish a few small groups behind real stretches of glazing. No private
//! floor plans are assumed. Doorways, switchbacks and aisles take priority.
use super::{AIR, facade, frontage::face};
use crate::World;

mod shades;

// Balcony doors and landmark entrances can replace an upper window after
// the interior pass. Let them claim their landings before hanging blinds.
pub(crate) struct Windows {
    bays: Vec<Bay>,
    seed: usize,
    base: i32,
    home: bool,
}

pub(crate) fn finish_windows(w: &mut World) {
    for window in std::mem::take(&mut w.windows) {
        shades::draw(w, window.bays, window.seed, window.base, window.home);
    }
}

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

// Keep the light from a shared floor/ceiling fixture away from windows.
// Structures without room furnishings still need perimeter lighting.
pub(super) fn recessed_light(
    seed: usize,
    x: i32,
    z: i32,
    story: i32,
    depth: u8,
    furnished: bool,
) -> bool {
    if furnished && depth < 7 {
        return false;
    }
    // One fitting per service area, set back from its edges so two
    // neighboring fittings never touch, even across negative coordinates.
    let span = if furnished { 9 } else { 7 };
    let section = x.div_euclid(span) + z.div_euclid(span) * 4096;
    let key = facade::room_key(seed, section as usize, story);
    let offset = |n: usize| 2 + n as i32 % (span - 4);
    x.rem_euclid(span) == offset(key & 255) && z.rem_euclid(span) == offset((key >> 8) & 255)
}

// Adjacent windows share an evening routine. Vary the fraction of rooms
// in use by address, with occasional late shifts brightening an office
// floor and more activity at street level.
fn occupied(seed: usize, x: i32, z: i32, level: i32, home: bool) -> bool {
    let address = facade::room_key(seed, 1, 0);
    let floor = facade::room_key(seed, 2, level);
    let chance = if home {
        32 + address % 31
    } else if level == 0 {
        40 + address % 25
    } else if floor.is_multiple_of(7) {
        58
    } else {
        8 + address % 16
    };
    let section = unit(address, x, z, home);
    facade::room_key(floor, section, 1) % 100 < chance
}

fn unit(address: usize, x: i32, z: i32, home: bool) -> usize {
    let span = if home { 8 } else { 13 };
    let section = (x + (address % 13) as i32).div_euclid(span)
        + (z + (address / 13 % 13) as i32).div_euclid(span) * 4096;
    section as usize
}

#[derive(Clone, Copy)]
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
    fn clear(&self, w: &World, doors: &[(i32, i32, i32, i32)], straight: bool, aisle: i32) -> bool {
        // Check a clear aisle around each group on the finished floor.
        for v in 1..=aisle {
            for u in -1..=1 {
                // At a diagonal window one corner is the wall itself.
                // The center sightline and the full rear aisle stay clear.
                if !straight && v == 1 && u != 0 {
                    continue;
                }
                let (x, z) = self.at(u, v);
                if !matches!(
                    w.get(x, self.y, z),
                    "oak_planks"
                        | "birch_planks"
                        | "smooth_stone"
                        | "ochre_froglight"
                        | "sea_lantern"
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
    // Keep the light source on the sightline in a shallow room. The
    // free row behind the chair leads past it to the corridor.
    fn reading_corner(&self, w: &mut World, key: usize) {
        let side = if key.is_multiple_of(2) { 1 } else { -1 };
        let wood = ["spruce", "mangrove", "dark_oak", "warped"][key / 2 % 4];
        let table = ["bookshelf", "stripped_oak_wood", "stripped_spruce_wood"][key / 8 % 3];
        let back = face(side * self.b, -side * self.a);
        self.put(w, side, 2, 1, &format!("{wood}_stairs[facing={back}]"));
        self.put(w, 0, 2, 1, table);
        self.put(w, 0, 2, 2, "lantern");
    }

    // Let the interior show through the whole sash. Leave long glazed
    // walls and colored architectural glass alone.
    fn reveal(&self, w: &mut World, height: i32) {
        let Some((left, right)) = opening(|u| {
            let (x, z) = self.at(u, 0);
            w.get(x, self.y + 2, z).contains("glass")
        }) else {
            return;
        };
        for u in left..=right {
            let (x, z) = self.at(u, 0);
            for h in 1..height {
                let block = w.get(x, self.y + h, z);
                if let Some(rest) = block
                    .strip_prefix("black_stained_glass")
                    .or_else(|| block.strip_prefix("gray_stained_glass"))
                {
                    w.set(x, self.y + h, z, &format!("light_gray_stained_glass{rest}"));
                }
            }
        }
    }

    fn furnish(&self, key: usize, home: bool, lit: bool, mut put: impl FnMut(i32, i32, i32, &str)) {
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
        let lamp = if home || key.is_multiple_of(3) {
            "lantern"
        } else {
            "end_rod[facing=up]"
        };
        let accent = if lit { lamp } else { planter };
        match key % 9 {
            0 | 1 if home => {
                // Low settee, floor rug, lamp on a side table.
                for u in -1..=0 {
                    put(u, 3, 1, &format!("{cushion}_stairs[facing={inside}]"));
                    put(u, 2, 1, rug);
                }
                put(1, 3, 1, "stripped_spruce_wood");
                put(1, 3, 2, accent);
            }
            2 | 3 => {
                // Dining nook. Stairs face away from the tabletop.
                for u in [-1, 1] {
                    let back = face(u * self.b, -u * self.a);
                    put(u, 2, 1, &format!("{trim}_stairs[facing={back}]"));
                }
                put(0, 2, 1, &format!("{trim}_slab[type=top]"));
                if lit || key % 4 == 2 {
                    put(0, 2, 2, accent)
                }
            }
            4 if home => {
                // A reading corner, occasionally visible between the blinds.
                put(-1, 3, 1, "bookshelf");
                put(
                    -1,
                    3,
                    2,
                    if lit {
                        lamp
                    } else if key.is_multiple_of(2) {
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
                put(1, 2, 2, accent);
            }
            _ => {
                for u in -1..=0 {
                    put(u, 2, 1, &format!("{trim}_slab[type=top]"))
                }
                put(0, 3, 1, &format!("{cushion}_stairs[facing={inside}]"));
                put(-1, 2, 2, accent);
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

// The center is known to be glass. Only accept complete one-, two-
// and three-block openings, even when looking in from an end pane.
fn opening(glass: impl Fn(i32) -> bool) -> Option<(i32, i32)> {
    let left = (1..=3).find(|u| !glass(-u))?;
    let right = (1..=3).find(|&u| !glass(u))?;
    (left + right <= 4).then_some((1 - left, right - 1))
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
    let mut windows = Vec::new();
    let mut corners = Vec::new();
    let mut lamps: Vec<(i32, i32, i32)> = Vec::new();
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
            if key % 5 < 2 && bay.clear(w, doors, straight, 4) {
                // One pool of light can serve several neighboring seats.
                let (cx, cz) = bay.at(0, 2);
                let lit = occupied(seed, cx, cz, floor - base, home)
                    && lamps.iter().all(|&(lx, lz, ly)| {
                        ly != floor || (cx - lx).pow(2) + (cz - lz).pow(2) >= 36
                    });
                if lit {
                    lamps.push((cx, cz, floor));
                    if home {
                        bay.reveal(w, y - floor);
                    }
                }
                bay.furnish(key / 5, home, lit, |u, v, h, block| {
                    bay.put(w, u, v, h, block)
                });
            } else if home || floor > base {
                let (cx, cz) = bay.at(0, 2);
                if occupied(seed, cx, cz, floor - base, home) {
                    corners.push((key, bay, straight, y - floor));
                }
            }
            if floor > base && !house {
                windows.push(bay);
                continue;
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
    // Give full dining and living areas first choice of windows. Vary
    // which end of a run gets the lamp instead of favoring map order.
    corners.sort_unstable_by_key(|c| c.0);
    for (key, bay, straight, height) in corners {
        let (cx, cz) = bay.at(0, 2);
        if lamps
            .iter()
            .any(|&(lx, lz, ly)| ly == bay.y && (cx - lx).pow(2) + (cz - lz).pow(2) < 64)
            || !bay.clear(w, doors, straight, 3)
        {
            continue;
        }
        bay.reading_corner(w, key);
        if home {
            bay.reveal(w, height);
        }
        lamps.push((cx, cz, bay.y));
    }
    if !windows.is_empty() {
        w.windows.push(Windows {
            bays: windows,
            seed,
            base,
            home,
        });
    }
}

// Some towers are built a second time to match their surveyed upper
// stories. Find the new window line, including deep recessed balconies.
// Only furnish bays where the floor continues inside the glass.
pub(crate) fn apartments(
    w: &mut World,
    seed: usize,
    cells: impl IntoIterator<Item = Cell>,
    floors: std::ops::RangeInclusive<i32>,
) {
    let mut windows = Vec::new();
    let mut placed = Vec::<(i32, i32, i32, bool)>::new();
    for (x, z) in cells {
        for y in floors.clone() {
            if !w.get(x, y + 2, z).ends_with("glass") {
                continue;
            }
            let key = facade::room_key(seed, (x * 37 + z).unsigned_abs() as usize, y);
            for (a, b) in DIRS {
                if !matches!(w.get(x - a, y, z - b), "oak_planks" | "birch_planks")
                    || w.get(x + a, y + 2, z + b) != AIR
                {
                    continue;
                }
                let bay = Bay { x, y, z, a, b };
                windows.push(bay);
                if key % 5 > 2 {
                    break;
                }
                let (cx, cz) = bay.at(0, 2);
                let clear = |r, lamps| {
                    placed.iter().all(|&(px, py, pz, lit)| {
                        py != y || lamps && !lit || (cx - px).pow(2) + (cz - pz).pow(2) >= r
                    })
                };
                if !clear(16, false) || !bay.clear(w, &[], false, 4) {
                    continue;
                }
                let lit = occupied(seed, cx, cz, y, true) && clear(64, true);
                placed.push((cx, y, cz, lit));
                if lit {
                    bay.reveal(w, 3);
                }
                bay.furnish(key / 5, true, lit, |u, v, h, block| {
                    bay.put(w, u, v, h, block)
                });
                break;
            }
        }
    }
    w.windows.push(Windows {
        bays: windows,
        seed,
        base: 0,
        home: true,
    });
    if std::env::var_os("MADISON_PROBES").is_some() {
        eprintln!(
            "Tower {seed}: {} furnished bays, {} lit",
            placed.len(),
            placed.iter().filter(|p| p.3).count()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_reaches_both_ends_of_short_sashes_only() {
        for width in 1..=7 {
            for center in 0..width {
                assert_eq!(
                    opening(|u| (0..width).contains(&(center + u))),
                    (width <= 3).then_some((-center, width - 1 - center))
                );
            }
        }
    }

    #[test]
    fn fixtures_are_recessed_and_staggered_across_floors() {
        let mut previous = None;
        for story in 1..=6 {
            let mut lights = Vec::new();
            for x in -18..18 {
                for z in -18..18 {
                    assert!(!recessed_light(37, x, z, story, 6, true));
                    if recessed_light(37, x, z, story, 7, true) {
                        lights.push((x, z));
                    }
                }
            }
            assert_eq!(lights.len(), 16);
            assert_ne!(previous.as_ref(), Some(&lights));
            previous = Some(lights);
        }
    }

    #[test]
    fn neighboring_windows_share_light_and_offices_are_quieter() {
        let mut homes = 0;
        let mut offices = 0;
        let mut changes = 0;
        for seed in 0..64 {
            for x in -64..64 {
                let home = occupied(seed, x, -7, 4, true);
                homes += usize::from(home);
                offices += usize::from(occupied(seed, x, -7, 4, false));
                changes += usize::from(home != occupied(seed, x + 1, -7, 4, true));
            }
        }
        assert!((2600..5300).contains(&homes));
        assert!((600..3000).contains(&offices));
        assert!(offices < homes);
        assert!((200..1000).contains(&changes));
    }

    #[test]
    fn every_lit_layout_has_one_supported_lamp_and_a_clear_aisle() {
        let bay = Bay {
            x: 0,
            y: 64,
            z: 0,
            a: 0,
            b: -1,
        };
        for home in [false, true] {
            for lit in [false, true] {
                for key in 0..72 {
                    let mut supports = Vec::new();
                    let mut lamps = 0;
                    bay.furnish(key, home, lit, |u, v, h, block| {
                        assert!((-1..=1).contains(&u) && (2..=3).contains(&v));
                        if h == 1
                            && (block.ends_with("_wood")
                                || block.ends_with("_slab[type=top]")
                                || block == "bookshelf")
                        {
                            supports.push((u, v));
                        }
                        if block == "lantern" || block.starts_with("end_rod") {
                            assert_eq!(h, 2);
                            assert!(supports.contains(&(u, v)));
                            lamps += 1;
                        }
                    });
                    assert_eq!(lamps, usize::from(lit));
                }
            }
        }
    }
}
