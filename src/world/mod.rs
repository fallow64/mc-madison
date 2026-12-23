//! Block grid and geographic indexing shared by all generation passes.
pub(crate) mod finish;
pub(crate) mod gis;
pub(crate) mod glyph;
mod lettering;
pub(crate) mod models;
use crate::save;
use std::collections::HashMap;
pub(crate) const R: i32 = 1856;
pub(crate) const WEST: i32 = -1840;
pub(crate) const N: usize = (2 * R * 2 * R) as usize;
pub(crate) fn ix(x: i32, z: i32) -> usize {
    ((z + R) * 2 * R + x + R) as usize
}
pub(crate) fn inside(x: i32, z: i32) -> bool {
    // Preserve the mile around Bassett, then round out the western edge
    // to include Camp Randall, Breese Terrace and the Field House.
    x * x + z * z <= 2_589_988 || (x + 1380).pow(2) + (z - 230).pow(2) <= 460 * 460
}

fn orthophoto() -> image::RgbImage {
    let mut photo = image::RgbImage::new((2 * R) as u32, (2 * R) as u32);
    for (file, x, z) in [("aerial", -1640, -1640), ("west", -1856, -256)] {
        let layer = image::open(format!("data/{file}.jpg")).unwrap().into_rgb8();
        image::imageops::replace(&mut photo, &layer, (R + x) as i64, (R + z) as i64);
    }
    photo
}
pub(crate) struct World {
    cars: Vec<models::Car>,
    pub(crate) parts: Vec<models::Part>,
    pub(crate) lettering: Vec<lettering::Lettering>,
    pub(crate) windows: Vec<crate::buildings::rooms::Windows>,
    pub(crate) signs: std::collections::BTreeMap<(i32, i32, i32), save::Sign>,
    pub(crate) shelves: std::collections::BTreeMap<[i32; 3], save::Shelf>,
    pub(crate) blocks: Vec<[u16; 192]>,
    pub(crate) palette: Vec<String>,
    ids: HashMap<String, u16>,
    fragile: Vec<bool>,
    attachments: Vec<(i32, i32, i32)>,
    pub(crate) ground: Vec<u8>,
    // Unsmoothed ground observations, in centimetres. Zero means a shadow
    // under an overhang or a surface with no classified ground returns.
    pub(crate) measured: Vec<u16>,
    // Last-return consensus height, confidence and multi-return fraction.
    pub(crate) surfaces: Vec<[u8; 4]>,
    pub(crate) roof: Vec<u8>,
    pub(crate) class: Vec<u8>,
    image: image::RgbImage,
}
impl World {
    pub(crate) fn new() -> Self {
        let mut w = World {
            cars: vec![],
            parts: vec![],
            lettering: vec![],
            windows: vec![],
            signs: Default::default(),
            shelves: Default::default(),
            blocks: vec![[0; 192]; N],
            palette: vec![],
            ids: HashMap::new(),
            fragile: Vec::new(),
            attachments: Vec::new(),
            ground: vec![0; N],
            measured: vec![0; N],
            surfaces: vec![[0; 4]; N],
            roof: vec![0; N],
            class: vec![0; N],
            image: orthophoto(),
        };
        w.id("air");
        w
    }

    /// Place the sign in the air block in front of the wall.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn sign(
        &mut self,
        x: i32,
        y: i32,
        z: i32,
        face: &str,
        lines: [&str; 4],
        wood: &str,
        color: &str,
    ) {
        let block = format!("{wood}_wall_sign[facing={face}]");
        self.set(x, y, z, &block);
        self.signs.insert(
            (x, y, z),
            save::Sign {
                pos: [x, y, z],
                lines: lines.map(str::to_owned),
                color: color.to_owned(),
                block,
                patterns: None,
            },
        );
    }
    pub(crate) fn shelf(&mut self, pos: [i32; 3], face: &str, wood: &str, items: [&str; 3]) {
        let items = items.map(|id| save::ShelfItem::Plain(id.into()));
        self.place_shelf(pos, face, wood, items);
    }
    pub(crate) fn reading_shelf(
        &mut self,
        pos: [i32; 3],
        face: &str,
        wood: &str,
        title: &'static str,
        pages: [&'static str; 2],
    ) {
        use save::ShelfItem::{Plain, WrittenBook};
        self.place_shelf(
            pos,
            face,
            wood,
            [
                Plain("book".into()),
                WrittenBook { title, pages },
                Plain("writable_book".into()),
            ],
        );
    }
    fn place_shelf(&mut self, pos: [i32; 3], face: &str, wood: &str, items: [save::ShelfItem; 3]) {
        let [x, y, z] = pos;
        let block = format!(
            "{wood}_shelf[facing={face},powered=false,side_chain=unconnected,waterlogged=false]"
        );
        self.set(x, y, z, &block);
        self.shelves.insert(pos, save::Shelf { block, items });
    }
    pub(crate) fn banner(
        &mut self,
        x: i32,
        y: i32,
        z: i32,
        face: &str,
        base: &str,
        patterns: &[(&str, &str)],
    ) {
        let block = format!("{base}_wall_banner[facing={face}]");
        self.set(x, y, z, &block);
        let layers = patterns
            .iter()
            .map(|&(pattern, color)| (pattern.to_owned(), color.to_owned()))
            .collect();
        self.signs.insert(
            (x, y, z),
            save::Sign {
                pos: [x, y, z],
                lines: Default::default(),
                color: base.to_owned(),
                block,
                patterns: Some(layers),
            },
        );
    }
    pub(crate) fn id(&mut self, name: &str) -> u16 {
        if let Some(id) = self.ids.get(name) {
            return *id;
        }
        let id = self
            .palette
            .len()
            .try_into()
            .expect("block palette exhausted");
        self.fragile
            .push(name.contains("_door[") || name.starts_with("potted_") || name == "flower_pot");
        self.palette.push(name.into());
        self.ids.insert(name.into(), id);
        id
    }
    pub(crate) fn get(&self, x: i32, y: i32, z: i32) -> &str {
        if !(0..192).contains(&y) || !inside(x, z) {
            return "air";
        }
        &self.palette[self.blocks[ix(x, z)][y as usize] as usize]
    }
    pub(crate) fn set(&mut self, x: i32, y: i32, z: i32, name: &str) {
        if (0..192).contains(&y) && inside(x, z) {
            let b = self.id(name);
            if self.fragile[b as usize] {
                self.attachments.push((x, y, z))
            }
            self.blocks[ix(x, z)][y as usize] = b;
        }
    }
    pub(crate) fn ground(&self, x: i32, z: i32) -> i32 {
        if inside(x, z) {
            self.ground[ix(x, z)] as i32
        } else {
            0
        }
    }
    pub(crate) fn roof(&self, x: i32, z: i32) -> i32 {
        if inside(x, z) {
            self.roof[ix(x, z)] as i32
        } else {
            0
        }
    }
    pub(crate) fn class(&self, x: i32, z: i32) -> u8 {
        if inside(x, z) {
            self.class[ix(x, z)]
        } else {
            0
        }
    }
    pub(crate) fn color(&self, x: i32, z: i32) -> [u8; 3] {
        if !inside(x, z) {
            return [0; 3];
        }
        self.image.get_pixel((x + R) as u32, (z + R) as u32).0
    }
    pub(crate) fn chunk(&self, cx: i32, cz: i32) -> Vec<u16> {
        let mut chunk = vec![0; 192 * 256];
        let mut any = false;
        for z in 0..16 {
            for x in 0..16 {
                let (a, b) = (cx * 16 + x, cz * 16 + z);
                if !inside(a, b) {
                    continue;
                }
                any = true;
                for (y, &id) in self.blocks[ix(a, b)].iter().enumerate() {
                    chunk[y * 256 + (16 * z + x) as usize] = id
                }
            }
        }
        if any { chunk } else { vec![] }
    }
}
