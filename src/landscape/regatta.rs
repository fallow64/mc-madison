//! Summer sailing on Mendota and Monona. Coordinates are metres in the
//! local survey grid. Boat occupancy, sail trim and colours are illustrative.
use crate::World;

// Local coordinates run forward from the mast and to starboard.
struct Boat {
    x: i32,
    z: i32,
    dx: i32,
    dz: i32,
}

impl Boat {
    fn at(&self, fore: i32, side: i32) -> (i32, i32) {
        (
            self.x + fore * self.dx - side * self.dz,
            self.z + fore * self.dz + side * self.dx,
        )
    }

    fn draw(&self, w: &mut World, rig: Rig) {
        let y = w.ground(self.x, self.z);
        // Reserve the entire swing of the rig, plus clear water beyond the
        // bow float. Reject a site as a unit if earlier passes used it.
        if !matches!(y, 58 | 60)
            || !(-9..=9).all(|i| {
                (-9..=9).all(|j| {
                    let (x, z) = self.at(i, j);
                    w.get(x, y, z) == "water" && (1..=14).all(|h| w.get(x, y + h, z) == "air")
                })
            })
        {
            return;
        }
        let mut put = |i, j, h, block: &str| {
            let (x, z) = self.at(i, j);
            w.set(x, y + h, z, block);
        };
        let chain = if self.dx == 0 {
            "iron_chain[axis=z]"
        } else {
            "iron_chain[axis=x]"
        };
        let oar = if self.dx == 0 {
            "iron_chain[axis=x]"
        } else {
            "iron_chain[axis=z]"
        };
        let (paint, radius, tack) = match rig {
            Rig::Shell | Rig::Tender => {
                let tender = matches!(rig, Rig::Tender);
                let length: i32 = if tender { 1 } else { 5 };
                for i in -length..=length {
                    put(
                        i,
                        0,
                        0,
                        if tender {
                            "dark_oak_planks"
                        } else {
                            "yellow_concrete"
                        },
                    );
                    put(
                        i,
                        0,
                        1,
                        if i.abs() == length {
                            "smooth_quartz_slab"
                        } else {
                            "spruce_trapdoor"
                        },
                    );
                }
                let seats: &[i32] = if tender { &[0] } else { &[-2, 2] };
                for &seat in seats {
                    put(seat, 0, 1, "dark_oak_slab");
                    for side in [-1, 1] {
                        if tender {
                            put(seat, side, 0, "spruce_planks");
                        }
                        for j in 1..=2 {
                            put(seat, side * j, 1, oar);
                        }
                        put(seat, side * 3, 1, "red_carpet");
                        put(seat, side * 3, 0, "white_concrete");
                    }
                }
                return;
            }
            Rig::Moored(c, r) => (c, r, 0),
            Rig::Sailing(c, r, t) => (c, r, t),
        };
        let stripe = format!("{paint}_concrete");
        let cover = format!("{paint}_wool");
        let mast = radius * 2 + 3;
        // Fine ends, coloured boot stripe, recessed teak cockpit.
        for i in -radius..=radius {
            put(i, 0, 0, "white_concrete");
            put(
                i,
                0,
                1,
                if (-radius + 1..0).contains(&i) {
                    "spruce_slab"
                } else {
                    "smooth_quartz_slab"
                },
            );
            if i.abs() < radius {
                for side in [-1, 1] {
                    put(i, side, 0, &stripe);
                    put(
                        i,
                        side,
                        1,
                        if i == radius - 1 || i == 1 - radius {
                            "smooth_quartz_slab"
                        } else {
                            "white_concrete"
                        },
                    );
                }
            }
        }
        for h in 1..=mast {
            put(0, 0, h, "iron_chain[axis=y]");
        }
        if tack == 0 {
            // Covered main, companionway hatch and a white pickup float.
            for i in 1..radius {
                put(-i, 0, 3, if i == 1 { chain } else { &cover });
            }
            put(1, 0, 1, "smooth_quartz");
            put(1, 0, 2, "dark_oak_trapdoor");
            put(radius + 1, 0, 1, chain);
            put(radius + 2, 0, 0, "blue_concrete");
            put(radius + 2, 0, 1, "smooth_quartz_slab");
            return;
        }
        // The boom swings out to leeward. Bring the head back in towards
        // the mast, using half courses to soften the sloping leech.
        for i in 1..=radius {
            let side = tack * (i / 3);
            put(-i, side, 3, chain);
            let rise = (mast - 4) * 2 * (radius + 1 - i) / radius;
            for h in 0..(rise + 1) / 2 {
                let cloth = if h * 2 + 1 == rise {
                    "smooth_quartz_slab"
                } else if h == 1 && i > 1 {
                    &cover
                } else {
                    "white_wool"
                };
                put(-i, side, 4 + h, cloth);
            }
        }
        // Lower, separately sheeted jib. The gap above the foredeck
        // widens aft, leaving the slot between the two sails open.
        put(radius, 0, 1, "smooth_quartz");
        for i in 1..=radius {
            let foot = 2 + (radius - i) / 2;
            let head = 2 + (mast - 5) * (radius - i) / radius;
            for h in foot..=head {
                put(
                    i,
                    if i == 1 && h < head - 1 { tack } else { 0 },
                    h,
                    if h == head {
                        "smooth_quartz_slab"
                    } else {
                        "white_wool"
                    },
                );
            }
        }
    }
}

enum Rig {
    Moored(&'static str, i32),
    Sailing(&'static str, i32, i32),
    Shell,
    Tender,
}

pub fn detail(w: &mut World) {
    use Rig::*;
    // Sample occupied pins from data/aerial.jpg in Outdoor UW field #1.
    // Field #2 and Willow Creek lie beyond this map. Keep the fairway
    // between the two groups and the approach to the Hoofer piers open.
    for (x, z, color, r) in [
        (-743, -733, "blue", 4),
        (-725, -705, "gray", 3),
        (-677, -728, "red", 4),
        (-676, -699, "cyan", 3),
        (-623, -755, "light_gray", 4),
        (-611, -722, "blue", 3),
        (-632, -697, "gray", 4),
        (-633, -671, "red", 3),
        (-521, -756, "cyan", 4),
        (-483, -755, "blue", 3),
        (-526, -715, "gray", 3),
        (-488, -693, "red", 4),
        (-436, -743, "light_gray", 3),
        (-426, -721, "blue", 4),
        (-418, -684, "cyan", 3),
        (-392, -635, "blue", 4),
    ] {
        Boat {
            x,
            z,
            dx: -1,
            dz: 0,
        }
        .draw(w, Moored(color, r));
    }
    for (x, z, dx, dz, rig) in [
        (-619, -648, 0, -1, Tender),
        (-818, -698, 0, 1, Sailing("red", 4, -1)),
        (-573, -853, 1, 0, Sailing("light_blue", 5, 1)),
        (-304, -721, 0, -1, Sailing("yellow", 3, 1)),
        // Out from Bernard-Hoover, well north of the park swim enclosure.
        (897, -1114, -1, 0, Shell),
        // Monona sailing grounds, southeast of the Terrace and Law Park.
        (1120, 538, 0, 1, Sailing("blue", 5, -1)),
        (1276, 355, 1, 0, Sailing("orange", 4, 1)),
    ] {
        Boat { x, z, dx, dz }.draw(w, rig);
    }
}
