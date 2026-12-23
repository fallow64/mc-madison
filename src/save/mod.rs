//! Direct Java Edition 26.3 NBT and Anvil export. Minecraft computes
//! lighting and height maps on first load, including across chunk borders.
use flate2::{
    Compression,
    write::{GzEncoder, ZlibEncoder},
};
use rayon::prelude::*;
use std::{
    fs,
    io::Write,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

const VERSION: i32 = 5023;
// Dusk over the Square. The teleport book can set the clock back to afternoon.
const BLUE_HOUR: i64 = 12_900;
mod navigation;
pub(crate) use navigation::arrivals;
pub(crate) struct Shelf {
    pub block: String,
    pub items: [ShelfItem; 3],
}
pub(crate) enum ShelfItem {
    Plain(String),
    WrittenBook {
        title: &'static str,
        pages: [&'static str; 2],
    },
}
impl ShelfItem {
    fn write(&self, n: &mut Nbt) {
        let id = match self {
            Self::Plain(id) => id.as_str(),
            Self::WrittenBook { .. } => "written_book",
        };
        n.string("id", &format!("minecraft:{id}"));
        n.int("count", 1);
        if let Self::WrittenBook { title, pages } = self {
            n.compound("components");
            n.compound("minecraft:written_book_content");
            n.string("title", title);
            n.string("author", "Madison");
            n.byte("resolved", 1);
            n.list("pages", 8, pages.len());
            for page in pages {
                n.utf(page);
            }
            n.end();
            n.end();
        }
    }
}
#[derive(Default)]
struct BlockEntities<'a> {
    signs: Vec<&'a Sign>,
    shelves: Vec<([i32; 3], &'a Shelf)>,
}
impl BlockEntities<'_> {
    fn write(&self, n: &mut Nbt) {
        n.list("block_entities", 10, self.signs.len() + self.shelves.len());
        for sign in &self.signs {
            sign.write(n);
        }
        for &(pos, shelf) in &self.shelves {
            for (field, value) in ["x", "y", "z"].into_iter().zip(pos) {
                n.int(field, value);
            }
            n.string("id", "minecraft:shelf");
            n.byte("align_items_to_bottom", 1);
            n.list("Items", 10, shelf.items.len());
            for (slot, item) in shelf.items.iter().enumerate() {
                n.byte("Slot", slot as u8);
                item.write(n);
                n.end();
            }
            n.end();
        }
    }
}
pub struct Sign {
    pub pos: [i32; 3],
    pub block: String,
    pub lines: [String; 4],
    pub color: String,
    pub patterns: Option<Vec<(String, String)>>,
}
impl Sign {
    fn write(&self, n: &mut Nbt) {
        for (field, value) in ["x", "y", "z"].into_iter().zip(self.pos) {
            n.int(field, value);
        }
        if let Some(layers) = &self.patterns {
            n.string("id", "minecraft:banner");
            n.list("patterns", 10, layers.len());
            for (pattern, color) in layers {
                n.string("pattern", &format!("minecraft:{pattern}"));
                n.string("color", color);
                n.end();
            }
            n.end();
            return;
        }
        n.string("id", "minecraft:sign");
        n.byte("is_waxed", 1);
        for side in ["front_text", "back_text"] {
            n.compound(side);
            n.string("color", &self.color);
            n.byte("has_glowing_text", u8::from(self.color != "black"));
            n.list("messages", 8, 4);
            for line in &self.lines {
                n.utf(line);
            }
            n.end();
        }
        n.end();
    }
}
#[derive(Default)]
struct Nbt(Vec<u8>);
impl Nbt {
    fn display(&mut self, id: &str, index: usize, pos: [f64; 3]) {
        self.string("id", id);
        let namespace = match id {
            "minecraft:text_display" => 0x8654414eu32,
            "minecraft:item_display" => 0x8654414fu32,
            _ => unreachable!(),
        };
        self.tag(11, "UUID");
        for a in [4, 0x4d414449, 0x534f4e26, namespace, index as u32 + 1] {
            self.0.extend(a.to_be_bytes());
        }
        self.list("Pos", 6, 3);
        for a in pos {
            self.0.extend(a.to_be_bytes());
        }
    }
    fn utf(&mut self, s: &str) {
        // Java modified UTF-8 uses separate three-byte sequences for
        // surrogate pairs. Business names can contain non-ASCII characters.
        if !s.is_ascii() || s.contains('\0') {
            let start = self.0.len();
            self.0.extend([0, 0]);
            for c in s.encode_utf16() {
                match c {
                    1..=127 => self.0.push(c as u8),
                    0..=2047 => self
                        .0
                        .extend([0xc0 | (c >> 6) as u8, 0x80 | (c & 63) as u8]),
                    _ => self.0.extend([
                        0xe0 | (c >> 12) as u8,
                        0x80 | ((c >> 6) & 63) as u8,
                        0x80 | (c & 63) as u8,
                    ]),
                }
            }
            let size = u16::try_from(self.0.len() - start - 2).unwrap();
            self.0[start..start + 2].copy_from_slice(&size.to_be_bytes());
            return;
        }
        self.0.extend((s.len() as u16).to_be_bytes());
        self.0.extend(s.as_bytes());
    }
    fn tag(&mut self, t: u8, key: &str) {
        self.0.push(t);
        self.utf(key)
    }
    fn compound(&mut self, k: &str) {
        self.tag(10, k)
    }
    fn end(&mut self) {
        self.0.push(0)
    }
    fn byte(&mut self, k: &str, x: u8) {
        self.tag(1, k);
        self.0.push(x)
    }
    fn int(&mut self, k: &str, x: i32) {
        self.tag(3, k);
        self.0.extend(x.to_be_bytes())
    }
    fn long(&mut self, k: &str, x: i64) {
        self.tag(4, k);
        self.0.extend(x.to_be_bytes())
    }
    fn string(&mut self, k: &str, x: &str) {
        self.tag(8, k);
        self.utf(x)
    }
    fn list(&mut self, k: &str, t: u8, len: usize) {
        self.tag(9, k);
        self.0.push(t);
        self.0.extend((len as u32).to_be_bytes())
    }
}
fn compressed(mut n: Nbt) -> Vec<u8> {
    n.end();
    n.end();
    let mut out = GzEncoder::new(Vec::new(), Compression::fast());
    out.write_all(&n.0).unwrap();
    out.finish().unwrap()
}

fn level(spawn: [i32; 3], now: i64) -> Vec<u8> {
    let mut n = Nbt::default();
    n.compound("");
    n.compound("Data");
    n.int("DataVersion", VERSION);
    n.int("version", 19133);
    n.compound("Version");
    n.int("Id", VERSION);
    n.string("Name", "26.3");
    n.string("Series", "main");
    n.byte("Snapshot", 0);
    n.end();
    n.list("version_history", 3, 1);
    n.0.extend(VERSION.to_be_bytes());
    n.string("LevelName", "Minecraft Madison");
    n.long("LastPlayed", now);
    n.byte("initialized", 1);
    n.int("GameType", 1);
    n.byte("allowCommands", 1);
    n.compound("difficulty_settings");
    n.string("difficulty", "peaceful");
    n.byte("locked", 0);
    n.byte("hardcore", 0);
    n.end();
    n.long("Time", BLUE_HOUR);
    n.compound("spawn");
    n.string("dimension", "minecraft:overworld");
    n.tag(11, "pos");
    n.0.extend(3i32.to_be_bytes());
    for p in spawn {
        n.0.extend(p.to_be_bytes())
    }
    for (field, v) in [("yaw", -41f32), ("pitch", -16.)] {
        n.tag(5, field);
        n.0.extend(v.to_be_bytes())
    }
    n.end();
    n.compound("DataPacks");
    n.list("Enabled", 8, 2);
    n.utf("vanilla");
    n.utf("file/madison");
    n.list("Disabled", 8, 0);
    n.end();
    compressed(n)
}

// Starting in Java 26.1 these records live alongside level.dat in the
// shared data directory. A custom generator must write the void preset
// there before first load, or the edge can grow ordinary overworld land.
fn data() -> Nbt {
    let mut n = Nbt::default();
    n.compound("");
    n.int("DataVersion", VERSION);
    n.compound("data");
    n
}
fn settings(dir: &Path) {
    let root = dir.join("data/minecraft");
    fs::create_dir_all(&root).unwrap();
    let mut n = data();
    n.int("clear_weather_time", i32::MAX);
    n.int("rain_time", 0);
    n.int("thunder_time", 0);
    n.byte("raining", 0);
    n.byte("thundering", 0);
    fs::write(root.join("weather.dat"), compressed(n)).unwrap();
    let mut n = data();
    n.compound("minecraft:overworld");
    n.byte("paused", 0);
    n.long("total_ticks", BLUE_HOUR);
    n.end();
    fs::write(root.join("world_clocks.dat"), compressed(n)).unwrap();
    let mut n = data();
    for rule in [
        "advance_time",
        "advance_weather",
        "spawn_mobs",
        "spawn_wandering_traders",
        "spawn_patrols",
        "spawn_phantoms",
        "mob_griefing",
    ] {
        n.byte(&format!("minecraft:{rule}"), 0);
    }
    n.int("minecraft:fire_spread_radius_around_player", 0);
    n.int("minecraft:random_tick_speed", 0);
    n.int("minecraft:respawn_radius", 0);
    // Let a player return from the cut edge without losing the atlas or builds.
    n.byte("minecraft:keep_inventory", 1);
    fs::write(root.join("game_rules.dat"), compressed(n)).unwrap();
    let mut n = data();
    n.long("seed", 43072);
    n.byte("generate_structures", 0);
    n.byte("bonus_chest", 0);
    n.compound("dimensions");
    for dim in [
        "minecraft:overworld",
        "minecraft:the_nether",
        "minecraft:the_end",
    ] {
        n.compound(dim);
        n.string("type", dim);
        n.compound("generator");
        if dim != "minecraft:overworld" {
            let nether = dim == "minecraft:the_nether";
            n.string("type", "minecraft:noise");
            n.string(
                "settings",
                if nether {
                    "minecraft:nether"
                } else {
                    "minecraft:end"
                },
            );
            n.compound("biome_source");
            n.string(
                "type",
                if nether {
                    "minecraft:multi_noise"
                } else {
                    "minecraft:the_end"
                },
            );
            if nether {
                n.string("preset", "minecraft:nether");
            }
            n.end();
            n.end();
            n.end();
            continue;
        }
        n.string("type", "minecraft:flat");
        n.compound("settings");
        n.list("structure_overrides", 8, 0);
        n.byte("lakes", 0);
        n.byte("features", 0);
        n.string("biome", "minecraft:plains");
        n.list("layers", 10, 1);
        n.int("height", 1);
        n.string("block", "minecraft:air");
        n.end();
        n.end();
        n.end();
        n.end();
    }
    n.end();
    fs::write(root.join("world_gen_settings.dat"), compressed(n)).unwrap();
}

fn state(s: &str) -> Vec<u8> {
    let mut n = Nbt::default();
    let (name, props) = s.split_once('[').unwrap_or((s, ""));
    n.string("id", &format!("minecraft:{name}"));
    if !props.is_empty() {
        n.compound("properties");
        for p in props.strip_suffix(']').unwrap().split(',') {
            let (k, v) = p.split_once('=').unwrap();
            n.string(k, v)
        }
        n.end()
    }
    n.end();
    n.0
}

fn section(n: &mut Nbt, y: u8, blocks: &[u16], states: &[Vec<u8>], biome: &str) {
    n.byte("Y", y);
    n.compound("biomes");
    n.list("palette", 8, 1);
    n.utf(biome);
    n.end();
    n.compound("block_states");
    let mut map = vec![u16::MAX; states.len()];
    let mut ids = Vec::new();
    for &b in blocks {
        let index = &mut map[b as usize];
        if *index == u16::MAX {
            *index = ids.len() as u16;
            ids.push(b);
        }
    }
    n.list("palette", 10, ids.len());
    for &id in &ids {
        n.0.extend_from_slice(&states[id as usize]);
    }
    if ids.len() > 1 {
        // Palette indices occupy at least 4 bits and never straddle two longs.
        let bits = (ids.len() - 1).ilog2().max(3) as usize + 1;
        let per = 64 / bits;
        n.tag(12, "data");
        n.0.extend((4096usize.div_ceil(per) as u32).to_be_bytes());
        for group in blocks.chunks(per) {
            let mut word = 0u64;
            for &b in group.iter().rev() {
                word = (word << bits) | map[b as usize] as u64;
            }
            n.0.extend(word.to_be_bytes())
        }
    }
    n.end();
    n.end()
}

fn encode(
    x: i32,
    z: i32,
    blocks: &[u16],
    states: &[Vec<u8>],
    entities: &BlockEntities,
    biome: &str,
) -> Vec<u8> {
    assert_eq!(blocks.len(), 192 * 256);
    let mut n = Nbt::default();
    n.compound("");
    n.int("DataVersion", VERSION);
    n.int("xPos", x);
    n.int("zPos", z);
    n.int("yPos", -4);
    n.string("Status", "minecraft:full");
    n.long("LastUpdate", BLUE_HOUR);
    n.long("InhabitedTime", 0);
    n.compound("structures");
    n.compound("starts");
    n.end();
    n.compound("References");
    n.end();
    n.end();
    entities.write(&mut n);
    for k in ["block_ticks", "fluid_ticks"] {
        n.list(k, 10, 0)
    }
    let layers: Vec<_> = blocks
        .chunks_exact(4096)
        .enumerate()
        .filter(|(_, s)| s.iter().any(|&b| b != 0))
        .collect();
    n.list("sections", 10, layers.len());
    for (y, s) in layers {
        section(&mut n, y as u8, s, states, biome)
    }
    n.end();
    let mut out = ZlibEncoder::new(Vec::new(), Compression::fast());
    out.write_all(&n.0).unwrap();
    out.finish().unwrap()
}

pub fn save(dir: &str, spawn: [i32; 3], world: &crate::World) {
    navigation::install(dir, world);
    let palette = &world.palette;
    let mut entities = std::collections::HashMap::<(i32, i32), BlockEntities>::new();
    for sign in world.signs.values() {
        let [x, y, z] = sign.pos;
        if world.get(x, y, z) == sign.block {
            entities
                .entry((x >> 4, z >> 4))
                .or_default()
                .signs
                .push(sign);
        }
    }
    eprintln!(
        "{} signs",
        entities.values().map(|e| e.signs.len()).sum::<usize>()
    );
    for (&pos, shelf) in &world.shelves {
        let [x, y, z] = pos;
        if world.get(x, y, z) == shelf.block {
            entities
                .entry((x >> 4, z >> 4))
                .or_default()
                .shelves
                .push((pos, shelf));
        }
    }
    let empty = BlockEntities::default();
    assert_eq!(palette[0], "air");
    assert!(palette.len() <= 65536);
    let states: Vec<_> = palette.iter().map(|s| state(s)).collect();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    let dir = Path::new(dir);
    let region = dir.join("dimensions/minecraft/overworld/region");
    fs::create_dir_all(&region).unwrap();
    settings(dir);
    write_entities(dir, world, now);
    (-4..=3)
        .into_par_iter()
        .flat_map(|rz| (-4..=3).into_par_iter().map(move |rx| (rx, rz)))
        .for_each(|(rx, rz)| {
            let mut file = vec![0u8; 8192];
            for i in 0usize..1024 {
                let x = rx * 32 + (i % 32) as i32;
                let z = rz * 32 + (i / 32) as i32;
                if !((crate::WEST >> 4)..=102).contains(&x) || !(-102..=102).contains(&z) {
                    continue;
                }
                let blocks = world.chunk(x, z);
                if blocks.is_empty() {
                    continue;
                }
                let (a, b) = (x * 16 + 8, z * 16 + 8);
                let biome = if world.get(a, world.ground(a, b), b) == "water" {
                    "minecraft:lukewarm_ocean"
                } else if a < -550 && b < -170 {
                    "minecraft:flower_forest"
                } else {
                    "minecraft:forest"
                };
                let bytes = encode(
                    x,
                    z,
                    &blocks,
                    &states,
                    entities.get(&(x, z)).unwrap_or(&empty),
                    biome,
                );
                put_chunk(&mut file, i, now, bytes);
            }
            if file.len() > 8192 {
                fs::write(region.join(format!("r.{rx}.{rz}.mca")), file).unwrap()
            }
        });
    fs::write(dir.join("level.dat"), level(spawn, now)).unwrap();
}

fn put_chunk(file: &mut Vec<u8>, i: usize, now: i64, bytes: Vec<u8>) {
    let count = (bytes.len() + 5).div_ceil(4096);
    assert!(count < 256);
    let header = ((file.len() / 4096) << 8) | count;
    file[i * 4..i * 4 + 4].copy_from_slice(&(header as u32).to_be_bytes());
    file[4096 + i * 4..4100 + i * 4].copy_from_slice(&((now / 1000) as u32).to_be_bytes());
    let end = file.len() + 4096 * count;
    file.extend((bytes.len() as u32 + 1).to_be_bytes());
    file.push(2);
    file.extend(bytes);
    file.resize(end, 0);
}
fn write_entities(dir: &Path, w: &crate::World, now: i64) {
    use std::collections::BTreeMap;
    let dir = dir.join("dimensions/minecraft/overworld/entities");
    fs::create_dir_all(&dir).unwrap();
    let mut chunks = BTreeMap::new();
    let chunk = |[x, _, z]: [f64; 3]| ((x.floor() as i32) >> 4, (z.floor() as i32) >> 4);
    for (i, l) in w.lettering.iter().enumerate() {
        chunks
            .entry(chunk(l.pos))
            .or_insert_with(|| (Vec::new(), Vec::new()))
            .0
            .push(i);
    }
    for (i, p) in w.parts.iter().enumerate() {
        chunks.entry(chunk(p.pos)).or_default().1.push(i);
    }
    let mut files = BTreeMap::new();
    for ((x, z), (labels, parts)) in chunks {
        let mut n = Nbt::default();
        n.compound("");
        n.int("DataVersion", VERSION);
        n.tag(11, "Position");
        for v in [2, x, z] {
            n.0.extend(v.to_be_bytes());
        }
        let board = (x, z) == (-1, 2);
        n.list(
            "Entities",
            10,
            labels.len() + parts.len() + if board { 4 } else { 0 },
        );
        if board {
            for i in 0i32..4 {
                let x = -12 + i % 2;
                let y = w.ground(-16, 36) + 2 - i / 2;
                n.string("id", "minecraft:item_frame");
                n.tag(11, "UUID");
                for a in [4, 0x4d414449, 0x534f4e26, 0x86544150u32 as i32, 100 + i] {
                    n.0.extend(a.to_be_bytes());
                }
                n.list("Pos", 6, 3);
                for a in [x as f64 + 0.5, y as f64 + 0.5, 32.03125] {
                    n.0.extend(a.to_be_bytes());
                }
                n.tag(11, "block_pos");
                for a in [3, x, y, 32] {
                    n.0.extend(a.to_be_bytes());
                }
                n.byte("Facing", 3);
                n.byte("ItemRotation", 0);
                n.byte("Fixed", 1);
                n.compound("Item");
                n.string("id", "minecraft:filled_map");
                n.int("count", 1);
                n.compound("components");
                n.int("minecraft:map_id", 100 + i);
                n.end();
                n.end();
                n.end();
            }
        }
        for i in parts {
            let part = &w.parts[i];
            n.display("minecraft:item_display", i, part.pos);
            n.compound("item");
            n.string("id", &format!("minecraft:{}", part.material));
            n.int("count", 1);
            n.end();
            n.string("item_display", "none");
            n.tag(5, "view_range");
            n.0.extend(part.range.to_be_bytes());
            n.list("transformation", 5, 16);
            for a in part.transform {
                n.0.extend(a.to_be_bytes());
            }
            n.end();
        }
        for i in labels {
            let l = &w.lettering[i];
            n.display("minecraft:text_display", i, l.pos);
            n.list("Rotation", 5, 2);
            for a in l.angles {
                n.0.extend(a.to_be_bytes())
            }
            n.compound("text");
            n.string("text", &l.text);
            n.string("color", &l.color);
            n.byte("bold", 1);
            n.end();
            n.byte("shadow", l.shadow as u8);
            n.int("line_width", 400);
            n.int("background", 0);
            n.string("billboard", "fixed");
            n.tag(5, "view_range");
            n.0.extend(2f32.to_be_bytes());
            let [u, v] = l.scale;
            n.list("transformation", 5, 16);
            for a in [u, 0., 0., 0., 0., v, 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.] {
                n.0.extend(a.to_be_bytes());
            }
            n.end();
        }
        n.end();
        let mut out = ZlibEncoder::new(Vec::new(), Compression::fast());
        out.write_all(&n.0).unwrap();
        let file = files
            .entry((x >> 5, z >> 5))
            .or_insert_with(|| vec![0; 8192]);
        put_chunk(
            file,
            ((x & 31) + 32 * (z & 31)) as usize,
            now,
            out.finish().unwrap(),
        );
    }
    for ((rx, rz), file) in files {
        fs::write(dir.join(format!("r.{rx}.{rz}.mca")), file).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shelf_exports_three_ordered_vanilla_item_stacks() {
        let shelf = Shelf {
            block: "spruce_shelf".into(),
            items: ["bread", "honey_bottle", "book"].map(|id| ShelfItem::Plain(id.into())),
        };
        let mut entities = BlockEntities::default();
        entities.shelves.push(([194, 69, -225], &shelf));
        let mut actual = Nbt::default();
        entities.write(&mut actual);

        let mut expected = Nbt::default();
        expected.list("block_entities", 10, 1);
        expected.int("x", 194);
        expected.int("y", 69);
        expected.int("z", -225);
        expected.string("id", "minecraft:shelf");
        expected.byte("align_items_to_bottom", 1);
        expected.list("Items", 10, 3);
        for (slot, id) in [
            (0, "minecraft:bread"),
            (1, "minecraft:honey_bottle"),
            (2, "minecraft:book"),
        ] {
            expected.byte("Slot", slot);
            expected.string("id", id);
            expected.int("count", 1);
            expected.end();
        }
        expected.end();
        assert_eq!(actual.0, expected.0);
    }

    #[test]
    fn written_book_exports_two_plain_text_pages() {
        let mut actual = Nbt::default();
        ShelfItem::WrittenBook {
            title: "A Walk",
            pages: ["Up the hill.\n", "Down to the lake."],
        }
        .write(&mut actual);

        let mut expected = Nbt::default();
        expected.string("id", "minecraft:written_book");
        expected.int("count", 1);
        expected.compound("components");
        expected.compound("minecraft:written_book_content");
        expected.string("title", "A Walk");
        expected.string("author", "Madison");
        expected.byte("resolved", 1);
        expected.list("pages", 8, 2);
        expected.utf("Up the hill.\n");
        expected.utf("Down to the lake.");
        expected.end();
        expected.end();
        assert_eq!(actual.0, expected.0);
    }
}
