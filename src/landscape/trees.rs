//! Local, metre-scale tree models. Shape the complete tree before clipping
//! it against the streetscape so even a pruned limb has a route to its trunk.
use super::hash;

const SIDE: usize = 25;
const LAYER: usize = SIDE * SIDE;
const MID: i32 = (SIDE / 2) as i32;
const LEAF: u8 = 1;
const WOOD: u8 = 2;
const BLOOM: u8 = 3;
type Point = (i32, i32, i32);

fn index((a, y, b): Point) -> usize {
    // One empty voxel around the model for the connectivity pass.
    debug_assert!(a.abs() < MID && b.abs() < MID && (1..=27).contains(&y));
    y as usize * LAYER + (b + MID) as usize * SIDE + (a + MID) as usize
}

pub(crate) struct Tree {
    pub radius: i32,
    pub wood: &'static str,
    leaf: &'static str,
    shape: [u8; LAYER * 29],
    seed: u32,
}

#[derive(Clone, Copy, PartialEq)]
enum Form {
    Spire,
    Column,
    Vase,
    Spreading,
    Round,
    Ornamental,
}

impl Tree {
    pub fn new(x: i32, z: i32, height: i32, species: &str, street: bool) -> Self {
        use Form::*;
        let seed = hash(x, z);
        let has = |names: &[&str]| names.iter().any(|s| species.contains(s));
        let form = if has(&["Pine", "Fir", "Spruce", "Cedar", "needleleaved"]) {
            Spire
        } else if has(&[
            "Apple",
            "apple",
            "Lilac",
            "Serviceberry",
            "Dogwood",
            "Hawthorn",
            "Cornelian Cherry",
        ]) {
            Ornamental
        } else if has(&["Birch", "Ginkgo", "Pear", "Poplar", "Street Keeper"]) {
            Column
        } else if has(&["Elm", "Hackberry", "Honeylocust", "Coffeetree"]) {
            Vase
        } else if has(&["Oak", "Planetree", "Walnut"]) {
            Spreading
        } else if species.is_empty() || matches!(species, "tree" | "broadleaved") {
            // Unidentified lidar peaks get a mixture of local silhouettes.
            match seed >> 29 {
                0 | 1 => Vase,
                2 | 3 => Spreading,
                4 => Column,
                _ => Round,
            }
        } else {
            Round
        };
        let h = height.clamp(5, if form == Ornamental { 10 } else { 27 });
        let spread = match form {
            Spire => 2,
            Column => 3,
            Vase | Spreading => 4,
            _ if species.contains("Maple") => 4,
            _ => 3 + (seed % 2) as i32,
        };
        let radius = ((h * spread + 5) / 10).clamp(2, if form == Spire { 4 } else { 8 });
        let (wood, leaf) = if form == Spire {
            ("spruce_wood", "spruce_leaves[persistent=true]")
        } else if species.contains("Birch") {
            ("birch_wood", "birch_leaves[persistent=true]")
        } else if has(&["Honeylocust", "Ginkgo", "Ash"]) || species.is_empty() && seed % 11 == 1 {
            ("oak_wood", "birch_leaves[persistent=true]")
        } else if form == Ornamental || has(&["Linden", "Basswood"]) {
            ("oak_wood", "azalea_leaves[persistent=true]")
        } else if has(&["Maple", "Elm"]) || seed % 5 == 2 {
            ("dark_oak_wood", "dark_oak_leaves[persistent=true]")
        } else {
            ("oak_wood", "oak_leaves[persistent=true]")
        };
        let mut tree = Self {
            radius,
            wood,
            leaf,
            shape: [0; LAYER * 29],
            seed,
        };
        if form == Spire {
            tree.conifer(h);
        } else {
            tree.deciduous(h, form, street);
        }
        tree
    }

    // Step one axis at a time to keep bark face-connected on diagonal limbs.
    fn limb(&mut self, (a, y, b): Point, (u, v, w): Point) {
        let mut p = [a, y, b];
        let delta = [u - a, v - y, w - b];
        let steps = delta.iter().map(|d| d.abs()).max().unwrap();
        self.shape[index((a, y, b))] = WOOD;
        for i in 1..=steps {
            for axis in [1, 0, 2] {
                let d = delta[axis];
                let target = [a, y, b][axis] + (d * i + d.signum() * (steps / 2)) / steps;
                if p[axis] != target {
                    p[axis] = target;
                    self.shape[index((p[0], p[1], p[2]))] = WOOD;
                }
            }
        }
    }

    // Stagger flattened sprays around the leader with open gaps between
    // successive whorls, tapering to a two-block needle tip.
    fn conifer(&mut self, h: i32) {
        self.limb((0, 1, 0), (0, h - 2, 0));
        for y in 3..=h {
            let span = self.radius as f32 * (h - y) as f32 / (h - 3) as f32;
            let tier = (y - 3) % 3;
            let width = if h < 8 {
                span + 0.6
            } else {
                span * [1., 0.78, 0.53][tier as usize] + 0.35
            };
            let turn = self.seed.wrapping_add((y / 3) as u32) % 2;
            for a in -self.radius..=self.radius {
                for b in -self.radius..=self.radius {
                    let rib = if turn == 0 {
                        a == 0 || b == 0
                    } else {
                        a.abs() == b.abs()
                    };
                    let d = (a * a + b * b) as f32;
                    let edge = width
                        + if rib && tier == 0 && y < h - 1 {
                            0.65
                        } else {
                            0.
                        };
                    if d <= edge * edge || y <= h - 2 && d == 1. {
                        let cell = &mut self.shape[index((a, y, b))];
                        if tier == 0 && rib && d < (span - 1.).max(0.).powi(2) && turn == 0 {
                            *cell = WOOD;
                        } else {
                            *cell = (*cell).max(LEAF);
                        }
                    }
                }
            }
        }
    }

    // Separate terminal leaf clusters leave windows of sky through the crown.
    fn tuft(&mut self, (x, y, z): Point, width: i32, depth: i32, flowers: bool) {
        for j in -depth..=depth {
            if y + j < 3 {
                continue;
            }
            // Keep the top of a young crown broad enough to survive
            // pruning below the four-block sidewalk clearance.
            let vertical = (j as f32 / depth as f32).powi(2) * if depth == 1 { 0.32 } else { 1. };
            for a in -width..=width {
                for b in -width..=width {
                    let d = vertical + (a * a + b * b) as f32 / (width * width) as f32;
                    let noise = hash(x + a + 31 * (y + j), z + b + (self.seed >> 8) as i32);
                    if d <= 0.83 + (noise % 42) as f32 * 0.01 || a == 0 && b == 0 {
                        let cell = &mut self.shape[index((x + a, y + j, z + b))];
                        if *cell == 0 {
                            *cell = if flowers && d > 0.5 && noise % 7 == 1 {
                                BLOOM
                            } else {
                                LEAF
                            };
                        }
                    }
                }
            }
        }
    }

    fn deciduous(&mut self, h: i32, form: Form, street: bool) {
        use Form::*;
        let r = self.radius;
        let flowers = form == Ornamental;
        let depth = (h / 5).max(2);
        let leader = h - depth;
        let fork = match form {
            Vase => h / 3,
            Spreading => h / 5,
            _ => h / 4,
        }
        // Train the lower scaffold up over the walk. Keep the surveyed tip
        // and let short trees carry a compact crown on a single leader.
        .max(if street { (h - 3).clamp(3, 5) } else { 3 });
        self.limb((0, 1, 0), (0, fork, 0));
        if h < 7 || street && h == 7 {
            self.limb((0, fork, 0), (0, h - 1, 0));
            self.tuft((0, h - 1, 0), r, 1, flowers);
            if !street || h >= 7 {
                self.tuft((0, h - 2, 0), if street { r - 1 } else { r }, 1, flowers);
            }
            return;
        }
        let phase = self.seed as f64;
        let offset = |angle: f64, reach: f64, y| {
            (
                (angle.sin() * reach).round() as i32,
                y,
                (angle.cos() * reach).round() as i32,
            )
        };
        let tip = offset(phase, (r / 4) as f64, leader);
        self.limb((0, fork, 0), tip);
        self.tuft(tip, (r * 3 / 5).max(2), depth, flowers);

        // Split the top of a large oak into two broad, uneven lobes.
        if form == Spreading && r >= 5 {
            let upper = offset(phase + 2.8, r as f64 * 0.48, leader - 1);
            self.limb((0, fork, 0), upper);
            self.tuft(upper, r / 2, depth, false);
        }
        let count = (r + 1).max(5);
        for k in 0..count {
            // Golden angle keeps the upper forks out of line with lower ones.
            let angle = phase + 2.399963 * (k + 1) as f64;
            let variant = hash((self.seed >> 8) as i32, k);
            let (reach, rise, thickness) = match form {
                Vase => (0.78, 74, 16),
                Spreading => (0.82, 59, 14),
                Column => (0.42, 64, 22),
                _ => (0.64, 65, 19),
            };
            // Vary the edges of a street crown with lighter sprays and
            // occasional clear sky between forks, before clipping to walls.
            let light = street && variant & 1 == 0;
            let width = ((r * 2 + 2) / 5).max(2) - i32::from(light);
            let ry = (h * thickness / 100).max(2) - i32::from(light);
            let cy = (h * (rise + (variant % 23) as i32 - 11) / 100).clamp(fork + 1, h - ry);
            let length = r as f64 * (reach + ((variant >> 8) % 5) as f64 * 0.04 - 0.08);
            let end = offset(angle, length, cy);
            let bend = if variant & 4096 == 0 { 0.38 } else { -0.38 };
            // Stagger branch collars up the trunk instead of building
            // a solid knot where the stair-stepped limbs converge.
            let collar = (fork + k % (h / 5)).min(cy - 1);
            self.limb((0, fork, 0), (0, collar, 0));
            let elbow = offset(
                angle + bend,
                length * 0.52,
                (collar + cy + i32::from(street)) / 2,
            );
            self.limb((0, collar, 0), elbow);
            self.limb(elbow, end);
            self.tuft(end, width, ry, flowers);
            if r >= 4 && !light && elbow.1 < h - ry {
                // A shorter side fork turns back toward the light. Elms
                // flare high at the rim, oaks carry a long low main arm.
                let side = offset(
                    angle + bend * 1.6,
                    length * 0.79,
                    (cy + if form == Vase { -ry / 2 } else { ry }).clamp(elbow.1 + 1, h - ry),
                );
                self.limb(elbow, side);
                self.tuft(side, (width - 1).max(2), ry, flowers);
            }
        }
    }

    pub fn connected(
        &mut self,
        mut clear: impl FnMut(i32, i32, i32) -> bool,
    ) -> Vec<(i32, i32, i32, &'static str)> {
        let mut stack = vec![index((0, 1, 0))];
        let mut connected = Vec::new();
        while let Some(i) = stack.pop() {
            let part = std::mem::take(&mut self.shape[i]);
            if part == 0 {
                continue;
            }
            let a = (i % SIDE) as i32 - MID;
            let b = (i % LAYER / SIDE) as i32 - MID;
            let y = (i / LAYER) as i32;
            if !clear(a, y, b) {
                continue;
            }
            let block = match part {
                WOOD => self.wood,
                BLOOM => "flowering_azalea_leaves[persistent=true]",
                _ => self.leaf,
            };
            connected.push((a, y, b, block));
            // Foliage may never be the only support of a severed limb.
            for j in [i - 1, i + 1, i - SIDE, i + SIDE, i - LAYER, i + LAYER] {
                if self.shape[j] != 0 && (part == WOOD || self.shape[j] != WOOD) {
                    stack.push(j);
                }
            }
        }
        connected
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surveyed_heights_and_trunk_clearance() {
        for species in [
            "White Pine",
            "Birch",
            "Elm",
            "Bur Oak",
            "Lilac",
            "Maple",
            "",
        ] {
            for h in 5..=27 {
                let mut tree = Tree::new(147, -33, h, species, false);
                let blocks = tree.connected(|_, _, _| true);
                let height = if species == "Lilac" { h.min(10) } else { h };
                assert_eq!(
                    blocks.iter().map(|b| b.1).max(),
                    Some(height),
                    "{species} {h}"
                );
                assert!(
                    blocks
                        .iter()
                        .all(|&(a, y, b, _)| y >= 3 || a == 0 && b == 0)
                );
                let leaves = blocks.iter().filter(|b| b.3.contains("leaves")).count();
                assert!(leaves >= (tree.radius.pow(2) * 2) as usize, "{species} {h}");
            }
        }
    }

    #[test]
    fn small_street_trees_can_clear_a_walk() {
        for x in 1..=40 {
            let mut tree = Tree::new(x, 71, 5, "Honeylocust", true);
            let blocks = tree.connected(|a, y, b| a == 0 && b == 0 || y > 4);
            assert!(blocks.iter().filter(|b| b.3.contains("leaves")).count() >= 8);
        }
    }

    #[test]
    fn street_forks_clear_the_walk_without_losing_the_crown() {
        for h in 7..=27 {
            for x in 1..=24 {
                let mut tree = Tree::new(x, 71, h, "Elm", true);
                let blocks = tree.connected(|a, y, b| a == 0 && b == 0 || y > 4);
                assert_eq!(blocks.iter().map(|p| p.1).max(), Some(h));
                assert!(
                    blocks.iter().all(|&(a, y, b, block)| {
                        y > 5 || a == 0 && b == 0 || block != tree.wood
                    })
                );
                let leaves = blocks.iter().filter(|b| b.3.contains("leaves")).count();
                assert!(leaves >= (tree.radius.pow(2) * 2) as usize);
            }
        }
    }

    #[test]
    fn foliage_cannot_support_severed_wood() {
        let mut tree = Tree::new(13, -82, 24, "Bur Oak", false);
        let blocks = tree.connected(|a, y, _| a != 1 || y >= 18);
        assert!(blocks.iter().any(|b| b.0 > 1));
        assert!(
            blocks
                .iter()
                .all(|&(a, y, _, block)| a != 1 || y >= 18 && block != tree.wood)
        );
        assert!(
            blocks
                .iter()
                .all(|&(a, _, _, block)| a < 1 || block != tree.wood)
        );
    }
}
