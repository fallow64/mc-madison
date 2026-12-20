// Level four, after monona::detail. Monona Terrace capabilities brochure
// pp. 3–4, 6: circular carpet motifs, shallow bowls, window lounges and
// an open reception floor at the end of the Capitol Promenade.
use crate::World;
use std::f64::consts::FRAC_1_SQRT_2 as K;

const LIGHT: &str = "ochre_froglight";
const RIM: &str = "smooth_quartz_slab[type=top]";
const COPPER: &str = "waxed_exposed_cut_copper_slab[type=top]";

// Same shifted centre as the nine arches in monona.
fn point(u: f64, v: f64) -> (i32, i32) {
    (
        (1059. + (v + u - 0.5) * K).round() as i32,
        (137. + (v - u + 0.5) * K).round() as i32,
    )
}

fn polar(r: f64, angle: f64) -> (i32, i32) {
    point(r * angle.sin(), r * angle.cos() - 1.5)
}

pub fn detail(w: &mut World) {
    for x in 1050..=1118 {
        for z in 128..=197 {
            let u = (x - z - 922) as f64 * K + 0.5;
            let v = (x + z - 1196) as f64 * K;
            let r = u.hypot(v + 1.5);
            if v <= 34.2
                || r > 57.3
                || u.abs() >= 40.5
                || !matches!(w.get(x, 70, z), "smooth_sandstone" | "terracotta")
                || w.get(x, 71, z) != "air"
            {
                continue;
            }
            // Stretch the promenade's twin borders into a fan. A split
            // sun disc sits at the junction with the curved window walk.
            let disc = u.hypot(v - 44.);
            let sweep = u.abs().hypot(v - 26.);
            let spoke = ((u.atan2(v + 1.5) * 62.3 + 4.9).rem_euclid(9.8) - 4.9).abs();
            let carpet = if (6.1..7.3).contains(&disc) {
                "yellow_terracotta"
            } else if disc < 6.1 {
                if (disc - 3.8).abs() < 0.55 || u.abs() < 0.75 {
                    "orange_terracotta"
                } else if (u > 0.) == (disc < 3.8) {
                    "red_terracotta"
                } else {
                    "red_wool"
                }
            } else if (sweep - 8.8).abs() < 0.65 || (r - 53.).abs() < 0.6 {
                "terracotta"
            } else if (sweep - 10.4).abs() < 0.6 || (r - 54.4).abs() < 0.55 {
                "yellow_terracotta"
            } else if r > 55. || v < 35.6 || (r - 50.).abs() < 1. {
                "red_terracotta"
            } else if (spoke - 2.4).abs() < 0.58 && (r - 46.).rem_euclid(4.) < 1.2 {
                "orange_terracotta"
            } else if (x + 2 * z).rem_euclid(5) == 0 {
                "red_concrete"
            } else {
                "red_wool"
            };
            w.set(x, 70, z, carpet);

            // Curved light slots on either side of the suspended dishes.
            // Keep the high birch field between the two lowered fascias.
            let slot = (r - 52.9).abs() < 0.65 || (r - 41.).abs() < 0.62;
            if slot || (spoke < 0.56 && (r - 46.).abs() < 0.6) {
                w.set(x, 76, z, LIGHT);
            } else if w.get(x, 76, z) == "sea_lantern" {
                w.set(x, 76, z, "birch_planks");
            }
            let fascia = if (41.65..42.7).contains(&r) || (51.2..52.25).contains(&r) {
                Some(COPPER)
            } else if (42.7..44.).contains(&r) || (50.1..51.2).contains(&r) {
                Some(RIM)
            } else {
                None
            };
            if let Some(block) = fascia {
                w.set(x, 75, z, block);
            }
        }
    }
    for i in -2..=2 {
        let (x, z) = polar(47., i as f64 * 0.282);
        bowl(w, x, z);
    }
    for side in [-1., 1.] {
        for angle in [0.16, 0.46, 0.704] {
            let (x, z) = polar(51.6, side * angle);
            lounge(w, x, z, side as i32);
        }
        let (x, z) = polar(41.7, side * 0.345);
        lounge(w, x, z, 0);
        // Bronze-footed standards and planters frame the existing wood
        // partitions. Leave both ends open to the wing corridors.
        for offset in [8., 21.5, 30.] {
            let (x, z) = point(side * offset, 35.8);
            for (y, b) in [
                (71, "waxed_exposed_cut_copper"),
                (72, "smooth_quartz"),
                (73, "smooth_quartz"),
                (74, LIGHT),
                (75, "waxed_exposed_cut_copper"),
            ] {
                w.set(x, y, z, b);
            }
        }
        for (u, v) in [(10., 36.5), (18.5, 36.5), (33., 36.5)] {
            let (x, z) = point(side * u, v);
            w.set(x, 71, z, "brown_terracotta");
            w.set(x, 72, z, "dark_oak_fence");
            w.set(x, 73, z, "azalea_leaves[persistent=true]");
            w.set(x, 74, z, "azalea_leaves[persistent=true]");
        }
    }
}

fn bowl(w: &mut World, x: i32, z: i32) {
    // A single bronze suspension rod, milky diffuser, and turned-up lip.
    w.set(x, 75, z, "waxed_exposed_copper_chain");
    for dx in -2..=2 {
        for dz in -2..=2 {
            let b = match dx * dx + dz * dz {
                0 | 1 => LIGHT,
                2 => "smooth_quartz",
                4 | 5 => RIM,
                _ => continue,
            };
            w.set(x + dx, 74, z + dz, b);
        }
    }
}

fn lounge(w: &mut World, x: i32, z: i32, side: i32) {
    // A low round of chairs. Keep one side open at the window groups.
    w.set(x, 71, z, "stripped_dark_oak_wood");
    for (dx, dz, back) in [
        (2, 0, "east"),
        (-2, 0, "west"),
        (0, 2, "south"),
        (0, -2, "north"),
    ] {
        if (side < 0 && dx == 2) || (side > 0 && dz == 2) {
            continue;
        }
        let wood = if side == 0 { "dark_oak" } else { "mangrove" };
        w.set(x + dx, 71, z + dz, &format!("{wood}_stairs[facing={back}]"));
    }
    if side == 0 {
        w.set(x, 72, z, "potted_orange_tulip");
    }
}
