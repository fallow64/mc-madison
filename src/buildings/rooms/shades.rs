//! Upper-floor window treatments. Install after the furniture so even a
//! very shallow blind never rules out a reading nook or a dining table.
use super::{AIR, Bay, World, facade, face, occupied, opening, unit};

// On a diagonal, the next pane is a stair step away. A run of three
// windows can have no rectangular bay deep enough for a desk. Hang a
// single pendant at the ceiling of some occupied rooms instead.
fn pendant(w: &mut World, bay: Bay) -> bool {
    let (x, z) = bay.at(0, 2);
    let y = bay.y + 3;
    if !matches!(w.get(x, y + 1, z), "oak_planks" | "birch_planks")
        || (0..=2).any(|h| w.get(x, y - h, z) != AIR)
        || !matches!(w.get(x, y - 3, z), "oak_planks" | "birch_planks")
    {
        return false;
    }
    // Keep one pool of light per room, including existing reading lamps.
    for u in x - 5..=x + 5 {
        for v in z - 5..=z + 5 {
            if (x - u).pow(2) + (z - v).pow(2) <= 30
                && (y - 1..=y).any(|h| {
                    matches!(
                        w.get(u, h, v),
                        "lantern" | "lantern[hanging=true]" | "ochre_froglight"
                    )
                })
            {
                return false;
            }
        }
    }
    w.set(x, y, z, "lantern[hanging=true]");
    true
}

// For a pair of drapes the open middle matters more than the total width.
// A narrow sash or a stepped diagonal gets a roller shade instead.
fn blind_length(key: usize, home: bool, sash: Option<(i32, i32)>, height: i32) -> i32 {
    match key % 20 {
        0..=3 => 1,
        4 if home => height,
        5..=7 if home => match sash {
            Some((0, 0)) | None => 1,
            Some((0, 2) | (-2, 0)) => height,
            Some((0, 1)) if (key / 20).is_multiple_of(2) => height,
            Some((-1, 0)) if !(key / 20).is_multiple_of(2) => height,
            _ => 0,
        },
        _ => 0,
    }
}

pub(super) fn draw(w: &mut World, windows: Vec<Bay>, seed: usize, base: i32, home: bool) {
    let address = facade::room_key(seed, 1, 0);
    for bay in windows {
        let Bay { x, y, z, a, b } = bay;
        let (xx, zz) = bay.at(0, 1);
        if !w.get(x, y + 2, z).ends_with("glass")
            || !matches!(
                w.get(xx, y, zz),
                "oak_planks" | "birch_planks" | "smooth_stone"
            )
            || w.get(x + a, y + 2, z + b) != AIR
        {
            continue;
        }
        // Anchor short openings on the same jamb even across a unit boundary.
        // Ribbon windows follow the room divisions used for the evening lamps.
        let sash = opening(|u| {
            let (px, pz) = bay.at(u, 0);
            w.get(px, y + 2, pz).ends_with("glass")
        });
        let (cx, cz) = bay.at(sash.map_or(0, |s| s.0), 2);
        let section = unit(address, cx, cz, home);
        let floor = facade::room_key(seed, 2, y - base);
        let key = facade::room_key(floor, section, 2);
        let head = if w.get(x, y + 3, z).ends_with("glass") {
            3
        } else {
            2
        };
        let sill = if w.get(x, y + 1, z).ends_with("glass") {
            1
        } else {
            2
        };
        if home
            && head == 3
            && key % 5 < 3
            && occupied(seed, cx, cz, y - base, true)
            && pendant(w, bay)
        {
            bay.reveal(w, 4);
        }
        let length = blind_length(key, home, sash, head - sill + 1);
        if length == 0
            || head == sill
            || (sill..=head)
                .any(|h| w.get(xx, y + h, zz) != AIR || !w.get(x, y + h, z).ends_with("glass"))
        {
            continue;
        }
        let wood = if home {
            ["pale_oak", "birch", "spruce", "poplar"][key / 40 % 4]
        } else {
            "pale_oak"
        };
        // Open trapdoors sit flush against the glass, leaving the walking
        // surface usable even where the balcony recess is only a block deep.
        let blind = format!(
            "{wood}_trapdoor[facing={},open=true,half=top]",
            face(-a, -b)
        );
        for h in head + 1 - length..=head {
            bay.put(w, 0, 1, h, &blind);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_views_stay_open_and_office_blinds_stop_at_the_head() {
        for home in [false, true] {
            for sash in [None, Some((0, 0)), Some((0, 1)), Some((-1, 1))] {
                let lengths = (0..40).map(|key| blind_length(key, home, sash, 3));
                assert!(lengths.clone().filter(|&h| h == 0).count() > 20);
                assert_eq!(lengths.max(), Some(if home { 3 } else { 1 }));
            }
        }
    }

    #[test]
    fn curtains_leave_a_view_between_panels() {
        for width in [2, 3] {
            for key in [5, 25] {
                let panels: Vec<_> = (0..width)
                    .map(|i| blind_length(key, true, Some((-i, width - 1 - i)), 2))
                    .collect();
                assert_eq!(panels.iter().filter(|&&n| n == 0).count(), 1);
                if width == 3 {
                    assert_eq!(panels, [2, 0, 2]);
                }
            }
        }
    }
}
