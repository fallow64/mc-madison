//! Illustrative deliveries and refuse collection on the private side of mapped lanes.
use crate::{World, buildings::frontage::face};
use serde_json::Value;

#[derive(Clone, Copy)]
struct Bay {
    x: i32,
    y: i32,
    z: i32,
    // Outward normal from the wall toward the service lane.
    dx: i32,
    dz: i32,
}

fn masonry(b: &str) -> bool {
    b.ends_with("_bricks")
        || b.ends_with("_terracotta")
        || b.ends_with("_concrete")
        || matches!(
            b,
            "bricks"
                | "stone"
                | "smooth_stone"
                | "polished_andesite"
                | "sandstone"
                | "smooth_sandstone"
                | "cut_sandstone"
                | "polished_granite"
        )
}

impl Bay {
    fn cell(self, side: i32, depth: i32) -> (i32, i32) {
        (
            self.x - self.dz * side + self.dx * depth,
            self.z + self.dx * side + self.dz * depth,
        )
    }
    fn fits(self, w: &World, side: i32, distance: i32) -> bool {
        // City "Other Impervious Areas" or turf. Exclude even unpainted
        // parking, driveways, gravel and every sidewalk and stair material.
        let y = self.y;
        let (x, z) = self.cell(side, 0);
        if w.ground(x, z) != y || !matches!(w.get(x, y, z), "stone" | "grass_block" | "moss_block")
        {
            return false;
        }
        let (x, z) = self.cell(side, -1);
        if !(1..=4).all(|h| masonry(w.get(x, y + h, z))) {
            return false;
        }
        // Keep a clear approach from the lane. Don't reach over parked
        // vehicles, fences, signs or a change in level to find a wall.
        (0..=distance).all(|d| {
            let (x, z) = self.cell(side, d);
            w.ground(x, z) == y && (1..=4).all(|h| w.get(x, y + h, z) == "air")
        })
    }
    fn clearance(self, w: &World) -> bool {
        // Neighbouring doors can swing into a pocket beside a blank pier.
        for side in -1..=3 {
            for d in -1..=1 {
                let (x, z) = self.cell(side, d);
                for h in 1..=3 {
                    let b = w.get(x, self.y + h, z);
                    if b.contains("_door[") || b.contains("_sign") || b.contains("_stairs") {
                        return false;
                    }
                }
            }
        }
        // Item and text displays don't necessarily own a collision block.
        let (x, z) = self.cell(1, 0);
        !w.parts
            .iter()
            .map(|p| p.pos)
            .chain(w.lettering.iter().map(|p| p.pos))
            .any(|[u, h, v]| {
                (u - x as f64 - 0.5).abs() < 3.
                    && (v - z as f64 - 0.5).abs() < 3.
                    && (h - self.y as f64 - 2.).abs() < 3.
            })
    }
    fn draw(self, w: &mut World, wide: bool, seed: usize) {
        let out = face(self.dx, self.dz);
        let put = |w: &mut World, side, h, block: &str| {
            let (x, z) = self.cell(side, 0);
            w.set(x, self.y + h, z, block);
        };
        // The slatted top of a bamboo trapdoor reads as an empty pallet.
        // Use a full stack under a crate so its bottom rests on the wood.
        let pallet = |w: &mut World, side, loaded| {
            if loaded {
                put(w, side, 1, "oak_planks");
                put(w, side, 2, &format!("barrel[facing={out}]"));
            } else {
                put(w, side, 1, &format!("bamboo_trapdoor[facing={out}]"));
            }
        };
        if seed.is_multiple_of(4) {
            pallet(w, 0, false);
            pallet(w, 1, true);
        } else {
            let paint = [
                "green_concrete",
                "cyan_terracotta",
                "blue_concrete",
                "green_terracotta",
            ][(seed / 4) % 4];
            let lid = format!("dark_oak_trapdoor[facing={out}]");
            for side in 0..=1 {
                put(w, side, 1, paint);
                put(w, side, 2, &lid);
            }
            if wide {
                pallet(w, 2, seed.is_multiple_of(3));
            }
        }
        if seed.is_multiple_of(5) {
            put(w, 0, 4, "polished_andesite_slab");
            put(w, 0, 3, "lantern[hanging=true]");
        }
    }
}

fn lane(w: &mut World, points: &[[f64; 2]], used: &mut Vec<(i32, i32)>, probes: bool) {
    for pair in points.windows(2) {
        let [x, z] = pair[0];
        let (a, b) = (pair[1][0] - x, pair[1][1] - z);
        let n = a.abs().max(b.abs()).ceil() as i32;
        'sample: for i in 0..n {
            let f = i as f64 / n as f64;
            let (u, v) = ((x + a * f).round() as i32, (z + b * f).round() as i32);
            let y = w.ground(u, v);
            if w.get(u, y, v) != "gray_concrete" {
                continue;
            }
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if (a * dx as f64 + b * dz as f64).abs() > 0.8 * a.hypot(b) {
                    continue;
                }
                for d in 4..=12 {
                    let bay = Bay {
                        x: u - d * dx,
                        y,
                        z: v - d * dz,
                        dx,
                        dz,
                    };
                    if !bay.fits(w, 0, d) || !bay.fits(w, 1, d) {
                        continue;
                    }
                    if used
                        .iter()
                        .any(|&(x, z)| (x - bay.x).pow(2) + (z - bay.z).pow(2) < 38 * 38)
                        || !bay.clearance(w)
                    {
                        continue;
                    }
                    let seed = (bay.x * 4703 + bay.z * 163).unsigned_abs() as usize;
                    let wide = bay.fits(w, 2, d);
                    bay.draw(w, wide, seed);
                    used.push((bay.x, bay.z));
                    if probes {
                        eprintln!(
                            "alley {} {y} {} dir {dx} {dz} dumpster {} pallets {} light {}",
                            bay.x,
                            bay.z,
                            !seed.is_multiple_of(4),
                            wide || seed.is_multiple_of(4),
                            seed.is_multiple_of(5)
                        );
                    }
                    continue 'sample;
                }
            }
        }
    }
}

pub fn detail(w: &mut World) {
    let probes = std::env::var_os("MADISON_PROBES").is_some();
    let mut used = Vec::<(i32, i32)>::new();
    for line in std::fs::read_to_string("data/ways.jsonl").unwrap().lines() {
        if !line.contains("\"service\"") {
            continue;
        }
        let mut way: Value = serde_json::from_str(line).unwrap();
        let t = &way["tags"];
        if t["highway"] != "service"
            || !(t["service"].is_null() || t["service"] == "alley")
            || t["access"] == "no"
            || t["indoor"] == "yes"
            || !t["tunnel"].is_null()
            || !t["bridge"].is_null()
        {
            continue;
        }
        let points: Vec<[f64; 2]> = serde_json::from_value(way["points"].take()).unwrap();
        lane(w, &points, &mut used, probes);
    }
    eprintln!("{} alley service bays", used.len());
}
