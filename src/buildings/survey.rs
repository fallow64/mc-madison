//! Cross-reference the footprint with *architectural* assessor attributes,
//! historical designations, shop locations and well-attested photo palettes.
//! Multiple condominiums occupy the same parcel. Choose the most informative
//! record, then assign buildings by area of overlap, never the bounding centre.
use crate::{N, inside, ix};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap},
    fs,
};

/// Photo palettes and source URLs, also shipped verbatim in the save.
pub(crate) const CATALOG: &str = include_str!("../../references/buildings.tsv");

type P = (i32, i32);
#[derive(Clone, Default)]
pub struct Parcel {
    pub style: String,
    pub wall: String,
    pub accent: String,
    pub year: i32,
    pub stories: f64,
    pub usage: String,
    pub number: String,
    pub street: String,
    pub basement: bool,
    pub fireplace: bool,
    pub attic: bool,
}
impl Parcel {
    fn quality(&self) -> u8 {
        u8::from(!self.wall.is_empty()) * 8
            + u8::from(self.year > 0) * 4
            + u8::from(!self.style.is_empty()) * 2
            + u8::from(!self.number.is_empty())
    }
    pub fn small(&self) -> bool {
        matches!(
            self.usage.as_str(),
            "Single family" | "2 Unit" | "3 Unit" | "4 Unit"
        ) || matches!(
            self.style.as_str(),
            "Bungalow"
                | "Old Style"
                | "Cape Cod"
                | "Craftsman"
                | "Colonial"
                | "Tudor"
                | "Ranch"
                | "Farmhouse"
        )
    }
    pub fn retail(&self) -> bool {
        matches!(
            self.style.as_str(),
            "Retail" | "Restaurant" | "Tavern" | "Office/Retail"
        ) || self.usage.contains("store")
            || self.usage.contains("Restaurant")
    }
    pub fn apartments(&self) -> bool {
        self.usage.starts_with("Apartments")
            || self.usage == "Condominium"
            || matches!(
                self.style.as_str(),
                "Apartment" | "Garden" | "Flat" | "Townhouse" | "Townhouse End Unit"
            )
    }
}
#[derive(Default, Clone)]
pub struct Photo {
    pub wall: String,
    pub trim: String,
    pub glass: String,
    pub design: String,
}
#[derive(Default, Clone)]
pub struct Venue {
    pub name: String,
    pub kind: String,
    pub pos: P,
}
#[derive(Default, Clone)]
pub struct Site {
    pub parcel: Parcel,
    pub landmark: String,
    pub architecture: String,
    pub photo: Photo,
    pub venue: Venue,
    pub doors: Vec<P>,
    pub address: String,
    pub toward: Option<P>,
    pub name: String,
}
impl Site {
    pub fn entrance_cost(&self, x: i32, z: i32, a: i32, b: i32) -> f64 {
        // Exact mapped entrances outrank all other cues. Otherwise aim
        // for the building's named street, even if its back is on an alley.
        if let Some(delta) = self
            .doors
            .iter()
            .map(|&(u, v)| (u - x).pow(2) + (v - z).pow(2))
            .min()
        {
            return 6. * (delta as f64).sqrt().min(35.);
        }
        if let Some((u, v)) = self.toward {
            let (dx, dz) = (u - x, v - z);
            let d = (dx as f64).hypot(dz as f64).max(1.);
            let alignment = f64::from(dx * a + dz * b) / d;
            return 0.69 * d - 16. * alignment;
        }
        0.
    }
}
#[derive(Default)]
struct Historic {
    name: String,
    design: String,
}
struct Segment {
    a: [f64; 2],
    b: [f64; 2],
    name: String,
}
impl Segment {
    fn closest(&self, x: f64, z: f64) -> (P, f64) {
        let [u, v] = self.a;
        let (dx, dz) = (self.b[0] - u, self.b[1] - v);
        let t = (((x - u) * dx + (z - v) * dz) / (dx * dx + dz * dz).max(0.001)).clamp(0., 1.);
        let (xx, zz) = (u + t * dx, v + t * dz);
        (
            (xx.round() as i32, zz.round() as i32),
            (xx - x).hypot(zz - z),
        )
    }
}
fn text(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").trim().to_string()
}
fn street(name: &str) -> String {
    name.split_whitespace()
        .filter(|w| {
            !matches!(
                *w,
                "Street"
                    | "St"
                    | "Avenue"
                    | "Ave"
                    | "Road"
                    | "Rd"
                    | "Court"
                    | "Ct"
                    | "Drive"
                    | "Dr"
                    | "Place"
                    | "Pl"
                    | "Lane"
                    | "Ln"
                    | "West"
                    | "East"
                    | "North"
                    | "South"
                    | "W"
                    | "E"
                    | "S"
                    | "N"
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}
pub(super) fn polygons(layer: &str, mut draw: impl FnMut(&Value, &[usize])) {
    let mut cells = Vec::new();
    let mut cuts = Vec::new();
    let west = (layer == "parcels").then_some("parcelsW");
    for layer in std::iter::once(layer).chain(west) {
        for item in crate::world::gis::features(layer) {
            let Some(rings) = item["geometry"]["rings"].as_array() else {
                continue;
            };
            let mut outline = vec![];
            let (mut top, mut bottom) = (1700, -1700);
            for r in rings {
                let mut ring: Vec<[f64; 2]> = vec![];
                for p in r.as_array().unwrap() {
                    let x = p[0].as_f64().unwrap() - 305148.088;
                    let z = 4771671.624 - p[1].as_f64().unwrap();
                    ring.push([x, z]);
                    top = top.min(z.floor() as i32);
                    bottom = bottom.max(z.ceil() as i32);
                }
                outline.push(ring);
            }
            cells.clear();
            for z in top.max(-1610)..=bottom.min(1610) {
                crate::buildings::raster(&outline, z, &mut cuts);
                for pair in cuts.chunks_exact(2) {
                    for x in pair[0].max(crate::WEST)..pair[1].min(1610) {
                        if inside(x, z) {
                            cells.push(ix(x, z));
                        }
                    }
                }
            }
            if !cells.is_empty() {
                draw(&item["attributes"], &cells);
            }
        }
    }
}
pub struct Survey {
    lot: Vec<u16>,
    lots: Vec<Parcel>,
    historic: Vec<u16>,
    landmarks: Vec<Historic>,
    names: HashMap<String, Photo>,
    pins: HashMap<usize, Venue>,
    entrances: HashMap<usize, P>,
    streets: HashMap<P, Vec<Segment>>,
    totals: [usize; 7],
}
fn majority(map: &[u16], cells: &[P]) -> usize {
    let mut counts = BTreeMap::<u16, usize>::new();
    for &(x, z) in cells {
        let id = map[ix(x, z)];
        if id != 0 {
            *counts.entry(id).or_default() += 1;
        }
    }
    counts
        .into_iter()
        .filter(|(_, n)| n * 4 >= cells.len())
        .max_by_key(|&(_, n)| n)
        .map_or(0, |p| p.0 as usize)
}
impl Survey {
    pub fn new() -> Self {
        let mut catalog = Self {
            lot: vec![0; N],
            lots: vec![Parcel::default()],
            historic: vec![0; N],
            landmarks: vec![Historic::default()],
            names: HashMap::new(),
            pins: HashMap::new(),
            entrances: HashMap::new(),
            streets: HashMap::new(),
            totals: [0; 7],
        };
        polygons("parcels", |t, cols| {
            let p = Parcel {
                style: text(t, "HomeStyle"),
                wall: text(t, "ExteriorWall1"),
                accent: text(t, "ExteriorWall2"),
                year: t["YearBuilt"]
                    .as_f64()
                    .filter(|y| *y > 0.)
                    .or_else(|| t["MaxConstructionYear"].as_f64())
                    .unwrap_or(0.) as i32,
                stories: t["Stories"].as_f64().unwrap_or(0.),
                basement: t["Basement"].as_f64().is_some_and(|n| n > 0.),
                fireplace: t["Fireplaces"].as_i64().is_some_and(|n| n > 0),
                attic: t["FinishedAttic"].as_f64().is_some_and(|n| n > 0.),
                usage: text(t, "PropertyUse"),
                number: t["HouseNbr"]
                    .as_i64()
                    .filter(|n| *n > 0)
                    .map(|n| n.to_string())
                    .unwrap_or_default(),
                street: street(&text(t, "StreetName")),
            };
            if p.quality() == 0 || p.usage == "Vacant" {
                return;
            }
            let i = catalog.lots.len() as u16;
            for &j in cols {
                let old = &catalog.lots[catalog.lot[j] as usize];
                if old.quality() < p.quality() {
                    catalog.lot[j] = i;
                }
            }
            catalog.lots.push(p);
        });
        polygons("historic", |t, cols| {
            if !matches!(t["LM_TYPE"].as_str(), Some("Structure" | "Building")) {
                return;
            }
            for &j in cols {
                catalog.historic[j] = catalog.landmarks.len() as u16;
            }
            catalog.landmarks.push(Historic {
                name: text(t, "HIST_NAME"),
                design: text(t, "Architecture"),
            });
        });
        for row in CATALOG.lines().skip(1) {
            let v: Vec<_> = row.split('\t').collect();
            assert!(
                v.len() == 6 && v[5].starts_with("http"),
                "bad reference {row}"
            );
            let old = catalog.names.insert(
                v[0].to_lowercase(),
                Photo {
                    wall: v[1].into(),
                    trim: v[2].into(),
                    glass: v[3].into(),
                    design: v[4].into(),
                },
            );
            assert!(old.is_none(), "duplicate reference {}", v[0]);
        }
        for line in fs::read_to_string("data/ways.jsonl").unwrap().lines() {
            let mut v: Value = serde_json::from_str(line).unwrap();
            let points: Vec<[f64; 2]> = serde_json::from_value(v["points"].take()).unwrap();
            let t = &v["tags"];
            let Some(&[x, z]) = points.first() else {
                continue;
            };
            if points.len() == 1 {
                let (x, z) = (x.round() as i32, z.round() as i32);
                if !inside(x, z) {
                    continue;
                }
                if matches!(
                    t["entrance"].as_str(),
                    Some("main" | "yes" | "shop" | "staircase" | "home")
                ) {
                    catalog.entrances.insert(ix(x, z), (x, z));
                }
                let kind = venue_type(t);
                let name = text(t, "name");
                if !kind.is_empty() && !name.is_empty() && !text(t, "level").starts_with('-') {
                    catalog.pins.insert(
                        ix(x, z),
                        Venue {
                            name,
                            kind,
                            pos: (x, z),
                        },
                    );
                }
            } else if t["name"].is_string()
                && matches!(
                    t["highway"].as_str(),
                    Some(
                        "residential"
                            | "living_street"
                            | "primary"
                            | "secondary"
                            | "tertiary"
                            | "unclassified"
                            | "trunk"
                            | "pedestrian"
                    )
                )
            {
                let name = street(&text(t, "name"));
                for e in points.windows(2) {
                    let [a, b] = [e[0], e[1]];
                    let bounds = |i: usize| {
                        (a[i].min(b[i]) as i32 - 65).div_euclid(80)
                            ..=(a[i].max(b[i]) as i32 + 65).div_euclid(80)
                    };
                    for i in bounds(0) {
                        for j in bounds(1) {
                            catalog.streets.entry((i, j)).or_default().push(Segment {
                                a,
                                b,
                                name: name.clone(),
                            });
                        }
                    }
                }
            }
        }
        catalog
    }
    pub fn site(&mut self, t: &Value, cells: &[P], part: bool) -> Site {
        let area = cells.len();
        let mut parcel = self.lots[majority(&self.lot, cells)].clone();
        let historic = &self.landmarks[majority(&self.historic, cells)];
        let name = text(t, "name");
        let photo = self
            .names
            .get(&name.to_lowercase())
            .cloned()
            .unwrap_or_default();
        let (sx, sz) = cells
            .iter()
            .fold((0i64, 0i64), |(a, b), &(x, z)| (a + x as i64, b + z as i64));
        let (cx, cz) = ((sx / area as i64) as i32, (sz / area as i64) as i32);
        let mut seen = Vec::new();
        let mut choices = Vec::new();
        let mut doors = vec![];
        if !part && area >= 30 {
            for &(x, z) in cells {
                if let Some(p) = self.pins.get(&ix(x, z)) {
                    choices.push(p.clone());
                }
                for (u, v) in [(x, z), (x + 1, z), (x, z + 1), (x - 1, z), (x, z - 1)] {
                    if let Some(&p) = self.entrances.get(&ix(u, v))
                        && !seen.contains(&p)
                    {
                        doors.push(p);
                        seen.push(p);
                    }
                }
            }
        }
        let osm_number = text(t, "addr:housenumber");
        let own_street = street(&text(t, "addr:street"));
        if !own_street.is_empty() {
            parcel.street = own_street;
        }
        let target = self
            .streets
            .get(&(cx.div_euclid(80), cz.div_euclid(80)))
            .into_iter()
            .flatten()
            .filter_map(|s| {
                let (p, dist) = s.closest(cx as f64, cz as f64);
                if dist > 92. {
                    return None;
                }
                let same = !parcel.street.is_empty() && s.name == parcel.street;
                Some(((dist * 100.) as i32 - if same { 4200 } else { 0 }, p))
            })
            .min()
            .map(|(_, p)| p);
        // At a multi-tenant property use a business near the frontage.
        // Other venues along State Street have an independent storefront pass.
        let (x, z) = target.unwrap_or((cx, cz));
        let kind = venue_type(t);
        let venue = if !kind.is_empty() && !name.is_empty() {
            Venue {
                name: name.clone(),
                kind,
                pos: (cx, cz),
            }
        } else {
            choices
                .into_iter()
                .min_by_key(|v| (v.pos.0 - x).pow(2) + (v.pos.1 - z).pow(2))
                .unwrap_or_default()
        };
        let address = if !osm_number.is_empty() {
            osm_number
        } else {
            parcel.number.clone()
        };
        if !part {
            self.totals[0] += 1;
            for (i, b) in [
                !parcel.wall.is_empty(),
                !photo.wall.is_empty(),
                !historic.name.is_empty(),
                !doors.is_empty(),
                !venue.name.is_empty(),
                !address.is_empty(),
            ]
            .into_iter()
            .enumerate()
            {
                self.totals[i + 1] += usize::from(b);
            }
        }
        Site {
            parcel,
            photo,
            landmark: historic.name.clone(),
            architecture: historic.design.clone(),
            doors,
            venue,
            toward: target,
            address,
            name,
        }
    }
    pub fn report(&self) {
        let [n, w, p, h, d, v, a] = self.totals;
        eprintln!(
            "Footprints {n}, assessor materials {w}, photo palettes {p}, landmark parcels {h}, mapped doors {d}, venues {v}, numbered {a}"
        );
    }
}
fn venue_type(t: &Value) -> String {
    for key in ["shop", "amenity", "tourism", "craft"] {
        let k = text(t, key);
        if k.is_empty() {
            continue;
        }
        if key == "shop" && !matches!(k.as_str(), "vacant" | "no" | "closed")
            || matches!(
                k.as_str(),
                "restaurant"
                    | "cafe"
                    | "bar"
                    | "pub"
                    | "bakery"
                    | "pharmacy"
                    | "fast_food"
                    | "ice_cream"
                    | "biergarten"
                    | "cinema"
                    | "bank"
                    | "theatre"
                    | "library"
                    | "bookshop"
                    | "hotel"
                    | "museum"
                    | "arts_centre"
                    | "clinic"
                    | "bicycle_rental"
                    | "brewery"
            )
        {
            return k;
        }
    }
    String::new()
}
/// The assessor's exterior record describes the material and often the
/// cladding on a separate storey. Shade choices stay within that family.
pub fn material(s: &str, seed: usize, prewar: bool) -> Option<&'static str> {
    Some(match s {
        "Brick" | "FBrk" | "Brk" => {
            if prewar {
                [
                    "bricks",
                    "bricks",
                    "cinnabar_bricks",
                    "brown_terracotta",
                    "bricks",
                    "mud_bricks",
                    "bricks",
                ][seed % 7]
            } else {
                [
                    "bricks",
                    "brown_terracotta",
                    "bricks",
                    "light_gray_terracotta",
                    "cinnabar_bricks",
                ][seed % 5]
            }
        }
        "Stone" if prewar => [
            "quartz_bricks",
            "light_gray_terracotta",
            "sandstone",
            "polished_diorite",
            "stone_bricks",
        ][seed % 5],
        "Stone" => [
            "polished_diorite",
            "smooth_stone",
            "stone_bricks",
            "white_terracotta",
        ][seed % 4],
        "Masonry Facing" => [
            "quartz_bricks",
            "polished_diorite",
            "stone_bricks",
            "white_terracotta",
        ][seed % 4],
        "Stucco" => [
            "white_concrete",
            "white_terracotta",
            "light_gray_terracotta",
            "smooth_quartz",
            "light_gray_concrete",
        ][seed % 5],
        "Wood" | "Wd" => [
            "pale_oak_planks",
            "birch_planks",
            "spruce_planks",
            "oak_planks",
            "birch_planks",
            "poplar_planks",
            "white_concrete",
        ][seed % 7],
        "Aluminum/Vinyl" | "Alum" | "RAlum" | "Vinyl" | "Composition" | "Smart Board"
        | "Cement board" | "Cement/Smart" | "Conc Board" => [
            "quartz_bricks",
            "pale_oak_planks",
            "light_gray_concrete",
            "white_terracotta",
            "calcite",
            "birch_planks",
            "white_concrete",
            "smooth_stone",
            "light_blue_terracotta",
        ][seed % 9],
        "Conc" | "CB" => ["light_gray_concrete", "smooth_stone", "stone_bricks"][seed % 3],
        "Metal Panel" | "RStl" => {
            ["iron_block", "polished_andesite", "light_gray_concrete"][seed % 3]
        }
        "Glass" => "light_gray_concrete",
        _ => return None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn road_names_and_grade() {
        assert_eq!(street("West Washington Avenue"), street("Washington"));
        assert_eq!(street("North Lake Street"), "lake");
        let s = Segment {
            a: [0., 0.],
            b: [8., 8.],
            name: "".into(),
        };
        assert_eq!(s.closest(7., 3.).0, (5, 5));
    }
    #[test]
    fn materials_keep_family() {
        for i in 0..20 {
            for prewar in [false, true] {
                let stucco = material("Stucco", i, prewar).unwrap();
                assert!(!stucco.contains("sandstone") && !stucco.contains("bricks"));
            }
            assert!(material("Brick", i, false).is_some());
        }
    }
}
