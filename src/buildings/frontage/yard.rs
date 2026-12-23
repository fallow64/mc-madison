//! Small improvements on spare lawn. The landscape pass handles foundation
//! plantings separately, including houses without a usable front door.
use super::{AIR, Door, Entry, P, World, backing, lawn, pavement};

fn probe(p: Door, kind: &str) {
    if std::env::var_os("MADISON_PROBES").is_some() {
        eprintln!("YARD\t{kind}\t{}\t{}\t{}\t{}\t{}", p.x, p.y, p.z, p.a, p.b);
    }
}

// Include sunken entries, low basement windows and the sides of stairs.
// Reserve the view of house numbers at both crop and tall-flower height.
fn clear<'a>(get: impl Fn(i32, i32, i32) -> &'a str) -> bool {
    matches!(get(0, 0, 0), "grass_block" | "moss_block" | "dirt")
        && (1..=2).all(|h| get(0, 0, h) == AIR)
        && (-1..=1).all(|u| {
            (-1..=1).all(|d| {
                (-2..=2).all(|h| {
                    let b = get(u, d, h);
                    !(b.contains("_door[")
                        || b.contains("_stairs")
                        || (1..=2).contains(&h) && b.contains("_sign")
                        || h <= 1 && b.contains("glass"))
                })
            })
        })
}

fn porch_border(w: &mut World, p: Door, seed: usize) {
    // Start at the outer post and wrap one end of the border toward
    // the walk. The other post often already has a potted arrangement.
    for d in [3, 2] {
        for side in [-1, 1] {
            let u = 3 * side;
            if !p.get(w, u, d, 2).contains("_fence") || !p.get(w, u - side, d, 1).contains("_fence")
            {
                continue;
            }
            let h = p.ground(w, u, d + 1) - p.y;
            let cells = [(u, d + 1), (u - side, d + 1), (u, d + 2)];
            if h.abs() > 1
                || !cells.iter().all(|&(a, b)| {
                    p.ground(w, a, b) == p.y + h && clear(|i, j, k| p.get(w, a + i, b + j, h + k))
                })
            {
                continue;
            }
            let flowers = [
                ["azalea", "allium", "oxeye_daisy"],
                ["flowering_azalea", "fern", "pink_tulip"],
                ["azalea", "cornflower", "cornflower"],
                ["fern", "oxeye_daisy", "azure_bluet"],
            ];
            for ((a, b), plant) in cells.into_iter().zip(flowers[seed % flowers.len()]) {
                p.set(w, a, b, h, "coarse_dirt");
                p.set(w, a, b, h + 1, plant);
            }
            let (x, z) = p.at(u, d + 1);
            probe(
                Door {
                    x,
                    z,
                    y: p.y + h,
                    ..p
                },
                "bed",
            );
            return;
        }
    }
}

fn side_yard(w: &World, p: Door, (u, d): P) -> Option<Door> {
    if u.abs() < 2 {
        return None;
    }
    let side = u.signum();
    // Walk back from a corner only while the same wall continues.
    for step in 0..=5 {
        let v = d - step;
        if !backing(p.get(w, u, v, 2)) {
            break;
        }
        let (x, z) = p.at(u + side, v);
        let y = w.ground(x, z);
        let spot = Door {
            x,
            y,
            z,
            a: p.b * side,
            b: -p.a * side,
        };
        if step == 0
            || (y - p.y).abs() > 1
            || !clear(|i, j, k| spot.get(w, i, j, k))
            || !(1..=2).all(|h| {
                let wall = spot.get(w, 0, -1, h);
                backing(wall) && !wall.contains("glass")
            })
        {
            continue;
        }
        // Keep a full metre of passage past anything left beside the house.
        let outside = spot.get(w, 0, 1, 0);
        if (lawn(outside) || pavement(outside)) && (1..=2).all(|h| spot.get(w, 0, 1, h) == AIR) {
            return Some(spot);
        }
    }
    None
}

pub(super) fn detail(w: &mut World, e: &Entry, mut corners: [P; 2], covered: bool) {
    let seed = e.seed / 31;
    if covered && seed.is_multiple_of(2) {
        porch_border(w, e.door, seed / 2);
    }
    let kind = seed / 11 % 6;
    if kind >= 4 {
        return;
    }
    if (seed / 67).is_multiple_of(2) {
        corners.reverse();
    }
    let Some(p) = corners.into_iter().find_map(|c| side_yard(w, e.door, c)) else {
        return;
    };
    // Give each bin a hinged lid against the wall. The condenser sits on
    // its own pad, with vertical fins and a perforated grille on top.
    p.set(
        w,
        0,
        0,
        0,
        if kind == 2 {
            "smooth_stone"
        } else {
            "coarse_dirt"
        },
    );
    match kind {
        0 | 1 => {
            let paint = ["gray_concrete", "green_terracotta"][kind];
            let lid = ["dark_oak", "waxed_oxidized_copper"][kind];
            p.set(w, 0, 0, 1, paint);
            p.set(w, 0, 0, 2, &format!("{lid}_trapdoor[facing={}]", p.face()));
        }
        2 => {
            p.set(w, 0, 0, 1, "polished_basalt[axis=y]");
            p.set(w, 0, 0, 2, "iron_trapdoor");
        }
        // A wall tap leaves the patch below it walkable.
        _ => p.set(w, 0, 0, 1, &format!("tripwire_hook[facing={}]", p.face())),
    }
    probe(p, ["cart", "recycling", "condenser", "tap"][kind]);
}

// A patch is one or two adjacent replacement flags, not speckling across
// the whole yard. Keep the short runs in a single material.
fn paving(seed: usize, old: bool, i: usize, len: usize) -> &'static str {
    let (field, patch) = match seed % 8 {
        0 | 1 if old => ("bricks", "stone_bricks"),
        2 if old => ("stone_bricks", "stone"),
        3 | 4 => ("andesite", "polished_andesite"),
        5 => ("polished_andesite", "stone"),
        _ => ("stone", "andesite"),
    };
    if len < 4 {
        return field;
    }
    let width = if len >= 7 { 2 } else { 1 };
    let start = seed / 8 % (len + 1 - width);
    if (start..start + width).contains(&i) {
        patch
    } else {
        field
    }
}

// The near row runs beside the walk. Set the tallest bloom back in the
// second row, with low flowers rounding the corner toward the sidewalk.
const BORDERS: [[&str; 6]; 4] = [
    [
        "pink_tulip",
        "pink_tulip",
        "peony",
        "fern",
        "azure_bluet",
        "pink_tulip",
    ],
    [
        "oxeye_daisy",
        "allium",
        "lilac",
        "allium",
        "oxeye_daisy",
        "fern",
    ],
    [
        "orange_tulip",
        "poppy",
        "rose_bush",
        "fern",
        "poppy",
        "orange_tulip",
    ],
    [
        "cornflower",
        "cornflower",
        "large_fern",
        "oxeye_daisy",
        "azure_bluet",
        "fern",
    ],
];
const CROPS: [[&str; 4]; 3] = [
    [
        "carrots[age=4]",
        "carrots[age=6]",
        "beetroots[age=3]",
        "beetroots[age=2]",
    ],
    [
        "potatoes[age=6]",
        "potatoes[age=5]",
        "carrots[age=5]",
        "carrots[age=7]",
    ],
    [
        "beetroots[age=2]",
        "beetroots[age=3]",
        "potatoes[age=5]",
        "potatoes[age=6]",
    ],
];

fn garden(w: &mut World, p: Door, seed: usize, door: Door) -> bool {
    let first = if seed.is_multiple_of(2) { 1 } else { -1 };
    for side in [first, -first] {
        let cells = [
            (side, 0),
            (side, 1),
            (2 * side, 0),
            (2 * side, 1),
            (side, 2),
            (2 * side, 2),
        ];
        let room = cells
            .iter()
            .take_while(|&&(u, d)| {
                p.ground(w, u, d) == p.y && clear(|i, j, k| p.get(w, u + i, d + j, k))
            })
            .count();
        if room < 3 {
            continue;
        }
        let vegetables = room >= 4 && (seed / 2).is_multiple_of(7);
        let palette = seed / 14;
        let (plants, soil) = if vegetables {
            (&CROPS[palette % CROPS.len()][..], "farmland[moisture=7]")
        } else {
            let count = room.min(3 + palette / BORDERS.len() % 4);
            (&BORDERS[palette % BORDERS.len()][..count], "coarse_dirt")
        };
        for (i, ((u, d), plant)) in cells.into_iter().zip(plants).enumerate() {
            p.set(w, u, d, 0, soil);
            if i == 2 && !vegetables {
                // From the sidewalk a tall bloom can hide a recessed
                // entrance even when the house number itself is clear.
                let (x, z) = p.at(u, d);
                if (x - door.x).abs().max((z - door.z).abs()) <= 5 {
                    p.set(
                        w,
                        u,
                        d,
                        1,
                        ["azure_bluet", "allium", "red_tulip", "fern"][palette % BORDERS.len()],
                    );
                } else {
                    p.set(w, u, d, 1, &format!("{plant}[half=lower]"));
                    p.set(w, u, d, 2, &format!("{plant}[half=upper]"));
                }
            } else {
                p.set(w, u, d, 1, plant);
            }
        }
        let (x, z) = p.at(side, 0);
        probe(
            Door { x, z, ..p },
            if vegetables { "vegetables" } else { "flowers" },
        );
        return true;
    }
    false
}

// On a stepped timber facade, the small hood sometimes shelters an
// unused strip of lawn beside the threshold. Return the deck under the
// hood to the wall and tuck a seat under it, facing the street.
fn stoop(w: &mut World, p: Door) {
    if !(1..=2).all(|d| {
        p.ground(w, 0, d) == p.y
            && pavement(p.get(w, 0, d, 0))
            && (1..=2).all(|h| p.get(w, 0, d, h) == AIR)
    }) || !p.get(w, 0, 1, 3).ends_with("_slab[type=top]")
    {
        return;
    }
    for u in [-1, 1] {
        let Some(wall) = [0, -1]
            .into_iter()
            .find(|&d| (1..=2).all(|h| p.get(w, u, d, h).ends_with("_planks")))
        else {
            continue;
        };
        // Only build on level, unclaimed grass with leg room in front.
        // Preserve the wall plate above the seat on recessed jambs.
        if !p.get(w, u, 1, 3).ends_with("_slab[type=top]")
            || !(wall + 1..=1).all(|d| {
                let upper = p.get(w, u, d, 2);
                p.ground(w, u, d) == p.y
                    && lawn(p.get(w, u, d, 0))
                    && p.get(w, u, d, 1) == AIR
                    && (upper == AIR || d == 0 && upper.contains("_wall_sign"))
                    && !super::beside_window(w, p, u, d, 1)
                    && super::DIRECTIONS.iter().all(|&(i, j)| {
                        let b = p.get(w, u + i, d + j, 1);
                        !(b.contains("_sign") || b.contains("_door[") && (u + i, d + j) != (0, 0))
                    })
            })
            || p.ground(w, u, 2) != p.y
            || !(1..=2).all(|h| p.get(w, u, 2, h) == AIR)
        {
            continue;
        }
        let seat = if p.get(w, u, wall, 1) == "spruce_planks" {
            "oak"
        } else {
            "spruce"
        };
        p.set(w, 0, 1, 0, "dark_oak_planks");
        for d in wall + 1..=1 {
            p.set(w, u, d, 0, "dark_oak_planks");
        }
        p.set(w, u, 1, 1, &format!("{seat}_stairs[facing={}]", p.back()));
        probe(p, "stoop");
        return;
    }
}

pub(super) fn finish_walk(w: &mut World, e: &Entry, mut walk: Vec<Door>) {
    if walk
        .first()
        .is_some_and(|p| (p.x, p.z) == e.door.at(0, 1) && p.get(w, 0, 0, 0) == "andesite")
    {
        stoop(w, e.door);
    }
    walk.retain(|p| p.ground(w, 0, 0) == p.y && p.get(w, 0, 0, 0) == "andesite");
    let old = e.historic || (1..1946).contains(&e.site.parcel.year);
    let seed = e.seed / 53;
    for (i, p) in walk.iter().enumerate() {
        p.set(w, 0, 0, 0, paving(seed, old, i, walk.len()));
    }
    // Leave some lawns plain. Work outwards from the house, skipping
    // stairs and staying close to this house even on long shared paths.
    if !(e.seed / 97).is_multiple_of(3) {
        for p in walk.into_iter().take(6) {
            if p.get(w, 0, 0, 1) == AIR && garden(w, p, e.seed / 101, e.door) {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_walk_repairs_stay_together() {
        for seed in 0..128 {
            for old in [true, false] {
                let field = paving(seed, old, 0, 1);
                for len in 1..=18 {
                    let patch: Vec<_> = (0..len)
                        .filter(|&i| paving(seed, old, i, len) != field)
                        .collect();
                    assert_eq!(patch.len(), usize::from(len >= 4) + usize::from(len >= 7));
                    if patch.len() == 2 {
                        assert_eq!(patch[0] + 1, patch[1]);
                    }
                }
            }
        }
    }

    #[test]
    fn protect_landings_and_basement_windows() {
        let spare = |at, block| {
            clear(|u, d, h| match (u, d, h) {
                pos if pos == at => block,
                (0, 0, 0) => "grass_block",
                _ => AIR,
            })
        };
        for (u, d) in super::super::DIRECTIONS {
            for h in 1..=2 {
                assert!(!spare((u, d, h), "dark_oak_wall_sign[facing=west]"));
            }
        }
        assert!(spare((1, 1, 2), "glass"));
        assert!(!spare((1, 1, 0), "glass"));
        assert!(!spare((1, 0, -2), "oak_door[half=lower]"));
        assert!(!spare((-1, 0, 1), "spruce_stairs[facing=north]"));
        assert!(!spare((0, 0, 0), "andesite"));
        assert!(!spare((0, 0, 0), "coarse_dirt"));
        assert!(!spare((0, 0, 2), "lantern"));
    }
}
