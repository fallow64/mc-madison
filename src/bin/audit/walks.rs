//! Find two-way walks on the *exported* blocks. No diagonals, jumping,
//! swimming, lawn shortcuts, clipping through corners or using closed doors.
//! Retain several surfaces per column for bridges, piers and the stadium tunnel.
//! Straight stair flights can be traversed in either direction. Corner stairs
//! and many partial blocks are left for visual inspection.
use super::{Chunk, Pos, Report, State};
use std::collections::VecDeque;

const START: Pos = [689, 79, -274];
// Feet coordinates on paved approaches, rather than on building centroids.
const WALKS: &[(&str, Pos)] = &[
    ("Meriter covered drive", [-676, 61, 694]),
    ("Meriter waiting room", [-682, 61, 703]),
    ("Meriter upper landing", [-685, 67, 714]),
    ("South Park fuel island", [-658, 61, 1009]),
    ("South Park shop aisle", [-677, 61, 1000]),
    ("Adams side porch", [-1326, 62, 683]),
    ("Orchard laundry folding table", [-1168, 62, 772]),
    ("Hawthorne Court grating", [-262, 63, -174]),
    ("Regent shop windows", [-1430, 62, 515]),
    ("Chamberlin stair apron", [-929, 77, -197]),
    ("Grainger case room", [-705, 68, 12]),
    ("Mosse student exhibition", [-530, 66, -115]),
    ("Agricultural Engineering walk", [-1390, 73, -256]),
    ("Broom courtyard", [525, 63, 396]),
    ("Brittingham path junction", [-455, 60, 1034]),
    ("Vilas verge walk", [-801, 63, 1034]),
    ("Charter service drive walk", [-980, 72, -23]),
    ("Iota Court apron", [83, 74, -543]),
    ("Babcock entrance walk", [-1492, 69, -161]),
    ("Railroad Street landing", [1439, 62, -484]),
    ("Butler driveway walk", [860, 65, -586]),
    ("East Main corner", [1030, 78, -255]),
    ("Franklin Street walk", [961, 62, -716]),
    ("Sellery west court", [-517, 66, 147]),
    ("Sellery east court", [-499, 66, 148]),
    ("Nick member services", [-457, 65, 209]),
    ("Nick Power House", [-459, 59, 233]),
    ("Nick lap pool deck", [-407, 59, 230]),
    ("Nick court 1", [-459, 65, 239]),
    ("Nick fitness balcony", [-442, 70, 207]),
    ("Nick court 3", [-369, 76, 239]),
    ("Nick track", [-405, 82, 210]),
    ("Nick Revolution", [-443, 59, 223]),
    ("Nick Momentum", [-359, 70, 210]),
    ("Nick Balance", [-382, 76, 207]),
    ("Nick Spark", [-359, 76, 210]),
    ("Nick Elevation", [-459, 82, 212]),
    ("Nick west racquetball", [-419, 82, 215]),
    ("Nick east racquetball", [-405, 82, 215]),
    ("Nick sprint ramp landing", [-464, 82, 205]),
    ("Nick track far side", [-405, 82, 255]),
    ("Nick diving well", [-381, 59, 230]),
    ("N Lake coach boarding", [-350, 63, 127]),
    ("North Park overpass", [-585, 72, -241]),
    ("Mosse upper plaza", [-541, 66, -181]),
    ("Valentia coffee", [-449, 66, -46]),
    ("Walgreens aisle", [-450, 66, 30]),
    ("Anytime Fitness", [-451, 66, 42]),
    ("Pitaya", [-451, 66, 7]),
    ("Majestic box office", [1018, 78, -179]),
    ("East Wilson at Tempest", [1108, 74, -80]),
    ("Quarter Row corner lounge", [215, 63, 628]),
    ("Capitol rotunda", [754, 88, -196]),
    ("State Street", [-10, 67, -234]),
    ("Station One apron", [277, 65, -93]),
    ("Station One engine floor", [270, 65, -100]),
    ("Station One hose bench", [264, 65, -104]),
    ("Station One gear racks", [251, 65, -94]),
    ("Museum book exchange", [750, 76, -408]),
    ("Mansion Hill book exchange", [471, 74, -476]),
    ("Regent book exchange", [-1088, 61, 533]),
    ("MacTaggart’s stair landing", [-32, 74, -424]),
    ("MacTaggart’s deli", [-42, 69, -426]),
    ("Madtown Wash front aisle", [-14, 62, 84]),
    ("Madtown Wash folding table", [-9, 62, 93]),
    ("Brittingham garden gate", [-257, 60, 850]),
    ("Brittingham garden plots", [-257, 60, 864]),
    ("Brittingham garden south walk", [-251, 60, 875]),
    ("Campus Hardware threshold", [90, 63, 433]),
    ("Echo Tap corner", [149, 64, 517]),
    ("Echo Tap inside", [149, 64, 513]),
    ("Echo Tap patio", [138, 64, 501]),
    ("WORT control room", [196, 63, 603]),
    ("WORT recording booth", [189, 63, 602]),
    ("South Bedford rail crossing", [270, 62, 680]),
    ("South Bedford at North Shore", [345, 60, 761]),
    ("Brittingham Park Path", [359, 60, 810]),
    ("Brittingham Boathouse porch", [328, 60, 911]),
    ("Brittingham Boathouse workshop", [323, 60, 911]),
    ("Royal Mart coolers", [195, 68, -246]),
    ("Anthology print table", [339, 68, -241]),
    ("Sencha Tea Bar counter", [358, 68, -230]),
    ("Goodman’s watch cases", [366, 69, -232]),
    ("Orpheum box office", [378, 69, -232]),
    ("Orpheum balcony", [390, 74, -266]),
    ("Leopold’s entrance", [-1183, 61, 544]),
    ("Leopold’s book stacks", [-1188, 61, 554]),
    ("Leopold’s reading corner", [-1192, 61, 557]),
    ("Lisa Link Peace Park fountain", [61, 68, -255]),
    ("Peace Park upper walk", [60, 69, -265]),
    ("Peace Park chess tables", [63, 69, -276]),
    ("Period Garden Park west bench", [566, 77, -644]),
    ("Period Garden Park east bench", [574, 77, -640]),
    ("Capitol west approach", [650, 80, -201]),
    ("Chazen passage", [-461, 66, -137]),
    ("Library Mall", [-448, 64, -295]),
    ("Memorial Union Terrace", [-508, 63, -471]),
    ("Goodspeed Pier", [-381, 62, -500]),
    ("Alumni Park entrance", [-453, 63, -370]),
    ("Rathskeller patio", [-515, 65, -433]),
    ("Rathskeller dining hall", [-514, 65, -421]),
    ("Main Lounge", [-514, 70, -421]),
    ("Hamel Family Browsing Library", [-530, 70, -414]),
    ("Daily Scoop counter", [-472, 65, -420]),
    ("Wisconsin Union Theater lobby", [-545, 66, -397]),
    ("Howard Temin Lakeshore Path", [-806, 63, -526]),
    ("East Campus Mall book arrival", [-465, 66, 47]),
    ("Mosse Humanities book arrival", [-579, 67, -151]),
    ("Chadbourne book arrival", [-650, 69, -173]),
    ("The Nick book arrival", [-464, 66, 193]),
    ("Southwest Path book arrival", [-839, 63, 273]),
    ("Vilas Hall book arrival", [-465, 66, -21]),
    ("Greenbush book arrival", [-949, 64, 808]),
    ("Chadbourne front court", [-614, 68, -138]),
    ("College Library windows", [-624, 77, -484]),
    ("College Library west desks", [-663, 77, -484]),
    ("College Library group room", [-638, 77, -473]),
    ("The Sett bowling", [-1170, 61, 99]),
    ("The Sett billiards", [-1171, 61, 85]),
    ("The Sett climbing wall", [-1181, 61, 80]),
    ("Geology Museum gallery", [-1045, 66, 238]),
    ("Geology Museum cave", [-1044, 66, 221]),
    ("Ingersoll Physics Museum sound bench", [-988, 77, -139]),
    ("Ingersoll Physics Museum puzzle", [-998, 77, -141]),
    ("Children’s Museum welcome desk", [737, 75, -432]),
    ("Children’s Museum Wildernest", [734, 75, -440]),
    ("Children’s Museum sky bridge", [734, 86, -445]),
    ("Children’s Museum Rooftop Ramble", [744, 91, -444]),
    ("Children’s Museum Capitol Overlook", [752, 91, -408]),
    ("Children’s Museum Wonderground", [748, 70, -460]),
    ("Possible-opolis climber", [736, 82, -442]),
    ("Possible-opolis diner", [750, 82, -440]),
    ("Possible-opolis puzzle", [739, 82, -449]),
    ("Monona Grand Terrace", [1091, 71, 169]),
    ("Monona lake windows", [1098, 71, 176]),
    ("Camp Randall south club", [-1586, 71, 352]),
    ("Camp Randall field view", [-1577, 71, 346]),
    ("East Campus Mall underpass", [-486, 61, 367]),
    ("Camp Randall Memorial Arch", [-1310, 66, 144]),
    ("James Madison Park", [965, 67, -963]),
    ("Edgewater plaza", [268, 74, -708]),
    ("Edgewater pier walk", [249, 62, -728]),
    ("Monona Terrace street approach", [1014, 76, 92]),
    ("Monona Terrace roof", [1053, 79, 131]),
    ("Monona west underpass", [968, 59, 244]),
    ("Monona east underpass", [1179, 59, 65]),
    ("Law Park pier", [621, 60, 676]),
    ("Kohl Center Gate A", [-288, 64, 305]),
    ("Camp Randall north arcade", [-1580, 66, 134]),
    ("Camp Randall field tunnel", [-1580, 64, 174]),
];

#[derive(Clone, Copy, PartialEq)]
enum Block {
    Air,
    Full,
    Half,
    // Axis and direction of ascent, positive toward east or south.
    Stair(Axis, bool),
    Carpet,
    OpenDoor(Axis),
    Barrier,
}

impl Block {
    fn from(state: &State) -> Self {
        match state.name.as_str() {
            // Flat rails have no collision. Excluding them cuts every
            // street crossing between downtown and the Monona lakeshore.
            "rail" if !state.prop("shape").starts_with("ascending_") => Self::Air,
            "air" | "light" => Self::Air,
            _ if state.kind == "door" && state.prop("open") == "true" => {
                Self::OpenDoor(match state.prop("facing") {
                    "north" | "south" => Axis::Z,
                    "east" | "west" => Axis::X,
                    _ => return Self::Barrier,
                })
            }
            "smooth_stone"
            | "iron_block"
            | "stone_bricks"
            | "tuff"
            | "polished_tuff"
            | "polished_blackstone"
            | "stripped_dark_oak_wood"
            | "polished_andesite"
            | "bricks"
            | "smooth_sandstone"
            | "smooth_quartz"
            | "quartz_bricks"
            | "terracotta"
            | "sea_lantern"
            | "cut_sandstone"
            | "polished_diorite"
            | "waxed_exposed_copper_grate"
            | "bamboo_mosaic"
            | "ochre_froglight"
            | "waxed_oxidized_copper_grate"
            | "waxed_oxidized_cut_copper"
            | "stripped_oak_log"
            | "polished_granite"
            | "andesite"
            | "cobblestone"
            | "gravel"
            | "stone"
            | "calcite"
            | "bone_block"
            | "gold_block"
            | "packed_mud" => Self::Full,
            name if name.ends_with("_wool")
                || name.ends_with("_planks")
                || name.ends_with("_concrete")
                || name.ends_with("_terracotta") =>
            {
                Self::Full
            }
            name if name.ends_with("_stairs")
                && matches!(state.prop("half"), "" | "bottom")
                && matches!(state.prop("shape"), "" | "straight") =>
            {
                match state.prop("facing") {
                    "north" => Self::Stair(Axis::Z, false),
                    "south" => Self::Stair(Axis::Z, true),
                    "east" => Self::Stair(Axis::X, true),
                    "west" => Self::Stair(Axis::X, false),
                    _ => Self::Barrier,
                }
            }
            name if name.ends_with("_slab") => {
                if matches!(state.prop("type"), "top" | "double") {
                    Self::Full
                } else {
                    Self::Half
                }
            }
            name if name.ends_with("_carpet") => Self::Carpet,
            _ => Self::Barrier,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Axis {
    X,
    Z,
}

// Heights in sixteenths, including thin thresholds. Two full blocks of
// clearance even where the player's body spans both sides of a step.
#[derive(Clone, Copy)]
struct Surface {
    feet: u16,
    ceiling: u16,
    axis: Option<Axis>,
    uphill: Option<bool>,
}
impl Surface {
    fn at(y: u16, base: Block, above: [Block; 3]) -> Option<Self> {
        let floor = (y + 1) * 16;
        // Pass straight through paired open door halves. Turning across
        // an open leaf would clip its hinge, even with enough headroom.
        if let (Block::Full, Block::OpenDoor(axis), Block::OpenDoor(upper)) =
            (base, above[0], above[1])
        {
            return (axis == upper).then_some(Self {
                feet: floor,
                ceiling: floor + 32,
                axis: Some(axis),
                uphill: None,
            });
        }
        let (feet, skip) = match (base, above[0]) {
            (Block::Half, Block::Air) => (floor - 8, 0),
            (Block::Full | Block::Stair(..), Block::Air) => (floor, 0),
            (Block::Full, Block::Carpet) => (floor + 1, 1),
            _ => return None,
        };
        let n = above
            .into_iter()
            .skip(skip)
            .take_while(|&s| s == Block::Air)
            .count()
            + skip;
        let ceiling = floor + n as u16 * 16;
        let (axis, uphill) = match base {
            Block::Stair(axis, positive) => (Some(axis), Some(positive)),
            _ => (None, None),
        };
        (ceiling >= feet + 32).then_some(Self {
            feet,
            ceiling,
            axis,
            uphill,
        })
    }
    fn along(self, axis: Axis) -> bool {
        self.axis.is_none_or(|a| a == axis)
    }
    fn edge(self, positive: bool) -> u16 {
        if self.uphill == Some(!positive) {
            self.feet - 8
        } else {
            self.feet
        }
    }

    // An upright stair has two treads half a metre apart. Match the
    // contacting edges, then check headroom at the *high* tread as well.
    fn connects(self, other: Self, positive: bool) -> bool {
        self.edge(positive).abs_diff(other.edge(!positive)) <= 9
            && self.ceiling.min(other.ceiling) >= 32 + self.feet.max(other.feet)
    }
}

// Feet on the exported pavement. Follow the northeast walk to Doty,
// cross to the southwest side, then use the signed crossing at North Shore.
const BEDFORD: &[Pos] = &[
    [186, 62, 344],
    [99, 62, 423],
    [77, 63, 441], // Full landing just west of the half step.
    [101, 63, 465],
    [107, 63, 472],
    [133, 64, 501],
    [149, 64, 518],
    [158, 64, 529],
    [186, 64, 559],
    [216, 63, 593],
    [203, 63, 605],
    [215, 62, 619],
    [270, 62, 680],
    [282, 62, 696],
    [305, 61, 718],
    [324, 61, 740],
    [345, 60, 761],
    [353, 60, 745],
    [377, 60, 769],
    [371, 60, 780],
    [359, 60, 810],
    [343, 60, 843],
    [333, 60, 865],
    [322, 60, 889],
    [314, 60, 904],
    [318, 60, 906],
    [323, 60, 907],
    [323, 60, 911],
    [328, 60, 911],
    [334, 60, 910],
];

// Follow the south sidewalk past the Majestic, cross Doty and round
// the corner onto the uphill side of East Wilson.
const KING_WILSON: &[Pos] = &[
    [950, 80, -182],
    [963, 80, -182],
    [992, 78, -180],
    [1018, 78, -179],
    [1046, 77, -177], // Level side of the raised curb.
    [1058, 76, -173],
    [1082, 76, -173],
    [1111, 74, -172],
    [1136, 73, -171],
    [1156, 72, -169],
    [1186, 70, -167],
    [1196, 70, -165],
    [1191, 70, -154],
    [1168, 71, -138],
    [1144, 72, -117],
    [1124, 73, -97],
    [1108, 74, -80],
];

fn near_walk([ax, _, az]: Pos, [bx, _, bz]: Pos, x: i32, z: i32) -> bool {
    let (dx, dz) = (bx - ax, bz - az);
    let (u, v) = (x - ax, z - az);
    let length = dx * dx + dz * dz;
    let along = u * dx + v * dz;
    if along <= 0 {
        u * u + v * v <= 9
    } else if along >= length {
        (x - bx).pow(2) + (z - bz).pow(2) <= 9
    } else {
        (u * dz - v * dx).pow(2) <= 9 * length
    }
}

const NONE: u32 = u32::MAX;
struct Landing {
    height: Surface,
    next: u32,
    steps: u32,
}

pub(super) struct Walks {
    blocks: Vec<Block>,
    first: Vec<u32>,
    landings: Vec<Landing>,
    x0: i32,
    z0: i32,
    stride: usize,
}

impl Walks {
    pub(super) fn new([x0, z0, x1, z1]: [i32; 4]) -> Self {
        // Pad the chunk bounds with an empty rim so a neighbor does not
        // wrap into the next row at an outermost street.
        let stride = ((x1 - x0 + 1) * 16 + 2) as usize;
        let height = ((z1 - z0 + 1) * 16 + 2) as usize;
        Self {
            blocks: Vec::new(),
            first: vec![NONE; stride * height],
            landings: Vec::new(),
            x0: x0 * 16 - 1,
            z0: z0 * 16 - 1,
            stride,
        }
    }
    fn index(&self, x: i32, z: i32) -> usize {
        (z - self.z0) as usize * self.stride + (x - self.x0) as usize
    }
    pub(super) fn add(&mut self, cx: i32, cz: i32, c: &Chunk, states: &[State]) {
        self.blocks
            .extend(states[self.blocks.len()..].iter().map(Block::from));
        let start = self.index(cx * 16, cz * 16);
        for y in 55..=109 {
            for i in 0..256 {
                let k = y * 256 + i;
                let id = |j| self.blocks[c.blocks[j] as usize];
                let base = id(k);
                if !matches!(base, Block::Full | Block::Half | Block::Stair(..)) {
                    continue;
                }
                let Some(height) =
                    Surface::at(y as u16, base, [id(k + 256), id(k + 512), id(k + 768)])
                else {
                    continue;
                };
                let cell = start + (i / 16) * self.stride + i % 16;
                let next = self.first[cell];
                self.first[cell] = self.landings.len() as u32;
                self.landings.push(Landing {
                    height,
                    next,
                    steps: NONE,
                });
            }
        }
    }
    fn locate(&self, [x, y, z]: Pos) -> Option<(usize, u32)> {
        self.locate_feet(x, (y * 16) as u16, z)
    }
    fn locate_feet(&self, x: i32, feet: u16, z: i32) -> Option<(usize, u32)> {
        if x < self.x0 || z < self.z0 || x - self.x0 >= self.stride as i32 {
            return None;
        }
        let cell = self.index(x, z);
        let mut id = *self.first.get(cell)?;
        while id != NONE {
            let node = &self.landings[id as usize];
            if node.height.uphill.is_none() && node.height.feet == feet {
                return Some((cell, id));
            }
            id = node.next;
        }
        None
    }
    fn flood(
        &mut self,
        start: (usize, u32),
        inside: impl Fn(usize) -> bool,
        mut mark: impl FnMut(u32),
    ) {
        mark(start.1);
        self.landings[start.1 as usize].steps = 0;
        let mut q = VecDeque::from([start]);
        while let Some((cell, id)) = q.pop_front() {
            let here = &self.landings[id as usize];
            let height = here.height;
            let steps = here.steps + 1;
            for dest in [cell - 1, cell + 1, cell - self.stride, cell + self.stride] {
                if !inside(dest) {
                    continue;
                }
                let axis = if dest.abs_diff(cell) == 1 {
                    Axis::X
                } else {
                    Axis::Z
                };
                if !height.along(axis) {
                    continue;
                }
                let mut j = self.first[dest];
                while j != NONE {
                    let next = &mut self.landings[j as usize];
                    if next.steps == NONE
                        && next.height.along(axis)
                        && height.connects(next.height, dest > cell)
                    {
                        next.steps = steps;
                        mark(j);
                        q.push_back((dest, j));
                    }
                    j = next.next;
                }
            }
        }
    }

    // A route from spawn can succeed by taking a parallel street. Require
    // each walk to pass each corner in order, within three metres
    // of the sidewalk center line or the indicated crossing.
    fn route(
        &mut self,
        report: &mut Report,
        points: &[Pos],
        [missing, broken, segments]: [&'static str; 3],
    ) -> u32 {
        let mut marked = Vec::new();
        let mut total = 0;
        for pair in points.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            let (Some(from), Some(to)) = (self.locate(a), self.locate(b)) else {
                report.hit(
                    missing,
                    if self.locate(a).is_none() { a } else { b },
                    "check the pavement",
                );
                continue;
            };
            let (x0, z0, stride) = (self.x0, self.z0, self.stride);
            self.flood(
                from,
                |i| {
                    let x = x0 + (i % stride) as i32;
                    let z = z0 + (i / stride) as i32;
                    near_walk(a, b, x, z)
                },
                |id| marked.push(id),
            );
            let steps = self.landings[to.1 as usize].steps;
            for id in marked.drain(..) {
                self.landings[id as usize].steps = NONE;
            }
            if steps == NONE {
                report.hit(broken, a, format!("toward {b:?}"));
            } else {
                total += steps;
                report.count(segments);
            }
        }
        total
    }

    // A route around a dip can be perfectly walkable. Also test the
    // pavement itself on level sections through the original defects.
    fn pavement(&self, report: &mut Report) {
        for (name, [x, y, z], [dx, dz], len) in [
            ("Rodney Court", [-29, 60, 853], [1, 1], 33),
            ("South Park approach", [-650, 61, 1351], [0, 1], 25),
            ("South Park lanes", [-660, 61, 1365], [1, 0], 20),
            ("North Shore", [458, 61, 687], [1, 0], 15),
            ("John Nolen bend", [629, 61, 575], [1, 0], 23),
            ("East Dayton", [628, 73, -409], [1, 0], 20),
            ("North Hamilton", [769, 69, -537], [0, 1], 21),
            ("Brooks skywalk approach", [-762, 61, 660], [0, 1], 13),
            ("Gilman drive", [-57, 69, -281], [1, 0], 12),
            ("Chadbourne", [-1683, 69, 396], [0, 1], 21),
            ("South Brooks", [-762, 67, 803], [0, 1], 23),
            ("East Mifflin apron", [1236, 61, -770], [-1, 0], 20),
            ("West Johnson", [212, 67, -150], [-1, 1], 15),
            ("West Gorham", [-32, 63, -79], [1, 1], 11),
            ("Hawthorne Court", [-262, 63, -176], [0, 1], 5),
            ("Monroe walk", [-1412, 64, 357], [1, 0], 12),
            ("Chamberlin apron", [-932, 77, -197], [1, 0], 7),
        ] {
            for i in 0..len {
                let p = [x + i * dx, y, z + i * dz];
                if let Some((_, id)) = self.locate(p)
                    && self.landings[id as usize].steps != NONE
                {
                    report.count("level pavement samples");
                } else {
                    report.hit("check street level", p, name);
                }
            }
        }
    }

    // The awning leaves just enough room to climb straight from the street
    // to the door. Both ends can still be reached around a missing half-step.
    fn doorway(&self, report: &mut Report) {
        let mut previous: Option<Surface> = None;
        for (z, feet) in [(731, 62 * 16), (732, 62 * 16 + 8), (733, 63 * 16)] {
            let Some(step) = self
                .locate_feet(-1256, feet, z)
                .map(|(_, id)| &self.landings[id as usize])
                .filter(|step| {
                    step.steps != NONE
                        && step.height.along(Axis::Z)
                        && previous.is_none_or(|p| p.connects(step.height, true))
                })
            else {
                report.hit(
                    "broken doorway approach",
                    [-1256, i32::from(feet / 16), z],
                    format_args!("expected reachable feet at y={}", f32::from(feet) / 16.0),
                );
                return;
            };
            previous = Some(step.height);
        }
        report.count("doorway approaches");
    }

    pub(super) fn verify(mut self, report: &mut Report) {
        let Some(start) = self.locate(START) else {
            report.hit("missing arrival pavement", START, "check the spawn");
            return;
        };
        let total = self.route(
            report,
            BEDFORD,
            [
                "missing Bedford landing",
                "broken Bedford connection",
                "Bedford segments",
            ],
        );
        println!(
            "West Washington to the boathouse via South Bedford, {total} steps on connected segments"
        );
        let total = self.route(
            report,
            KING_WILSON,
            [
                "missing King/Wilson landing",
                "broken King/Wilson connection",
                "King/Wilson segments",
            ],
        );
        println!("Capitol Square to East Wilson via King, {total} steps on connected segments");
        self.flood(start, |_| true, |_| {});
        self.pavement(report);
        self.doorway(report);
        // Optional camera support for scripts/review/survey.py. Write one
        // low, level, reachable landing per column, in sixteenths of a block.
        if let Some(path) = std::env::var_os("MADISON_WALK_GRID") {
            use std::io::{BufWriter, Write};
            let mut grid = BufWriter::new(std::fs::File::create_new(path).unwrap());
            for value in [self.x0, self.z0, self.stride as i32] {
                grid.write_all(&value.to_le_bytes()).unwrap();
            }
            for &first in &self.first {
                let mut id = first;
                let mut feet = 0u16;
                while id != NONE {
                    let landing = &self.landings[id as usize];
                    if landing.steps != NONE && landing.height.uphill.is_none() {
                        feet = landing.height.feet;
                    }
                    id = landing.next;
                }
                grid.write_all(&feet.to_le_bytes()).unwrap();
            }
            grid.flush().unwrap();
        }
        for &(name, pos) in WALKS {
            match self
                .locate(pos)
                .map(|(_, j)| self.landings[j as usize].steps)
            {
                Some(NONE) => report.hit("check paved route", pos, name),
                None => report.hit("missing route endpoint", pos, name),
                Some(steps) => {
                    report.count("two-way walks");
                    println!("Walk to {name}, {steps} blocks each way");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Block::*, *};
    #[test]
    fn walk_corridor_follows_the_diagonal_and_stops_at_the_ends() {
        let a = [10, 64, 12];
        let b = [40, 60, 52];
        assert!(near_walk(a, b, 25, 32));
        assert!(near_walk(b, a, 26, 31));
        assert!(!near_walk(a, b, 30, 27));
        assert!(near_walk(a, b, 10, 9));
        assert!(!near_walk(b, a, 10, 8));
    }
    #[test]
    fn door_swing_blocks_sideways_travel() {
        let door = OpenDoor(Axis::Z);
        let step = Surface::at(64, Full, [door, door, Barrier]).unwrap();
        assert!(step.along(Axis::Z) && !step.along(Axis::X));
        assert!(Surface::at(64, Full, [door, Barrier, Air]).is_none());
    }
    #[test]
    fn rails_leave_walkable_crossings() {
        let mut state = State::new("rail".into(), Default::default());
        state.props.insert("shape".into(), "north_east".into());
        assert!(Block::from(&state) == Air);
        state.props.insert("shape".into(), "ascending_east".into());
        assert!(Block::from(&state) == Barrier);
    }
    #[test]
    fn full_rise_needs_an_intermediate_step_in_both_directions() {
        let a = Surface::at(64, Full, [Air; 3]).unwrap();
        let b = Surface::at(65, Half, [Air; 3]).unwrap();
        let c = Surface::at(65, Full, [Carpet, Air, Air]).unwrap();
        assert!(
            a.connects(b, true)
                && b.connects(a, false)
                && b.connects(c, true)
                && c.connects(b, false)
        );
        assert!(!a.connects(c, true) && !c.connects(a, false));
    }
    #[test]
    fn reachable_door_still_needs_a_direct_half_step() {
        let mut walk = Walks::new([-79, 45, -79, 45]);
        for (z, y, base) in [(731, 61, Full), (732, 62, Half), (733, 62, Full)] {
            let cell = walk.index(-1256, z);
            walk.first[cell] = walk.landings.len() as u32;
            walk.landings.push(Landing {
                height: Surface::at(y, base, [Air; 3]).unwrap(),
                next: NONE,
                steps: 1,
            });
        }
        let mut report = Report::default();
        walk.doorway(&mut report);
        assert_eq!(report.counts["doorway approaches"], 1);
        walk.landings[1].height = walk.landings[0].height;
        walk.doorway(&mut report);
        assert_eq!(report.issues["broken doorway approach"].0, 1);
    }
    #[test]
    fn climb_a_flight_only_in_the_supported_orientation() {
        let base = Surface::at(64, Full, [Air; 3]).unwrap();
        let lower = Surface::at(65, Stair(Axis::X, true), [Air; 3]).unwrap();
        let upper = Surface::at(66, Stair(Axis::X, true), [Air; 3]).unwrap();
        let top = Surface::at(66, Full, [Air; 3]).unwrap();
        for (from, to) in [(base, lower), (lower, upper), (upper, top)] {
            assert!(from.connects(to, true) && to.connects(from, false));
        }
        assert!(!lower.along(Axis::Z) && lower.along(Axis::X));
        assert!(!lower.connects(upper, false) && !upper.connects(lower, true));
        let cramped = Surface::at(65, Stair(Axis::X, true), [Air, Air, Barrier]).unwrap();
        assert!(!cramped.connects(upper, true));
    }

    #[test]
    fn corner_and_inverted_stairs_are_not_straight_treads() {
        let mut state = State::new("oak_stairs".into(), Default::default());
        state.props.insert("facing".into(), "north".into());
        assert!(Block::from(&state) == Stair(Axis::Z, false));
        state.props.insert("half".into(), "top".into());
        assert!(Block::from(&state) == Barrier);
        state.props.insert("half".into(), "bottom".into());
        state.props.insert("shape".into(), "inner_right".into());
        assert!(Block::from(&state) == Barrier);
    }

    #[test]
    fn headroom_is_checked_across_the_entire_transition() {
        let a = Surface::at(64, Full, [Air, Air, Barrier]).unwrap();
        let b = Surface::at(65, Half, [Air; 3]).unwrap();
        assert!(!a.connects(b, true) && !b.connects(a, false));
        assert!(Surface::at(65, Full, [Air, Barrier, Air]).is_none());
    }
}
