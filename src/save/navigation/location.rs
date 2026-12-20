//! A four-metre gazetteer for the handheld map. Work is done once in Rust,
//! leaving just two indexed reads when a player is holding the atlas.
use super::super::{compressed, data};
use crate::{World, inside, streets::signage};
use serde_json::Value;
use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader},
    path::Path,
};

const HALF: i32 = 512;
const SIDE: i32 = 2 * HALF;
fn index(x: i32, z: i32) -> usize {
    ((z + HALF) * SIDE + x.rem_euclid(SIDE)) as usize
}
fn center(k: i32) -> i32 {
    4 * k + 2
}

#[derive(Clone, Copy)]
struct Cell {
    primary: usize,
    crossing: usize,
    distance: f64,
    area: usize,
    landmark: usize,
}
impl Default for Cell {
    fn default() -> Self {
        Self {
            primary: usize::MAX,
            crossing: usize::MAX,
            distance: 44.0,
            area: 0,
            landmark: 0,
        }
    }
}

fn road_grid(roads: &[signage::Segment]) -> Vec<Cell> {
    let mut grid = vec![Cell::default(); (SIDE * SIDE) as usize];
    for crossing in [false, true] {
        let limit = if crossing { 17. } else { 44. };
        if crossing {
            for cell in &mut grid {
                cell.distance = limit;
            }
        }
        for (i, road) in roads.iter().enumerate() {
            let [x, z] = road.start;
            let [u, v] = road.unit;
            let bounds = |p: f64, q: f64| {
                let cell = |x: f64| ((x - 2.) / 4.).floor() as i32;
                cell(p.min(q) - limit).max(-HALF)..=cell(p.max(q) + limit).min(HALF - 1)
            };
            for j in bounds(z, z + v * road.length) {
                let dz = center(j) as f64 - z;
                for k in bounds(x, x + u * road.length) {
                    let dx = center(k) as f64 - x;
                    let cell = &mut grid[index(k, j)];
                    let t = (dx * u + dz * v).clamp(0., road.length);
                    let d = (dx - t * u).hypot(dz - t * v);
                    if d >= cell.distance {
                        continue;
                    }
                    if crossing {
                        let Some(first) = roads.get(cell.primary) else {
                            continue;
                        };
                        if first.name == road.name
                            || (u * first.unit[1] - v * first.unit[0]).abs() < 0.57
                        {
                            continue;
                        }
                        cell.crossing = i;
                    } else {
                        cell.primary = i;
                    }
                    cell.distance = d;
                }
            }
        }
    }
    grid
}

fn polygon(mut rings: Vec<Vec<[f64; 2]>>, utm: bool, mut visit: impl FnMut(usize)) {
    let (mut lo, mut hi) = (HALF, -HALF);
    for [x, z] in rings.iter_mut().flatten() {
        if utm {
            *x -= 305148.088;
            *z = 4771671.624 - *z;
        }
        *x = (*x - 2.) / 4.;
        *z = (*z - 2.) / 4.;
        lo = lo.min(z.floor() as i32);
        hi = hi.max(z.ceil() as i32);
    }
    let mut xs = Vec::new();
    for row in lo.max(-HALF)..=hi.min(HALF - 1) {
        crate::buildings::raster(&rings, row, &mut xs);
        for pair in xs.chunks_exact(2) {
            for col in pair[0].max(-HALF)..pair[1].min(HALF) {
                visit(index(col, row));
            }
        }
    }
}

fn features(grid: &mut [Cell]) -> Vec<String> {
    let mut names = vec![String::new()];
    for feature in crate::world::gis::features("neighborhoods") {
        let attr = &feature["attributes"];
        if attr["STATUS"] != "Active" || attr["CLASSIFICA"] != "Neighborhood Association" {
            continue;
        }
        let Some(name) = attr["NEIGHB_NAME"].as_str() else {
            continue;
        };
        let id = names.len();
        names.push(
            match name.trim() {
                "Capitol Neighborhoods" => "Downtown Madison",
                n => n,
            }
            .into(),
        );
        polygon(
            serde_json::from_value(feature["geometry"]["rings"].clone()).unwrap(),
            true,
            |i| grid[i].area = id,
        );
    }
    let mut sites = Vec::new();
    for line in BufReader::new(fs::File::open("data/ways.jsonl").unwrap()).lines() {
        let mut way: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let t = &way["tags"];
        let Some(name) = t["name"].as_str() else {
            continue;
        };
        if name.chars().count() > 40 {
            continue;
        }
        let category = if matches!(t["leisure"].as_str(), Some("park" | "garden" | "stadium"))
            || name == "Bascom Hill"
        {
            0
        } else if matches!(
            t["building"].as_str(),
            Some(
                "university"
                    | "dormitory"
                    | "public"
                    | "civic"
                    | "boathouse"
                    | "hotel"
                    | "stadium"
                    | "church"
            )
        ) || matches!(
            t["amenity"].as_str(),
            Some("theatre" | "library" | "arts_centre" | "museum")
        ) || matches!(
            name,
            "Orpheum Theatre"
                | "Mansion Hill Inn"
                | "Madison Children's Museum"
                | "Edgewater Hotel"
                | "Camp Randall Stockade"
                | "Gates of Heaven"
                | "Milwaukee Road Depot"
                | "Grace Episcopal Church"
        ) {
            1
        } else {
            continue;
        };
        let name = match name {
            "Field House" => "UW Field House",
            "Armory and Gymnasium" => "Red Gym",
            "Central Library" => "Madison Central Library",
            "Best Western Premier Park Hotel" => "Park Hotel",
            "Edgewater Hotel" => "The Edgewater",
            "Madison Children's Museum" => "Madison Children’s Museum",
            "Overture Center for the Arts" => "Overture Center",
            other => other,
        }
        .to_owned();
        let points: Vec<[f64; 2]> = serde_json::from_value(way["points"].take()).unwrap();
        if points.len() < 4 || points.first() != points.last() {
            continue;
        }
        let mut rings = vec![points];
        if way["holes"].is_array() {
            rings
                .extend(serde_json::from_value::<Vec<Vec<[f64; 2]>>>(way["holes"].take()).unwrap());
        }
        sites.push((category, name, rings));
    }
    sites.sort_by_key(|s| s.0);
    for (_, name, rings) in sites {
        let id = names.len();
        names.push(name);
        polygon(rings, false, |i| grid[i].landmark = id);
    }
    // Named outdoor spaces and individual businesses occupying just part of a
    // larger building. These small boundaries also cover their entrances.
    for (name, x, z, rx, rz) in [
        ("Memorial Union Terrace", -508, -471, 64, 21),
        ("Bassett Street Brunch Club", -16, 22, 17, 12),
        ("Chazen Museum of Art", -461, -138, 44, 29),
        ("Wisconsin State Capitol", 754, -196, 60, 60),
        ("Library Mall", -448, -290, 39, 31),
        ("Camp Randall Stadium", -1584, 257, 91, 110),
        ("Kohl Center", -282, 362, 66, 65),
        // Leave Alumni Way to its own park polygon. The OSM building
        // already covers the gym itself, so include just its front porch.
        ("Red Gym", -405, -380, 12, 6),
        ("Madison Museum of Contemporary Art", 367, -188, 16, 12),
        ("Carillon Tower", -942, -403, 12, 12),
        ("Madison Children’s Museum", 738, -430, 18, 23),
        ("Washburn Observatory", -1266, -420, 19, 17),
        ("Brittingham Boathouse", 324, 909, 21, 15),
        ("Camp Randall Memorial Arch", -1310, 144, 10, 10),
        ("Monona Terrace", 1059, 137, 47, 47),
    ] {
        let id = names.len();
        names.push(name.into());
        for row in (z - rz) / 4 - 1..=(z + rz) / 4 + 1 {
            for col in (x - rx) / 4 - 1..=(x + rx) / 4 + 1 {
                let a = (center(col) - x) as f64 / rx as f64;
                let b = (center(row) - z) as f64 / rz as f64;
                if a * a + b * b <= 1. {
                    grid[index(col, row)].landmark = id;
                }
            }
        }
    }
    names
}

fn label(
    w: &World,
    c: Cell,
    x: i32,
    z: i32,
    names: &[String],
    roads: &[String],
) -> (String, String) {
    if !inside(x, z) {
        return Default::default();
    }
    let mut area = names[c.area].as_str();
    if (x < -300 && z < 430 && matches!(area, "Campus Area" | ""))
        || matches!(
            names[c.landmark].as_str(),
            "UW Field House"
                | "Camp Randall Stadium"
                | "Camp Randall Memorial Arch"
                | "Kohl Center"
                | "Memorial Union Terrace"
                | "Witte Residence Hall"
                | "Memorial Union"
        )
    {
        area = "UW–Madison";
    }
    // The Campus Area association reaches the Capitol-side blocks of
    // Bassett. Use the broader downtown name east of the campus corridor.
    if area.is_empty() || (area == "Campus Area" && x > -125) {
        area = "Downtown Madison";
    }
    if c.landmark != 0 {
        return (names[c.landmark].clone(), area.into());
    }
    let g = w.ground(x, z);
    if w.get(x, g, z) == "water" && w.get(x, g + 3, z) == "air" {
        return (
            (if g == 60 {
                "Lake Mendota"
            } else if x < 550 && z > 500 {
                "Monona Bay"
            } else {
                "Lake Monona"
            })
            .into(),
            "Madison".into(),
        );
    }
    let Some(first) = roads.get(c.primary) else {
        return (area.into(), String::new());
    };
    let name = if let Some(second) = roads.get(c.crossing) {
        format!("{} & {}", first.min(second), first.max(second))
    } else {
        first.clone()
    };
    (name, area.into())
}

// A street polygon alone cannot distinguish a basement or a rooftop.
// Keep the same atlas caption, refining just the occupied floors.
// Bounds are inclusive at the feet, with a little inset for the walls.
fn room_lookup(labels: &mut Vec<(String, String)>, rooms: &mut Vec<[i32; 7]>) -> String {
    use std::fmt::Write;
    let mut commands = String::new();
    for (room, building, [x, y, z], [east, top, south]) in [
        (
            "College Library",
            "Helen C. White Hall",
            [-672, 77, -487],
            [-600, 78, -456],
        ),
        (
            "Sett Recreation",
            "Union South",
            [-1183, 61, 72],
            [-1158, 64, 124],
        ),
        (
            "UW Geology Museum",
            "Weeks Hall",
            [-1056, 66, 219],
            [-1033, 70, 246],
        ),
        (
            "Ingersoll Physics Museum",
            "Chamberlin Hall",
            [-1000, 77, -142],
            [-975, 79, -133],
        ),
        (
            "Possible-opolis",
            "Madison Children’s Museum",
            [731, 82, -451],
            [752, 86, -430],
        ),
        (
            "South End Zone",
            "Camp Randall Stadium",
            [-1618, 71, 346],
            [-1554, 74, 372],
        ),
        (
            "Grand Terrace",
            "Monona Terrace",
            [1072, 71, 153],
            [1106, 75, 181],
        ),
        (
            "Grand Terrace",
            "Monona Terrace",
            [1095, 71, 141],
            [1115, 75, 153],
        ),
        (
            "Grand Terrace",
            "Monona Terrace",
            [1062, 71, 181],
            [1087, 75, 195],
        ),
    ] {
        let key = (room.to_owned(), building.to_owned());
        let id = labels.iter().position(|v| v == &key).unwrap_or_else(|| {
            labels.push(key);
            labels.len() - 1
        });
        rooms.push([x, y, z, east, top, south, id as i32]);
        writeln!(commands, "execute if entity @s[x={x},y={y},z={z},dx={},dy={},dz={}] run return run function madison:nav/caption {{label:{id}}}", east-x, top-y, south-z).unwrap();
    }
    commands
}

pub(super) fn save(dir: &Path, w: &World) {
    let roads = signage::streets();
    let mut grid = road_grid(&roads);
    let roads: Vec<_> = roads
        .iter()
        .map(|road| {
            signage::blade(&road.name)
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    let names = features(&mut grid);
    let mut cells = Vec::new();
    let mut ids = HashMap::new();
    let mut labels = Vec::new();
    let mut n = data();
    n.compound("contents");
    // NBT indices can count from the right. Store the western half after
    // the eastern half, so negative X needs no arithmetic in the data pack.
    for row in -HALF..HALF {
        n.compound(&format!("r{row}"));
        n.tag(11, "c");
        n.0.extend(SIDE.to_be_bytes());
        for col in (0..HALF).chain(-HALF..0) {
            let entry = label(
                w,
                grid[index(col, row)],
                center(col),
                center(row),
                &names,
                &roads,
            );
            let id = *ids.entry(entry).or_insert_with_key(|k| {
                let id = labels.len() as i32;
                labels.push(k.clone());
                id
            });
            cells.extend(u16::try_from(id).unwrap().to_be_bytes());
            n.0.extend(id.to_be_bytes());
        }
        n.end();
    }
    // Negative column indices count from the end, like the street grid.
    n.compound("city");
    for (j, row) in super::atlas::city_index().iter().enumerate() {
        n.tag(11, &format!("r{}", j as i32 - super::atlas::CITY_HALF));
        n.0.extend((row.len() as i32).to_be_bytes());
        for id in row {
            n.0.extend(id.to_be_bytes());
        }
    }
    n.end();
    let mut bounds = Vec::new();
    let rooms = room_lookup(&mut labels, &mut bounds);
    fs::write(dir.join("madison/cells.bin"), cells).unwrap();
    let index = serde_json::json!({"version":1,"labels":labels,"rooms":bounds});
    fs::write(dir.join("madison/index.json"), index.to_string()).unwrap();
    n.compound("atlas");
    n.list("labels", 10, labels.len());
    eprintln!("Atlas: {} locations", labels.len());
    for (name, area) in labels {
        n.string("name", &name);
        let tail = if area.is_empty() {
            String::new()
        } else {
            format!("  ·  {area}")
        };
        n.string("area", &tail);
        n.end();
    }
    n.end();
    n.end();
    let root = dir.join("data/madison_index");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("command_storage.dat"), compressed(n)).unwrap();
    let functions = dir.join("datapacks/madison/data/madison/function");
    fs::write(
        functions.join("location.mcfunction"),
        format!(
            "execute unless dimension minecraft:overworld run return 0
# Let the current caption fade out over a fully raised two-handed map.
execute if entity @s[x_rotation=50..90] unless items entity @s weapon.offhand * run return 0
execute unless entity @s[x=-2048,y=-64,z=-2048,dx=4095,dy=383,dz=4095] run return 0
{rooms}execute store result storage madison:cursor x int 1 run data get entity @s Pos[0] 0.25
execute store result storage madison:cursor z int 1 run data get entity @s Pos[2] 0.25
function madison:nav/lookup with storage madison:cursor
"
        ),
    )
    .unwrap();
    fs::write(functions.join("nav/lookup.mcfunction"),
"$execute store result storage madison:cursor label int 1 run data get storage madison_index:r$(z) c[$(x)]
function madison:nav/caption with storage madison:cursor
").unwrap();
    fs::write(functions.join("nav/caption.mcfunction"),
r##"$title @s actionbar [{nbt:"labels[$(label)].name",storage:"madison_index:atlas",interpret:true,color:"#FFF6DC",bold:true,shadow_color:-15392711},{nbt:"labels[$(label)].area",storage:"madison_index:atlas",interpret:true,color:"#85FAF0",shadow_color:-15720136}]
"##).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nbt_columns_wrap_west_of_origin() {
        assert_eq!(index(0, -HALF), 0);
        assert_eq!(index(-1, -HALF), 1023);
        assert_eq!(index(-HALF, HALF - 1), 1024 * 1023 + 512);
        assert_eq!(index(0, -1) + 1024, index(0, 0));
    }
}
