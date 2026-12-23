//! Outdoor recreation on the two lake shores and in the Greenbush neighborhood.
//! Coordinates are metre offsets in the same UTM grid as the roads and trees.
use crate::World;

mod basketball;
pub(crate) mod neighborhood;
mod peace;

const WHITE: &str = "white_concrete";
const POLE: &str = "andesite_wall";
const MESH: &str = "iron_bars[north=true,east=true,south=true,west=true]";
const ASPHALT: &str = "andesite";

fn clear(w: &World, x: i32, z: i32) -> bool {
    let y = w.ground(x, z);
    y > 0
        && !matches!(
            w.get(x, y, z),
            "water" | "black_concrete" | "yellow_concrete"
        )
        && (1..=4).all(|i| matches!(w.get(x, y + i, z), "air" | "short_grass" | "fern"))
}

// Rotated rectangles are sampled at every block center. Forward-only placement
// would leave gaps on Madison's diagonal streets and sidelines.
struct Court {
    x: f32,
    z: f32,
    dx: f32,
    dz: f32,
}
impl Court {
    fn new(x: f32, z: f32, dx: f32, dz: f32) -> Self {
        let len = dx.hypot(dz);
        Self {
            x,
            z,
            dx: dx / len,
            dz: dz / len,
        }
    }
    fn pos(&self, u: f32, v: f32) -> (i32, i32) {
        (
            (self.x + self.dz * u + self.dx * v).round() as i32,
            (self.z - self.dx * u + self.dz * v).round() as i32,
        )
    }
    fn surface(
        &self,
        w: &mut World,
        width: f32,
        length: f32,
        paint: impl Fn(f32, f32) -> &'static str,
    ) {
        let (cx, cz) = self.pos(0., 0.);
        let y = w.ground(cx, cz);
        let radius = (width.hypot(length)).ceil() as i32;
        for x in cx - radius..=cx + radius {
            for z in cz - radius..=cz + radius {
                let (a, b) = (x as f32 - self.x, z as f32 - self.z);
                let u = (a * self.dz - b * self.dx).abs();
                let v = (a * self.dx + b * self.dz).abs();
                if u > width || v > length || !clear(w, x, z) {
                    continue;
                }
                let g = w.ground(x, z);
                if (g - y).abs() > 1 {
                    continue;
                }
                for h in y + 1..=g + 1 {
                    w.set(x, h, z, "air");
                }
                w.set(x, y, z, paint(u, v));
                w.ground[crate::ix(x, z)] = y as u8;
            }
        }
    }
    fn basketball(&self, w: &mut World, small: bool) {
        let (a, b) = if small { (5.5, 9.5) } else { (7., 12.) };
        self.surface(w, a + 0.85, b + 0.85, |u, v| {
            let arc = u.hypot(b - v - 1.5);
            if u >= a - 0.25
                || v >= b - 0.4
                || v < 0.45
                || ((u - 2.).abs() < 0.45 && v > b - 5.)
                || ((b - v - 5.).abs() < 0.45 && u <= 2.)
                || (arc - (a - 1.)).abs() < 0.45
                || (u.hypot(v) - 1.7).abs() < 0.4
            {
                WHITE
            } else if u < 2. && v > b - 5. {
                "light_gray_concrete"
            } else {
                ASPHALT
            }
        });
        for s in [-1., 1.] {
            let (x, z) = self.pos(0., s * (b + 0.7));
            let y = w.ground(x, z);
            for i in 1..=4 {
                w.set(x, y + i, z, POLE);
            }
            for j in -1..=1 {
                let (a, c) = self.pos(j as f32, s * b);
                w.set(a, y + 4, c, WHITE);
                w.set(a, y + 3, c, WHITE);
            }
            let (a, c) = self.pos(0., s * (b - 1.));
            w.set(a, y + 3, c, "acacia_trapdoor[half=top]");
            w.set(a, y + 2, c, "cobweb");
        }
    }
    fn net(&self, w: &mut World, volley: bool) {
        let h = if volley { 3 } else { 1 };
        let (x, z) = self.pos(0., 0.);
        let y = w.ground(x, z);
        // Closely sample the top tape so angled nets meet their posts.
        for j in -22..=22 {
            let (a, b) = self.pos(j as f32 * 0.25, 0.);
            w.set(a, y + h, b, MESH);
        }
        for s in [-1., 1.] {
            let (a, b) = self.pos(s * 5.5, 0.);
            for k in w.ground(a, b) + 1..=y + h {
                w.set(a, k, b, if volley { "birch_fence" } else { POLE });
            }
        }
    }
    fn volleyball(&self, w: &mut World) {
        self.surface(w, 5.9, 10.2, |u, v| {
            if ((u - 4.).abs() < 0.45 && v < 8.5) || ((v - 8.).abs() < 0.45 && u <= 4.5) {
                "smooth_sandstone"
            } else {
                "sand"
            }
        });
        self.net(w, true);
    }
}

// Four acrylic courts share the fenced enclosure at S Bassett Street.
fn tennis(w: &mut World) {
    let grounds = Court::new(550.5, 598.5, 22., 28.);
    grounds.surface(w, 31., 18., |_, _| "green_terracotta");
    for i in [-21., -7., 7., 21.] {
        let c = Court::new(
            grounds.x + i * grounds.dz,
            grounds.z - i * grounds.dx,
            22.,
            28.,
        );
        c.surface(w, 5.9, 12.4, |u, v| {
            if u >= 5.1
                || v >= 11.5
                || (u - 4.).abs() < 0.4
                || (v - 6.4).abs() < 0.43 && u <= 4.
                || u < 0.42 && v <= 6.4
            {
                WHITE
            } else if u > 4. {
                "green_terracotta"
            } else {
                "cyan_terracotta"
            }
        });
        c.net(w, false);
    }
    fence(
        w,
        &[(564, 565), (586, 593), (537, 632), (515, 603), (564, 565)],
        3,
    );
    fence(
        w,
        &[
            (642, 501),
            (650, 512),
            (615, 564),
            (588, 551),
            (584, 546),
            (641, 500),
            (642, 501),
        ],
        1,
    );
}
fn fence(w: &mut World, p: &[(i32, i32)], height: i32) {
    for (idx, pair) in p.windows(2).enumerate() {
        let ((x, z), (a, b)) = (pair[0], pair[1]);
        let n = (x - a).abs() + (z - b).abs();
        let point = |i: i32| {
            let dx = (i * (a - x).abs() + n / 2) / n;
            (x + dx * (a - x).signum(), z + (i - dx) * (b - z).signum())
        };
        for i in 0..=n {
            if idx % 2 == 1 && n > 10 && (i - n / 2).abs() <= 2 {
                continue;
            }
            let (u, v) = point(i);
            let g = w.ground(u, v);
            let material = if i == n || i % 10 == 0 {
                POLE
            } else {
                // Explicit connections keep the diagonal mesh continuous even
                // before Minecraft sends the first neighbor updates.
                let prev = point(i - 1);
                let next = point(i + 1);
                match (prev.0 + next.0 - 2 * u, prev.1 + next.1 - 2 * v) {
                    (-1, -1) => "iron_bars[west=true,north=true]",
                    (1, -1) => "iron_bars[east=true,north=true]",
                    (-1, 1) => "iron_bars[west=true,south=true]",
                    (1, 1) => "iron_bars[east=true,south=true]",
                    _ if prev.0 == u => "iron_bars[north=true,south=true]",
                    _ => "iron_bars[east=true,west=true]",
                }
            };
            for y in 1..=height {
                w.set(u, g + y, v, material);
            }
        }
    }
}

fn rubber(w: &mut World, p: &[(i32, i32)], mat: &str) {
    let lo = p.iter().map(|i| i.1).min().unwrap();
    let hi = p.iter().map(|i| i.1).max().unwrap();
    for z in lo..=hi {
        let mut cut = vec![];
        for e in p.windows(2) {
            let ((a, b), (c, d)) = (e[0], e[1]);
            if (z >= b) != (z >= d) {
                cut.push(a + (c - a) * (z - b) / (d - b));
            }
        }
        cut.sort_unstable();
        for e in cut.chunks_exact(2) {
            for x in e[0]..=e[1] {
                let y = w.ground(x, z);
                if clear(w, x, z)
                    && !matches!(
                        w.get(x, y, z),
                        "smooth_stone" | "stone_bricks" | "polished_andesite"
                    )
                {
                    w.set(x, y, z, mat);
                }
            }
        }
    }
}

fn swing(w: &mut World, x: i32, z: i32, beam: &str) {
    let y = w.ground(x, z);
    for dx in -4i32..=4 {
        w.set(x + dx, y + 4, z, beam);
        if dx.abs() == 4 {
            for k in w.ground(x + dx, z) + 1..y + 4 {
                w.set(x + dx, k, z, POLE);
            }
        } else if dx % 2 != 0 {
            for k in 1..=3 {
                w.set(x + dx, y + k, z, "iron_chain[axis=y]");
            }
        } else if dx != 0 {
            w.set(x + dx, y + 1, z, "dark_oak_slab[type=top]");
        }
    }
}

fn tower(w: &mut World, x: i32, z: i32, frame: &str, slide: &str) {
    let y = w.ground(x, z);
    for dx in -1i32..=1 {
        for dz in -1i32..=1 {
            w.set(x + dx, y + 2, z + dz, frame);
            w.set(x + dx, y + 5, z + dz, "smooth_sandstone_slab");
            if dx != 0 && dz != 0 {
                for k in w.ground(x + dx, z + dz) + 1..y + 5 {
                    w.set(x + dx, k, z + dz, "dark_oak_fence");
                }
            }
        }
    }
    w.set(x, y + 5, z, "smooth_sandstone");
    w.set(x, y + 6, z, "smooth_sandstone_slab");
    w.set(x, y + 1, z - 2, "birch_stairs[facing=south]");
    w.set(x, y + 2, z + 2, slide);
    w.set(x, y + 1, z + 3, slide);
    w.set(x, y + 1, z + 4, "smooth_red_sandstone_slab");
    for dx in [-1, 1] {
        w.set(x + dx, y + 2, z + 2, "acacia_fence");
        w.set(x + dx, y + 1, z + 3, "acacia_fence");
    }
}

fn playspaces(w: &mut World) {
    // Jenni and Kyle Foundation playground, including the looped path.
    let loop_path = [
        (-436, 979),
        (-430, 977),
        (-423, 978),
        (-416, 984),
        (-408, 985),
        (-403, 989),
        (-402, 992),
        (-404, 1000),
        (-408, 1002),
        (-415, 999),
        (-424, 1005),
        (-430, 1004),
        (-434, 997),
        (-440, 997),
        (-443, 993),
        (-442, 987),
        (-436, 979),
    ];
    rubber(w, &loop_path, "green_terracotta");
    for p in loop_path.windows(2) {
        let ((x, z), (a, b)) = (p[0], p[1]);
        let n = (a - x).abs() + (b - z).abs();
        for i in 0..=n {
            let (u, v) = (x + (a - x) * i / n, z + (b - z) * i / n);
            let g = w.ground(u, v);
            if clear(w, u, v)
                && matches!(
                    w.get(u, g, v),
                    "green_terracotta" | "grass_block" | "moss_block"
                )
            {
                w.set(u, g, v, "smooth_stone");
            }
        }
    }
    swing(w, -410, 993, "purple_concrete");
    for x in [-427, -421] {
        tower(w, x, 986, "purple_concrete", "yellow_concrete");
    }
    let y = w.ground(-427, 986);
    for x in -425..=-423 {
        w.set(x, y + 2, 986, "lime_concrete");
        for z in [985, 987] {
            w.set(x, y + 3, z, "warped_fence[east=true,west=true]");
        }
    }
    // Half-block rises from the west side of the play deck.
    for j in 0..=8 {
        let (x, h) = (-437 + j, y + 1 + j / 5);
        for z in 985..=987 {
            w.set(
                x,
                h,
                z,
                if j % 5 < 2 && z == 986 {
                    "warped_slab"
                } else {
                    "lime_concrete"
                },
            );
            if z != 986 {
                w.set(x, h + 1, z, "warped_fence[east=true,west=true]");
            }
        }
    }
    for x in -436..=-432 {
        w.set(x, y + 3, 994, "purple_concrete");
        if x == -436 || x == -432 {
            for h in 1..=2 {
                w.set(x, y + h, 994, "purple_concrete");
            }
        }
    }
    for x in -429..=-427 {
        w.set(x, y + 1, 1002, "spruce_stairs[facing=south]");
    }

    rubber(
        w,
        &[
            (-306, 863),
            (-309, 858),
            (-331, 864),
            (-329, 874),
            (-315, 875),
            (-306, 863),
        ],
        "cyan_terracotta",
    );
    swing(w, -325, 869, "blue_concrete");
    tower(w, -313, 863, "blue_concrete", "lime_concrete");
    let y = w.ground(-316, 871);
    for dx in -2..=2 {
        w.set(
            -316 + dx,
            y + 1,
            871,
            if dx == 0 {
                POLE
            } else {
                "acacia_slab[type=top]"
            },
        );
    }

    rubber(
        w,
        &[
            (66, 1035),
            (73, 1041),
            (80, 1044),
            (87, 1044),
            (95, 1037),
            (90, 1031),
            (84, 1031),
            (77, 1024),
            (66, 1035),
        ],
        "packed_mud",
    );
    swing(w, 87, 1036, "stripped_spruce_log[axis=x]");
    tower(w, 76, 1032, "stripped_spruce_wood", "smooth_red_sandstone");

    // Edward Klief and James Madison Parks.
    rubber(
        w,
        &[
            (-1103, 639),
            (-1105, 660),
            (-1092, 661),
            (-1089, 649),
            (-1085, 646),
            (-1073, 638),
            (-1081, 627),
            (-1092, 628),
            (-1092, 637),
            (-1103, 639),
        ],
        "gray_terracotta",
    );
    swing(w, -1098, 651, "light_blue_concrete");
    tower(w, -1085, 634, "white_concrete", "blue_concrete");
    rubber(
        w,
        &[
            (847, -919),
            (839, -925),
            (843, -929),
            (842, -934),
            (859, -934),
            (858, -924),
            (853, -924),
            (847, -919),
        ],
        "packed_mud",
    );
    swing(w, 853, -930, "dark_oak_planks");
    tower(w, 844, -928, "cyan_concrete", "yellow_concrete");
}

fn picnic(w: &mut World, x: i32, z: i32) {
    let y = w.ground(x, z);
    for dx in -1..=1 {
        for dz in -1..=1 {
            if !clear(w, x + dx, z + dz) || w.ground(x + dx, z + dz) != y {
                return;
            }
        }
    }
    for dx in -1..=1 {
        w.set(x + dx, y + 1, z, "spruce_slab[type=top]");
        for dz in [-1, 1] {
            w.set(x + dx, y + 1, z + dz, "oak_slab");
        }
    }
}

fn fields(w: &mut World) {
    // No permanent chalk in the summer aerial. Alternate mowing passes on
    // existing turf only, keeping paths, shade trees and grade intact.
    for (cx, cz, dx, dz, a, b) in [
        (-370, 925, 0.69f32, 0.72f32, 34., 46.),
        (770, -871, 0.52, 0.85, 36., 40.),
    ] {
        for i in -62..=62 {
            for j in -62..=62 {
                let (u, v) = (dx * i as f32 + dz * j as f32, dz * i as f32 - dx * j as f32);
                if u.abs() > a || v.abs() > b || u.rem_euclid(12.) < 6. {
                    continue;
                }
                let (x, z) = (cx + i, cz + j);
                let g = w.ground(x, z);
                if w.get(x, g, z) == "grass_block" {
                    w.set(x, g, z, "moss_block");
                }
            }
        }
    }
}

pub fn detail(w: &mut World) {
    peace::detail(w);
    basketball::detail(w);
    for (x, z, a, b, small) in [
        (669.3, -852., 19., -17., false),
        (682.1, -837.7, 19., -17., false),
        (-1123., 613.4, 25.5, 0.4, false),
        (583.8, 569.6, 15.4, 20.3, false),
        (107.7, 1004., 16., -12., true),
    ] {
        Court::new(x, z, a, b).basketball(w, small);
    }
    for (x, z, a, b) in [
        (-499.7, 1036.3, 2.6, 20.3),
        (-511.4, 1037.8, 2.6, 20.3),
        (-1116.2, 638.9, -0.5, 22.),
        (894.3, -959.8, 18.5, -16.6),
    ] {
        Court::new(x, z, a, b).volleyball(w);
    }
    tennis(w);
    playspaces(w);
    for (x, z) in [(669, -828), (867, -931), (-465, 1048), (-261, 815)] {
        picnic(w, x, z);
    }
    fields(w);
}
