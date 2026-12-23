//! Laundry in private side and back yards. Work from assessor boundaries
//! after the trees, walkways and outdoor furniture have all been placed.
use super::{AIR, DIRECTIONS, Door, P, World};
use crate::{R, buildings::survey, inside, ix};

fn point(i: usize) -> P {
    (i as i32 % (2 * R) - R, i as i32 / (2 * R) - R)
}

fn house(w: &World, lot: &[usize]) -> Option<(P, P)> {
    let mut n = 0;
    let (mut x, mut z) = (0, 0);
    for &i in lot {
        let (a, b) = point(i);
        // These LiDAR tiles leave buildings unclassified. Recover the
        // house from its built walls, omitting tree trunks and foliage.
        let g = w.ground(a, b);
        if w.roof(a, b) >= g + 4
            && (2..=3).all(|h| {
                let block = w.get(a, g + h, b);
                super::backing(block) && !block.contains("_wood") && !block.contains("_log")
            })
        {
            x += a;
            z += b;
            n += 1;
        }
    }
    if n < 18 {
        return None;
    }
    let center = (x / n, z / n);
    // Nearest pavement belonging to a street, excluding drives and alleys.
    let mut front = None;
    let mut best = 32 * 32;
    for a in -31..=31 {
        for b in -31..=31 {
            let r = a * a + b * b;
            let (x, z) = (center.0 + a, center.1 + b);
            if r < best && inside(x, z) && w.get(x, w.ground(x, z), z) == "gray_concrete" {
                best = r;
                front = Some((a, b));
            }
        }
    }
    Some((center, front?))
}

// The entire strip, including a passage along each side, must fit on one
// parcel. Keep short ground cover everywhere except the post footings.
fn clear<'a>(mut get: impl FnMut(i32, i32, i32) -> &'a str) -> bool {
    (-3i32..=3).all(|u| {
        (-1..=2).all(|d| {
            matches!(get(u, d, 0), "grass_block" | "moss_block")
                && match get(u, d, 1) {
                    AIR => true,
                    "short_grass" | "fern" => d != 0 || u.abs() != 2,
                    _ => false,
                }
                && (2..=4).all(|h| get(u, d, h) == AIR)
        })
    })
}

fn site(w: &World, lot: &[usize]) -> Option<Door> {
    let ((cx, cz), (fx, fz)) = house(w, lot)?;
    let mut best = None;
    let mut score = 0;
    for &i in lot {
        let (x, z) = point(i);
        let (dx, dz) = (x - cx, z - cz);
        if !(36..=529).contains(&(dx * dx + dz * dz)) || dx * fx + dz * fz >= 0 {
            continue;
        }
        let y = w.ground(x, z);
        if !matches!(w.get(x, y, z), "grass_block" | "moss_block") {
            continue;
        }
        for (a, b) in DIRECTIONS {
            let p = Door { x, y, z, a, b };
            // Face the house with the rail close to the property edge.
            let toward = -dx * a - dz * b;
            if toward < 2 {
                continue;
            }
            let in_lot = |u, d| {
                let (x, z) = p.at(u, d);
                lot.binary_search(&ix(x, z)).is_ok()
            };
            if in_lot(0, -5) {
                continue;
            }
            let rank = alignment(in_lot) + toward;
            if rank <= score {
                continue;
            }
            if clear(|u, d, h| {
                if h == 0 && (!in_lot(u, d) || p.ground(w, u, d) != y) {
                    return AIR;
                }
                p.get(w, u, d, h)
            }) {
                best = Some(p);
                score = rank;
            }
        }
    }
    best
}

// Favour lines parallel to a boundary over the corner of a diagonal lot.
fn alignment(inside: impl Fn(i32, i32) -> bool) -> i32 {
    [-2, 0, 2].into_iter().filter(|&u| !inside(u, -3)).count() as i32 * 6
}

fn hang(w: &mut World, p: Door, seed: usize) {
    let post = ["oak_fence", "spruce_fence", "birch_fence"][seed % 3];
    for u in [-2, 2] {
        for h in 1..=2 {
            p.set(w, u, 0, h, post);
        }
        // Extend just the inside rail to meet the chain.
        let joint = super::face(-p.b * u.signum(), p.a * u.signum());
        p.set(w, u, 0, 3, &format!("{post}[{joint}=true]"));
    }
    let chain = if p.a == 0 {
        "iron_chain[axis=x]"
    } else {
        "iron_chain[axis=z]"
    };
    let colors = [
        ["white", "light_blue", "blue"],
        ["yellow", "white", "orange"],
        ["pink", "white", "light_gray"],
        ["white", "cyan", "green"],
        ["blue", "red", "white"],
    ][seed / 7 % 5];
    for (i, base) in colors.into_iter().enumerate() {
        let u = i as i32 - 1;
        p.set(w, u, 0, 3, chain);
        if seed / 17 % 5 == i {
            continue;
        }
        let (x, z) = p.at(u, 1);
        let stripe = if base == "white" {
            "light_blue"
        } else {
            "white"
        };
        let layers: &[(&str, &str)] = match (seed / 31 + i) % 4 {
            0 => &[("stripe_bottom", stripe), ("stripe_top", stripe)],
            1 => &[("stripe_middle", stripe)],
            _ => &[],
        };
        w.banner(x, p.y + 3, z, p.face(), base, layers);
    }
}

pub(crate) fn detail(w: &mut World) {
    let mut sites = Vec::new();
    survey::polygons("parcels", |tags, lot| {
        if matches!(
            tags["PropertyUse"].as_str(),
            Some("Single family" | "2 Unit" | "3 Unit")
        ) && (150..=1800).contains(&lot.len())
            && let Some(p) = site(w, lot)
        {
            sites.push((lot[0].wrapping_mul(2654435761) as u32, p));
        }
    });
    // Resolve neighbouring candidates in a stable order independent of
    // the assessor's page boundaries.
    sites.sort_by_key(|s| s.0);
    let mut done = Vec::<P>::new();
    for (seed, p) in sites {
        if done
            .iter()
            .any(|&(x, z)| (x - p.x).pow(2) + (z - p.z).pow(2) < 55 * 55)
        {
            continue;
        }
        hang(w, p, seed as usize);
        done.push((p.x, p.z));
        if std::env::var_os("MADISON_PROBES").is_some() {
            eprintln!("CLOTHESLINE\t{}\t{}\t{}\t{}\t{}", p.x, p.y, p.z, p.a, p.b);
        }
        if done.len() == 65 {
            break;
        }
    }
    eprintln!("{} backyard clotheslines", done.len());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reserve_posts_rail_and_passage() {
        let free = |pos, b| {
            clear(|u, d, h| {
                if (u, d, h) == pos {
                    b
                } else if h == 0 {
                    "moss_block"
                } else {
                    AIR
                }
            })
        };
        assert!(free((1, 1, 1), "short_grass"));
        assert!(!free((-2, 0, 1), "fern"));
        assert!(!free((1, 1, 3), "oak_leaves"));
        assert!(!free((-3, 0, 0), "andesite"));
        assert!(!free((0, 2, 1), "oak_stairs"));
    }
}
