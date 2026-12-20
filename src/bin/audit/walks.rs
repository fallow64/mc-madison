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
    ("Capitol rotunda", [754, 88, -196]),
    ("State Street", [-10, 67, -234]),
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
            "air" => Self::Air,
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
        if x < self.x0 || z < self.z0 || x - self.x0 >= self.stride as i32 {
            return None;
        }
        let cell = self.index(x, z);
        let mut id = *self.first.get(cell)?;
        while id != NONE {
            let node = &self.landings[id as usize];
            if node.height.uphill.is_none() && node.height.feet == (y * 16) as u16 {
                return Some((cell, id));
            }
            id = node.next;
        }
        None
    }
    pub(super) fn verify(mut self, report: &mut Report) {
        let Some(start) = self.locate(START) else {
            report.hit("missing arrival pavement", START, "check the spawn");
            return;
        };
        self.landings[start.1 as usize].steps = 0;
        let mut q = VecDeque::from([start]);
        while let Some((cell, id)) = q.pop_front() {
            let here = &self.landings[id as usize];
            let height = here.height;
            let steps = here.steps + 1;
            for dest in [cell - 1, cell + 1, cell - self.stride, cell + self.stride] {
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
                        q.push_back((dest, j));
                    }
                    j = next.next;
                }
            }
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
