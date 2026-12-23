//! Street-side book exchanges from the public_bookcase points in ways.jsonl.
//! A few points fall inside the rasterized walls. Anchor each cabinet to
//! the nearest usable frontage or garden edge. The little stories are fiction.
use crate::World;

struct BoxSite {
    x: i32,
    z: i32,
    face: &'static str,
    title: &'static str,
    pages: [&'static str; 2],
}

const fn site(
    x: i32,
    z: i32,
    face: &'static str,
    title: &'static str,
    first: &'static str,
    second: &'static str,
) -> BoxSite {
    BoxSite {
        x,
        z,
        face,
        title,
        pages: [first, second],
    }
}

const STOPS: &[BoxSite] = &[
    site(
        752,
        -409,
        "south",
        "The Eighth Key",
        "On the museum piano I played seven notes and ran upstairs. My brother followed me all the way to the roof without saying a word.",
        "At the very end of the boardwalk he took a deep breath and sang the last note to the Capitol.",
    ),
    site(
        788,
        -393,
        "north",
        "On the Square",
        "We agreed to go once around the Square before breakfast. We bought a bag of cheese curds and a warm loaf of bread.",
        "There are four corners to the Square. We sat on the third one for the rest of the morning.",
    ),
    site(
        624,
        -130,
        "north",
        "A Bell and a Bike",
        "My little bike bell is just one note higher than the big church bell. I found this out at noon on my first day as a courier.",
        "Now I leave five minutes early and wait on the corner. We play a duet at twelve.",
    ),
    site(
        469,
        -476,
        "east",
        "Porch Light",
        "Every evening I used to see a tiny green lamp in the upstairs window across the street. I thought a student was up late reading.",
        "Today we helped the neighbors move. The reader was a fern.",
    ),
    site(
        1073,
        -625,
        "south",
        "The Extra Chair",
        "At our house we each brought one kitchen chair. By September nobody could say where the seventh one had come from.",
        "We keep it by the door. On warm nights we take it down to the sidewalk to watch the fireflies.",
    ),
    site(
        1009,
        -1028,
        "east",
        "Sailing Lesson",
        "My grandpa taught me the points of sail with a paper boat in a puddle by the boathouse.",
        "He made the waves. I made the wind. A passing dog drank most of Lake Mendota.",
    ),
    site(
        -894,
        318,
        "east",
        "Chalk Marks",
        "I drew a crooked line on the sidewalk outside the lab and went in to finish a problem set.",
        "When I came out, someone had added two wheels, handlebars and a basket full of chalk flowers.",
    ),
    site(
        -1120,
        173,
        "north",
        "Weather Report",
        "I asked the man carrying the umbrella if he thought it would rain. He said he studied clouds for a living.",
        "We stood there looking up until the first drops hit. The umbrella was for a play. It had no cloth.",
    ),
    site(
        -1088,
        535,
        "north",
        "One More Chapter",
        "I bought a cinnamon roll on Regent and walked west to find a place to read. By the time I got to the bookstore, only the middle was left.",
        "I saved it for the last page. If you find a little sugar in the binding, that was me.",
    ),
    site(
        -880,
        634,
        "west",
        "The Blue Bicycle",
        "For weeks I fixed up an old blue bicycle after work. I got the gears right. I got the front wheel true.",
        "My daughter rode it as far as the corner, came back and asked if we could paint it yellow.",
    ),
    site(
        -905,
        781,
        "east",
        "The Missing Cup",
        "The recipe said two cups of flour. We had one. I took the measuring cup next door and came back with enough for a whole cake.",
        "We carried it over while the icing was still soft. They were waiting with a bowl of strawberries.",
    ),
    site(
        -1284,
        897,
        "south",
        "Hill Country",
        "My brother coasted down every hill with his feet sticking straight out. I took the long way around with both hands on the brakes.",
        "We always arrived at the same time. He had to go back for his hat.",
    ),
    site(
        -982,
        1270,
        "south",
        "The Long Way Home",
        "It takes eleven minutes to get home if you go straight. I timed it once.",
        "Today I counted eight rabbits, met a dog called Harold and came home with a tomato plant. Forty minutes flat.",
    ),
    site(
        -520,
        712,
        "north",
        "Night Shift",
        "I used to wave at the early bus from the hospital steps. Same driver, same thermos on the dash.",
        "My last morning on nights, she pulled over and handed me a paper cup of coffee. She knew how I took it.",
    ),
    site(
        -80,
        589,
        "north",
        "At the Crossing",
        "The little red lights started blinking. Behind me a long line of bikes came to a stop. A kid in a yellow helmet started counting cars.",
        "By the time the last one passed we were all counting out loud. Thirty-seven.",
    ),
    site(
        643,
        494,
        "east",
        "Garden Exchange",
        "A stranger gave me a packet of squash seeds in May. I put three in the ground and forgot where.",
        "By August I knew. If you walk over to the garden by the bay, please take a squash. Please take two.",
    ),
];

pub(crate) fn detail(w: &mut World) {
    let mut count = 0;
    for (i, s) in STOPS.iter().enumerate() {
        let (x, z) = (s.x, s.z);
        let y = w.ground(x, z);
        let (a, b) = match s.face {
            "west" => (-1, 0),
            "east" => (1, 0),
            "south" => (0, 1),
            _ => (0, -1),
        };
        let free = |block: &str| {
            matches!(
                block,
                "air" | "fern" | "short_grass" | "poppy" | "dandelion"
            )
        };
        if !(1..=3).all(|h| free(w.get(x, y + h, z)))
            || !(1..=2).all(|h| free(w.get(x + a, y + h, z + b)))
            || !matches!(
                w.get(x, y, z),
                "grass_block" | "moss_block" | "smooth_stone" | "stone" | "stone_bricks"
            )
        {
            eprintln!("Book exchange site blocked at {x} {y} {z}");
            continue;
        }
        let (wood, paint, roof) = match i % 5 {
            0 => ("birch", "lime_terracotta", "waxed_oxidized_cut_copper_slab"),
            1 => ("mangrove", "red_terracotta", "dark_oak_slab"),
            2 => ("oak", "blue_terracotta", "brick_slab"),
            3 => ("warped", "cyan_terracotta", "waxed_cut_copper_slab"),
            _ => ("dark_oak", "yellow_terracotta", "dark_prismarine_slab"),
        };
        w.set(x, y + 1, z, paint);
        w.reading_shelf([x, y + 2, z], s.face, wood, s.title, s.pages);
        w.set(x, y + 3, z, roof);
        w.sign(
            x + a,
            y + 1,
            z + b,
            s.face,
            ["Little Free", "Library", "", "Read a book"],
            "dark_oak",
            "white",
        );
        count += 1;
        if std::env::var_os("MADISON_PROBES").is_some() {
            eprintln!("BOOKBOX {x} {} {z} {} {}", y + 2, s.face, s.title);
        }
    }
    eprintln!("{count} book exchanges");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unique_books_and_short_readable_pages() {
        let mut titles = std::collections::BTreeSet::new();
        let mut sites = std::collections::BTreeSet::new();
        for stop in STOPS {
            assert!(sites.insert((stop.x, stop.z)));
            assert!(stop.title.len() <= 32 && titles.insert(stop.title));
            for page in stop.pages {
                assert!(!page.is_empty() && page.len() <= 180);
            }
        }
    }
}
