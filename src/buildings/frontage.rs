//! Finishing pass across the whole city. Defer work outside the wall until
//! all neighbouring footprints are known. A corner shop must never consume
//! the front steps of the house next to it.
use crate::{World, buildings::survey::Site, inside};
pub(crate) mod clothesline;
mod furniture;
mod yard;
type P = (i32, i32);
const AIR: &str = "air";
const LIGHT: &str = "ochre_froglight";
const DIRECTIONS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

#[derive(Clone, Copy)]
pub struct Door {
    pub x: i32,
    pub z: i32,
    pub y: i32,
    pub a: i32,
    pub b: i32,
}
impl Door {
    /// Local screen right and distance in front of the wall.
    fn at(self, u: i32, d: i32) -> P {
        (
            self.x + self.a * d + self.b * u,
            self.z + self.b * d - self.a * u,
        )
    }
    fn get(self, w: &World, u: i32, d: i32, h: i32) -> &str {
        let (x, z) = self.at(u, d);
        w.get(x, self.y + h, z)
    }
    fn set(self, w: &mut World, u: i32, d: i32, h: i32, b: &str) {
        let (x, z) = self.at(u, d);
        w.set(x, self.y + h, z, b);
    }
    fn ground(self, w: &World, u: i32, d: i32) -> i32 {
        let (x, z) = self.at(u, d);
        w.ground(x, z)
    }
    fn sign(self, w: &mut World, u: i32, d: i32, h: i32, lines: [&str; 4], wood: &str) {
        let (x, z) = self.at(u, d);
        if lines.iter().all(|l| l.is_empty())
            || w.get(x, self.y + h, z) != AIR
            || !backing(self.get(w, u, d - 1, h))
        {
            return;
        }
        w.sign(x, self.y + h, z, self.face(), lines, wood, "white");
    }
    fn face(self) -> &'static str {
        face(self.a, self.b)
    }
    fn back(self) -> &'static str {
        face(-self.a, -self.b)
    }
    fn street(self, w: &World, u: i32, d: i32) -> bool {
        let (x, z) = self.at(u, d);
        matches!(
            w.get(x, w.ground(x, z), z),
            "gray_concrete"
                | "yellow_concrete"
                | "white_concrete"
                | "green_terracotta"
                | "water"
                | "iron_block"
                | "gray_terracotta"
        )
    }
    fn faces(self, w: &World, u: i32, h: i32) -> bool {
        let b = self.get(w, u, 0, h);
        b != AIR
            && !b.contains("door")
            && !b.contains("slab")
            && !b.contains("stairs")
            && !b.contains("fence")
            && !b.contains("sign")
    }
    fn panel(self, w: &mut World, u: i32, d: i32, y: i32, wood: &str, hinge: &str) {
        for (i, half) in [(1, "lower"), (2, "upper")] {
            self.set(
                w,
                u,
                d,
                y + i,
                &format!(
                    "{wood}_door[half={half},hinge={hinge},facing={}]",
                    self.back()
                ),
            );
        }
    }
}
pub fn face(a: i32, b: i32) -> &'static str {
    match (a, b) {
        (1, 0) => "east",
        (-1, 0) => "west",
        (0, 1) => "south",
        _ => "north",
    }
}
pub struct Entry {
    pub door: Door,
    pub site: Site,
    pub seed: usize,
    pub area: usize,
    pub house: bool,
    pub shop: bool,
    pub historic: bool,
    pub apartment: bool,
    pub top: i32,
    pub period: i32,
    pub trim: String,
    pub wall: String,
    pub base: i32,
    pub lobby: i32,
}
fn lawn(b: &str) -> bool {
    matches!(b, "grass_block" | "moss_block" | "dirt" | "coarse_dirt")
}
fn pavement(b: &str) -> bool {
    matches!(
        b,
        "smooth_stone"
            | "polished_andesite"
            | "stone_bricks"
            | "andesite"
            | "dirt_path"
            | "packed_mud"
            | "gravel"
            | "stone"
            | "light_gray_concrete"
    )
}
fn private_walk(w: &mut World, p: Door) -> Vec<Door> {
    // Search the front yard for the nearest accessible sidewalk, including
    // diagonal walks. Restrict the entire proposal to open ground, then draw.
    let Some(route) = (2i32..=18).find_map(|d| {
        // Leave room for a straight stoop before turning toward an offset
        // sidewalk. Fall back to the early turn around trees and banks.
        let mut choices = (0..=d.min(11)).flat_map(|u| {
            let start = if u > 0 && d >= 3 && u < d { 2 } else { 1 };
            (1..=start).rev().flat_map(move |k| [(u, k), (-u, k)])
        });
        choices.find_map(|(u, start)| {
            let (x, z) = p.at(u, d);
            if !inside(x, z) || !pavement(w.get(x, w.ground(x, z), z)) {
                return None;
            }
            let mut path = Vec::new();
            let mut prev = 0;
            let mut last = p.y;
            for k in 1..=d {
                let v = (u as f64 * (k - start).max(0) as f64 / (d - start) as f64).round() as i32;
                for i in (0..=(v - prev).abs()).map(|step| prev + step * (v - prev).signum()) {
                    let (x, z) = p.at(i, k);
                    let g = w.ground(x, z);
                    let b = w.get(x, g, z);
                    if (g - last).abs() > 1
                        || !(lawn(b) || pavement(b))
                        || (1..=2).any(|a| w.get(x, g + a, z) != AIR)
                    {
                        return None;
                    }
                    if lawn(b) {
                        path.push(Door { x, y: g, z, ..p });
                    }
                    last = g;
                }
                prev = v;
            }
            Some(path)
        })
    }) else {
        return Vec::new();
    };
    // Keep a single pavement marker until all porches and neighbouring
    // walks have been laid out. Only these newly paved cells get refinished.
    for cell in &route {
        cell.set(w, 0, 0, 0, "andesite");
    }
    route
}
fn entrance_space(p: Door, w: &World, u: i32, d: i32, roof: i32) -> bool {
    let g = p.ground(w, u, d);
    if (g - p.y).abs() > 1 || p.street(w, u, d) {
        return false;
    }
    let (x, z) = p.at(u, d);
    let b = w.get(x, g, z);
    if !lawn(b) && !pavement(b) {
        return false;
    }
    (g + 1..=p.y + roof).all(|h| {
        let b = w.get(x, h, z);
        b == AIR
            || d == 1
                && h == p.y + 3
                && matches!(
                    b,
                    "dark_oak_slab[type=top]" | "polished_blackstone_slab[type=top]"
                )
    })
}
fn planter(p: Door, w: &mut World, u: i32, d: i32, h: i32, seed: usize) {
    if (0..2).all(|k| p.get(w, u, d, h + k) == AIR) {
        p.set(
            w,
            u,
            d,
            h,
            if seed.is_multiple_of(2) {
                "flowering_azalea_leaves[persistent=true]"
            } else {
                "azalea_leaves[persistent=true]"
            },
        );
        p.set(
            w,
            u,
            d,
            h + 1,
            [
                "potted_cornflower",
                "potted_oxeye_daisy",
                "potted_red_tulip",
                "potted_fern",
                "potted_azure_bluet",
            ][seed % 5],
        );
    }
}
/// A painted spindle porch, a timber bungalow porch on masonry piers,
/// or an open concrete stoop. Keep the trim continuous around the returns.
struct Porch {
    post: &'static str,
    pier: Option<&'static str>,
    deck: &'static str,
    fascia: &'static str,
    roof: &'static str,
    step: &'static str,
    compact: bool,
}

impl Porch {
    fn for_house(e: &Entry) -> Self {
        let lot = &e.site.parcel;
        let old = e.historic || (1..1946).contains(&lot.year);
        let variant = e.seed / 7;
        // Cream-painted millwork against dark brick, stained wood against
        // light clapboards and stucco. Pick up the house trim on grey siding.
        let (post, fascia) = match e.wall.as_str() {
            "bricks"
            | "cinnabar_bricks"
            | "brown_terracotta"
            | "spruce_planks"
            | "light_blue_terracotta" => ("pale_oak_fence", "pale_oak"),
            "birch_planks"
            | "stripped_birch_wood"
            | "smooth_sandstone"
            | "sandstone"
            | "cut_sandstone" => ("spruce_fence", "dark_oak"),
            _ if e.trim == "dark_oak_planks" => ("dark_oak_fence", "dark_oak"),
            _ if e.trim == "pale_oak_planks" => ("pale_oak_fence", "pale_oak"),
            _ => ("spruce_fence", "spruce"),
        };
        if matches!(lot.style.as_str(), "Bungalow" | "Craftsman" | "Tudor")
            || e.site.architecture.contains("Prairie")
        {
            Self {
                post: "spruce_fence",
                pier: Some(if e.wall == "bricks" || variant.is_multiple_of(2) {
                    "bricks"
                } else {
                    "stone_bricks"
                }),
                deck: "spruce_planks",
                fascia: "dark_oak",
                roof: "deepslate_tile",
                step: "stone_brick",
                compact: lot.style == "Tudor",
            }
        } else if lot.style == "Ranch" || (!old && lot.year >= 1950 && lot.style != "Colonial") {
            Self {
                post: "iron_bars",
                pier: None,
                deck: "polished_andesite",
                fascia: "polished_andesite",
                roof: "polished_tuff",
                step: "polished_andesite",
                compact: true,
            }
        } else {
            Self {
                post,
                pier: None,
                deck: if variant.is_multiple_of(2) {
                    "spruce_planks"
                } else {
                    "oak_planks"
                },
                fascia,
                roof: if variant.is_multiple_of(3) {
                    "deepslate_tile"
                } else {
                    "polished_tuff"
                },
                step: if old { "spruce" } else { "polished_andesite" },
                compact: matches!(lot.style.as_str(), "Cape Cod" | "Colonial")
                    || (!old && variant.is_multiple_of(3)),
            }
        }
    }

    fn cap(&self) -> &'static str {
        match self.fascia {
            "dark_oak" => "dark_oak_planks",
            "pale_oak" => "pale_oak_planks",
            "spruce" => "spruce_planks",
            _ => "polished_andesite",
        }
    }
}

// Check the returns as well as the rear wall on a staggered frontage.
fn beside_window(w: &World, p: Door, u: i32, d: i32, h: i32) -> bool {
    DIRECTIONS
        .iter()
        .any(|&(i, j)| p.get(w, u + i, d + j, h).contains("glass"))
}

fn porch(w: &mut World, e: &Entry, front: &[(i32, i32)]) -> bool {
    let p = e.door;
    let style = Porch::for_house(e);
    if e.top <= p.y + 3 {
        return false;
    }
    // On a diagonal block a three-wide portico can start one block
    // farther back at one jamb. Keep its street edge straight.
    let wall = |u| front.iter().find(|&&(i, _)| i == u).map(|&(_, v)| v);
    // On a high parlor floor the windows run up to +3. Fit the soffit
    // to the solid course above them before considering a smaller porch.
    let mut sizes = [(3i32, 3), (3, 2), (2, 3), (2, 2), (1, 2), (1, 1)]
        .into_iter()
        .flat_map(|(side, d)| [3, 4].map(|height| (side, d, height)));
    let Some((side, d, beam_h)) = sizes.find(|&(side, d, height)| {
        if e.top <= p.y + height || style.compact && (side > 2 || d > 2) {
            return false;
        }
        let landing = p.ground(w, 0, d + 1);
        (landing - p.y).abs() <= 1
            && (e.site.address.is_empty() || p.get(w, 0, d + 1, height) == AIR)
            && (1..=2).all(|h| p.get(w, 0, d + 1, landing - p.y + h) == AIR)
            && (-side..=side).all(|u| {
                let Some(v) = wall(u) else { return false };
                v < d
                    && (v == 0 || side == 1)
                    && (v + 1..=d).all(|k| {
                        let g = p.ground(w, u, k);
                        let surface = p.get(w, u, k, g - p.y);
                        (lawn(surface) || u == 0 && surface == "andesite")
                            && entrance_space(p, w, u, k, height)
                            && !beside_window(w, p, u, k, height)
                            && !(d == 3
                                && u.abs() == side
                                && k == d
                                && (1..height).any(|h| beside_window(w, p, u, k, h)))
                    })
            })
    }) else {
        return false;
    };
    // A shallow portico fits within the lintel course. Only a deep
    // veranda has room for a half-block rise behind its drip edge.
    let beam = format!("{}_slab[type=top]", style.roof);
    let capital = format!("{}_stairs[facing={},half=top]", style.fascia, p.back());
    let cap = style.cap();
    let shingle = format!("{}_slab", style.roof);
    let rise = d == 3
        && (-side..=side).all(|u| {
            (1..d).all(|v| {
                p.get(w, u, v, beam_h + 1) == AIR && !beside_window(w, p, u, v, beam_h + 1)
            })
        });
    // A veranda needs its full posts. At a tight setback, the porch
    // can instead hang from a matched pair of brackets above the glass.
    let posts = [-side, side]
        .into_iter()
        .all(|u| (1..beam_h).all(|h| !beside_window(w, p, u, d, h)));
    let rails = posts
        && side >= 2
        && (!style.compact || p.ground(w, 0, d) < p.y)
        && (-side..=side).all(|u| {
            (1..=d).all(|v| !(v == d || u.abs() == side) || !beside_window(w, p, u, v, 1))
        });
    let opening = if side == 3 && (e.seed / 3).is_multiple_of(2) {
        1
    } else {
        0
    };
    let numbered = !e.site.address.is_empty();
    for u in -side..=side {
        for v in wall(u).unwrap() + 1..=d {
            let end = u.abs() == side;
            let column = posts && end && v == d;
            let g = p.ground(w, u, v);
            if g < p.y {
                p.set(w, u, v, -1, "stone_bricks");
            }
            if g > p.y {
                p.set(w, u, v, 1, AIR);
            }
            p.set(w, u, v, 0, style.deck);
            let (x, z) = p.at(u, v);
            w.ground[crate::ix(x, z)] = p.y as u8;
            if beam_h == 4 && p.get(w, u, v, 3).ends_with("_slab[type=top]") {
                p.set(w, u, v, 3, AIR);
            }
            if column {
                for h in 2..beam_h {
                    p.set(w, u, v, h, style.post);
                }
            }
            if let Some(pier) = style.pier.filter(|_| column) {
                p.set(w, u, v, 1, pier);
            } else if column || rails && (end || v == d && u.abs() > opening) {
                let mut links = Vec::new();
                if rails {
                    if end {
                        links.push(p.back());
                        if v < d {
                            links.push(p.face());
                        }
                    }
                    if v == d {
                        let s = u.signum();
                        if !end {
                            links.push(face(p.b * s, -p.a * s));
                        }
                        if u.abs() > opening + 1 {
                            links.push(face(-p.b * s, p.a * s));
                        }
                    }
                }
                let rail = if links.is_empty() {
                    style.post.to_owned()
                } else {
                    format!(
                        "{}[{}]",
                        style.post,
                        links
                            .iter()
                            .map(|dir| format!("{dir}=true"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                };
                p.set(w, u, v, 1, &rail);
            }
            p.set(
                w,
                u,
                v,
                beam_h,
                if column && side == 1 || !posts && end {
                    &capital
                } else if column || numbered && u == 0 && v == d {
                    cap
                } else {
                    &beam
                },
            );
            if rise && v < d {
                p.set(w, u, v, beam_h + 1, &shingle);
            }
        }
    }
    if numbered {
        p.sign(
            w,
            0,
            d + 1,
            beam_h,
            ["", &e.site.address, "", ""],
            "dark_oak",
        );
    }
    if side >= 2 && d >= 2 && !beside_window(w, p, 1, 1, beam_h - 1) {
        p.set(w, 1, 1, beam_h, cap);
        p.set(
            w,
            1,
            1,
            beam_h - 1,
            if e.historic || (1..1946).contains(&e.site.parcel.year) {
                "waxed_exposed_copper_lantern[hanging=true]"
            } else {
                "lantern[hanging=true]"
            },
        );
    }
    furniture::porch(w, e, &style, side, beam_h);
    for u in -opening..=opening {
        if p.ground(w, u, d + 1) == p.y - 1
            && entrance_space(p, w, u, d + 1, 2)
            && (lawn(p.get(w, u, d + 1, -1)) || p.get(w, u, d + 1, -1) == "andesite")
        {
            p.set(
                w,
                u,
                d + 1,
                0,
                &format!("{}_stairs[facing={}]", style.step, p.back()),
            );
        }
    }
    if side >= 2 && lawn(p.get(w, side, d + 1, 0)) && !p.street(w, side, d + 1) {
        planter(p, w, side, d + 1, 1, e.seed);
    }
    true
}

fn backing(b: &str) -> bool {
    b != AIR
        && !matches!(b, "water" | "grass_block" | "dirt" | "gravel")
        && ![
            "door", "slab", "stairs", "bar", "fence", "sign", "lantern", "leaves", "carpet",
            "_wall",
        ]
        .iter()
        .any(|k| b.contains(k))
}
/// Tracks a straight, skew or fully diagonal street wall. Adjacent samples
/// can move at most one metre in depth. Do not run around a corner.
fn facade(w: &World, p: Door, max: i32) -> Vec<(i32, i32)> {
    let mut columns = vec![(0, 0)];
    for sign in [-1, 1] {
        let mut last = 0;
        for i in 1..=max {
            let u = sign * i;
            let Some(v) = [last + 1, last, last - 1].into_iter().find(|&d| {
                backing(p.get(w, u, d, 2))
                    && p.get(w, u, d + 1, 2) == AIR
                    && p.get(w, u, d + 1, 1) == AIR
                    && (p.ground(w, u, d + 1) - p.y).abs() <= 1
                    && p.get(w, u, d, 1) != AIR
                    && !p.get(w, u, d, 1).contains("door")
            }) else {
                break;
            };
            last = v;
            columns.push((u, v));
        }
    }
    columns.sort_unstable();
    columns
}

fn plaque(name: &str, address: &str) -> [String; 4] {
    let mut rows: [String; 4] = Default::default();
    let mut n = 0;
    // Proportional sign text is 90 pixels wide. Prefer whole words and
    // preserve abbreviations on the doorplates.
    for s in name.split_whitespace() {
        if !rows[n].is_empty() && rows[n].chars().count() + s.chars().count() >= 14 {
            n += 1;
            if n == 4 {
                break;
            }
        }
        if !rows[n].is_empty() {
            rows[n].push(' ');
        }
        rows[n].extend(s.chars().take(14));
    }
    if n < 2 {
        rows.rotate_right(1)
    }
    if rows[3].is_empty() && !address.is_empty() {
        rows[3] = address.chars().take(13).collect();
    }
    rows
}

// A house on a hill may be entered from the first or second floor.
// Use the most recent floor below the uphill threshold. Never remove
// the intervening storey if the rear walk already reaches the upper one.
fn entry_drop(above_base: i32, lobby: i32, period: i32) -> i32 {
    if above_base < lobby {
        above_base.max(0)
    } else {
        (above_base - lobby) % period
    }
}

fn inner_landing(w: &mut World, e: &Entry) {
    let p = e.door;
    let rise = entry_drop(p.y - e.base, e.lobby, e.period);
    if !e.house || !(1..=2).contains(&rise) {
        return;
    }
    // Finish only the reserved entry. A side wall, a stairwell fitted
    // earlier, or a neighbouring house takes precedence.
    for d in 1..=rise {
        if !matches!(
            p.get(w, 0, -d, -rise),
            "smooth_stone" | "oak_planks" | LIGHT
        ) || !(-rise + 1..=1).all(|h| {
            matches!(
                p.get(w, 0, -d, h),
                AIR | "oak_planks" | "smooth_stone" | LIGHT
            )
        }) {
            return;
        }
    }
    if rise == 1 {
        p.set(w, 0, -1, 0, "oak_slab");
    } else {
        p.set(w, 0, -1, -1, "oak_planks");
        let stair = format!("oak_stairs[facing={}]", p.face());
        p.set(w, 0, -1, 0, &stair);
        p.set(w, 0, -2, -1, &stair);
    }
    // Leave two clear blocks above the raised threshold. Cap the small
    // opening with a built-in bench on the next floor. Relieve adjacent
    // ceiling edges by half a block so a player can step down and turn.
    if p.get(w, 0, -1, 3) == AIR && p.get(w, 0, -1, 4) == AIR {
        p.set(w, 0, -1, 3, "oak_slab");
    }
    for (u, d) in [(0, -2), (-1, -1), (1, -1)] {
        if matches!(p.get(w, u, d, 2), "oak_planks" | LIGHT)
            && p.get(w, u, d, 1) == AIR
            && p.get(w, u, d, 0) == AIR
        {
            p.set(w, u, d, 2, "oak_slab[type=top]");
        }
    }
}

fn entrance(w: &mut World, e: &Entry, front: &[(i32, i32)], covered: bool) {
    let p = e.door;
    let old = e.historic || (1..1946).contains(&e.site.parcel.year);
    let wood = if e.house {
        if old {
            ["dark_oak", "spruce", "oak", "mangrove"][e.seed % 4]
        } else {
            ["pale_oak", "spruce", "oak", "birch"][e.seed % 4]
        }
    } else if e.shop || e.apartment {
        "birch"
    } else if old {
        "dark_oak"
    } else {
        "oak"
    };
    p.panel(
        w,
        0,
        0,
        0,
        wood,
        if e.seed.is_multiple_of(2) {
            "left"
        } else {
            "right"
        },
    );
    // Keep the first step through the door at threshold height. A lamp or
    // service column one metre inside cannot take precedence over an entry.
    let floor = p.get(w, 0, -1, 0);
    if matches!(
        floor,
        AIR | "dirt" | "grass_block" | "stone" | "stone_bricks"
    ) {
        p.set(
            w,
            0,
            -1,
            0,
            if e.house {
                "oak_planks"
            } else {
                "smooth_stone"
            },
        );
    }
    for h in 1..=2 {
        let b = p.get(w, 0, -1, h);
        if !b.contains("stairs") && !b.contains("door") && !b.contains("glass") {
            p.set(w, 0, -1, h, AIR);
        }
    }
    inner_landing(w, e);
    if covered {
        return;
    }
    if p.ground(w, 0, 1) == p.y - 1 && p.get(w, 0, 1, 0) == AIR && !p.street(w, 0, 1) {
        p.set(
            w,
            0,
            1,
            0,
            &format!("polished_andesite_stairs[facing={}]", p.back()),
        );
    }
    let number = &e.site.address;
    let name = if e.house {
        ""
    } else if !e.site.venue.name.is_empty() {
        &e.site.venue.name
    } else {
        &e.site.name
    };
    let lines = plaque(name, number);
    let jamb = front
        .iter()
        .filter(|&(u, v)| {
            *u != 0
                && (!e.house || !p.get(w, *u, *v, 2).contains("glass"))
                && (1..=2).all(|d| p.get(w, *u, *v + d, 2) == AIR)
        })
        .min_by_key(|(u, v)| (u.abs() + v.abs(), *u));
    if let Some(&(u, v)) = jamb {
        if e.house && name.is_empty() && !number.is_empty() {
            p.sign(w, u, v + 1, 2, ["", number, "", ""], "dark_oak");
        } else if !name.is_empty() || !number.is_empty() {
            p.sign(
                w,
                u,
                v + 1,
                2,
                lines.each_ref().map(String::as_str),
                if old { "spruce" } else { "dark_oak" },
            );
        }
    }
    let mut needs_number = e.house && jamb.is_none() && !number.is_empty();
    if e.house && e.top >= p.y + 4 {
        // Join the staggered bays across the inside corner. On tight lots
        // the projecting hood needs no uprights on the public sidewalk.
        let style = Porch::for_house(e);
        let soffit = format!("{}_slab[type=top]", style.roof);
        let corbel = format!("{}_stairs[facing={},half=top]", style.fascia, p.back());
        for &(u, v) in front.iter().filter(|(u, _)| u.abs() <= 1) {
            if !backing(p.get(w, u, v, 3)) || p.get(w, u, v, 3).contains("glass") {
                continue;
            }
            let edge = v.max(0) + 1;
            for d in v + 1..=edge {
                if p.ground(w, u, d) > p.y
                    || p.street(w, u, d)
                    || beside_window(w, p, u, d, 3)
                    || !matches!(p.get(w, u, d, 3), AIR | "dark_oak_slab[type=top]")
                {
                    break;
                }
                let bracket = u != 0 && d == v + 1 && !style.compact;
                if u == 0 && needs_number {
                    if p.get(w, 0, 2, 3) != AIR {
                        break;
                    }
                    p.set(w, 0, 1, 3, style.cap());
                    p.sign(w, 0, 2, 3, ["", number, "", ""], "dark_oak");
                    needs_number = false;
                } else {
                    p.set(w, u, d, 3, if bracket { &corbel } else { &soffit });
                }
            }
        }
    }
    if needs_number && !p.get(w, 0, 0, 3).contains("glass") {
        p.sign(w, 0, 1, 3, ["", number, "", ""], "dark_oak");
    }
}

/// Window boxes and painted shutters on homes with enough lawn or a
/// toe-width ledge. The curb and the entrance path always stay unobstructed.
fn window_dress(w: &mut World, e: &Entry, front: &[(i32, i32)]) {
    let p = e.door;
    let shutter = if matches!(
        e.wall.as_str(),
        "bricks" | "brown_terracotta" | "cinnabar_bricks"
    ) {
        "dark_oak"
    } else {
        ["spruce", "dark_oak", "warped", "pale_oak", "mangrove"][e.seed % 5]
    };
    // A thin ledge catches light under the upper sashes. Keep it off
    // contiguous glass walls, porches, neighboring buildings and low eaves.
    let masonry = matches!(
        e.wall.as_str(),
        "bricks" | "brown_terracotta" | "cinnabar_bricks" | "stone_bricks"
    );
    let old = e.historic || (1..1955).contains(&e.site.parcel.year);
    let sill = if masonry {
        let stone = match e.trim.as_str() {
            "sandstone" | "cut_sandstone" | "smooth_sandstone" => "smooth_sandstone",
            "smooth_stone" => "smooth_stone",
            "smooth_quartz" => "smooth_quartz",
            "polished_andesite" => "polished_andesite",
            _ => "polished_diorite",
        };
        format!("{stone}_slab[type=top]")
    } else {
        let ledge = if e.wall == "spruce_planks" || e.wall == "light_gray_terracotta" {
            "pale_oak"
        } else if old && e.seed % 4 < 2 {
            "spruce"
        } else {
            "dark_oak"
        };
        format!("{ledge}_trapdoor[facing={},half=top,open=false]", p.face())
    };
    if old || masonry || e.seed.is_multiple_of(4) {
        for &(u, v) in front {
            let mut y = e.base + e.lobby - p.y;
            while y + 2 < (e.top - p.y + 2).min(16) {
                let outside = v + 1;
                if y >= 3
                    && p.y + y - p.ground(w, u, outside) >= 3
                    && backing(p.get(w, u, v, y))
                    && !p.get(w, u, v, y).contains("glass")
                    && (1..=2).all(|h| p.get(w, u, v, y + h).contains("glass"))
                    && (y..=y + 2).all(|h| p.get(w, u, outside, h) == AIR)
                    && p.get(w, u, outside + 1, y) == AIR
                    && !p.get(w, u, outside, y - 1).contains("sign")
                {
                    p.set(w, u, outside, y, &sill);
                }
                y += e.period;
            }
        }
    }
    let mut gap = -200;
    for &(u, v) in front {
        if u.abs() < 2
            || u - gap < 3
            || !p.get(w, u, v, 2).contains("glass")
            || p.street(w, u, v + 1)
        {
            continue;
        }
        let g = p.ground(w, u, v + 1);
        if g > p.y || p.get(w, u, v + 1, 1) != AIR || p.get(w, u, v + 1, 2) != AIR {
            continue;
        }
        // A window on a return can face the landing of a neighbouring door.
        // Check both courses to catch thresholds one block higher or lower.
        if !e.seed.is_multiple_of(3)
            && lawn(p.get(w, u, v + 1, g - p.y))
            && !DIRECTIONS
                .iter()
                .any(|&(i, j)| (1..=2).any(|h| p.get(w, u + i, v + 1 + j, h).contains("_door[")))
        {
            p.set(
                w,
                u,
                v + 1,
                1,
                &format!(
                    "{}_stairs[facing={},half=top]",
                    if e.historic { "sandstone" } else { shutter },
                    p.back()
                ),
            );
            let flower = [
                "potted_poppy",
                "potted_fern",
                "potted_azure_bluet",
                "potted_allium",
                "potted_red_tulip",
                "potted_cornflower",
            ];
            p.set(
                w,
                u,
                v + 1,
                2,
                flower[(e.seed + u.unsigned_abs() as usize) % flower.len()],
            );
        }
        if e.seed % 3 != 1 {
            for s in [-1, 1] {
                if (u + s).abs() < 2
                    || !p.faces(w, u + s, 2)
                    || p.get(w, u + s, 0, 2).contains("glass")
                    || v != 0
                {
                    continue;
                }
                let panel = format!(
                    "{shutter}_trapdoor[facing={},open=true,half=bottom]",
                    p.face()
                );
                for h in [1, 2] {
                    if p.get(w, u + s, 1, h) == AIR
                        && backing(p.get(w, u + s, 0, h))
                        && lawn(p.get(w, u + s, 1, 0))
                    {
                        p.set(w, u + s, 1, h, &panel);
                    }
                }
            }
        }
        gap = u;
    }
}

fn shop(w: &mut World, e: &Entry, front: &[(i32, i32)]) -> bool {
    let p = e.door;
    if front.len() < 3 || e.top < p.y + 4 {
        return false;
    }
    let kind = e.site.venue.kind.as_str();
    let name = &e.site.venue.name;
    let food = matches!(
        kind,
        "cafe"
            | "bar"
            | "pub"
            | "restaurant"
            | "bakery"
            | "ice_cream"
            | "fast_food"
            | "brewery"
            | "biergarten"
    );
    let color = match kind {
        "cafe" | "bakery" => ["green", "brown", "orange"][e.seed % 3],
        "bar" | "pub" | "brewery" => ["black", "green", "red"][e.seed % 3],
        "pharmacy" | "clinic" => "blue",
        "bookshop" | "books" => "green",
        "ice_cream" => "pink",
        _ => ["green", "blue", "red", "cyan", "brown", "gray"][e.seed % 6],
    };
    let tinted = format!("{color}_concrete");
    let mut bays = Vec::new();
    for &(u, v) in front {
        if p.street(w, u, v + 1) || p.ground(w, u, v + 1) > p.y || !backing(p.get(w, u, v, 3)) {
            continue;
        }
        let b = p.get(w, u, v + 1, 3);
        if !(b == AIR
            || b == "polished_blackstone_slab[type=top]"
            || b == "dark_oak_slab[type=top]")
        {
            continue;
        }
        bays.push((u, v));
    }
    if bays.len() < 3 || !bays.contains(&(0, 0)) {
        return false;
    }
    let fabric = food || !name.is_empty() && e.seed % 4 == 1;
    let mut straight = Vec::new();
    for &(u, v) in &bays {
        let valance = if fabric && (u + 12) % 2 == 0 && e.seed.is_multiple_of(3) {
            "white_concrete"
        } else {
            &tinted
        };
        p.set(
            w,
            u,
            v + 1,
            3,
            if fabric || !name.is_empty() {
                valance
            } else {
                "polished_blackstone_slab[type=top]"
            },
        );
        if v == 0 {
            straight.push(u);
        }
        if fabric
            && p.get(w, u, v + 2, 3) == AIR
            && p.get(w, u, v + 2, 2) == AIR
            && p.ground(w, u, v + 2) <= p.y
            && !p.street(w, u, v + 2)
        {
            p.set(
                w,
                u,
                v + 2,
                3,
                &format!(
                    "{}_stairs[facing={}]",
                    match color {
                        "red" => "red_nether_brick",
                        "green" | "cyan" => "dark_prismarine",
                        "blue" | "gray" | "black" => "polished_blackstone",
                        _ => "dark_oak",
                    },
                    p.back()
                ),
            );
        }
        if u.abs() < 2
            || p.get(w, u, v - 1, 1) != AIR
            || p.get(w, u, v - 1, 2) != AIR
            || !backing(p.get(w, u, v - 1, 0))
            || !p.get(w, u, v, 2).contains("glass")
        {
            continue;
        }
        if food {
            // Bar seats behind the shopfront and a warm pool of light above.
            if u.abs() % 3 == 1 {
                p.set(w, u, v - 1, 1, "spruce_slab[type=top]");
                p.set(
                    w,
                    u,
                    v - 1,
                    2,
                    if e.seed.is_multiple_of(2) {
                        "potted_fern"
                    } else {
                        "white_candle[lit=true]"
                    },
                );
            } else {
                p.set(
                    w,
                    u,
                    v - 1,
                    1,
                    &format!(
                        "dark_oak_stairs[facing={}]",
                        face(p.b * u.signum(), -p.a * u.signum())
                    ),
                );
            }
        } else {
            p.set(
                w,
                u,
                v - 1,
                1,
                if kind.contains("book") {
                    "bookshelf"
                } else {
                    "stripped_oak_wood"
                },
            );
            p.set(
                w,
                u,
                v - 1,
                2,
                match (u.abs() + e.seed as i32).rem_euclid(4) {
                    0 => "potted_cactus",
                    1 => "potted_cornflower",
                    2 => "potted_azalea_bush",
                    _ => "lantern",
                },
            );
        }
        if p.get(w, u, v - 1, 3) == "smooth_stone" && u.abs() == 4 {
            p.set(w, u, v - 1, 3, LIGHT);
        }
    }
    // A place name should sit directly on an actual fascia. Whenever a
    // corner cuts through it the small wall plate is the only lettering.
    if !name.is_empty() && !fabric && straight.contains(&0) {
        let mut left = 0;
        let mut right = 0;
        while straight.contains(&(left - 1)) {
            left -= 1;
        }
        while straight.contains(&(right + 1)) {
            right += 1;
        }
        let width = right - left + 1;
        let len = name.chars().count();
        if width >= 4 && len <= 32 && (left..=right).all(|u| p.get(w, u, 2, 3) == AIR) {
            let (x, z) = p.at(0, 1);
            let shift = f64::from(left + right) * 0.5;
            let yaw = match p.face() {
                "south" => 0.,
                "east" => -90.,
                "west" => 90.,
                _ => 180.,
            };
            let size = (((width as f32 - 0.65) / len as f32) * 6.0).min(2.7);
            w.inscription(
                [
                    x as f64 + 0.5 + p.a as f64 * 0.52 + p.b as f64 * shift,
                    p.y as f64 + 3.18,
                    z as f64 + 0.5 + p.b as f64 * 0.52 - p.a as f64 * shift,
                ],
                [yaw, 0.],
                [size, 2.35],
                &name.to_uppercase(),
                "#FFF4DA",
                false,
            );
        }
    }
    true
}

/// Stacked balconies are different from a continuous external gallery.
/// Find complete bays, then repeat a deck at each actual occupied floor.
fn balconies(w: &mut World, e: &Entry, front: &[(i32, i32)]) -> usize {
    if !e.apartment || e.area < 115 || e.top - e.base < 7 {
        return 0;
    }
    let surveyed = e.site.photo.design == "balconies";
    if !surveyed
        && (e.historic
            || !e.site.photo.design.is_empty()
            || (1..1965).contains(&e.site.parcel.year)
            || e.seed % 3 == 1)
    {
        return 0;
    }
    let p = e.door;
    let mut count = 0;
    let glass = surveyed || e.site.parcel.year > 2003;
    let deck = if glass {
        "smooth_stone_slab[type=top]"
    } else {
        "polished_andesite_slab[type=top]"
    };
    let rail = if glass {
        "light_blue_stained_glass_pane"
    } else {
        "iron_bars"
    };
    let mut end = -99;
    for block in front.windows(3) {
        let (u, v) = block[1];
        if (u.abs() < 2 && front.len() > 5)
            || u < end + 6
            || block.iter().any(|&(i, j)| p.street(w, i, j + 1))
        {
            continue;
        }
        let mut tiers = 0;
        for floor in (e.base + e.lobby..=e.top - 3).step_by(e.period as usize) {
            let h = floor - p.y;
            if h < 3
                || block.iter().any(|&(i, j)| {
                    p.ground(w, i, j + 2) + 3 > floor
                        || !(1..=2).all(|a| backing(p.get(w, i, j, h + a)))
                        || (1..=2).any(|d| {
                            (0..=2).any(|k| {
                                let b = p.get(w, i, j + d, h + k);
                                b != AIR && !(d == 1 && k == 0 && b.ends_with("_slab[type=top]"))
                            })
                        })
                })
            {
                continue;
            }
            if !block
                .iter()
                .any(|&(i, j)| p.get(w, i, j, h + 2).contains("glass"))
            {
                continue;
            }
            if [1, 2].iter().any(|&k| p.get(w, u, v - 1, h + k) != AIR)
                || p.get(w, u, v - 1, h) == AIR
            {
                continue;
            }
            for &(i, j) in block {
                for d in 1..=2 {
                    p.set(w, i, j + d, h, deck);
                    if i == u && d == 1 {
                        continue;
                    }
                    let mut links = Vec::new();
                    if i != u {
                        links.push(face(p.a * (3 - 2 * d), p.b * (3 - 2 * d)));
                    }
                    if d == 2 {
                        for s in [-1i32, 1] {
                            if (i - u + s).abs() > 1 {
                                continue;
                            }
                            let t = block[(i - u + s + 1) as usize].1;
                            if t == j || t + 1 == j {
                                links.push(face(p.b * s, -p.a * s));
                            } else {
                                links.push(p.face());
                            }
                        }
                    } else {
                        links.push(p.back());
                        if v == j - 1 {
                            links.push(face(p.b * (u - i), -p.a * (u - i)));
                        }
                    }
                    let props = links
                        .into_iter()
                        .map(|k| format!("{k}=true"))
                        .collect::<Vec<_>>()
                        .join(",");
                    p.set(w, i, j + d, h + 1, &format!("{rail}[{props}]"));
                }
            }
            p.panel(w, u, v, h, if glass { "birch" } else { "spruce" }, "right");
            if block.iter().all(|&(_, j)| j == v) {
                furniture::balcony(w, e, u, v + 2, h);
            }
            tiers += 1;
        }
        if tiers > 0 {
            count += tiers;
            end = u;
        }
    }
    count
}

pub fn bespoke(x: i32, z: i32, name: &str) -> bool {
    let name = name.to_lowercase();
    (-340..=549).contains(&x) && (z - (-235 + (x + 10).div_euclid(20))).abs() < 21
        || (-50..=17).contains(&x) && (-9..=42).contains(&z)
        || [
            "camp randall",
            "field house",
            "kellner hall",
            "memorial union",
            "the bbq stand",
            "brat stand",
            "state capitol",
            "kohl center",
            "overture center",
            "science hall",
            "witte residence hall",
            "ogg residence hall",
            "sellery residence hall",
            "union south",
            "wisconsin institute for discovery",
            "madison children's museum",
            "hub madison bassett",
            "the lux",
            "concourse hotel",
            "best western premier park hotel",
            "armory and gymnasium",
            "wisconsin historical society",
            "central library",
            "memorial library",
            "old fashioned",
            "heritage tavern",
            "monona terrace",
            "van hise hall",
            "washburn observatory",
            "bascom hall",
            "mansion hill inn",
            "edgewater",
            "keenan house",
            "carillon tower",
            "grace episcopal",
            "bethel lutheran",
            "holy redeemer",
            "luther memorial",
            "lamp house",
            "gates of heaven",
            "wando",
            "vintage spirits",
            "nitty gritty",
            "milwaukee road depot",
        ]
        .iter()
        .any(|s| name.contains(s))
}

pub fn detail(w: &mut World, entries: &[Entry]) {
    let (mut houses, mut porches, mut paths, mut shops, mut decks) = (0, 0, 0, 0, 0);
    let mut yards = Vec::new();
    for e in entries {
        let p = e.door;
        if !(1..=2).all(|h| p.get(w, 0, 0, h).contains("_door[")) || e.top < p.y + 3 {
            continue;
        }
        // An uphill door needs a level landing *before* its canopy.
        // Otherwise a one-metre rise leaves just 1.5 m of headroom.
        let (x, z) = p.at(0, 1);
        if w.ground(x, z) == p.y + 1 && p.get(w, 0, 1, 2) == AIR {
            let b = p.get(w, 0, 1, 1);
            if lawn(b) || pavement(b) {
                let stone = if lawn(b) {
                    "andesite".into()
                } else {
                    b.to_owned()
                };
                w.set(x, p.y, z, &stone);
                w.set(x, p.y + 1, z, AIR);
                w.ground[crate::ix(x, z)] = p.y as u8;
            }
        }
        let street = facade(
            w,
            p,
            if e.apartment {
                19
            } else if e.house {
                8
            } else {
                5
            },
        );
        let mut covered = false;
        if e.house {
            houses += 1;
            let walk = private_walk(w, p);
            paths += usize::from(!walk.is_empty());
            covered = porch(w, e, &street);
            porches += usize::from(covered);
            yards.push((e, [street[0], street[street.len() - 1]], covered, walk));
        }
        entrance(w, e, &street, covered);
        if e.house {
            window_dress(w, e, &street);
        }
        let mut awning = false;
        if !e.house
            && e.shop
            && (!e.site.venue.name.is_empty()
                || e.site.parcel.retail()
                || e.site.photo.design == "shop")
        {
            let frontage: Vec<_> = street
                .iter()
                .copied()
                .filter(|(u, _)| u.abs() <= 5)
                .collect();
            awning = shop(w, e, &frontage);
            shops += usize::from(awning);
        }
        let bays = balconies(w, e, &street);
        decks += bays;
        if std::env::var_os("MADISON_PROBES").is_some() {
            if e.house {
                eprintln!(
                    "THRESHOLD\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    p.x, p.y, p.z, p.a, p.b, e.base, e.lobby
                );
            }
            eprintln!(
                "PROBE\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                p.x,
                p.y,
                p.z,
                p.a,
                p.b,
                e.house,
                covered,
                awning,
                bays,
                e.top,
                e.site.name,
                e.site.venue.name
            );
        }
    }
    // Let every neighbour lay their path before claiming any spare lawn.
    for &(e, corners, covered, _) in &yards {
        yard::detail(w, e, corners, covered);
    }
    for (e, _, _, walk) in yards {
        yard::finish_walk(w, e, walk);
    }
    eprintln!(
        "Doorways {}, houses {houses}, porches {porches}, garden paths {paths}, storefronts {shops}, balconies {decks}",
        entries.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uphill_doors_use_the_closest_storey() {
        assert_eq!(entry_drop(0, 3, 3), 0);
        assert_eq!(entry_drop(1, 3, 3), 1);
        assert_eq!(entry_drop(2, 4, 3), 2);
        assert_eq!(entry_drop(3, 3, 3), 0);
        assert_eq!(entry_drop(4, 3, 3), 1);
    }

    #[test]
    fn local_frames_and_plaque() {
        for (a, b) in DIRECTIONS {
            let p = Door {
                x: 0,
                z: 0,
                y: 60,
                a,
                b,
            };
            assert_eq!(p.at(0, 1), (a, b));
            assert_eq!(p.at(3, 2), (a * 2 + b * 3, b * 2 - a * 3));
        }
        for line in plaque("The Very Long Restaurant Name Incorporated", "101") {
            assert!(line.chars().count() <= 14);
        }
        assert!(bespoke(-16, 31, ""));
        assert!(!bespoke(310, 310, ""));
    }
}
