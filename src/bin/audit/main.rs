//! Read-only audit of fresh Madison exports (the exact NBT layout in src/save/mod.rs,
//! before Minecraft rewrites it). Use audit SAVE [examples] [--walks].
mod walks;
use std::{
    collections::{BTreeMap, HashMap},
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::Path,
    process::ExitCode,
};

type Pos = [i32; 3];
type Row = BTreeMap<i32, Chunk>;
struct Chunk {
    blocks: Vec<u16>,
    entities: BTreeMap<Pos, (String, String)>,
}
#[derive(Default)]
struct Report {
    counts: BTreeMap<&'static str, usize>,
    issues: BTreeMap<&'static str, (usize, Vec<String>)>,
    limit: usize,
}
impl Report {
    fn hit(&mut self, key: &'static str, p: Pos, detail: impl std::fmt::Display) {
        self.issue(key, format_args!("{p:?} {detail}"));
    }
    fn issue(&mut self, key: &'static str, detail: impl std::fmt::Display) {
        let (count, examples) = self.issues.entry(key).or_default();
        *count += 1;
        if examples.len() < self.limit {
            examples.push(detail.to_string())
        }
    }
    fn count(&mut self, k: &'static str) {
        *self.counts.entry(k).or_default() += 1
    }
    fn finish(self) -> ExitCode {
        println!(
            "Scanned {:?}. Only nonzero findings shown. Block positions are [X, Y, Z].",
            self.counts
        );
        if self.issues.is_empty() {
            return ExitCode::SUCCESS;
        }
        for (key, (count, examples)) in self.issues {
            println!("{key}: {count}");
            for e in examples {
                println!("  {e}")
            }
        }
        ExitCode::FAILURE
    }
}
struct State {
    name: String,
    props: BTreeMap<String, String>,
    kind: &'static str,
}
impl State {
    fn prop(&self, k: &str) -> &str {
        self.props.get(k).map_or("", String::as_str)
    }
    fn new(name: String, props: BTreeMap<String, String>) -> Self {
        let kind = match name.as_str() {
            "air" | "water" | "light" | "lava" => "empty",
            s if s.ends_with("_sign") => "sign",
            s if s.ends_with("_shelf") => "shelf",
            s if s.ends_with("_banner") => "banner",
            s if s.ends_with("_door") => "door",
            "lantern" | "soul_lantern" => "lantern",
            s if s.ends_with("copper_lantern") => "lantern",
            "rail" | "powered_rail" | "detector_rail" | "activator_rail" | "flower_pot"
            | "sand" | "gravel" => "floor",
            s if s.starts_with("potted_") || s.ends_with("_concrete_powder") => "floor",
            "anvil" | "barrel" | "cauldron" | "water_cauldron" | "composter" | "lectern"
            | "smoker" | "furnace" | "chest" | "crafting_table" | "enchanting_table"
            | "grindstone" | "brewing_stand" | "bookshelf" | "chiseled_bookshelf"
            | "stonecutter" | "bell" | "decorated_pot" => "fixture",
            _ => "other",
        };
        Self { name, props, kind }
    }
}
#[derive(Default)]
struct Palette {
    ids: HashMap<Vec<u8>, u16>,
    states: Vec<State>,
}
struct Nbt<'a>(&'a [u8]);
impl<'a> Nbt<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let (head, tail) = self.0.split_at(n);
        self.0 = tail;
        head
    }
    fn byte(&mut self) -> u8 {
        self.take(1)[0]
    }
    fn int(&mut self) -> i32 {
        i32::from_be_bytes(self.take(4).try_into().unwrap())
    }
    fn string(&mut self) -> &'a [u8] {
        let n = u16::from_be_bytes(self.take(2).try_into().unwrap());
        self.take(n as usize)
    }
    fn text(&mut self) -> &'a str {
        std::str::from_utf8(self.string()).unwrap()
    }
    fn tag(&mut self, t: u8, k: &str) {
        assert_eq!(self.byte(), t);
        assert_eq!(self.text(), k)
    }
    fn end(&mut self) {
        assert_eq!(self.byte(), 0)
    }
    fn list(&mut self, k: &str, t: u8) -> i32 {
        self.tag(9, k);
        assert_eq!(self.byte(), t);
        self.int()
    }
    fn state(&mut self, p: &mut Palette) -> u16 {
        let start = self.0;
        self.tag(8, "id");
        let name = self.text().strip_prefix("minecraft:").unwrap();
        let props = self.0;
        if self.0[0] != 0 {
            self.tag(10, "properties");
            while self.byte() != 0 {
                self.string();
                self.string();
            }
        }
        self.end();
        let raw = &start[..start.len() - self.0.len()];
        if let Some(id) = p.ids.get(raw) {
            return *id;
        }
        let mut s = Nbt(props);
        let mut map = BTreeMap::new();
        if s.0[0] != 0 {
            s.tag(10, "properties");
            while s.byte() != 0 {
                map.insert(s.text().to_owned(), s.text().to_owned());
            }
        }
        let id = p.states.len().try_into().unwrap();
        p.states.push(State::new(name.to_owned(), map));
        p.ids.insert(raw.to_vec(), id);
        id
    }
    fn chunk(&mut self, x: i32, z: i32, p: &mut Palette, r: &mut Report) -> Chunk {
        self.tag(10, "");
        self.tag(3, "DataVersion");
        assert_eq!(self.int(), 5023);
        for (k, v) in [("xPos", x), ("zPos", z), ("yPos", -4)] {
            self.tag(3, k);
            assert_eq!(self.int(), v)
        }
        self.tag(8, "Status");
        self.string();
        for k in ["LastUpdate", "InhabitedTime"] {
            self.tag(4, k);
            self.take(8);
        }
        self.tag(10, "structures");
        for k in ["starts", "References"] {
            self.tag(10, k);
            self.end()
        }
        self.end();
        let mut entities = BTreeMap::new();
        for _ in 0..self.list("block_entities", 10) {
            let pos = ["x", "y", "z"].map(|k| {
                self.tag(3, k);
                self.int()
            });
            self.tag(8, "id");
            let id = self.text().strip_prefix("minecraft:").unwrap();
            let mut lines = Vec::new();
            if id == "shelf" {
                self.tag(1, "align_items_to_bottom");
                assert_eq!(self.byte(), 1);
                assert_eq!(self.list("Items", 10), 3);
                for slot in 0..3 {
                    self.tag(1, "Slot");
                    assert_eq!(self.byte(), slot);
                    self.tag(8, "id");
                    let item = self.text().strip_prefix("minecraft:").unwrap();
                    assert!(!item.is_empty() && item != "air");
                    self.tag(3, "count");
                    assert_eq!(self.int(), 1);
                    if item == "written_book" && self.0[0] != 0 {
                        self.tag(10, "components");
                        self.tag(10, "minecraft:written_book_content");
                        self.tag(8, "title");
                        assert!(!self.string().is_empty());
                        self.tag(8, "author");
                        assert_eq!(self.text(), "Madison");
                        self.tag(1, "resolved");
                        assert_eq!(self.byte(), 1);
                        assert_eq!(self.list("pages", 8), 2);
                        for _ in 0..2 {
                            assert!(!self.string().is_empty());
                        }
                        self.end();
                        self.end();
                        r.count("written_book");
                    }
                    self.end();
                }
            } else if id == "banner" {
                for _ in 0..self.list("patterns", 10) {
                    for k in ["pattern", "color"] {
                        self.tag(8, k);
                        self.string();
                    }
                    self.end()
                }
            } else {
                assert_eq!(id, "sign");
                self.tag(1, "is_waxed");
                self.byte();
                for side in ["front_text", "back_text"] {
                    self.tag(10, side);
                    self.tag(8, "color");
                    self.string();
                    self.tag(1, "has_glowing_text");
                    self.byte();
                    for _ in 0..self.list("messages", 8) {
                        let line = self.string();
                        if side == "front_text" && !line.is_empty() {
                            lines.push(String::from_utf8_lossy(line));
                        }
                    }
                    self.end()
                }
            }
            self.end();
            if (pos[0] >> 4, pos[2] >> 4) != (x, z) {
                r.hit("entity in wrong chunk", pos, format_args!("chunk {x} {z}"))
            }
            if entities
                .insert(pos, (id.to_owned(), lines.join(" ")))
                .is_some()
            {
                r.hit("duplicate entity", pos, id)
            }
        }
        for k in ["block_ticks", "fluid_ticks"] {
            assert_eq!(self.list(k, 10), 0)
        }
        let mut blocks = vec![0; 192 * 256];
        for _ in 0..self.list("sections", 10) {
            self.tag(1, "Y");
            let y = self.byte() as usize;
            self.tag(10, "biomes");
            assert_eq!(self.list("palette", 8), 1);
            self.string();
            self.end();
            self.tag(10, "block_states");
            let n = self.list("palette", 10) as usize;
            let ids: Vec<_> = (0..n).map(|_| self.state(p)).collect();
            let dst = &mut blocks[y * 4096..][..4096];
            if n == 1 {
                dst.fill(ids[0])
            } else {
                let bits = (n - 1).ilog2().max(3) + 1;
                self.tag(12, "data");
                let groups = dst.chunks_mut((64 / bits) as usize);
                assert_eq!(self.int() as usize, groups.len());
                for group in groups {
                    let mut word = u64::from_be_bytes(self.take(8).try_into().unwrap());
                    for b in group {
                        *b = ids[(word & ((1 << bits) - 1)) as usize];
                        word >>= bits
                    }
                }
            }
            self.end();
            self.end();
        }
        self.end();
        assert!(self.0.is_empty());
        Chunk { blocks, entities }
    }
}
fn audit(rows: &[Row; 3], cz: i32, states: &[State], r: &mut Report) {
    let get = |[x, y, z]: Pos| -> &State {
        if !(0..192).contains(&y) {
            return &states[0];
        }
        let row = &rows[((z >> 4) - cz + 1) as usize];
        &states[row.get(&(x >> 4)).map_or(0, |c| {
            c.blocks[(y * 256 + (z & 15) * 16 + (x & 15)) as usize] as usize
        })]
    };
    for (&cx, c) in &rows[1] {
        r.count("chunks");
        for (&pos, (id, _)) in &c.entities {
            if (pos[2] >> 4) == cz && get(pos).kind != id {
                r.hit(
                    "entity/block mismatch",
                    pos,
                    format_args!("{id} on {}", get(pos).name),
                )
            }
        }
        for (i, &id) in c.blocks.iter().enumerate() {
            let s = &states[id as usize];
            if matches!(s.kind, "empty" | "other") {
                continue;
            }
            let x = cx * 16 + (i & 15) as i32;
            let z = cz * 16 + ((i >> 4) & 15) as i32;
            let y = (i >> 8) as i32;
            let pos = [x, y, z];
            let below = [x, y - 1, z];
            let above = [x, y + 1, z];
            let label = || c.entities.get(&pos).map_or("", |(_, text)| text.as_str());
            r.count(s.kind);
            let support = match s.kind {
                "sign" | "banner" | "shelf" => {
                    if !c.entities.contains_key(&pos) {
                        r.hit("review missing entity", pos, &s.name)
                    }
                    if s.kind == "shelf" {
                        continue;
                    }
                    if s.name.contains("_wall_") {
                        let back = match s.prop("facing") {
                            "east" => [x - 1, y, z],
                            "west" => [x + 1, y, z],
                            "north" => [x, y, z + 1],
                            "south" => [x, y, z - 1],
                            _ => {
                                r.hit("invalid facing", pos, &s.name);
                                continue;
                            }
                        };
                        let front = get([2 * x - back[0], y, 2 * z - back[2]]);
                        if front.kind != "empty" && !matches!(front.kind, "banner" | "sign") {
                            r.hit(
                                if [
                                    "_wood",
                                    "_planks",
                                    "_terracotta",
                                    "_concrete",
                                    "_bricks",
                                    "_pillar",
                                ]
                                .iter()
                                .any(|suffix| front.name.ends_with(suffix))
                                    || matches!(
                                        front.name.as_str(),
                                        "calcite"
                                            | "cut_sandstone"
                                            | "smooth_quartz"
                                            | "polished_andesite"
                                            | "polished_diorite"
                                    )
                                {
                                    "review opaque block in front"
                                } else {
                                    "review possible obstruction"
                                },
                                pos,
                                format_args!(
                                    "{} {} faces {} {}",
                                    s.name,
                                    s.prop("facing"),
                                    front.name,
                                    label()
                                ),
                            )
                        }
                        back
                    } else {
                        below
                    }
                }
                "door" => {
                    let lower = s.prop("half") == "lower";
                    let mate = get(if lower { above } else { below });
                    if mate.name != s.name
                        || mate.prop("half") != if lower { "upper" } else { "lower" }
                    {
                        r.hit(
                            "unpaired door half",
                            pos,
                            format_args!(
                                "{} {:?} paired with {} {:?}",
                                s.name, s.props, mate.name, mate.props
                            ),
                        )
                    } else if lower
                        && ["facing", "hinge", "open", "powered"]
                            .iter()
                            .any(|k| s.prop(k) != mate.prop(k))
                    {
                        r.hit(
                            "door property mismatch",
                            pos,
                            format_args!("{} {:?} vs {:?}", s.name, s.props, mate.props),
                        )
                    }
                    if !lower {
                        continue;
                    }
                    below
                }
                "lantern" if s.prop("hanging") == "true" => above,
                "fixture" if s.prop("attachment") == "ceiling" || s.prop("face") == "ceiling" => {
                    above
                }
                "fixture" => {
                    if get(below).kind == "empty" {
                        let neighbors = [
                            above,
                            [x + 1, y, z],
                            [x - 1, y, z],
                            [x, y, z + 1],
                            [x, y, z - 1],
                        ]
                        .map(&get);
                        let isolated = neighbors.iter().all(|s| s.kind == "empty");
                        r.hit(
                            if isolated {
                                "isolated fixture"
                            } else {
                                "review attached fixture without base"
                            },
                            pos,
                            format_args!(
                                "{} {:?} above/east/west/south/north {:?}",
                                s.name,
                                s.props,
                                neighbors.map(|s| s.name.as_str())
                            ),
                        );
                    }
                    continue;
                }
                _ => below,
            };
            let base = get(support);
            if matches!(base.kind, "empty" | "sign" | "banner") {
                r.hit(
                    match s.kind {
                        "sign" => "unsupported sign",
                        "banner" => "unsupported banner",
                        "door" => "unsupported door",
                        "lantern" => "unsupported lantern",
                        "fixture" => "missing ceiling support",
                        _ if matches!(s.name.as_str(), "gravel" | "sand")
                            || s.name.ends_with("_concrete_powder") =>
                        {
                            "unsupported gravity block"
                        }
                        _ => "unsupported floor block",
                    },
                    pos,
                    format_args!(
                        "{} {:?} needs {support:?}, found {} {}",
                        s.name,
                        s.props,
                        base.name,
                        label()
                    ),
                )
            }
        }
    }
}
// Independently check the export against the two disks in world::inside.
// A chunk or region intersects a disk if its closest block to the center
// lies inside it. Include the western extension and even one-block slivers.
fn intersects(x: i32, z: i32, side: i32) -> bool {
    let distance = |cx: i32, cz: i32| {
        (cx - cx.clamp(x, x + side - 1)).pow(2) + (cz - cz.clamp(z, z + side - 1)).pow(2)
    };
    distance(0, 0) <= 2_589_988 || distance(-1380, 230) <= 460 * 460
}

fn expected_regions() -> BTreeMap<String, (i32, i32)> {
    let mut regions = BTreeMap::new();
    for rz in -4..=3 {
        for rx in -4..=3 {
            if intersects(rx * 512, rz * 512, 512) {
                regions.insert(format!("r.{rx}.{rz}.mca"), (rx, rz));
            }
        }
    }
    regions
}

fn chunk_sector(x: i32, z: i32, location: u32, report: &mut Report) -> Option<u32> {
    let pos = [x * 16, 0, z * 16];
    let sector = location >> 8;
    match (intersects(pos[0], pos[2], 16), location) {
        (false, 0) => {}
        (false, _) => report.hit("unexpected chunk", pos, format_args!("chunk {x} {z}")),
        (true, 0) => report.hit("missing chunk", pos, format_args!("chunk {x} {z}")),
        (true, _) if sector < 2 || location & 255 == 0 => {
            report.hit("invalid chunk location", pos, format_args!("chunk {x} {z}"))
        }
        (true, _) => return Some(sector),
    }
    None
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("audit SAVE [examples] [--walks]");
    let mut walks = false;
    let mut limit = 10;
    for arg in args {
        if arg == "--walks" {
            walks = true
        } else {
            limit = arg.parse().expect("audit SAVE [examples] [--walks]")
        }
    }
    let mut r = Report {
        limit,
        ..Default::default()
    };
    let mut files = Vec::new();
    let mut index = BTreeMap::new();
    let mut expected = expected_regions();
    for entry in
        fs::read_dir(Path::new(&path).join("dimensions/minecraft/overworld/region")).unwrap()
    {
        let entry = entry.unwrap();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.ends_with(".mca") {
            continue;
        }
        let Some((rx, rz)) = expected.remove(name.as_ref()) else {
            r.issue("unexpected region", name);
            continue;
        };
        let mut f = File::open(entry.path()).unwrap();
        let mut header = [0; 4096];
        f.read_exact(&mut header).unwrap();
        for (i, b) in header.chunks_exact(4).enumerate() {
            let (x, z) = (rx * 32 + i as i32 % 32, rz * 32 + i as i32 / 32);
            let location = u32::from_be_bytes(b.try_into().unwrap());
            if let Some(sector) = chunk_sector(x, z, location, &mut r) {
                index
                    .entry(z)
                    .or_insert_with(Vec::new)
                    .push((x, files.len(), sector))
            }
        }
        files.push(f);
    }
    for name in expected.into_keys() {
        r.issue("missing region", name);
    }
    if !r.issues.is_empty() {
        eprintln!("Invalid region coverage. Skipping block and walk checks.");
        return r.finish();
    }
    let mut palette = Palette::default();
    palette
        .states
        .push(State::new("air".into(), BTreeMap::new()));
    let mut rows: [Row; 3] = Default::default();
    let first = *index.keys().next().expect("no chunks");
    let last = *index.keys().last().unwrap();
    let mut routes = walks.then(|| {
        let xs = index.values().flatten().map(|entry| entry.0);
        let (lo, hi) = (xs.clone().min().unwrap(), xs.max().unwrap());
        walks::Walks::new([lo, first, hi, last])
    });
    let mut compressed = Vec::new();
    let mut raw = Vec::new();
    for z in first..=last + 1 {
        rows.rotate_left(1);
        rows[2].clear();
        if let Some(entries) = index.get(&z) {
            for &(x, file, sector) in entries {
                let f = &mut files[file];
                f.seek(SeekFrom::Start(sector as u64 * 4096)).unwrap();
                let mut len = [0; 4];
                f.read_exact(&mut len).unwrap();
                compressed.resize(u32::from_be_bytes(len) as usize, 0);
                f.read_exact(&mut compressed).unwrap();
                assert_eq!(compressed[0], 2);
                raw.clear();
                flate2::read::ZlibDecoder::new(&compressed[1..])
                    .read_to_end(&mut raw)
                    .unwrap();
                let c = Nbt(&raw).chunk(x, z, &mut palette, &mut r);
                if let Some(walks) = routes.as_mut() {
                    walks.add(x, z, &c, &palette.states);
                }
                rows[2].insert(x, c);
            }
        }
        audit(&rows, z - 1, &palette.states, &mut r)
    }
    if let Some(routes) = routes {
        routes.verify(&mut r);
    }
    r.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footprint_includes_partial_regions_and_the_stadium() {
        let regions = expected_regions();
        assert_eq!(regions.len(), 45);
        assert!(regions.contains_key("r.-1.-4.mca"));
        assert!(regions.contains_key("r.-4.0.mca"));
        assert!(!regions.contains_key("r.3.3.mca"));
        let mut chunks = 0;
        for &(rx, rz) in regions.values() {
            for i in 0..1024 {
                let (x, z) = (rx * 32 + i % 32, rz * 32 + i / 32);
                if intersects(x * 16, z * 16, 16) {
                    chunks += 1;
                }
            }
        }
        assert_eq!(chunks, 32_804);
    }

    #[test]
    fn swapping_a_boundary_chunk_into_the_void_fails_even_without_examples() {
        let mut report = Report::default();
        assert_eq!(chunk_sector(-115, 14, 0x201, &mut report), Some(2));
        assert_eq!(chunk_sector(-116, 14, 0, &mut report), None);
        assert!(report.issues.is_empty());
        chunk_sector(-115, 14, 0, &mut report);
        chunk_sector(-116, 14, 0x201, &mut report);
        assert_eq!(report.issues["missing chunk"].0, 1);
        assert_eq!(report.issues["unexpected chunk"].0, 1);
        assert_eq!(report.finish(), ExitCode::FAILURE);
    }

    #[test]
    fn walks_without_spawn_fail_the_audit() {
        let mut report = Report::default();
        walks::Walks::new([0, 0, 0, 0]).verify(&mut report);
        assert_eq!(report.issues["missing arrival pavement"].0, 1);
        assert_eq!(report.finish(), ExitCode::FAILURE);
    }
}
