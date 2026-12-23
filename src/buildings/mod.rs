//! General buildings, inferred structure, entrances and roof forms.
pub(crate) mod approaches;
pub(crate) mod bassett;
mod facade;
pub(crate) mod foundations;
pub(crate) mod frontage;
pub(crate) mod fuel;
pub(crate) mod garages;
pub(crate) mod halls;
mod massing;
pub(crate) mod milton;
pub(crate) mod regent;
pub(crate) mod regent_row;
pub(crate) mod roofs;
pub(crate) mod roofscape;
pub(crate) mod rooms;
pub(crate) mod stairwells;
pub(crate) mod survey;
pub(crate) mod washington_place;

// Sample returns in world coordinates and space windows and columns
// along the surveyed wall segments, including inner courtyard walls.
use crate::World;
use frontage::{Door, Entry};
use serde_json::Value;
use std::{
    fs::File,
    io::{BufRead, BufReader},
};
type Ring = Vec<[f64; 2]>;
const AIR: &str = "air";
fn tag<'a>(t: &'a Value, key: &str) -> &'a str {
    t[key].as_str().unwrap_or("")
}
fn meters(s: &str) -> i32 {
    let v = s
        .trim()
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .next()
        .unwrap_or_default()
        .parse::<f64>()
        .unwrap_or(0.);
    (v * if s.contains("ft") || s.contains('\'') {
        0.3048
    } else {
        1.
    })
    .round()
    .clamp(0., 130.) as i32
}
fn median(v: &mut [i32]) -> i32 {
    if v.is_empty() {
        return 0;
    }
    let n = v.len() / 2;
    *v.select_nth_unstable(n).1
}
pub(crate) fn raster(rings: &[Ring], z: i32, out: &mut Vec<i32>) {
    out.clear();
    for r in rings {
        for p in r.windows(2) {
            let [[x1, z1], [x2, z2]] = [p[0], p[1]];
            let y = z as f64;
            if (z1 > y) != (z2 > y) {
                out.push((x1 + (x2 - x1) * (y - z1) / (z2 - z1)).ceil() as i32);
            }
        }
    }
    out.sort_unstable();
}
fn wall_frame(rings: &[Ring], x: i32, z: i32) -> (f64, f64, f64, f64) {
    wall_sample(rings, x, z).1
}

fn wall_sample(rings: &[Ring], x: i32, z: i32) -> (usize, (f64, f64, f64, f64)) {
    let mut best = (f64::INFINITY, 0, (0., 0., 0., 0.));
    for (segment, p) in rings.iter().flat_map(|r| r.windows(2)).enumerate() {
        let [[a, b], [c, d]] = [p[0], p[1]];
        let (dx, dz) = (c - a, d - b);
        let len2 = dx * dx + dz * dz;
        if len2 < 0.01 {
            continue;
        }
        let t = (((x as f64 - a) * dx + (z as f64 - b) * dz) / len2).clamp(0., 1.);
        let (u, v) = (x as f64 - a - dx * t, z as f64 - b - dz * t);
        let dist = u * u + v * v;
        if dist < best.0 {
            let len = len2.sqrt();
            best = (dist, segment, (t * len, len, -dz / len, dx / len));
        }
    }
    (best.1, best.2)
}
fn wall_color(s: &str) -> Option<&'static str> {
    if let Some(hex) = s
        .strip_prefix('#')
        .and_then(|h| u32::from_str_radix(h, 16).ok())
    {
        let [_, r, g, b] = hex.to_be_bytes();
        return Some(if r.saturating_sub(g) > 35 && g.saturating_sub(b) < 45 {
            "bricks"
        } else if r.saturating_sub(b) > 33 {
            "white_terracotta"
        } else if b.saturating_sub(r) > 24 {
            "cyan_terracotta"
        } else if g < 75 {
            "deepslate_tiles"
        } else if g < 140 {
            "stone_bricks"
        } else if g < 191 {
            "light_gray_concrete"
        } else {
            "calcite"
        });
    }
    Some(match s {
        "sandstone" => "sandstone",
        "limestone" => "smooth_quartz",
        "tan" | "beige" | "yellow" | "cream" | "sand" => "white_terracotta",
        "red" | "brick" | "brick_red" | "red_brown" => "bricks",
        "orange" => "terracotta",
        "brown" | "dark_red" | "maroon" => "brown_terracotta",
        "stone" | "stone_bricks" | "granite" => "stone_bricks",
        "black" | "dark_grey" | "dark_gray" => "polished_deepslate",
        "white" | "ivory" => "white_concrete",
        "blue" | "dark_blue" => "blue_terracotta",
        "green" | "copper" => "oxidized_copper",
        "gray" | "grey" | "concrete" | "light_gray" | "light_grey" => "light_gray_concrete",
        "wood" | "timber" => "spruce_planks",
        "metal" | "steel" => "polished_andesite",
        "glass" => "cyan_stained_glass",
        _ => return None,
    })
}
// Facade finishes depend on the substrate. Keep the roof colour lookup
// independent so a warm roof still has matching stairs and ridge slabs.
fn tagged_wall(colour: &str, material: &str) -> Option<&'static str> {
    match (colour, material) {
        (_, "sandstone") => Some("sandstone"),
        (_, "limestone") => Some("smooth_quartz"),
        ("tan" | "beige" | "cream" | "yellow", "brick") => Some("cut_sandstone"),
        ("tan" | "beige" | "cream", _) => Some("white_terracotta"),
        ("indianred", _) => Some("bricks"),
        ("darkred", _) => Some("brown_terracotta"),
        _ => wall_color(colour).or_else(|| wall_color(material)),
    }
}

// Distance in Manhattan steps from a facade. Use the same footprint as the
// shell so interior fixtures also follow diagonal walls and courtyard returns.
fn facade_depth(
    cells: &[(i32, i32)],
    heights: &[i32],
    width: usize,
    idx: impl Fn(i32, i32) -> usize,
) -> Vec<u8> {
    let mut d: Vec<_> = heights
        .iter()
        .map(|&h| if h == 0 { 0u8 } else { 8 })
        .collect();
    // Rasterization emits rows in increasing z, then increasing x.
    for &(x, z) in cells {
        let i = idx(x, z);
        d[i] = d[i].min(1 + d[i - 1].min(d[i - width]));
    }
    for &(x, z) in cells.iter().rev() {
        let i = idx(x, z);
        d[i] = d[i].min(1 + d[i + 1].min(d[i + width]));
    }
    d
}

fn build(
    w: &mut World,
    v: &Value,
    city: bool,
    occupied: &mut [bool],
    survey: &mut survey::Survey,
    fronts: &mut Vec<Entry>,
) {
    let t = &v["tags"];
    let typ = tag(t, "building");
    let part = tag(t, "building:part");
    let name = tag(t, "name").to_lowercase();
    let mut rings = vec![serde_json::from_value::<Ring>(v["points"].clone()).unwrap()];
    if let Some(h) = v["holes"].as_array() {
        for hole in h {
            rings.push(serde_json::from_value(hole.clone()).unwrap())
        }
    }
    if rings[0].len() < 3 {
        return;
    }
    let (mut x0, mut z0, mut x1, mut z1) = (1800, 1800, -1800, -1800);
    for r in &mut rings {
        if r.first() != r.last() {
            r.push(r[0]);
        }
        for &[a, b] in r.iter() {
            x0 = x0.min(a.floor() as i32 - 3);
            x1 = x1.max(a.ceil() as i32 + 3);
            z0 = z0.min(b.floor() as i32 - 3);
            z1 = z1.max(b.ceil() as i32 + 3);
        }
    }
    if x1 < crate::WEST || z1 < -1610 || x0 > 1610 || z0 > 1610 || x1 - x0 > 900 || z1 - z0 > 900 {
        return;
    }
    let width = (x1 - x0 + 1) as usize;
    let idx = |x: i32, z: i32| (z - z0) as usize * width + (x - x0) as usize;
    let mut raw = vec![0; idx(x1, z1) + 1];
    let mut cells = Vec::new();
    let mut ground = Vec::new();
    let mut readings = Vec::new();
    let mut cuts = Vec::new();
    let mut rgb = [0usize; 3];
    for z in z0 + 3..=z1 - 3 {
        raster(&rings, z, &mut cuts);
        for pair in cuts.chunks_exact(2) {
            for x in pair[0]..pair[1] {
                if !crate::inside(x, z) {
                    continue;
                }
                let g = w.ground(x, z);
                if g <= 0 {
                    continue;
                }
                let h = w.roof(x, z);
                cells.push((x, z));
                ground.push(g);
                raw[idx(x, z)] = if h - g >= 2 && !matches!(w.class(x, z), 3..=5) {
                    readings.push(h);
                    h
                } else {
                    -1
                };
                for (a, b) in rgb.iter_mut().zip(w.color(x, z)) {
                    *a += b as usize
                }
            }
        }
    }
    let area = cells.len();
    if area == 0 {
        return;
    }
    let key = crate::ix;
    if city
        && (area < 9
            || readings.len() * 2 < area
            || cells.iter().filter(|&&(x, z)| occupied[key(x, z)]).count() * 10 > area)
    {
        return;
    }
    for &(x, z) in &cells {
        occupied[key(x, z)] = true;
    }
    let [r, g, b] = rgb.map(|n| (n / area) as i32);
    let base = median(&mut ground);
    let seed = (x0 * 14731 + z1 * 8527 + x1 * 29 + z0 * 199).unsigned_abs() as usize;
    let site = survey.site(t, &cells, !part.is_empty());
    let lot = &site.parcel;
    let design = site.photo.design.as_str();
    let refwall = !site.photo.wall.is_empty();
    // The county survey calls both buildings and crowns "unclassified".
    // Use late-return agreement to see through a tree. A whole measured
    // upper storey takes precedence over an inaccurate parcel assignment.
    let cottage = matches!(typ, "house" | "detached" | "semidetached_house" | "terrace")
        || ((lot.small() || design == "house") && area < 470)
        || (area < 150 && typ == "yes" && lot.stories <= 2.5);
    let specified = meters(tag(t, "height")).max(meters(tag(t, "building:height")));
    let annotated = meters(tag(t, "building:levels"));
    let stories = if annotated > 0 {
        annotated
    } else {
        lot.stories.ceil() as i32
    };
    let limit = base
        + specified
            .saturating_add(2)
            .max(5 + (stories.max(2) * 7 + 1) / 2);
    let firm_high = cottage
        && cells
            .iter()
            .filter(|&&(x, z)| {
                let [lo, hi, c, m] = w.surfaces[key(x, z)];
                c >= 80 && m < 10 && i32::from(u16::from_le_bytes([lo, hi])) > limit * 100
            })
            .count()
            * 2
            > area;
    readings.clear();
    for &(x, z) in &cells {
        let r = &mut raw[idx(x, z)];
        let [lo, hi, confidence, multi] = w.surfaces[key(x, z)];
        let late = (i32::from(u16::from_le_bytes([lo, hi])) + 65) / 100;
        if *r > 0 && (cottage || multi >= 12) {
            if confidence >= 55 && late >= w.ground(x, z) + 2 && (cottage || *r > late + 1) {
                *r = late;
            } else if multi >= 28 && confidence < 50 {
                *r = -1;
            }
            if cottage && !firm_high && *r > limit {
                *r = -1;
            }
        }
        if *r > 0 {
            readings.push(*r);
        }
    }
    let peak = median(&mut readings);
    let period_house = lot.small() && area < 470 && peak - base < 17;
    let house = matches!(typ, "house" | "detached" | "terrace" | "semidetached_house")
        || period_house
        || design == "house"
        || matches!(typ, "yes" | "residential" | "apartments")
            && area < 280
            && !lot.retail()
            && design != "shop"
            && peak - base < 14
            && tag(t, "roof:shape") != "flat";
    let row = matches!(typ, "terrace" | "semidetached_house") || lot.style == "Townhouse";
    let residential = house
        || lot.apartments()
        || design == "balconies"
        || matches!(typ, "residential" | "apartments" | "dormitory" | "hotel")
        || name.contains("residence hall");
    let retail = lot.retail()
        || design == "shop"
        || !site.venue.name.is_empty()
        || matches!(typ, "retail" | "commercial" | "office" | "hotel")
        || t.get("shop").is_some();
    let garage = matches!(typ, "garage" | "garages" | "shed" | "hut" | "kiosk") || area < 40;
    let canopy = tag(t, "amenity") == "shelter"
        || matches!(typ, "roof" | "carport" | "canopy" | "shelter")
        || matches!(part, "roof" | "canopy");
    let ramp = typ == "parking"
        || name.contains("parking")
        || name.contains("ramp")
        || lot.style == "Parking";
    let historic = matches!(typ, "church" | "cathedral" | "chapel" | "synagogue")
        || t.get("historic").is_some()
        || design == "heritage"
        || !site.landmark.is_empty();
    let museum = name.contains("chazen")
        || name.contains("elvehjem")
        || (!part.is_empty()
            && (-512.0..-405.0).contains(&rings[0][0][0])
            && (-175.0..-110.0).contains(&rings[0][0][1]));
    let capitol = name.contains("wisconsin state capitol") || name == "state capitol";
    let mut levels = meters(tag(t, "building:levels"));
    if levels == 0 && !garage && !canopy && !city && (1.0..=17.0).contains(&lot.stories) {
        levels = lot.stories.round() as i32;
    }
    let expected = if capitol {
        27
    } else if specified > 0 {
        specified
    } else if levels > 0 {
        (levels as f64 * 3.35).round() as i32 + 1
    } else if garage || canopy {
        4
    } else if house {
        9
    } else if area > 1000 {
        17
    } else {
        11
    };
    let low = meters(tag(t, "min_height")).max(meters(tag(t, "building:min_level")) * 3);
    let sufficient = readings.len() * if cottage { 5 } else { 3 } >= area;
    let typical = sufficient && peak >= base + 3 && (levels == 0 || peak - base >= 2 * levels);
    let complex = area >= 480
        && !house
        && !garage
        && !canopy
        && !capitol
        && !museum
        && low == 0
        && part.is_empty()
        && lot.year <= 2024;
    let tower = if complex && !typical && levels >= 3 && readings.len() * 3 >= area {
        massing::tower(&raw, width, area, base + 2 * levels)
    } else {
        None
    };
    let valid = typical || tower.is_some();
    let top = if let Some(tall) = tower {
        tall
    } else if typical || (cottage && readings.len() * 9 >= area && peak >= base + 4) {
        peak
    } else {
        base + expected
    };
    let highrise = top - base >= 19;
    let glass = lot.wall == "Glass"
        || design == "curtain"
        || tag(t, "building:material") == "glass"
        || [
            "glass",
            "convention",
            "discovery",
            "overture",
            "monona terrace",
            "biochemical",
            "biotechn",
            "engineering centers",
        ]
        .iter()
        .any(|n| name.contains(n));
    let ribbon = design == "ribbon";
    let curtain = glass
        || ribbon
        || !refwall
            && lot.wall.is_empty()
            && !historic
            && !residential
            && !museum
            && !capitol
            && !ramp
            && highrise
            && matches!(typ, "office" | "commercial")
            && seed.is_multiple_of(3);
    let prewar = historic || (1..1946).contains(&lot.year);
    let wall = if refwall {
        site.photo.wall.as_str()
    } else if capitol || name.contains("monona terrace") {
        "smooth_quartz"
    } else if [
        "science hall",
        "armory and gymnasium",
        "music hall",
        "north hall",
        "south hall",
        "birge hall",
        "sterling hall",
        "lathrop hall",
        "chadbourne residence hall",
        "waters residence hall",
        "smith residence hall",
        "milwaukee road depot",
    ]
    .contains(&name.as_str())
    {
        "bricks"
    } else if [
        "overture center for the arts",
        "edgewater hotel",
        "central library",
    ]
    .contains(&name.as_str())
    {
        "white_concrete"
    } else if [
        "van hise hall",
        "william h. sewell social sciences building",
        "memorial library",
        "helen c. white hall",
        "kohl center",
    ]
    .contains(&name.as_str())
    {
        "light_gray_concrete"
    } else if museum || name.contains("memorial union") || name.contains("bascom hall") {
        "smooth_sandstone"
    } else if ramp {
        "light_gray_concrete"
    } else if let Some(c) = tagged_wall(
        &tag(t, "building:colour").to_ascii_lowercase(),
        tag(t, "building:material"),
    ) {
        c
    } else if name.contains("hampton inn") || name.contains("brunch club") {
        "bricks"
    } else if !canopy && let Some(block) = survey::material(&lot.wall, seed, prewar) {
        block
    } else if historic {
        ["bricks", "stone_bricks", "quartz_bricks"][seed % 3]
    } else if retail && !highrise {
        [
            "bricks",
            "bricks",
            "brown_terracotta",
            "white_terracotta",
            "polished_granite",
        ][seed % 5]
    } else if house {
        [
            "white_terracotta",
            "bricks",
            "birch_planks",
            "light_gray_concrete",
            "calcite",
            "light_gray_terracotta",
            "white_concrete",
            "pale_oak_planks",
        ][seed % 8]
    } else if r - b > 26 || r - g > 12 {
        "bricks"
    } else if highrise {
        [
            "smooth_stone",
            "light_gray_concrete",
            "bricks",
            "white_concrete",
            "bricks",
            "polished_andesite",
        ][seed % 6]
    } else {
        [
            "bricks",
            "quartz_bricks",
            "bricks",
            "polished_granite",
            "light_gray_concrete",
            "stone_bricks",
        ][seed % 6]
    };
    let trim = if refwall {
        site.photo.trim.as_str()
    } else if matches!(
        wall,
        "bricks" | "brown_terracotta" | "cinnabar_bricks" | "mud_bricks"
    ) {
        // Older brickwork retains its warm stone lintels. Newer buildings
        // use precast bands, with darker steel framing on tall curtain walls.
        if prewar {
            "white_terracotta"
        } else if curtain && highrise {
            "polished_andesite"
        } else if lot.year >= 1990 {
            "smooth_quartz"
        } else {
            "smooth_stone"
        }
    } else if capitol || house || museum || historic {
        "smooth_quartz"
    } else {
        "polished_andesite"
    };
    let accent = (!refwall && !lot.accent.is_empty() && lot.accent != lot.wall)
        .then(|| survey::material(&lot.accent, seed / 17, prewar))
        .flatten();
    let window = if refwall {
        site.photo.glass.as_str()
    } else if curtain || museum {
        "light_blue_stained_glass"
    } else if capitol || historic || house {
        "black_stained_glass"
    } else {
        [
            "gray_stained_glass",
            "cyan_stained_glass",
            "black_stained_glass",
            "gray_stained_glass",
        ][seed % 4]
    };
    let pitched = house && !garage && tag(t, "roof:shape") != "flat";
    let roof = wall_color(tag(t, "roof:colour")).unwrap_or(if pitched && r - g < 24 {
        [
            "deepslate_tiles",
            "deepslate_bricks",
            "polished_tuff",
            "gray_terracotta",
        ][seed % 4]
    } else if b - r > 12 && g - r > 12 {
        "oxidized_copper"
    } else if r - g > 24 {
        "terracotta"
    } else if g > 163 {
        "light_gray_concrete"
    } else if g > 118 {
        "smooth_stone"
    } else if g > 84 {
        "stone"
    } else {
        "deepslate_tiles"
    });
    // When returns are missing, orient the roof to the longest surveyed
    // eave, including on the isthmus's rotated street grid.
    let side = rings[0]
        .windows(2)
        .max_by(|a, b| {
            let length = |p: &[[f64; 2]]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
            length(a).total_cmp(&length(b))
        })
        .unwrap();
    let angle = (side[1][1] - side[0][1]).atan2(side[1][0] - side[0][0]);
    let (sin, cos) = angle.sin_cos();
    let across = |x: f64, z: f64| z * cos - x * sin;
    let (left, right) = rings[0]
        .iter()
        .map(|&[x, z]| across(x, z))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
            (lo.min(v), hi.max(v))
        });
    let mut courts = 0;
    if complex && valid && !ramp && top - base >= 9 {
        let mut ground = vec![false; raw.len()];
        for &(x, z) in &cells {
            let j = idx(x, z);
            if raw[j] < 0 && w.measured[key(x, z)] != 0 && w.roof(x, z) <= w.ground(x, z) + 1 {
                ground[j] = true;
            }
        }
        courts = massing::courts(&mut raw, width, ground);
        if courts > 0 {
            cells.retain(|&(x, z)| raw[idx(x, z)] != 0);
        }
    }
    if (courts > 0 || tower.is_some()) && std::env::var_os("MADISON_PROBES").is_some() {
        eprintln!("MASS\t{x0}\t{z0}\t{area}\t{base}\t{peak}\t{expected}\t{top}\t{courts}\t{name}");
    }
    let mut heights = vec![0; raw.len()];
    let mut sample = Vec::with_capacity(25);
    // Median at the local scale preserves distinct wings and rooftop equipment.
    // Reject branches beside a facade instead of extending them up the wall.
    for &(x, z) in &cells {
        sample.clear();
        for a in -2..=2 {
            for b in -2..=2 {
                let y = raw[idx(x + a, z + b)];
                if y > 0 {
                    sample.push(y)
                }
            }
        }
        let y = median(&mut sample);
        let h = if valid && sample.len() >= 3 && y > base + 1 && (!house || y <= top + 5) {
            y
        } else if valid && complex {
            continue;
        } else if house && !valid && !garage && tag(t, "roof:shape") != "flat" {
            let q = across(x as f64, z as f64);
            top + ((q - left).min(right - q) * 0.8).round().min(4.) as i32 - 2
        } else {
            top
        };
        let h = if capitol && (x - 754).pow(2) + (z + 196).pow(2) > 23 * 23 {
            h.clamp(base + 18, base + 31)
        } else {
            h
        };
        heights[idx(x, z)] = h.max(base + low + 2).max(w.ground(x, z) + 2).min(190);
    }
    if complex && valid {
        massing::fill(&mut heights, &raw, width, peak);
        for &(x, z) in &cells {
            let h = &mut heights[idx(x, z)];
            *h = (*h).max(base + 2).max(w.ground(x, z) + 2).min(190);
        }
    }
    let roof_plan = roofs::fit(
        &cells,
        &heights,
        &raw,
        (x0, z0),
        width,
        base,
        house && !garage,
        tag(t, "roof:shape"),
        capitol || canopy || museum,
        angle,
    );
    let heights = &roof_plan.heights;
    let depth = facade_depth(&cells, heights, width, idx);
    let elevation = facade::elevations(&rings);
    let style = facade::Style::select(&site, house, row, residential, historic, curtain, seed);
    let period = if capitol {
        6
    } else if house || ramp || highrise && (levels == 0 || top - base < levels * 4) {
        3
    } else {
        4
    };
    let sashes = (house && !canopy && !garage && !ramp && !capitol && !museum)
        .then(|| facade::Sashes::fit(&elevation, &cells, &depth, heights, idx, style, seed));
    let tall_parlor =
        (prewar || lot.stories >= 2.) && sashes.as_ref().is_some_and(|s| s.tall_parlor(base + low));
    let lobby = if period == 3 && (highrise && !ramp && !house || tall_parlor) {
        4
    } else {
        period
    };
    let arcade = !house
        && !garage
        && !ramp
        && !historic
        && !capitol
        && !museum
        && (retail || curtain || highrise);
    let pitch = if museum {
        7.
    } else if capitol {
        5.
    } else {
        style.spacing(seed)
    };
    let masonry = matches!(
        wall,
        "bricks"
            | "brown_terracotta"
            | "cinnabar_bricks"
            | "mud_bricks"
            | "polished_granite"
            | "stone_bricks"
    );
    let frame = if refwall && curtain {
        wall
    } else if masonry || house {
        "dark_oak_planks"
    } else {
        "polished_deepslate"
    };
    let spandrel = if refwall {
        trim
    } else if curtain {
        "cyan_terracotta"
    } else if masonry {
        "brown_terracotta"
    } else {
        "polished_andesite"
    };
    let finned = !house
        && !garage
        && !ramp
        && !canopy
        && !museum
        && !capitol
        && (design == "tower"
            || historic && seed.is_multiple_of(2)
            || !refwall && highrise && !residential && seed % 5 == 1);
    // Use a quiet whole-building accent where two finishes are recorded.
    let panel_material = accent.unwrap_or({
        if masonry {
            if prewar {
                "polished_granite"
            } else {
                "light_gray_terracotta"
            }
        } else if matches!(
            wall,
            "polished_andesite" | "light_gray_concrete" | "gray_concrete"
        ) {
            "white_terracotta"
        } else {
            "polished_andesite"
        }
    });
    let mut chimney = None;
    let hotel = name.starts_with("hampton inn");
    let room_lighting =
        !garage && !ramp && !canopy && !capitol && !museum && !hotel && part.is_empty() && low == 0;
    let mut entrance = (f64::MAX, 0, 0, 0, 0);
    let mut row_entries = Vec::new();
    for &(x, z) in &cells {
        let y = heights[idx(x, z)];
        let ground = w.ground(x, z);
        let skywalk = museum && (-470..=-450).contains(&x);
        let floor = if skywalk {
            (base + 8).min(y - 2)
        } else if canopy {
            y - 1
        } else if low > 0 {
            base + low
        } else {
            base.max(ground)
        };
        let near = [idx(x + 1, z), idx(x - 1, z), idx(x, z + 1), idx(x, z - 1)];
        let edge = near.iter().any(|&i| heights[i] == 0);
        let inner = near.iter().map(|&i| heights[i]).min().unwrap();
        // Upper wings can start several metres behind the street wall.
        // Carry the same bay grid up the visible setback face.
        let fenestrated = edge || (!pitched && y - inner > 3);
        let (u, len, dx, dz) = if fenestrated {
            wall_frame(&elevation, x, z)
        } else {
            (0., 0., 0., 0.)
        };
        let bay = if fenestrated {
            len / (len / pitch).round().max(1.)
        } else {
            1.
        };
        let dist = if fenestrated {
            ((u / bay).fract() - 0.5).abs() * bay
        } else {
            0.
        };
        // One sample along a 45-degree facade represents sqrt(2)
        // metres. Keep a solid pier, even between broad sheets of glass.
        let step = 1. / dx.abs().max(dz.abs()).max(0.707);
        let corner = u.min(len - u);
        let sash = sashes.as_ref().filter(|_| edge);
        let opening = sash.and_then(|s| s.window[idx(x, z)]);
        let pier = if sash.is_some() {
            opening.is_none()
        } else {
            dist >= bay * 0.5 - 0.54 * step || corner < 0.82 * step
        };
        // Only perimeter cells have a wall coordinate. An interior cell
        // has u = len = 0 and would otherwise pass the corner test,
        // turning the open space beneath every canopy into solid stone.
        let post = edge && pier && (corner < 0.9 * step || dist >= bay * 0.5 - 0.41 * step);
        let unit = opening.unwrap_or_else(|| (u / bay).floor() as usize);
        let panel = fenestrated
            && !garage
            && !ramp
            && !canopy
            && !hotel
            && !capitol
            && !museum
            && style.panel((len / bay).round() as usize, unit, seed);
        let wall = if panel {
            if refwall { trim } else { panel_material }
        } else if row && len > 10. && (unit / 2) % 2 == 1 {
            if masonry {
                "brown_terracotta"
            } else {
                "white_terracotta"
            }
        } else {
            wall
        };
        let aperture = if museum {
            0.75
        } else if capitol {
            1.1 * step
        } else {
            style.opening(bay, step, unit, seed)
        };
        let d = depth[idx(x, z)];
        let service = d >= 5 && (x + seed as i32).rem_euclid(9) == 0 && z.rem_euclid(9) == 0;
        if pitched
            && area > 60
            && d >= 3
            && y >= top
            && y < 188
            && (lot.fireplace || prewar && !seed.is_multiple_of(3) || y + 2 <= raw[idx(x, z)])
            && chimney.is_none()
            && near.iter().all(|&i| (heights[i] - y).abs() <= 1)
        {
            chimney = Some((x, y, z));
        }
        if edge
            && !skywalk
            && low == 0
            && !canopy
            && len >= 4.
            && floor <= ground + 1
            && y - floor >= 3
        {
            for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if raw[idx(x + a, z + b)] != 0 || depth[idx(x - a, z - b)] < 2 {
                    continue;
                }
                let outside = w.ground(x + a, z + b);
                if (outside - floor).abs() > 1 || w.get(x + a, outside + 1, z + b) != AIR {
                    continue;
                }
                let path = matches!(
                    w.get(x + 2 * a, w.ground(x + 2 * a, z + 2 * b), z + 2 * b),
                    "smooth_stone"
                        | "stone"
                        | "light_gray_concrete"
                        | "polished_andesite"
                        | "stone_bricks"
                );
                let score = if hotel {
                    ((x + 16).pow(2) + (z - 32).pow(2)) as f64
                } else {
                    site.entrance_cost(x, z, a, b) + (u - len / 2.).abs() * 0.6
                        - len.min(36.) / 7.
                        - if path { 6. } else { 0. }
                        + if corner < 1.7 { 5. } else { 0. }
                };
                if row && len >= 11. && corner > 1.5 {
                    row_entries.push((x, z, a, b, u, len));
                }
                if score < entrance.0 {
                    entrance = (score, x, z, a, b)
                }
            }
        }
        if low == 0 && !skywalk && (!canopy || post) {
            for h in ground..floor {
                w.set(
                    x,
                    h,
                    z,
                    if canopy {
                        "polished_andesite"
                    } else {
                        "stone_bricks"
                    },
                );
            }
        }
        // An uphill entrance can be above the house's floor datum.
        // Terrain defines the visible foundation and exterior threshold,
        // never a second, sloping floor directly under a level ceiling.
        let slab = if sashes.is_some() && low == 0 && part.is_empty() && floor > base {
            if edge {
                for h in base..floor {
                    w.set(x, h, z, "stone_bricks");
                }
                floor
            } else {
                base
            }
        } else {
            floor
        };
        for h in slab..=y {
            let rise = h - base - low;
            // Two exterior materials commonly mean masonry below siding.
            // Keep the entire lower storey consistent around the turn.
            let wall = if residential && rise <= lobby && !garage && !canopy {
                accent.unwrap_or(wall)
            } else {
                wall
            };
            let level = if rise < lobby {
                rise
            } else {
                (rise - lobby) % period
            };
            let story = if rise < lobby {
                0
            } else {
                1 + (rise - lobby) / period
            };
            let ground_story = rise < lobby;
            let panes = if residential && !curtain {
                facade::family_glass(window, facade::room_key(seed, unit, story))
            } else {
                window
            };
            let block = if h == y {
                if edge && !house && !canopy {
                    if curtain { frame } else { trim }
                } else {
                    roof
                }
            } else if canopy {
                trim
            } else if skywalk && edge {
                if x % 4 == 0 { trim } else { window }
            } else if h == slab {
                if edge { trim } else { "smooth_stone" }
            } else if hotel && edge && z >= 14 && x <= -7 && h - floor <= 3 {
                if (x + z).rem_euclid(7) < 2 {
                    "polished_blackstone"
                } else {
                    "light_blue_stained_glass"
                }
            } else if hotel && h - floor == 3 && !edge {
                AIR
            } else if h > inner || edge {
                if !edge && (pitched || y - inner <= 3) {
                    if pitched {
                        roof
                    } else if y > top + 1 {
                        "polished_andesite"
                    } else {
                        wall
                    }
                } else if ramp {
                    if post || level == 0 {
                        wall
                    } else if level == 1 {
                        "smooth_stone_slab"
                    } else {
                        AIR
                    }
                } else if garage {
                    if edge && len >= 5. && (u - len * 0.5).abs() <= 1.6 && h - floor <= 2 {
                        "smooth_stone"
                    } else {
                        wall
                    }
                } else if h == y - 1 && !pitched && !curtain {
                    if historic
                        || capitol
                        || museum
                        || panel
                        || !house && masonry && len >= 8. && y - floor >= 7
                    {
                        trim
                    } else {
                        wall
                    }
                } else if edge && ground_story && arcade {
                    if pier {
                        if corner < 1.5 { trim } else { frame }
                    } else {
                        "gray_stained_glass"
                    }
                } else if rise == lobby && arcade {
                    trim
                } else if pier {
                    if capitol || museum {
                        trim
                    } else if curtain {
                        frame
                    } else if house
                        && corner < 0.85 * step
                        && len >= 9. * step
                        && (prewar || seed.is_multiple_of(4))
                    {
                        trim
                    } else {
                        wall
                    }
                } else if level == 0 {
                    if capitol {
                        trim
                    } else if curtain || highrise && !residential {
                        spandrel
                    } else if house
                        && style.sash()
                        && prewar
                        && !masonry
                        && rise == lobby
                        && y - h >= 3
                        && seed % 3 == 1
                    {
                        trim
                    } else if panel && story > 0 {
                        if refwall { spandrel } else { frame }
                    } else if residential && !house && highrise && seed % 3 == 2 && story % 3 == 0 {
                        trim
                    } else {
                        wall
                    }
                } else if sash.is_some() {
                    // The local roof can be much higher than the median on
                    // gable ends. Finish a full sash or keep a solid spandrel.
                    let floor_y = h - level;
                    if y - floor_y < 3 {
                        wall
                    } else if ground_story && lobby == 4 && level == 1 && y - floor_y >= 4 {
                        if historic || masonry || style.sash() && seed.is_multiple_of(2) {
                            trim
                        } else {
                            wall
                        }
                    } else {
                        panes
                    }
                } else if dist > aperture {
                    wall
                } else if level == 1
                    && !curtain
                    && ((period >= 4 && !ground_story) || (house && ground_story && lobby == 4))
                {
                    if historic
                        || masonry && !museum
                        || house && style.sash() && seed.is_multiple_of(2)
                    {
                        trim
                    } else {
                        wall
                    }
                } else {
                    panes
                }
            } else if level == 0 {
                if rooms::recessed_light(seed, x, z, story, d, room_lighting) {
                    if residential {
                        "ochre_froglight"
                    } else {
                        "sea_lantern"
                    }
                } else if residential {
                    "oak_planks"
                } else {
                    "smooth_stone"
                }
            } else if skywalk || ramp || garage || hotel || museum || capitol {
                AIR
            } else if service {
                if residential {
                    "stripped_oak_wood"
                } else {
                    "smooth_quartz"
                }
            } else if d == 5 && residential && !house && (x + z + seed as i32).rem_euclid(12) < 7 {
                // Apartment corridors stay aligned on consecutive floors.
                if panel || story % 4 == 2 {
                    "light_gray_terracotta"
                } else {
                    "white_terracotta"
                }
            } else {
                AIR
            };
            w.set(x, h, z, block);
        }
        if edge && !canopy && !garage && !skywalk && !capitol && !museum && !hotel && y - floor >= 4
        {
            // Face-adjacent projections make an unbroken ledge around a
            // stepped diagonal. Stay above pedestrians and clear other walls.
            for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (xx, zz) = (x + a, z + b);
                if raw[idx(xx, zz)] != 0 {
                    continue;
                }
                let clear = w.ground(xx, zz) + 4;
                let mut project = |h: i32, material: &str| {
                    if h >= clear && w.get(xx, h, zz) == AIR {
                        w.set(xx, h, zz, material);
                    }
                };
                if !pitched && len >= 4. {
                    if arcade && base + lobby + low <= y - 3 {
                        project(
                            base + lobby + low,
                            if masonry {
                                "dark_oak_slab[type=top]"
                            } else {
                                "polished_deepslate_slab[type=top]"
                            },
                        );
                    }
                    // Keep fins narrow on diagonal walls. Pair the wider
                    // window bays of masonry buildings between pilasters.
                    if finned
                        && post
                        && len >= 9.
                        && y - floor >= 9
                        && ((u / bay).round() as i32 % 2 == 0 || corner < 1.)
                        && (a != 0) == (dx.abs() >= dz.abs())
                    {
                        let foot = base + low + lobby;
                        if foot >= clear {
                            project(foot, trim);
                            for h in foot + 1..y - 1 {
                                project(
                                    h,
                                    if historic && !masonry {
                                        "quartz_bricks"
                                    } else {
                                        wall
                                    },
                                );
                            }
                            project(y - 1, trim);
                        }
                    }
                }
            }
        }
        if edge && len > 8. && !garage && !canopy && (capitol || museum) {
            let (a, b) = (dx.round() as i32, dz.round() as i32);
            let (a, b) = if raw[idx(x + a, z + b)] == 0 {
                (a, b)
            } else {
                (-a, -b)
            };
            if raw[idx(x + a, z + b)] != 0 {
                continue;
            }
            // Relief on large masonry facades and narrow dormer eaves.
            if capitol && post {
                for h in floor + 1..y {
                    w.set(
                        x + a,
                        h,
                        z + b,
                        if h == floor + 1 || h == y - 1 {
                            "chiseled_quartz_block"
                        } else {
                            "quartz_pillar"
                        },
                    )
                }
            }
            if !roof_plan.pitched && (house || historic || capitol || museum) {
                let h = if house { y } else { y - 1 };
                if w.get(x + a, h, z + b) == AIR {
                    w.set(x + a, h, z + b, if house { roof } else { trim })
                }
            }
        }
    }
    // Check clearance before roof tiles are installed. The chimney
    // penetrates its own stair or slab, never a neighboring building.
    let chimney = chimney.filter(|&(x, y, z)| (1..=3).all(|h| w.get(x, y + h, z) == AIR));
    roof_plan.finish(w, roof, trim, site.toward, &lot.style, chimney, lot.attic);
    if !roof_plan.pitched
        && !house
        && !garage
        && !ramp
        && !canopy
        && !capitol
        && !museum
        && !hotel
        && part.is_empty()
        && low == 0
        && area >= 160
        && !frontage::bespoke(cells[0].0, cells[0].1, &site.name)
    {
        roofscape::build(
            w,
            &cells,
            &depth,
            heights,
            &raw,
            width,
            (x0, z0),
            base,
            angle,
            roof,
            residential,
            seed,
            !historic,
        );
    }
    if let Some((x, y, z)) = chimney {
        w.set(x, y + 1, z, "bricks");
        w.set(x, y + 2, z, "bricks");
        w.set(x, y + 3, z, "stone_brick_slab");
    }
    let (_, x, z, a, b) = entrance;
    if a == 0 && b == 0 {
        return;
    }
    let mut doors = vec![(x, z, a, b)];
    if row {
        // Give attached houses separate entrances along the path-facing
        // frontage, choosing only accessible samples on that wall.
        let (along, len, nx, nz) = wall_frame(&elevation, x, z);
        let count = if typ == "semidetached_house" {
            2
        } else {
            (len / 7.).round() as i32
        };
        let bay = len / count.max(1) as f64;
        if count >= 2 && bay >= 5.5 {
            let mut entries = Vec::new();
            for n in 0..count {
                let mid = (n as f64 + 0.5) * bay;
                let choice = row_entries
                    .iter()
                    .filter(|&&(xx, zz, _, _, u, l)| {
                        (l - len).abs() < 0.01
                            && (u - mid).abs() <= 1.25
                            && ((xx - x) as f64 * nx + (zz - z) as f64 * nz).abs() < 1.
                            && ((xx - x) as f64 * nz - (zz - z) as f64 * nx - (u - along)).abs()
                                < 1.
                    })
                    .min_by(|p, q| (p.4 - mid).abs().total_cmp(&(q.4 - mid).abs()));
                if let Some(&(xx, zz, aa, bb, _, _)) = choice {
                    entries.push((xx, zz, aa, bb));
                }
            }
            if entries.len() > 1 {
                doors = entries;
            }
        }
    }
    let ordinary = room_lighting && !frontage::bespoke(x, z, &site.name);
    if ordinary {
        rooms::detail(
            w,
            &cells,
            &depth,
            heights,
            idx,
            &doors,
            base,
            lobby,
            period,
            residential,
            house,
            seed,
        );
        if residential && lot.basement {
            foundations::build(
                w,
                &cells,
                &depth,
                width,
                (x0, z0),
                base,
                &doors,
                &site.doors,
            );
        }
        stairwells::fit(
            w,
            &cells,
            &depth,
            heights,
            width,
            (x0, z0),
            base,
            lobby,
            period,
            residential,
            &doors,
        );
    }
    for (x, z, a, b) in doors {
        let h = base.max(w.ground(x, z));
        if ordinary {
            fronts.push(Entry {
                door: Door { x, z, y: h, a, b },
                site: site.clone(),
                seed,
                area,
                house,
                shop: retail,
                historic,
                apartment: residential && !house,
                top: heights[idx(x, z)],
                period,
                trim: trim.into(),
                wall: wall.into(),
                base,
                lobby,
            });
        }
        let dir = match (a, b) {
            (1, 0) => "east",
            (-1, 0) => "west",
            (0, 1) => "south",
            _ => "north",
        };
        let door = if house { "spruce_door" } else { "oak_door" };
        for (dy, half) in [(1, "lower"), (2, "upper")] {
            w.set(x, h + dy, z, &format!("{door}[facing={dir},half={half}]"));
        }
        if !hotel && !garage && heights[idx(x, z)] > h + 3 {
            w.set(
                x,
                h + 3,
                z,
                if residential || historic {
                    "ochre_froglight"
                } else {
                    "sea_lantern"
                },
            );
            for q in -1..=1 {
                let (xx, zz) = (x + a + b * q, z + b - a * q);
                if raw[idx(xx, zz)] == 0
                    && w.get(xx, h + 3, zz) == AIR
                    && (!house
                        || [(1, 0), (-1, 0), (0, 1), (0, -1)]
                            .into_iter()
                            .all(|(dx, dz)| !w.get(xx + dx, h + 3, zz + dz).contains("glass")))
                {
                    w.set(
                        xx,
                        h + 3,
                        zz,
                        if house {
                            "dark_oak_slab[type=top]"
                        } else {
                            "polished_blackstone_slab[type=top]"
                        },
                    )
                }
            }
        }
    }
}

// Rebuild the two drums, peristyle, dome, lantern and gilded Wisconsin
// figure. The measured roof profile supplies the four projecting wings.
fn capitol(w: &mut World) {
    const CX: i32 = 754;
    const CZ: i32 = -196;
    let base = w.ground(CX, CZ);
    let stone = "smooth_quartz";
    let molding = "quartz_bricks";
    for dx in -23..=23 {
        for dz in -23..=23 {
            let x = CX + dx;
            let z = CZ + dz;
            let r = ((dx * dx + dz * dz) as f64).sqrt();
            if r > 23. {
                continue;
            }
            let theta = (dz as f64).atan2(dx as f64) / std::f64::consts::TAU;
            let col = ((theta * 24.).round() - theta * 24.).abs();
            let rib = ((theta * 16.).round() - theta * 16.).abs();
            for h in 21..=88 {
                let mat = match h {
                    21..=27 if r < 21. => {
                        if r >= 19. && col > 0.22 {
                            "gray_stained_glass"
                        } else if r >= 19. || h == 21 {
                            stone
                        } else {
                            AIR
                        }
                    }
                    21..=27 => continue,
                    28..=30 if r <= 22. => molding,
                    31..=32 if r <= 20. => stone,
                    33..=45 if r <= 15. => {
                        if r <= 13. {
                            AIR
                        } else if col > 0.24 && (35..44).contains(&h) {
                            "gray_stained_glass"
                        } else {
                            stone
                        }
                    }
                    33..=45 if (r - 18.).abs() <= 1.2 && col < 0.23 => {
                        if h == 33 || h == 45 {
                            "chiseled_quartz_block"
                        } else {
                            "quartz_pillar"
                        }
                    }
                    46..=48 if r <= 20. => molding,
                    49..=51 if r <= 17. => {
                        if rib > 0.28 && h == 50 {
                            "black_stained_glass"
                        } else {
                            stone
                        }
                    }
                    52 if r <= 18. => molding,
                    53..=72 => {
                        let rad = 16.5 * (1. - ((h - 52) as f64 / 21.).powi(2)).sqrt();
                        if r <= rad + 0.55 && rib < 0.09 {
                            molding
                        } else if r <= rad && r >= rad - 2.7 {
                            stone
                        } else {
                            AIR
                        }
                    }
                    73 if r < 6. => molding,
                    74..=77 if r <= 4. => {
                        if (theta * 8.).cos() > 0. {
                            "gray_stained_glass"
                        } else {
                            stone
                        }
                    }
                    78 if r <= 5. => molding,
                    79..=81 if r <= (82 - h) as f64 => stone,
                    82..=87 if r < 1. || h <= 84 && r < 1.5 || dx == -1 && h == 85 && dz == 0 => {
                        "gold_block"
                    }
                    _ => AIR,
                };
                w.set(x, base + h, z, mat);
            }
        }
    }
}

pub fn build_city(w: &mut World) {
    let mut occupied = vec![false; crate::N];
    let mut survey = survey::Survey::new();
    let mut fronts = Vec::new();
    let mut parts = Vec::new();
    for path in [
        "data/ways.jsonl",
        "data/roofs.jsonl",
        "data/west-roofs.jsonl",
    ] {
        let city = path.ends_with("roofs.jsonl");
        for line in BufReader::new(File::open(path).unwrap()).lines() {
            let line = line.unwrap();
            if !line.contains("\"building\"") && !line.contains("\"building:part\"") {
                continue;
            }
            let v: Value = serde_json::from_str(&line).unwrap();
            let t = &v["tags"];
            if t.get("indoor").is_some()
                || tag(t, "generator:source") == "solar" && tag(t, "building") == "roof"
                || tag(t, "location") == "underground"
                || tag(t, "man_made") == "courtyard"
                || tag(t, "level").starts_with('-')
            {
                continue;
            }
            if !matches!(tag(t, "building"), "" | "no" | "construction" | "ruins") {
                build(w, &v, city, &mut occupied, &mut survey, &mut fronts);
            } else if !matches!(tag(t, "building:part"), "" | "no") && t.get("level").is_none() {
                parts.push(v);
            }
        }
        for v in parts.drain(..) {
            let p = &v["points"][0];
            if (p[0].as_f64().unwrap_or(0.) - 754.).abs() < 40.
                && (p[1].as_f64().unwrap_or(0.) + 196.).abs() < 40.
            {
                continue;
            }
            build(w, &v, false, &mut occupied, &mut survey, &mut fronts);
        }
    }
    survey.report();
    frontage::detail(w, &fronts);
    capitol(w);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warm_facades_respect_material() {
        assert_eq!(tagged_wall("tan", "brick"), Some("cut_sandstone"));
        assert_eq!(tagged_wall("tan", "stucco"), Some("white_terracotta"));
        assert_eq!(tagged_wall("tan", "sandstone"), Some("sandstone"));
        assert_eq!(tagged_wall("", "limestone"), Some("smooth_quartz"));
        assert_eq!(tagged_wall("red", "brick"), Some("bricks"));
        assert_eq!(tagged_wall("", ""), None);
    }

    #[test]
    fn courtyard_depth_follows_both_walls() {
        let mut heights = [0; 121];
        let mut cells = Vec::new();
        let idx = |x: i32, z: i32| (z * 11 + x) as usize;
        for z in 1..10 {
            for x in 1..10 {
                if (x, z) != (5, 5) {
                    heights[idx(x, z)] = 93;
                    cells.push((x, z));
                }
            }
        }
        let depth = facade_depth(&cells, &heights, 11, idx);
        assert_eq!(depth[idx(5, 5)], 0);
        assert_eq!(depth[idx(6, 5)], 1);
        assert_eq!(depth[idx(6, 6)], 2);
        assert_eq!(depth[idx(3, 3)], 3);
        assert_eq!(depth[idx(1, 5)], 1);
    }

    #[test]
    fn diagonal_wall_uses_true_metres() {
        let rings = vec![vec![[0., 0.], [12., 12.], [12., 0.], [0., 0.]]];
        let (u, len, nx, nz) = wall_frame(&rings, 6, 5);
        let step = 1. / nx.abs().max(nz.abs());
        assert!((len - 12. * step).abs() < 1e-8);
        assert!((u - 5.5 * step).abs() < 1e-8);
        let (v, ..) = wall_frame(&rings, 7, 6);
        assert!((v - u - step).abs() < 1e-8);
    }
}
