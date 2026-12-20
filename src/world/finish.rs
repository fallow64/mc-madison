//! Resolve the places where a custom facade, shop or stair supplants
//! previously generated blocks. Work from the final geometry.
use super::{R, WEST, World, ix};

fn facing(sign: &str) -> Option<(i32, i32)> {
    match sign.split_once("_wall_sign[facing=")?.1 {
        "east]" => Some((1, 0)),
        "south]" => Some((0, 1)),
        "west]" => Some((-1, 0)),
        "north]" => Some((0, -1)),
        _ => None,
    }
}

fn wall(b: &str) -> bool {
    let b = b.split('[').next().unwrap();
    b.ends_with("_concrete")
        || b.ends_with("_wood")
        || b.ends_with("_planks")
        || b.ends_with("_terracotta")
        || b.ends_with("_bricks")
        || b.ends_with("_pillar")
        || matches!(
            b,
            "bricks"
                | "stone"
                | "calcite"
                | "smooth_stone"
                | "sandstone"
                | "smooth_sandstone"
                | "cut_sandstone"
                | "smooth_quartz"
                | "polished_andesite"
                | "polished_diorite"
                | "polished_granite"
                | "polished_deepslate"
                | "polished_blackstone"
        )
}

// A number plate can move to an adjacent pier of its own street wall.
// Keep bearings fixed. A missing backing after a building replacement
// invalidates the old sign rather than moving its name onto a neighbor.
fn plates(w: &mut World) {
    let mut shifted = 0;
    let mut retired = 0;
    for (old, mut sign) in std::mem::take(&mut w.signs) {
        let (x, y, z) = old;
        if w.get(x, y, z) != sign.block {
            continue;
        }
        let Some((a, b)) = facing(&sign.block) else {
            w.signs.insert(old, sign);
            continue;
        };
        let back = w.get(x - a, y, z - b);
        let front = w.get(x + a, y, z + b);
        let missing = matches!(back, "air" | "water");
        let address = sign
            .lines
            .iter()
            .any(|s| s.starts_with(|c: char| c.is_ascii_digit()));
        let obstructed = wall(front)
            || address
                && (front.contains("_door[")
                    || front.contains("glass")
                    || front.ends_with("_wall"));
        if !missing && !obstructed {
            w.signs.insert(old, sign);
            continue;
        }
        let place = if missing {
            None
        } else {
            [0, 1, -1].into_iter().find_map(|dy| {
                [0, 1, -1, 2, -2].into_iter().find_map(|u| {
                    let (xx, yy, zz) = (x + u * b, y + dy, z - u * a);
                    (wall(w.get(xx - a, yy, zz - b))
                        && yy > w.ground(xx, zz)
                        && (0..=2).all(|k| w.get(xx + a * k, yy, zz + b * k) == "air"))
                    .then_some((xx, yy, zz))
                })
            })
        };
        w.set(x, y, z, "air");
        if let Some((u, v, t)) = place {
            sign.pos = [u, v, t];
            w.set(u, v, t, &sign.block);
            w.signs.insert((u, v, t), sign);
            shifted += 1;
        } else {
            retired += 1;
        }
    }
    eprintln!("Sign clearances: {shifted} relocated, {retired} obsolete");
}

fn masonry(w: &mut World) {
    // Finish exposed cuts along sidewalks. Tall grades get a retaining face
    // and one-block grass steps get a soft green edge. Never raise the path,
    // bury a landing or replace planting soil under a tree.
    let stride = 2 * R as usize;
    let [dirt, cap, face, grass, moss, turf] = [
        "dirt",
        "polished_andesite",
        "stone_bricks",
        "grass_block",
        "moss_block",
        "moss_carpet",
    ]
    .map(|s| w.id(s));
    let paved: Vec<_> = w
        .palette
        .iter()
        .map(|s| {
            matches!(
                s.as_str(),
                "smooth_stone"
                    | "polished_andesite"
                    | "light_gray_concrete"
                    | "gray_concrete"
                    | "gray_terracotta"
                    | "yellow_concrete"
                    | "white_concrete"
                    | "stone_bricks"
                    | "bricks"
                    | "stone"
                    | "andesite"
                    | "smooth_quartz"
                    | "cobblestone"
                    | "smooth_sandstone"
            )
        })
        .collect();
    let mut count = 0;
    let mut edges = 0;
    for z in -1610..=1610 {
        for x in WEST..=1610 {
            let i = ix(x, z);
            let h = w.ground[i] as usize;
            if h < 4 || w.blocks[i][h - 1] != dirt {
                continue;
            }
            let neighbors = [i - 1, i + 1, i - stride, i + stride];
            if w.blocks[i][h] == grass {
                let drop = neighbors
                    .into_iter()
                    .filter_map(|j| {
                        let g = w.ground[j] as usize;
                        (g > 0
                            && g < h
                            && paved[w.blocks[j][g] as usize]
                            && w.blocks[j][h] == 0
                            && w.blocks[j][h + 1] == 0)
                            .then(|| h - g)
                    })
                    .max()
                    .unwrap_or(0);
                if drop == 0 {
                    continue;
                }
                // A low edge accepts the same shrubs and flowers as the lawn.
                // Carry taller stone walls right up to a thin sod cap.
                if drop == 1 || w.blocks[i][h + 1] != 0 {
                    w.blocks[i][h] = moss;
                } else {
                    w.blocks[i][h] = cap;
                    w.blocks[i][h + 1] = turf;
                }
                for d in 1..drop.min(4) {
                    if w.blocks[i][h - d] != dirt {
                        break;
                    }
                    w.blocks[i][h - d] = face;
                }
                edges += 1;
                continue;
            }
            if !paved[w.blocks[i][h] as usize]
                || !neighbors
                    .iter()
                    .any(|&j| w.ground[j] > 0 && w.blocks[j][h - 1] == 0)
            {
                continue;
            }
            for (d, mat) in [cap, face, face].into_iter().enumerate() {
                let y = h - 1 - d;
                if w.blocks[i][y] != dirt {
                    break;
                }
                w.blocks[i][y] = mat;
            }
            count += 1;
        }
    }
    eprintln!("Masonry under elevated pavement: {count} columns, {edges} green or retained banks");
}

fn full_pair(state: &str, other: &str) -> bool {
    let Some((name, props)) = state.split_once('[') else {
        return false;
    };
    let Some((second, other_props)) = other.split_once('[') else {
        return false;
    };
    name == second && (props.contains("half=upper") != other_props.contains("half=upper"))
}

pub(crate) fn complete(w: &mut World) {
    // The setter records only the small set of fragile items. Never scan
    // every underground voxel for the few overridden doors and flowerpots.
    for (x, y, z) in std::mem::take(&mut w.attachments) {
        let s = w.get(x, y, z);
        if s.contains("_door[") {
            let dy = if s.contains("half=upper") { -1 } else { 1 };
            let pair = w.get(x, y + dy, z);
            if !full_pair(s, pair) {
                // The later wall takes precedence over an old half-door.
                let material = if wall(pair) {
                    pair.to_owned()
                } else {
                    "air".into()
                };
                w.set(x, y, z, &material);
            }
        } else if (s.starts_with("potted_") || s == "flower_pot") && w.get(x, y - 1, z) == "air" {
            w.set(x, y, z, "air");
        }
    }
    masonry(w);
    plates(w);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn door_pair_must_have_two_halves_of_one_species() {
        let top = "spruce_door[half=upper,facing=east]";
        assert!(full_pair(top, "spruce_door[facing=east,half=lower]"));
        assert!(!full_pair(top, top));
        assert!(!full_pair(top, "oak_door[half=lower]"));
        assert!(!full_pair(top, "bricks"));
    }
    #[test]
    fn thin_support_is_not_an_opaque_facade() {
        assert!(wall("stripped_birch_wood[axis=z]"));
        for state in [
            "air",
            "stone_brick_slab",
            "spruce_door[half=upper]",
            "iron_bars",
            "nether_brick_fence",
        ] {
            assert!(!wall(state))
        }
    }
}
