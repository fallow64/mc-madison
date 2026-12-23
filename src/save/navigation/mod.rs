//! Vanilla Java 26.3 navigation pack. Map IDs refer to the world's baked map data.
mod atlas;
mod fountains;
mod location;
mod search;
mod shelves;
mod teleports;
use std::{fmt::Write, fs, path::Path};
pub(crate) use teleports::arrivals;

const MAP: &str = "minecraft:filled_map[custom_data~{madison_map:1b}]";
const MAIN: &str = "weapon.mainhand";
const OFF: &str = "weapon.offhand";

const REGIONAL: &str = "filled_map[custom_data~{madison_map:1b,zoom:1b}]";
const CITY: &str = "filled_map[custom_data~{madison_map:1b,zoom:2b}]";

// A filled map normally has no Use action. A silent, indefinite use gives us
// the vanilla using_item trigger without an eating animation or slowdown.
// Clicking a door or using a tool in the main hand retains vanilla priority.
fn item(id: &str, zoom: u8) -> String {
    format!(
        r#"minecraft:filled_map[custom_data={{madison_map:1b,zoom:{zoom}b}},map_id={id},max_stack_size=1,item_name={{text:"Madison"}},consumable={{consume_seconds:100000000.0,animation:"none",sound:"minecraft:intentionally_empty",has_consume_particles:false}},use_effects={{can_sprint:true,interact_vibrations:false,speed_multiplier:1.0}},lore=[{{keybind:"key.use",color:"aqua",italic:false,extra:[{{text:" · Cycle zoom",color:"gray"}}]}}]]"#
    )
}

// Never move stacks between hands. Each write is conditional on still
// finding our own map, even if the selected slot changed during a click.
fn tile(id: &str, zoom: u8) -> String {
    let prefix = if id.contains('$') { "$" } else { "" };
    let wanted = format!("filled_map[custom_data~{{madison_map:1b,zoom:{zoom}b}},map_id={id}]");
    let stack = item(id, zoom);
    format!(
        "{prefix}execute if items entity @s {MAIN} {MAP} unless items entity @s {MAIN} {wanted} run item replace entity @s {MAIN} with {stack}\n\
            {prefix}execute unless items entity @s {MAIN} {MAP} if items entity @s {OFF} {MAP} unless items entity @s {OFF} {wanted} run item replace entity @s {OFF} with {stack}\n"
    )
}

fn select_view([local, regional, city]: [&str; 3]) -> String {
    let mut body = String::new();
    for (hand, guard) in [
        (MAIN, String::new()),
        (OFF, format!("unless items entity @s {MAIN} {MAP} ")),
    ] {
        for (view, function) in [(CITY, city), (REGIONAL, regional)] {
            writeln!(body,"execute {guard}if items entity @s {hand} {view} run return run function madison:nav/{function}").unwrap();
        }
    }
    writeln!(body, "function madison:nav/{local}").unwrap();
    body
}

// Test upper bounds in order. The first and last tiles extend to infinity.
// A midpoint switch leaves 64 blocks of margin on each detail map (256 on overview).
fn dispatch(
    axis: char,
    first: i32,
    count: i32,
    stride: i32,
    target: impl Fn(i32) -> String,
) -> String {
    let mut body = String::new();
    for index in 0..count {
        if index + 1 < count {
            let max = (first + index) * stride + stride / 2;
            write!(body, "execute if predicate {{type:\"minecraft:location_check\",predicate:{{position:{{{axis}:{{max:{max}}}}}}}}} run ").unwrap();
        }
        writeln!(body, "return run function madison:{}", target(index)).unwrap();
    }
    body
}

pub(super) fn install(dir: &str, world: &crate::World) {
    atlas::save(dir, world);
    save(dir);
    shelves::install(dir, world);
    teleports::install(dir, world);
    location::save(Path::new(dir), world);
    search::save(Path::new(dir), world);
}

fn save(dir: &str) {
    let root = Path::new(dir).join("datapacks/madison");
    let tags = root.join("data/minecraft/tags/function");
    let functions = root.join("data/madison/function");
    fs::create_dir_all(&tags).unwrap();
    fs::create_dir_all(functions.join("nav")).unwrap();
    fs::write(root.join("pack.mcmeta"), r#"{"pack":{"description":"Madison atlas, teleports, flight and fountains","min_format":[121,0],"max_format":[121,0]}}"#).unwrap();
    let write = |name: &str, body: &str| {
        fs::write(functions.join(format!("{name}.mcfunction")), body).unwrap();
    };
    fountains::install(write);
    for tag in ["load", "tick"] {
        fs::write(
            tags.join(format!("{tag}.json")),
            format!(r#"{{"values":["madison:nav/{tag}"]}}"#),
        )
        .unwrap();
    }
    // Adventure is the server opt-in. Never replace a player's own gear or
    // issue a second stack when the first one moves out of slot two.
    write("nav/flight", "execute unless items entity @s armor.chest * unless items entity @s hotbar.* minecraft:elytra unless items entity @s inventory.* minecraft:elytra unless items entity @s weapon.offhand minecraft:elytra run item replace entity @s armor.chest with minecraft:elytra[unbreakable={}]
function madison:nav/rockets
");
    write("nav/rockets", &rockets());
    let advancements = root.join("data/madison/advancement");
    fs::create_dir_all(&advancements).unwrap();
    fs::write(
        advancements.join("atlas_use.json"),
        r#"{
  "criteria": {"use": {"trigger":"minecraft:using_item","conditions":{"item":{
    "items":"minecraft:filled_map","predicates":{"minecraft:custom_data":"{madison_map:1b}"}
  }}}},
  "rewards":{"function":"madison:nav/press"}
}"#,
    )
    .unwrap();

    write(
        "nav/load",
        "scoreboard objectives add madison.nav dummy\nscoreboard objectives add madison.use dummy\nscoreboard objectives add madison.book dummy\nscoreboard objectives add madison.rockets dummy\nscoreboard objectives add madison.tp trigger \"Madison Teleports\"\nscoreboard objectives add madison.recover trigger\n",
    );
    // The plugin refreshes #paper every ten ticks. Count down even after an
    // unclean shutdown so a copied world always recovers without the plugin.
    write("nav/tick", &format!("{}execute if score #paper madison.nav matches 1.. run return run scoreboard players remove #paper madison.nav 1
function madison:nav/vanilla
", fountains::TRIGGERS));
    // Remove only the other renderer's tagged items when changing modes.
    write(
        "nav/paper",
        r#"clear @s minecraft:filled_map[custom_data~{madison_map:1b}]
clear @s minecraft:written_book[custom_data~{madison_teleports:1b}]
"#,
    );
    write(
        "nav/restore",
        r#"clear @s minecraft:filled_map[custom_data~{PublicBukkitValues:{"madison:atlas":1b}}]
clear @s minecraft:written_book[custom_data~{PublicBukkitValues:{"madison:teleports":1b}}]
clear @s minecraft:compass[custom_data~{PublicBukkitValues:{"madison:teleports":1b}}]
scoreboard players reset @s madison.nav
scoreboard players reset @s madison.book
scoreboard players reset @s madison.tp
tag @s remove madison.paper
"#,
    );
    // A continuous press triggers every tick. Remember the leading edge
    // per player and let the latch expire once the button is released.
    write("nav/press", "advancement revoke @s only madison:atlas_use
execute if score #paper madison.nav matches 1.. run return 0
execute unless score @s madison.use matches 1.. at @s if dimension minecraft:overworld run function madison:nav/zoom
scoreboard players set @s madison.use 3
");
    // A vanilla server visitor can recover a guide or map without operator access.
    write(
        "nav/recover",
        "scoreboard players set @s madison.recover 0
function madison:book
function madison:map
",
    );
    write(
        "nav/vanilla",
        "execute as @a[tag=madison.paper] run function madison:nav/restore
execute as @a unless score @s madison.nav matches 1..2 at @s run function madison:map
execute as @a[scores={madison.book=1..4}] run function madison:nav/upgrade_book
execute as @a unless score @s madison.book matches 5 run function madison:book
execute as @a[scores={madison.tp=1..}] run function madison:nav/teleport
scoreboard players set @a[scores={madison.tp=..-1}] madison.tp 0
scoreboard players enable @a madison.tp
execute as @a[scores={madison.recover=1..}] at @s run function madison:nav/recover
scoreboard players enable @a madison.recover
scoreboard players remove @a[scores={madison.use=1..}] madison.use 1
scoreboard players add #clock madison.nav 1
execute if score #clock madison.nav matches 10.. run function madison:nav/pulse
",
    );
    write(
        "nav/pulse",
        &format!(
            "scoreboard players set #clock madison.nav 0
execute as @a[gamemode=adventure] run function madison:nav/flight
execute as @a[scores={{madison.nav=2}}] unless items entity @s {MAIN} {MAP} unless items entity @s {OFF} {MAP} run function madison:nav/hide
execute as @a at @s if items entity @s {MAIN} {MAP} run function madison:nav/held
execute as @a at @s unless items entity @s {MAIN} {MAP} if items entity @s {OFF} {MAP} run function madison:nav/held
"
        ),
    );
    write(
        "nav/hide",
        "scoreboard players set @s madison.nav 1\ntitle @s actionbar \"\"\n",
    );
    write(
        "nav/held",
        "execute unless dimension minecraft:overworld run return 0\nexecute unless score @s madison.nav matches 2 run scoreboard players set @s madison.nav 2\nfunction madison:nav/update\nfunction madison:location\n",
    );
    write("nav/update", &select_view(["near", "far", "city"]));
    write("nav/zoom", &select_view(["far", "city", "near"]));

    // At 32 m per pixel the artwork stays fixed. The projected map ID only
    // changes on crossing a cell, and the game still rotates the arrow.
    let scale = 1.0 / f64::from(atlas::CITY_CELL);
    write("nav/city", &format!("execute unless entity @s[x=-2047,y=-64,z=-2047,dx=4093,dy=383,dz=4093] run return run function madison:nav/city_tile {{id:104}}
execute store result storage madison:cursor cx int 1 run data get entity @s Pos[0] {scale}
execute store result storage madison:cursor cz int 1 run data get entity @s Pos[2] {scale}
function madison:nav/city_lookup with storage madison:cursor
"));
    write("nav/city_lookup", "$execute store result storage madison:cursor id int 1 run data get storage madison_index:city r$(cz)[$(cx)]
function madison:nav/city_tile with storage madison:cursor
");
    write("nav/city_tile", &tile("$(id)", 2));

    // The score survives death. Manual recovery is idempotent while a map is carried.
    let mut grant = String::from("scoreboard players set @s madison.nav 1\n");
    for slots in ["hotbar.*", "inventory.*", OFF] {
        writeln!(
            grant,
            "execute if items entity @s {slots} {MAP} run return 0"
        )
        .unwrap();
    }
    // The Capitol approach lies on neighborhood sheet 38.
    let first = item("38", 0);
    writeln!(grant,"execute unless items entity @s {OFF} * run return run item replace entity @s {OFF} with {first}").unwrap();
    writeln!(grant,"execute unless items entity @s {MAIN} * run return run item replace entity @s {MAIN} with {first}").unwrap();
    for slot in 0..9 {
        writeln!(grant, "execute unless items entity @s hotbar.{slot} * run return run item replace entity @s hotbar.{slot} with {}", first).unwrap();
    }
    writeln!(grant, "give @s {}", first).unwrap();
    write("map", &grant);

    for (name, first_id, x, z, width, height, stride) in [
        ("near", 1, -5, -4, 10, 9, 384),
        ("far", 91, -1, -1, 3, 3, 1536),
    ] {
        write(
            &format!("nav/{name}"),
            &dispatch('z', z, height, stride, |row| format!("nav/{name}_{row}")),
        );
        for row in 0..height {
            let start = first_id + row * width;
            write(
                &format!("nav/{name}_{row}"),
                &dispatch('x', x, width, stride, |col| {
                    format!("nav/tile_{}", start + col)
                }),
            );
            for id in start..start + width {
                write(
                    &format!("nav/tile_{id}"),
                    &tile(&id.to_string(), u8::from(id > 90)),
                );
            }
        }
    }
}

// Top up to 64 below 32, matching the plugin. A clear limit of zero only counts.
// Other kinds of rocket count toward the total but are never overwritten.
fn rockets() -> String {
    const ROCKET: &str = "minecraft:firework_rocket[fireworks={flight_duration:1,explosions:[]}]";
    let mut body = String::from(
        "execute store result score @s madison.rockets run clear @s minecraft:firework_rocket 0\nexecute if score @s madison.rockets matches 32.. run return 0\n",
    );
    let slots = (0..9)
        .map(|i| format!("hotbar.{i}"))
        .chain((0..27).map(|i| format!("inventory.{i}")))
        .chain(["weapon.offhand".to_owned()]);
    for slot in slots {
        body.push_str(&format!("execute if items entity @s {slot} {ROCKET} run return run item replace entity @s {slot} with {ROCKET} 64\n"));
    }
    body.push_str(&format!("execute unless items entity @s hotbar.1 * run item replace entity @s hotbar.1 with {ROCKET} 64\n"));
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_zoom_only_updates_the_hand_with_an_atlas() {
        for (id, zoom) in [("46", 0), ("95", 1), ("$(id)", 2)] {
            let body = tile(id, zoom);
            assert_eq!(body.lines().count(), 2);
            for (line, hand) in body.lines().zip([MAIN, OFF]) {
                let (conditions, action) = line.split_once(" run ").unwrap();
                assert!(conditions.contains(&format!("if items entity @s {hand} {MAP} ")));
                assert!(action.starts_with(&format!(
                    "item replace entity @s {hand} with minecraft:filled_map["
                )));
                assert!(action.contains("key.use"));
                assert!(!action.contains("swapOffhand"));
                assert!(action.contains(&format!("zoom:{zoom}b")));
                assert!(conditions.contains(&format!("map_id={id}]")));
            }
        }
    }
    #[test]
    fn using_the_map_cycles_all_three_views() {
        let zoom = select_view(["far", "city", "near"]);
        for slot in [MAIN, OFF] {
            assert!(zoom.contains(&format!(
                "{slot} {REGIONAL} run return run function madison:nav/city"
            )));
            assert!(zoom.contains(&format!(
                "{slot} {CITY} run return run function madison:nav/near"
            )));
        }
        assert!(zoom.ends_with("function madison:nav/far\n"));
    }
}
