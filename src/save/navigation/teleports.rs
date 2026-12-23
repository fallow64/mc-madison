//! Destinations use /trigger. The clock uses ordinary player commands,
//! preserving server permissions.
use serde_json::{Value, json};
use std::{fmt::Write, fs, path::Path};

const DATA: &str = include_str!("../../../assets/teleports.tsv");
const BOOK: &str = "minecraft:written_book[custom_data~{madison_teleports:1b}]";
const INK: &str = "#143B4C";
const TEAL: &str = "#00675F";
const RED: &str = "#932F20";
const PER_PAGE: usize = 6;

struct Stop {
    category: &'static str,
    name: &'static str,
    hint: &'static str,
    feet: [i32; 3],
    yaw: i32,
    pitch: i32,
}

fn destinations() -> Vec<Stop> {
    DATA.lines()
        .skip(1)
        .map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 8, "Malformed teleport: {line}");
            let n = |i: usize| fields[i].parse::<i32>().unwrap();
            Stop {
                category: fields[0],
                name: fields[1],
                hint: fields[2],
                feet: [n(3), n(4), n(5)],
                yaw: n(6),
                pitch: n(7),
            }
        })
        .collect()
}

// Hand-built shopfronts with a curated street view. The underlying OSM
// polygon can span multiple shops or wrap around the intended entrance.
pub(super) fn storefront(address: &str) -> Option<[i32; 5]> {
    let name = match address {
        "711 State Street" => "University Books",
        "583 State Street" => "Colectivo",
        "1301 Regent Street" => "Leopold’s",
        "44 West Johnson Street" => "Brunch Club",
        _ => return None,
    };
    let stop = destinations().into_iter().find(|s| s.name == name)?;
    let [x, y, z] = stop.feet;
    Some([x, y, z, stop.yaw, stop.pitch])
}

pub(crate) fn arrivals() -> impl Iterator<Item = [i32; 3]> {
    destinations().into_iter().map(|s| s.feet)
}

fn link(text: &str, page: usize) -> Value {
    json!({"text":text,"color":TEAL,"click_event":{"action":"change_page","page":page}})
}

// Use direct commands here. A trigger that ran them as the data pack would
// let any visitor change the clock for the whole server.
fn lighting() -> Value {
    let mut entries = vec![
        json!({"text":"Time of day\n","color":INK,"bold":true}),
        json!({"text":"Singleplayer or\nserver operators\n","color":RED}),
    ];
    for (label, ticks, view) in [
        ("Afternoon", 8600, "Bascom Hill"),
        ("Sunset", 12000, "Union Terrace"),
        ("Blue hour", 12900, "State Street"),
        ("Midnight", 18000, "Capitol Square"),
    ] {
        entries.push(json!({"text":format!("\n> {label}\n"),"color":TEAL,
            "click_event":{"action":"run_command","command":format!("/time set {ticks}")},
            "hover_event":{"action":"show_text","value":{"text":format!("Try {view}"),"color":"aqua"}}
        }));
    }
    entries.push(link("\n< Contents", 1));
    json!({"text":"","extra":entries})
}

fn pages(stops: &[Stop]) -> Vec<Value> {
    let mut contents = vec![
        json!({"text":"Madison Teleports\n","color":INK,"bold":true}),
        json!({"text":"CONTENTS\n\n","color":RED}),
    ];
    let mut pages = vec![Value::Null];
    for (i, group) in stops.chunks(PER_PAGE).enumerate() {
        let title = group[0].category;
        assert!(group.iter().all(|s| s.category == title));
        if i > 0 {
            contents.push(json!({"text":"\n"}));
        }
        contents.push(link(&format!("{:02}  {title}", i + 1), i + 2));
        let mut entries = vec![json!({"text":title,"bold":true,"color":INK})];
        for (j, stop) in group.iter().enumerate() {
            let id = i * PER_PAGE + j + 1;
            entries.push(json!({"text":"\n\n"}));
            entries.push(json!({"text":format!("> {}",stop.name),"color":TEAL,
                "click_event":{"action":"run_command","command":format!("/trigger madison.tp set {id}")},
                "hover_event":{"action":"show_text","value":{"text":format!("Teleport to {}\n",stop.name),"color":"aqua","extra":[{"text":stop.hint,"color":"white"}]}}
            }));
        }
        entries.push(json!({"text":"\n"}));
        let mut back = link("< Contents", 1);
        back["color"] = json!(RED);
        entries.push(back);
        pages.push(json!({"text":"","extra":entries}));
    }
    contents.push(link("\n> Time of day", pages.len() + 1));
    pages.push(lighting());
    pages[0] = json!({"text":"","extra":contents});
    pages
}

fn book_content(stops: &[Stop]) -> Value {
    json!({"title":"Madison Teleports","author":"Madison","resolved":true,"pages":pages(stops)})
}

fn command(stops: &[Stop]) -> String {
    let content = book_content(stops);
    format!(
        r#"minecraft:written_book[custom_data={{madison_teleports:1b}},item_name={{text:"Madison Teleports",color:"aqua",italic:false}},lore=[{{keybind:"key.use",color:"yellow",italic:false,extra:[{{text:" · Teleport to 60 places",color:"gray"}}]}}],written_book_content={content}]"#
    )
}

pub(super) fn install(dir: &str, w: &crate::World) {
    let stops = destinations();
    let mut go = String::new();
    for (i, s) in stops.iter().enumerate() {
        let [x, y, z] = s.feet;
        assert!(
            crate::inside(x, z)
                && w.get(x, y - 1, z) != "air"
                && w.get(x, y, z) == "air"
                && w.get(x, y + 1, z) == "air",
            "Blocked teleport: {}",
            s.name
        );
        writeln!(go,"execute if score @s madison.tp matches {} in minecraft:overworld run tp @s {} {y} {} {} {}",i+1,x as f64+0.5,z as f64+0.5,s.yaw,s.pitch).unwrap();
    }
    fs::write(Path::new(dir).join("madison/places.tsv"), DATA).unwrap();
    let root = Path::new(dir).join("datapacks/madison/data/madison/function");
    go.push_str("scoreboard players set @s madison.tp 0\n");
    fs::write(root.join("nav/teleport.mcfunction"), go).unwrap();

    // The atlas starts in the offhand. Leave slot one free for its Use action.
    let mut give = String::from("scoreboard players set @s madison.book 5\n");
    // Recovery also refreshes a guide that was in storage during an upgrade.
    for slot in ["hotbar.*", "inventory.*", "weapon.offhand"] {
        writeln!(
            give,
            "execute if items entity @s {slot} {BOOK} run return run function madison:nav/upgrade_book"
        )
        .unwrap();
    }
    let stack = command(&stops);
    writeln!(give,"execute unless items entity @s hotbar.8 * run return run item replace entity @s hotbar.8 with {stack}").unwrap();
    writeln!(give, "give @s {stack}").unwrap();
    fs::write(root.join("book.mcfunction"), give).unwrap();
    // Reuse one modifier for all slots when upgrading an older world's book.
    let modifiers = root.parent().unwrap().join("item_modifier");
    fs::create_dir_all(&modifiers).unwrap();
    let modifier = json!({
        "type":"minecraft:set_components",
        "components":{
            "minecraft:item_model":"minecraft:written_book",
            "minecraft:enchantment_glint_override":true,
            "minecraft:written_book_content":book_content(&stops),
        }
    });
    fs::write(modifiers.join("book.json"), modifier.to_string()).unwrap();
    let mut upgrade = String::new();
    for slot in (0..9)
        .map(|i| format!("hotbar.{i}"))
        .chain((0..27).map(|i| format!("inventory.{i}")))
        .chain(["weapon.offhand".to_owned()])
    {
        writeln!(
            upgrade,
            "execute if items entity @s {slot} {BOOK} run item modify entity @s {slot} madison:book"
        )
        .unwrap();
    }
    upgrade.push_str("scoreboard players set @s madison.book 5\n");
    fs::write(root.join("nav/upgrade_book.mcfunction"), upgrade).unwrap();
    // Keep the original recovery command available.
    fs::write(root.join("compass.mcfunction"), "function madison:book\n").unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uses_native_signed_book_appearance() {
        let item = command(&destinations());
        assert!(item.starts_with("minecraft:written_book["));
        assert!(item.contains(r#""author":"Madison""#));
        assert!(!item.contains("item_model="));
        assert!(!item.contains("enchantment_glint_override="));
    }
    #[test]
    fn menu_fits_the_book_and_only_offers_distinct_choices() {
        let stops = destinations();
        let mut labels = std::collections::HashSet::new();
        for s in &stops {
            assert!(labels.insert(s.name), "Repeated destination: {}", s.name);
            assert!(!s.hint.is_empty());
        }
        for page in pages(&stops) {
            let text: String = page["extra"]
                .as_array()
                .unwrap()
                .iter()
                .map(|part| part["text"].as_str().unwrap())
                .collect();
            assert!(text.lines().count() <= 14, "{text}");
        }
        assert!(command(&stops).len() < 32_000);
    }

    #[test]
    fn every_destination_has_one_link_and_a_return_path() {
        let stops = destinations();
        assert_eq!(stops.len(), 60);
        let book = pages(&stops);
        assert_eq!(book.len(), 12);
        let index = book[0]["extra"].as_array().unwrap().last().unwrap();
        assert_eq!(index["click_event"]["page"], book.len());
        let times = book.last().unwrap()["extra"].as_array().unwrap();
        assert_eq!(times.last().unwrap()["click_event"]["page"], 1);
        for (entry, ticks) in times[2..6].iter().zip([8600, 12000, 12900, 18000]) {
            assert_eq!(
                entry["click_event"]["command"],
                format!("/time set {ticks}")
            );
        }
        let mut feet = std::collections::HashSet::new();
        for (i, s) in stops.iter().enumerate() {
            assert!(feet.insert(s.feet));
            assert!(crate::inside(s.feet[0], s.feet[2]));
            assert!(s.pitch.abs() <= 90 && s.yaw.abs() <= 180);
            let page = i / PER_PAGE + 1;
            assert_eq!(book[0]["extra"][2 * page]["click_event"]["page"], page + 1);
            let links = book[page]["extra"].as_array().unwrap();
            assert_eq!(
                links[2 + 2 * (i % PER_PAGE)]["click_event"]["command"],
                format!("/trigger madison.tp set {}", i + 1)
            );
            assert_eq!(links.last().unwrap()["click_event"]["page"], 1);
        }
    }
}
