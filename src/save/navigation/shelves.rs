//! Vanilla Adventure visitors may take a story or a display item. Refill
//! empty slots on use only. Never replace anything a visitor left behind.
use crate::save::{Shelf, ShelfItem};
use serde_json::json;
use std::{fmt::Write, fs, path::Path};

fn restock(body: &mut String, [x, y, z]: [i32; 3], shelf: &Shelf) {
    let wood = shelf.block.split('[').next().unwrap();
    for (slot, item) in shelf.items.iter().enumerate() {
        let stack = match item {
            ShelfItem::Plain(id) => id.clone(),
            ShelfItem::WrittenBook { title, pages } => {
                let book = json!({
                    "title":title, "author":"Madison", "resolved":true, "pages":pages,
                });
                format!("written_book[written_book_content={book}]")
            }
        };
        writeln!(
            body,
            "execute positioned {x} {y} {z} if entity @s[distance=..7] if block ~ ~ ~ minecraft:{wood} unless items block ~ ~ ~ container.{slot} * run item replace block ~ ~ ~ container.{slot} with minecraft:{stack}"
        ).unwrap();
    }
}

pub(super) fn install(dir: &str, world: &crate::World) {
    let root = Path::new(dir).join("datapacks/madison/data/madison");
    let advancement = json!({
        "criteria":{"use":{
            "trigger":"minecraft:item_used_on_block",
            "conditions":{"location":{
                "type":"minecraft:location_check",
                "predicate":{"block":{"blocks":"#minecraft:wooden_shelves"}}
            }}
        }},
        "rewards":{"function":"madison:nav/restock"}
    });
    fs::write(
        root.join("advancement/shelf_use.json"),
        advancement.to_string(),
    )
    .unwrap();
    let mut body = String::from(
        "advancement revoke @s only madison:shelf_use
execute if score #paper madison.nav matches 1.. run return 0
execute unless entity @s[gamemode=adventure] run return 0
execute unless dimension minecraft:overworld run return 0
",
    );
    let mut shelves: Vec<_> = world.shelves.iter().collect();
    shelves.sort_unstable_by_key(|(pos, _)| **pos);
    for (&pos @ [x, y, z], shelf) in shelves {
        if world.get(x, y, z) == shelf.block {
            restock(&mut body, pos, shelf);
        }
    }
    fs::write(root.join("function/nav/restock.mcfunction"), body).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_shelf_only_refills_empty_slots() {
        let shelf = Shelf {
            block: "oak_shelf[facing=east]".into(),
            items: [
                ShelfItem::Plain("book".into()),
                ShelfItem::WrittenBook {
                    title: "A walk",
                    pages: ["First", "Last"],
                },
                ShelfItem::Plain("writable_book".into()),
            ],
        };
        let mut body = String::new();
        restock(&mut body, [-12, 63, 7], &shelf);
        assert_eq!(body.lines().count(), 3);
        for (slot, cmd) in body.lines().enumerate() {
            assert!(cmd.contains(
                "positioned -12 63 7 if entity @s[distance=..7] if block ~ ~ ~ minecraft:oak_shelf"
            ));
            assert!(cmd.contains(&format!("unless items block ~ ~ ~ container.{slot} * run item replace block ~ ~ ~ container.{slot} ")));
        }
        assert!(body.contains(r#""pages":["First","Last"]"#));
    }
}
