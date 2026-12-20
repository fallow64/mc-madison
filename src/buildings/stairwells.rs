//! Switchback stairs fitted inside the common footprint of the storeys.
//! The width includes a guard on either side. The two end rows are the
//! landings, so a single flight can fit in a five by three block space.
use crate::World;
use std::collections::VecDeque;
type Cell = (i32, i32);
type Door = (i32, i32, i32, i32);
const DIRS: [Cell; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const AIR: &str = "air";

struct Interior<'a> {
    depth: &'a [u8],
    ceiling: &'a [i32],
    width: usize,
    origin: Cell,
    base: i32,
    lobby: i32,
    period: i32,
}
impl Interior<'_> {
    fn index(&self, (x, z): Cell) -> usize {
        (z - self.origin.1) as usize * self.width + (x - self.origin.0) as usize
    }
    fn usable(&self, p: Cell) -> bool {
        self.ceiling[self.index(p)] >= self.base + self.lobby
    }
    fn floor(&self, n: i32) -> i32 {
        if n == 0 {
            self.base
        } else {
            self.base + self.lobby + (n - 1) * self.period
        }
    }
}

#[derive(Clone, Copy)]
struct Stair {
    start: Cell, // first landing, in line with the first tread
    along: Cell,
    end: i32,
    flights: i32,
}
impl Stair {
    fn at(self, u: i32, v: i32) -> Cell {
        let (a, b) = self.along;
        (self.start.0 + a * u - b * v, self.start.1 + b * u + a * v)
    }
    fn edge(self) -> i32 {
        if self.flights == 1 { 1 } else { 3 }
    }
    fn inside_run(self, (x, z): Cell) -> bool {
        let (a, b) = self.along;
        let (x, z) = (x - self.start.0, z - self.start.1);
        (1..self.end).contains(&(a * x + b * z)) && (-1..=self.edge()).contains(&(a * z - b * x))
    }
    // Reserve enough room on the highest floor to walk off the final
    // tread. Depth two or greater protects the facade and irregular courts.
    fn measure(&mut self, room: &Interior, doors: &[Door]) -> Option<i32> {
        let mut ceiling = i32::MAX;
        let mut inset = 8;
        for u in 0..=self.end {
            for v in -1..=self.edge() {
                let p = self.at(u, v);
                let i = room.index(p);
                ceiling = ceiling.min(room.ceiling[i]);
                if ceiling < room.floor(self.flights) + 3 {
                    return None;
                }
                inset = inset.min(room.depth[i] as i32);
            }
        }
        if doors.iter().any(|&(x, z, a, b)| {
            self.inside_run((x - a, z - b)) || self.inside_run((x - 2 * a, z - 2 * b))
        }) {
            return None;
        }
        if self.flights > 1 {
            self.flights = 1 + (ceiling - room.floor(1) - 3) / room.period;
        }
        Some(inset)
    }

    // Trace a short aisle through the generated furniture to the first
    // landing. A courtyard, grade change or exterior wall cannot be cut.
    fn aisle(self, room: &Interior, doors: &[Door]) -> Option<Vec<Cell>> {
        let mut prev = vec![None; room.depth.len()];
        let mut queue = VecDeque::from([self.start]);
        prev[room.index(self.start)] = Some(self.start);
        while let Some((x, z)) = queue.pop_front() {
            if doors.iter().any(|&(u, v, a, b)| (u - a, v - b) == (x, z)) {
                let mut path = vec![];
                let mut p = (x, z);
                while p != self.start {
                    path.push(p);
                    p = prev[room.index(p)]?;
                }
                return Some(path);
            }
            for (a, b) in DIRS {
                let p = (x + a, z + b);
                let i = room.index(p);
                if prev[i].is_none() && !self.inside_run(p) && room.usable(p) {
                    prev[i] = Some((x, z));
                    queue.push_back(p);
                }
            }
        }
        None
    }
    fn build(self, room: &Interior, home: bool, mut place: impl FnMut(i32, i32, i32, &str)) {
        let (deck, post, material, light) = if home {
            (
                "oak_planks",
                "stripped_spruce_log",
                "spruce",
                "ochre_froglight",
            )
        } else {
            (
                "smooth_stone",
                "polished_andesite",
                "polished_andesite",
                "sea_lantern",
            )
        };
        let (out, back) = match self.along {
            (1, 0) => ("east", "west"),
            (-1, 0) => ("west", "east"),
            (0, 1) => ("south", "north"),
            _ => ("north", "south"),
        };
        let steps = [out, back].map(|d| format!("{material}_stairs[facing={d}]"));
        let rail = format!(
            "{}[{out}=true,{back}=true]",
            if home { "spruce_fence" } else { "iron_bars" }
        );
        let mut put = |u, v, y, b: &str| {
            let (x, z) = self.at(u, v);
            place(x, y, z, b)
        };
        let edge = self.edge();
        // Clear only the fitted volume, preserving the roof and floors
        // above it. Keep both ends open all the way across each landing.
        for n in 0..=self.flights {
            let floor = room.floor(n);
            let ceiling = if n == self.flights {
                floor + 3
            } else {
                room.floor(n + 1)
            };
            for u in 0..=self.end {
                for v in -1..=edge {
                    let run = u > 0 && u < self.end;
                    let core = run && v == 1 && self.flights > 1;
                    let guard = run && (v == -1 || v == edge);
                    let newel = u == 1 || u == self.end - 1;
                    put(u, v, floor, if guard && newel { light } else { deck });
                    for y in floor + 1..ceiling {
                        put(
                            u,
                            v,
                            y,
                            if core {
                                if newel && y == floor + 2 { light } else { post }
                            } else if guard && y == floor + 1 {
                                if newel { post } else { &rail }
                            } else {
                                AIR
                            },
                        );
                    }
                }
            }
        }
        for n in 0..self.flights {
            let from = room.floor(n);
            let to = room.floor(n + 1);
            let lane = 2 * (n % 2);
            let sign = if lane == 0 { 1 } else { -1 };
            let landing = if lane == 0 { self.end } else { 0 };
            let foot = landing - sign * (to - from + 1);
            // A three-block storey leaves only two empty blocks. The
            // player's trailing shoulder still occupies the approach tile
            // when their feet reach the first tread. Raise its soffit and
            // close the back of that opening on the floor above.
            if to - from == 3 {
                put(foot, lane, to, AIR);
                put(foot, if lane == 0 { -1 } else { edge }, to + 1, post);
            }
            put(foot, lane, to + 1, post);
            for step in 1..=to - from {
                let u = foot + sign * step;
                let y = from + step;
                put(u, lane, y, &steps[(n % 2) as usize]);
                for h in y + 1..=to + 2 {
                    put(u, lane, h, AIR)
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn fit(
    w: &mut World,
    cells: &[Cell],
    depth: &[u8],
    heights: &[i32],
    width: usize,
    origin: Cell,
    base: i32,
    lobby: i32,
    period: i32,
    residential: bool,
    doors: &[Door],
) {
    if doors.is_empty() || cells.len() < 35 || !matches!((lobby, period), (3, 3) | (4, 3) | (4, 4))
    {
        return;
    }
    // A column can be deep inside the ground footprint but exposed on
    // a setback above. Stop below every neighboring roof as well.
    let mut ceiling = vec![0; heights.len()];
    for &(x, z) in cells {
        let i = (z - origin.1) as usize * width + (x - origin.0) as usize;
        if depth[i] >= 2 && w.ground(x, z) <= base {
            ceiling[i] = [i, i - width, i + width, i + 1, i - 1]
                .map(|j| heights[j])
                .into_iter()
                .min()
                .unwrap();
        }
    }
    let room = Interior {
        depth,
        ceiling: &ceiling,
        width,
        origin,
        base,
        lobby,
        period,
    };
    let mut best = None;
    // First serve as many floors as possible. Among equal plans trade a
    // few blocks of walking distance for more separation from windows.
    let mut score = (0, 0);
    for &start in cells {
        let i = room.index(start);
        if ceiling[i] < room.floor(1) + 3 {
            continue;
        }
        let max_flights = 1 + (ceiling[i] - room.floor(1) - 3) / period;
        let distance = doors
            .iter()
            .map(|&(x, z, _, _)| (x - start.0).abs() + (z - start.1).abs())
            .min()
            .unwrap();
        let upper_bound = depth[i] as i32 * 3 - distance;
        if (max_flights, upper_bound) <= score {
            continue;
        }
        for along in DIRS {
            for flights in [2, 1] {
                if flights == 1 && (1, upper_bound) <= score {
                    continue;
                }
                if flights == 2 && max_flights < 2 {
                    continue;
                }
                let mut proposal = Stair {
                    start,
                    along,
                    end: lobby + 1,
                    flights,
                };
                if let Some(inset) = proposal.measure(&room, doors)
                    && (proposal.flights, inset * 3 - distance) > score
                {
                    score = (proposal.flights, inset * 3 - distance);
                    best = Some(proposal);
                }
            }
        }
    }
    if let Some(stair) = best
        && let Some(path) = stair.aisle(&room, doors)
    {
        for (x, z) in path {
            for y in base + 1..base + lobby {
                w.set(x, y, z, AIR)
            }
        }
        stair.build(&room, residential, |x, y, z, b| w.set(x, y, z, b));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clearance_includes_previous_tread_and_turns() {
        for (lobby, period) in [(3, 3), (4, 3), (4, 4)] {
            let room = Interior {
                depth: &[],
                ceiling: &[],
                width: 0,
                origin: (0, 0),
                base: 60,
                lobby,
                period,
            };
            let stair = Stair {
                start: (0, 0),
                along: (1, 0),
                end: lobby + 1,
                flights: 5,
            };
            let mut blocks = std::collections::HashMap::new();
            stair.build(&room, true, |x, y, z, b| {
                blocks.insert((x, y, z), b.to_owned());
            });
            for n in 0..stair.flights {
                let z = 2 * (n % 2);
                let sign = if z == 0 { 1 } else { -1 };
                let x = if z == 0 { stair.end } else { 0 };
                let top = room.floor(n + 1);
                for y in room.floor(n) + 1..=top {
                    let u = x - sign * (top - y + 1);
                    assert!(blocks[&(u, y, z)].starts_with("spruce_stairs"));
                    for dy in 1..=2 {
                        assert_eq!(blocks[&(u, y + dy, z)], AIR);
                        assert_eq!(blocks[&(u - sign, y + dy, z)], AIR);
                    }
                }
                for v in 0..=2 {
                    assert_eq!(blocks[&(x, top, v)], "oak_planks");
                    for dy in 1..=2 {
                        assert_eq!(blocks[&(x, top + dy, v)], AIR);
                    }
                }
            }
        }
    }

    #[test]
    fn stops_below_setback_and_routes_around_run() {
        let depth = vec![4; 16 * 16];
        let mut ceiling = vec![86; 16 * 16];
        for i in 0..16 {
            for j in [0, 1, 14, 15] {
                ceiling[i * 16 + j] = 0;
                ceiling[j * 16 + i] = 0;
            }
        }
        ceiling[8 * 16 + 7] = 70;
        let room = Interior {
            depth: &depth,
            ceiling: &ceiling,
            width: 16,
            origin: (0, 0),
            base: 60,
            lobby: 4,
            period: 3,
        };
        let mut stair = Stair {
            start: (5, 7),
            along: (1, 0),
            end: 5,
            flights: 2,
        };
        let doors = [(14, 7, 1, 0)];
        assert!(stair.measure(&room, &doors).is_some());
        assert_eq!(stair.flights, 2);
        let path = stair.aisle(&room, &doors).unwrap();
        assert_eq!(path.first(), Some(&(13, 7)));
        assert!(path.into_iter().all(|p| !stair.inside_run(p)));
        assert!(stair.measure(&room, &[(11, 7, 1, 0)]).is_none());
    }
}
