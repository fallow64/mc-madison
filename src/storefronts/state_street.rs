// The local east-west axis runs along State, drifting south by about
// a block every twenty metres. Frontages below are measured on ways.jsonl.
// They deliberately exclude corner returns and cross streets.
mod glazing;
mod masonry;
mod sidewalk;
mod upper;
use crate::World;
const BLACK: &str = "polished_blackstone";
const LAMP: &str = "ochre_froglight";
const RED: &str = "red_concrete";
const STONE: &str = "smooth_sandstone";
const GLASS: &str = "light_gray_stained_glass";
const AIR: &str = "air";

#[derive(Clone, Copy, PartialEq)]
enum Front {
    Stripe,
    Hood,
    Flush,
    Blade,
    Cafe,
    Pub,
    Books,
    Flowers,
}
use Front::*;

// Inclusive limits, two lines of sign copy, fascia color, treatment.
// Shop points sometimes sit well inside their building. Project them onto
// the surveyed State frontage, splitting multi-tenant buildings by bay.
type Tenant = (i32, i32, &'static str, &'static str, &'static str, Front);
const NORTH: &[Tenant] = &[
    (-308, -291, "Walgreens", "", "red", Flush),
    (-288, -282, "RAYGUN", "", "black", Blade),
    (-281, -274, "The Guild", "Gaming Lounge", "purple", Flush),
    (-273, -268, "UW Credit", "Union", "blue", Flush),
    (-267, -259, "CHIPOTLE", "Mexican Grill", "brown", Hood),
    (-258, -249, "sweetgreen", "", "green", Flush),
    (-247, -242, "jamba", "", "orange", Blade),
    (-241, -236, "Popeyes", "", "orange", Hood),
    (-235, -229, "Stop & Shop", "", "blue", Flush),
    (-227, -222, "City Bar", "", "black", Pub),
    (-221, -216, "Puregreen", "", "green", Flush),
    (-215, -207, "Target", "", "red", Flush),
    (-146, -128, "Potbelly", "Sandwich Shop", "brown", Cafe),
    (-126, -108, "Whisky Jack's", "Saloon", "black", Pub),
    (-107, -98, "QDOBA", "", "orange", Hood),
    (-86, -79, "Okashi", "", "pink", Blade),
    (-77, -70, "Taco Bell", "Cantina", "purple", Flush),
    (-69, -60, "Freedom", "Skate Shop", "black", Blade),
    (-29, -20, "The Red Shed", "", "red", Pub),
    (27, 40, "Chocolate", "Shoppe", "light_blue", Stripe),
    (71, 77, "Turtle Island", "", "cyan", Flush),
    (92, 98, "Ellipse", "Coffee & Crepes", "brown", Cafe),
    (107, 116, "Fair Trade", "Coffee House", "green", Cafe),
    (118, 123, "August", "", "black", Flush),
    (133, 140, "Badger Liquor", "", "red", Blade),
    (170, 190, "J&P", "Fresh Market", "green", Hood),
    (193, 198, "Royal Mart", "", "red", Flush),
    (199, 204, "Ru Yi", "Noodles", "orange", Blade),
    (205, 209, "Metric", "Forrest Studio", "green", Flush),
    (210, 216, "Taiwan", "Little Eats", "yellow", Hood),
    (217, 222, "Himali Chulo", "", "red", Flush),
    (223, 231, "Parthenon", "Gyros", "blue", Stripe),
    (232, 245, "Princess", "of India", "magenta", Hood),
    (247, 253, "Triangle", "Market", "red", Blade),
    (313, 326, "Noodles", "& Company", "red", Hood),
    (328, 333, "Little", "Luxuries", "purple", Hood),
    (334, 341, "Anthology", "", "black", Books),
    (342, 347, "El Aguila", "Real", "green", Stripe),
    (349, 354, "Gacha", "", "pink", Flush),
    (355, 361, "Sencha", "Tea Bar", "green", Cafe),
    (363, 372, "Goodman's", "Jewelers", "black", Blade),
    (405, 411, "Botanist", "Social", "green", Flowers),
    (412, 416, "Paul's Club", "", "black", Pub),
    (457, 469, "Ashirwad", "", "red", Hood),
    (478, 483, "SingleStitch", "", "black", Flush),
    (497, 502, "Cielo", "", "light_blue", Blade),
    (503, 511, "Michelangelos", "Coffee House", "black", Cafe),
    (513, 525, "Ian's Pizza", "on State", "red", Blade),
];
const SOUTH: &[Tenant] = &[
    (-311, -305, "Pinkus Market", "", "pink", Hood),
    (-304, -297, "Forage", "Kitchen", "green", Flush),
    (-295, -287, "Starbucks", "", "green", Cafe),
    (-285, -262, "Rally House", "", "red", Flush),
    (-254, -250, "Mochi", "", "pink", Stripe),
    (-249, -245, "Studs", "", "yellow", Flush),
    (-241, -236, "Mediterranean", "Cafe", "blue", Cafe),
    (-235, -230, "Sunshine", "Daydream", "purple", Blade),
    (-229, -223, "Rising Sons", "Deli", "green", Hood),
    (-222, -217, "Poke Plus", "", "orange", Stripe),
    (-216, -204, "STATE STREET", "BRATS", "red", Pub),
    (-182, -171, "Colectivo", "Coffee", "cyan", Cafe),
    (-170, -162, "Raising", "Cane's", "red", Blade),
    (-160, -149, "MOOYAH", "Burgers", "red", Flush),
    (-148, -142, "Pink Heifer", "BBQ Saloon", "pink", Blade),
    (-141, -133, "Conrad's", "Grill", "black", Hood),
    (-132, -126, "So Gong Dong", "", "red", Stripe),
    (-124, -115, "Naf Naf", "Grill", "orange", Hood),
    (-113, -106, "European Wax", "Center", "red", Flush),
    (-105, -100, "Jimmy John's", "", "black", Blade),
    (-99, -91, "Monday's", "", "green", Pub),
    (-90, -84, "Pricked", "Piercing", "black", Flush),
    (-83, -76, "Wake n", "Bakery", "pink", Stripe),
    (-60, -54, "Dank 1848", "", "green", Flush),
    (-53, -47, "Puffin Pass", "", "black", Blade),
    (-46, -42, "Chen's", "Noodles", "red", Stripe),
    (-41, -28, "Stop & Shop", "", "blue", Hood),
    (-5, -1, "Jersey Mike's", "Subs", "blue", Hood),
    (42, 49, "D.P. Dough", "", "red", Blade),
    (51, 61, "Hawk's", "Bar & Grill", "black", Pub),
    (62, 71, "Izakaya", "Kuroyama", "red", Hood),
    (80, 90, "LeC's", "Patisserie", "pink", Stripe),
    (91, 99, "Mimosa", "Books & Gifts", "purple", Books),
    (161, 174, "Double Tap", "", "black", Pub),
    (178, 192, "RAGSTOCK", "", "red", Blade),
    (194, 202, "The Soap", "Opera", "red", Flush),
    (204, 209, "Mackesey's", "Irish Pub", "green", Pub),
    (218, 227, "Little Sweet", "", "pink", Stripe),
    (229, 239, "Jazzman", "& Duet", "black", Hood),
    (451, 460, "Red Square", "Flowers", "red", Flowers),
    (474, 487, "Wisconsin", "Cheese Mart", "yellow", Stripe),
    (499, 508, "High Crowd", "Cafe", "green", Cafe),
    (510, 519, "Pinebox", "", "black", Flush),
    (524, 530, "Clary's", "Popcorn", "red", Stripe),
    (531, 540, "Teddywedgers", "", "green", Hood),
];

fn door(w: &mut World, x: i32, y: i32, z: i32, face: &str, wood: &str, hinge: &str) {
    for (h, half) in [(1, "lower"), (2, "upper")] {
        w.set(
            x,
            y + h,
            z,
            &format!("{wood}_door[facing={face},half={half},hinge={hinge}]"),
        );
    }
}

fn cafe_table(w: &mut World, x: i32, z: i32, color: &str) {
    let y = w.ground(x, z);
    for a in -1..=1 {
        for b in -1..=1 {
            if w.ground(x + a, z + b) != y || !(1..=4).all(|h| w.get(x + a, y + h, z + b) == AIR) {
                return;
            }
        }
    }
    for (a, dir) in [(-1, "west"), (1, "east")] {
        w.set(x + a, y + 1, z, &format!("spruce_stairs[facing={dir}]"));
    }
    w.set(x, y + 1, z, "spruce_planks");
    let cloth = match color {
        "red" => "red_wool",
        "blue" => "blue_wool",
        "green" => "green_wool",
        "cyan" => "cyan_wool",
        "black" => "black_wool",
        _ => "brown_wool",
    };
    w.set(x, y + 2, z, "barrier");
    let mut m = w.model(x, y + 1, z, 0., 1.);
    m.put("spruce_planks", [0., 1.75, 0.], [0.1, 1.5, 0.1]);
    // Shorter outer panels clip the four corners of the parasol.
    for i in -2i32..=2 {
        let width = if i.abs() == 2 { 1.72 } else { 2.76 };
        m.angled(
            cloth,
            [i as f32 * 0.55, 2.62 - 0.105 * i.abs() as f32, 0.],
            [0.565, 0.11, width],
            0.,
            -0.19 * i.signum() as f32,
        );
    }
    m.put("spruce_planks", [0., 2.71, 0.], [0.14, 0.12, 0.14]);
}

// The generic building pass sometimes puts a shelf right across the threshold.
// Its other furniture, partition walls and ceiling lights stay in place.
fn fit_out(
    w: &mut World,
    d: i32,
    (x, y, z): (i32, i32, i32),
    offset: i32,
    name: &str,
    style: Front,
) {
    let a = offset.abs();
    let book = matches!(name, "Anthology" | "Mimosa" | "Little");
    let food = matches!(style, Cafe | Pub)
        || matches!(
            name,
            "Chocolate"
                | "Parthenon"
                | "Ian's Pizza"
                | "LeC's"
                | "Little Sweet"
                | "Clary's"
                | "Teddywedgers"
        );
    if !(book || food || style == Flowers || matches!(name, "The Soap" | "Wisconsin" | "J&P"))
        || name == "STATE STREET"
    {
        return;
    }
    for depth in 2..=5 {
        let back = z - d * depth;
        // Some stores have a floor one metre above the sidewalk datum.
        let floor = y + i32::from(w.get(x, y + 1, back) == "smooth_stone");
        if !matches!(
            w.get(x, floor, back),
            "smooth_stone" | "oak_planks" | "sea_lantern" | LAMP
        ) {
            break;
        }
        let lower = w.get(x, floor + 1, back);
        let upper = w.get(x, floor + 2, back);
        if !matches!(lower, AIR | "bookshelf" | "stripped_spruce_wood")
            || !matches!(upper, AIR | "potted_fern" | "potted_azalea_bush")
        {
            break;
        }
        if a == 0 {
            if depth <= 3 && lower != AIR {
                w.set(x, floor + 1, back, AIR);
                w.set(x, floor + 2, back, AIR);
            }
            if depth == 2 && floor > y && matches!(name, "Fair Trade" | "Ian's Pizza") {
                // Start the climb past the lintel, with a full level landing.
                w.set(
                    x,
                    floor,
                    back,
                    if d > 0 {
                        "polished_andesite_stairs[facing=north]"
                    } else {
                        "polished_andesite_stairs[facing=south]"
                    },
                );
            }
            continue;
        }
        // Leave a cross aisle behind the windows and a three-wide path in.
        if depth < 3 || a < 2 || lower != AIR || upper != AIR {
            continue;
        }
        let (base, top) = if book && depth == 4 {
            (
                "bookshelf",
                if a % 3 == 0 {
                    "lantern"
                } else if name == "Mimosa" {
                    "bookshelf"
                } else {
                    "decorated_pot"
                },
            )
        } else if food && offset * d == -2 {
            // Only put chairs around a table that fits in the same room.
            if depth == 3
                && (w.get(x, floor + 1, z - 4 * d) != AIR
                    || w.get(x, floor + 2, z - 4 * d) != AIR
                    || w.get(x, floor, z - 4 * d) == AIR)
            {
                break;
            }
            if depth == 5 && w.get(x, floor + 1, z - 4 * d) != "stripped_dark_oak_wood" {
                break;
            }
            match depth {
                3 => (
                    if d > 0 {
                        "spruce_stairs[facing=south]"
                    } else {
                        "spruce_stairs[facing=north]"
                    },
                    AIR,
                ),
                4 => ("stripped_dark_oak_wood", "lantern"),
                _ => (
                    if d > 0 {
                        "spruce_stairs[facing=north]"
                    } else {
                        "spruce_stairs[facing=south]"
                    },
                    AIR,
                ),
            }
        } else if depth == 5 && (!food || offset * d > 0) {
            match name {
                "Chocolate" => (
                    if a % 3 == 0 {
                        "black_concrete"
                    } else {
                        "white_concrete"
                    },
                    ["pink_carpet", "lime_carpet", "brown_carpet"][a as usize % 3],
                ),
                "The Soap" => (
                    "mangrove_planks",
                    [
                        "pink_candle[candles=3]",
                        "white_candle[candles=4]",
                        "light_blue_candle[candles=2]",
                    ][a as usize % 3],
                ),
                "Wisconsin" => ("barrel[facing=up]", "yellow_terracotta"),
                "J&P" => (
                    "barrel[facing=up]",
                    if a % 2 == 0 { "melon" } else { "pumpkin" },
                ),
                "Parthenon" | "Ian's Pizza" if a == 3 => (
                    if d > 0 {
                        "smoker[facing=south]"
                    } else {
                        "smoker[facing=north]"
                    },
                    "polished_andesite_slab",
                ),
                "Parthenon" | "Ian's Pizza" => (
                    "smooth_quartz",
                    if a == 2 {
                        "lantern"
                    } else {
                        "heavy_weighted_pressure_plate"
                    },
                ),
                _ if style == Flowers => (
                    "moss_block",
                    if a % 2 == 0 {
                        "potted_allium"
                    } else {
                        "potted_oxeye_daisy"
                    },
                ),
                _ if style == Pub => (
                    "dark_oak_planks",
                    if a % 2 == 0 {
                        "brewing_stand"
                    } else {
                        "lantern"
                    },
                ),
                _ if food => (
                    "stripped_spruce_wood",
                    if a == 2 {
                        "lantern"
                    } else if a % 2 == 1 {
                        "cake"
                    } else {
                        "flower_pot"
                    },
                ),
                _ => continue,
            }
        } else {
            continue;
        };
        w.set(x, floor + 1, back, base);
        w.set(x, floor + 2, back, top);
    }
}

fn shop(w: &mut World, d: i32, (l, r, name, sub, color, style): Tenant) {
    let mid = (l + r) / 2;
    let face = if d > 0 { "south" } else { "north" };
    let tone = format!("{color}_concrete");

    let wood = if name == "The Soap" {
        "mangrove"
    } else if matches!(name, "Colectivo" | "Fair Trade" | "Anthology") {
        "oak"
    } else if matches!(style, Pub | Books | Cafe) {
        "dark_oak"
    } else {
        "oak"
    };
    let frame = if name == "The Soap" {
        "mangrove_planks"
    } else if wood == "oak" {
        BLACK
    } else {
        "dark_oak_planks"
    };
    let mut front = vec![];
    for x in l..=r {
        let road = -235 + (x + 10).div_euclid(20);
        // Find the shell itself. Shelter roofs, lamps, projecting window sills,
        // and the previous entrance canopy are all closer to the road.
        let setback = if l == -5 && d == -1 { 19 } else { 14 };
        for distance in 7..=setback {
            let z = road - d * distance;
            let y = w.ground(x, z);
            if (1..=3).all(|h| {
                let b = w.get(x, y + h, z);
                b != AIR
                    && !["slab", "stairs", "fence", "wall", "bars", "trapdoor"]
                        .iter()
                        .any(|s| b.contains(s))
            }) && (1..=2).any(|h| w.get(x, y + h, z - d) == AIR)
            {
                front.push((x, y, z));
                break;
            }
        }
    }
    let Some(&(entry, y0, z0)) = front.iter().min_by_key(|&&(x, _, _)| (x - mid).abs()) else {
        return;
    };
    if front.len() < 3 {
        return;
    }
    masonry::dress(w, d, &front, name);
    let awning = matches!(style, Stripe | Cafe | Hood | Books | Flowers)
        && !matches!(name, "Fair Trade" | "Colectivo");
    let blade = matches!(style, Blade | Pub);
    let double = matches!(name, "The Soap" | "Colectivo" | "Ian's Pizza")
        && front.contains(&(entry + 1, y0, z0));
    for &(x, y, z) in &front {
        let paired = double && x == entry + 1;
        let door_bay = x == entry || paired;
        let pier = !door_bay && (x == l || x == r || (x - entry).abs() % 5 == 0);
        let out = z + d;
        w.set(x, y, z, "polished_andesite");
        if door_bay {
            door(
                w,
                x,
                y,
                z,
                face,
                wood,
                if double && paired == (d < 0) {
                    "right"
                } else {
                    "left"
                },
            );
            for h in 1..=2 {
                w.set(x, y + h, z - d, AIR);
                w.set(x, y + h, out, AIR);
            }
            w.set(x, y, z - d, "smooth_stone");
            w.set(x, y + 3, z, LAMP);
        } else {
            // Keep solid jambs beside both door leaves and at steps in
            // the facade. Recess the intervening panes over their plinth.
            let clear = matches!(
                name,
                "Colectivo" | "Fair Trade" | "The Soap" | "Anthology" | "Chocolate"
            );
            let recessed = [x - 1, x + 1]
                .into_iter()
                .all(|u| u != entry && !(double && u == entry + 1) && front.contains(&(u, y, z)));
            let glazing = match (clear, recessed) {
                _ if pier => frame,
                (true, true) => "glass_pane[east=true,west=true]",
                (false, true) => "light_gray_stained_glass_pane[east=true,west=true]",
                (true, false) => "glass",
                (false, false) => GLASS,
            };
            for h in 1..=2 {
                w.set(x, y + h, z, glazing);
            }
            w.set(
                x,
                y + 3,
                z,
                if pier {
                    frame
                } else if awning {
                    tone.as_str()
                } else {
                    frame
                },
            );
            if !pier && w.get(x, y + 1, z - d) == AIR && w.get(x, y + 2, z - d) == AIR {
                let display = match style {
                    _ if name == "Parthenon" => "smooth_quartz",
                    _ if name == "The Soap" => "mangrove_planks",
                    _ if name == "Chocolate" => "white_concrete",
                    _ if name == "Anthology" => "chiseled_bookshelf[facing=south]",
                    Blade if name == "Pink Heifer" => BLACK,
                    Books => "bookshelf",
                    Pub if d < 0 => "barrel[facing=north]",
                    Pub => "barrel[facing=south]",
                    Cafe | Stripe => "birch_slab[type=top]",
                    Flowers => "moss_block",
                    _ => "smooth_quartz_slab[type=top]",
                };
                w.set(x, y + 1, z - d, display);
                if name == "The Soap" {
                    w.set(
                        x,
                        y + 2,
                        z - d,
                        [
                            "pink_candle[candles=3]",
                            "flower_pot",
                            "potted_lily_of_the_valley",
                        ][x.rem_euclid(3) as usize],
                    );
                } else if name == "Chocolate" {
                    w.set(
                        x,
                        y + 2,
                        z - d,
                        ["pink_carpet", "white_carpet", "brown_carpet", "lime_carpet"]
                            [x.rem_euclid(4) as usize],
                    );
                } else if name == "Pink Heifer" {
                    // Warm orange walls and pendant lamps over a black counter.
                    w.set(x, y + 3, z - d, "orange_terracotta");
                    if (x - entry).abs() == 2 {
                        w.set(x, y + 2, z - d, "lantern[hanging=true]");
                    }
                }
                glazing::window(w, (x, y, z), d, name, style, x - entry);
            }
        }
        fit_out(
            w,
            d,
            (x, y, z),
            if paired { 0 } else { x - entry },
            name,
            style,
        );
        // Keep transoms clear and drop the valance half a step below the fascia.
        if awning {
            let stripe = (style == Stripe || name == "Michelangelos") && (x - l) % 2 == 1;
            // The carpet rests on the sign's top slab. A stair behind
            // the canvas supports the overhang at each masonry pier.
            let cloth = if stripe {
                "white"
            } else if name == "Parthenon" && (x - entry).abs() == 1 {
                "light_blue"
            } else {
                color
            };
            w.set(x, y + 4, out, &format!("{cloth}_wool"));
            w.set(x, y + 4, out + d, &format!("{cloth}_carpet"));
            if pier {
                let back = if d > 0 { "north" } else { "south" };
                w.set(
                    x,
                    y + 3,
                    out,
                    &format!("polished_blackstone_stairs[facing={back},half=top]"),
                );
            }
            w.set(
                x,
                y + 3,
                out + d,
                if stripe {
                    "smooth_quartz_slab[type=top]"
                } else {
                    match color {
                        "red" | "pink" => "mangrove_slab[type=top]",
                        "green" | "cyan" | "blue" | "light_blue" => {
                            "dark_prismarine_slab[type=top]"
                        }
                        "orange" | "yellow" => "acacia_slab[type=top]",
                        "brown" => "dark_oak_slab[type=top]",
                        _ => "polished_blackstone_slab[type=top]",
                    }
                },
            );
        } else {
            let fascia = match name {
                "The Soap" | "Fair Trade" => STONE,
                "Colectivo" => BLACK,
                _ => &tone,
            };
            w.set(x, y + 3, out, fascia);
            w.set(
                x,
                y + 4,
                out,
                if blade || matches!(name, "Fair Trade" | "Colectivo") {
                    "polished_blackstone_slab"
                } else {
                    "smooth_quartz_slab"
                },
            );
            if name == "Colectivo" && w.get(x, y + 4, out + d) == AIR {
                w.set(
                    x,
                    y + 4,
                    out + d,
                    if (x - l) % 3 == 0 {
                        "polished_blackstone_slab"
                    } else {
                        "light_gray_stained_glass"
                    },
                );
            }
        }
        if pier
            && !door_bay
            && (x - entry).abs() > 1
            && w.get(x, y + 1, out) == AIR
            && w.get(x, y + 2, out) == AIR
            && (style == Flowers || style == Cafe || style == Pub)
        {
            if w.get(x, y, out) == AIR && w.get(x, y - 1, out) != AIR {
                w.set(x, y, out, "dark_oak_fence");
            }
            w.set(x, y + 1, out, "barrel[facing=up]");
            w.set(
                x,
                y + 2,
                out,
                if style == Flowers {
                    "potted_red_tulip"
                } else {
                    "flowering_azalea"
                },
            );
        }
    }
    // Visit Madison exterior photos (Fair Trade, Colectivo, Parthenon),
    // Badger Herald's Soap Opera storefront, Anthology's card window,
    // Michelangelo's own patio photo and the Madison Commons scoop cases.
    // Fit the type to a single uninterrupted plane, even on stepped shells.
    let title = format!("{name} {sub}");
    let caption = match name {
        "Fair Trade" => "FAIR TRADE COFFEE HOUSE",
        "Colectivo" => "COLECTIVO",
        "The Soap" => "THE SOAP OPERA",
        "Anthology" => "ANTHOLOGY",
        "Michelangelos" => "Michelangelo's COFFEE",
        "Chocolate" => "Chocolate Shoppe Ice Cream",
        "Parthenon" => "PARTHENON GYROS",
        "Ian's Pizza" => "Ian's PIZZA ON STATE",
        "Chen's" | "J&P" | "Walgreens" => "",
        _ => title.trim(),
    };
    let run = front
        .chunk_by(|a, b| a.0 + 1 == b.0 && a.1 == b.1 && a.2 == b.2)
        .max_by_key(|part| part.len())
        .unwrap();
    if !caption.is_empty() && run.len() >= 3 {
        let (start, y, z) = run[0];
        let width = run.len() as f64;
        let light = matches!(name, "The Soap" | "Fair Trade")
            || (!awning && matches!(color, "yellow" | "pink" | "light_blue"));
        if awning {
            for &(x, _, _) in run {
                w.set(
                    x,
                    y + 3,
                    z + 2 * d,
                    match color {
                        "blue" | "green" | "cyan" => "dark_prismarine_slab[type=top]",
                        "red" | "magenta" => "mangrove_slab[type=top]",
                        "brown" | "orange" => "dark_oak_slab[type=top]",
                        _ => "polished_blackstone_slab[type=top]",
                    },
                );
            }
        }
        let distance = if awning { 2.54 } else { 1.54 };
        let mut paint = |line: &str, height: f64, scale: f32| {
            w.inscription(
                [
                    start as f64 + width / 2.,
                    y as f64 + height,
                    z as f64 + 0.5 + distance * d as f64,
                ],
                [if d > 0 { 0. } else { 180. }, 0.],
                [
                    scale.min((width as f32 - 0.3) / (0.17 * line.len() as f32)),
                    scale,
                ],
                line,
                if light { "#321F20" } else { "#FFF7E6" },
                false,
            );
        };
        if name == "Fair Trade" && width < 7. {
            paint("FAIR TRADE", 3.51, 1.8);
            paint("COFFEE HOUSE", 3.06, 1.55);
        } else if awning {
            paint(caption, 3.54, 1.65);
        } else if width < 8. && !sub.is_empty() && caption == title {
            paint(name, 3.45, 2.);
            paint(sub, 3.04, 1.5);
        } else {
            paint(caption, 3.1, 2.85);
        }
    } else {
        // Keep the lettering beside the street tree and clear of the shelter.
        let sign_x = match name {
            "Chen's" => entry + 1,
            "J&P" => entry - 3,
            _ => entry,
        };
        let mut sign_z = z0 + 2 * d;
        if awning {
            // Give the wall sign a full-height mounting block.
            w.set(sign_x, y0 + 3, sign_z, &tone);
            sign_z += d;
        } else if name == "Walgreens" {
            // The recessed door sits two blocks behind the red storefront.
            w.set(entry, y0 + 3, sign_z, BLACK);
            sign_z += d;
            w.set(entry, y0 + 3, sign_z, &tone);
            w.set(entry, y0 + 4, sign_z, "smooth_quartz_slab");
            sign_z += d;
        }
        w.sign(
            sign_x,
            y0 + 3,
            sign_z,
            face,
            ["", name, sub, ""],
            "dark_oak",
            "white",
        );
    }
    if blade {
        let x = entry + if r - entry >= 3 { 2 } else { -2 };
        if let Some(&(_, y, z)) = front.iter().find(|p| p.0 == x) {
            // Reach past the stepped oak cornice on Goodman's west side.
            let tip = if name == "Goodman's" { 4 } else { 3 };
            for u in 1..=tip {
                w.set(x, y + 5, z + d * u, "polished_blackstone_slab")
            }
            for u in tip - 1..=tip {
                w.set(x, y + 4, z + d * u, if u < tip { LAMP } else { &tone })
            }
            if name == "Ian's Pizza" {
                // Red cap and white lettering on the dark projecting box.
                w.set(x, y + 5, z + 3 * d, RED);
                w.set(x, y + 4, z + 3 * d, BLACK);
                for (a, yaw) in [(-1., 90.), (1., -90.)] {
                    w.inscription(
                        [
                            x as f64 + 0.5 + 0.54 * a,
                            y as f64 + 4.05,
                            (z + 3 * d) as f64 + 0.5,
                        ],
                        [yaw, 0.],
                        [0.8, 1.1],
                        "Ian's\nPIZZA\nON STATE",
                        "#EBFAFF",
                        true,
                    );
                }
            } else {
                for (a, side) in [(-1, "west"), (1, "east")] {
                    w.sign(
                        x + a,
                        y + 4,
                        z + tip * d,
                        side,
                        ["", name, sub, ""],
                        "dark_oak",
                        "white",
                    );
                }
            }
        }
    }
    sidewalk::display(w, &front, entry, d, name);
    if (style == Cafe && name != "Colectivo") || name == "STATE STREET" || name == "Hawk's" {
        for delta in [-3, 3] {
            if (l..=r).contains(&(entry + delta)) {
                cafe_table(w, entry + delta, z0 + 4 * d, color);
            }
        }
    }
}

// The half-timbered beer hall and its red patio at 603 State.
fn brats(w: &mut World) {
    let y = w.ground(-210, -236);
    for x in -215_i32..=-204 {
        let bay = (x + 215) % 4;
        let peak = 2 - (bay - 2).abs();
        for h in 4..=8 {
            let block = match (bay, h) {
                (0, _) | (_, 4 | 8) => "dark_oak_wood",
                (_, 5..=6) => "gray_stained_glass",
                _ => "bricks",
            };
            w.set(x, y + h, -235, block);
        }
        w.set(x, y + 8, -236, "dark_oak_stairs[facing=south,half=top]");
        for h in 0..=peak {
            w.set(
                x,
                y + 9 + h,
                -235,
                if h == peak {
                    "dark_oak_wood"
                } else {
                    "white_terracotta"
                },
            );
        }
        let edge = match bay {
            1 => "deepslate_tile_stairs[facing=east]",
            3 => "deepslate_tile_stairs[facing=west]",
            _ => "deepslate_tile_slab",
        };
        for z in -236..=-233 {
            w.set(x, y + 9 + peak, z, edge);
        }
        if bay == 0 && !(-212..=-208).contains(&x) {
            w.banner(
                x,
                y + 7,
                -236,
                "north",
                "red",
                &[
                    ("triangle_bottom", "white"),
                    ("half_horizontal", "red"),
                    ("stripe_left", "white"),
                    ("stripe_right", "white"),
                    ("border", "red"),
                ],
            );
        }
    }
    // Five two-metre letters on the lintel facing the pedestrian mall.
    let letters: [&[(&str, &str)]; 5] = [
        &[("border", "white"), ("stripe_middle", "white")],
        &[
            ("stripe_right", "white"),
            ("half_horizontal_bottom", "red"),
            ("stripe_downright", "white"),
            ("stripe_top", "white"),
            ("stripe_left", "white"),
            ("stripe_middle", "white"),
        ],
        &[
            ("stripe_left", "white"),
            ("stripe_right", "white"),
            ("stripe_top", "white"),
            ("stripe_middle", "white"),
        ],
        &[("stripe_center", "white"), ("stripe_top", "white")],
        &[
            ("stripe_downright", "white"),
            ("stripe_top", "white"),
            ("stripe_bottom", "white"),
        ],
    ];
    for (i, patterns) in letters.iter().enumerate() {
        let x = -212 + i as i32;
        w.set(x, y + 7, -235, RED);
        w.set(x, y + 6, -235, RED);
        w.banner(x, y + 7, -236, "north", "red", patterns);
    }
}

// Both faces read downwards. Vanilla loom layers let one letter occupy
// two metres instead of making the entire blade twice its actual height.
fn orpheum(w: &mut World) {
    let y = w.ground(378, -222);
    for x in 373..=383 {
        let a = (x - 378_i32).abs();
        for h in 1..=11 {
            let block = match (a, h) {
                (5, 1 | 10) => "chiseled_sandstone",
                (5 | 2, _) => "cut_sandstone",
                (0, 1..=2) => AIR,
                (0..=1, 1..=3) => "black_stained_glass",
                (4, 1..=2) => BLACK,
                (3, 6..=8) => "gray_stained_glass",
                (_, 10) => "chiseled_sandstone",
                _ => STONE,
            };
            w.set(x, y + h, -223, block);
        }
        if a <= 1 {
            w.set(x, y, -223, "smooth_stone");
            for h in 1..=2 {
                w.set(x, y + h, -224, AIR)
            }
            if a == 1 {
                door(
                    w,
                    x,
                    y,
                    -223,
                    "south",
                    "oak",
                    if x < 378 { "left" } else { "right" },
                )
            }
        }
        if a == 5 || a == 2 {
            for h in 6..=9 {
                w.set(x, y + h, -222, "sandstone_wall")
            }
        }
        w.set(
            x,
            y + 10,
            -222,
            "smooth_sandstone_stairs[facing=north,half=top]",
        );
        w.set(x, y + 11, -222, "smooth_sandstone_slab");
        // Box marquee, with a row of recessed bulbs beneath the readerboard.
        for z in -222..=-219 {
            let rim = a == 5 || z == -219;
            w.set(
                x,
                y + 3,
                z,
                if rim {
                    "mangrove_slab[type=top]"
                } else if (x + z) % 2 == 0 {
                    LAMP
                } else {
                    "smooth_quartz"
                },
            );
            w.set(
                x,
                y + 4,
                z,
                if rim && a == 5 && z == -219 {
                    RED
                } else {
                    "pearlescent_froglight"
                },
            );
            w.set(x, y + 5, z, if rim { RED } else { "nether_bricks" });
        }
    }
    for (x, msg) in [(375, "MADISON"), (378, "O R P H E U M"), (381, "WISCONSIN")] {
        w.sign(x, y + 4, -218, "south", ["", msg, "", ""], "birch", "black");
    }
    for (x, face) in [(372, "west"), (384, "east")] {
        w.sign(
            x,
            y + 4,
            -220,
            face,
            ["", "ORPHEUM", "THEATRE", ""],
            "birch",
            "black",
        );
    }
    for a in [-1, 1] {
        for i in 0..=4 {
            w.set(
                378 + a * i,
                y + 14 - i,
                -223,
                "iron_bars[east=true,west=true]",
            );
            w.set(378 + a * i, y + 11, -223, BLACK);
        }
    }
    for h in 6..=20 {
        for z in -221..=-219 {
            w.set(
                378,
                y + h,
                z,
                if z == -220 && h % 2 == 0 { LAMP } else { RED },
            );
        }
        if h % 4 == 2 {
            w.set(378, y + h, -218, "gold_block")
        }
    }
    w.set(378, y + 21, -220, "mangrove_slab");
    for z in -226..=-222 {
        w.set(378, y + 13, z, BLACK);
        w.set(378, y + 12, z, "iron_bars[north=true,south=true]");
        if z < -222 {
            for h in 9..=11 {
                w.set(378, y + h, z, BLACK)
            }
        }
    }
    let letters: [&[(&str, &str)]; 7] = [
        &[("border", "white")],
        &[
            ("stripe_right", "white"),
            ("half_horizontal_bottom", "red"),
            ("stripe_downright", "white"),
            ("stripe_middle", "white"),
            ("stripe_top", "white"),
            ("stripe_left", "white"),
        ],
        &[
            ("stripe_right", "white"),
            ("half_horizontal_bottom", "red"),
            ("stripe_middle", "white"),
            ("stripe_top", "white"),
            ("stripe_left", "white"),
        ],
        &[
            ("stripe_left", "white"),
            ("stripe_right", "white"),
            ("stripe_middle", "white"),
        ],
        &[
            ("stripe_left", "white"),
            ("stripe_top", "white"),
            ("stripe_middle", "white"),
            ("stripe_bottom", "white"),
        ],
        &[
            ("stripe_left", "white"),
            ("stripe_right", "white"),
            ("stripe_bottom", "white"),
        ],
        &[
            ("triangle_top", "white"),
            ("half_horizontal_bottom", "red"),
            ("stripe_left", "white"),
            ("stripe_right", "white"),
        ],
    ];
    // The two broad faces read NEW, then O through M from top to bottom.
    for (x, face) in [(377, "west"), (379, "east")] {
        w.sign(
            x,
            y + 20,
            -220,
            face,
            ["", "NEW", "", ""],
            "mangrove",
            "white",
        );
        for (i, patterns) in letters.iter().enumerate() {
            w.banner(x, y + 19 - 2 * i as i32, -220, face, "red", patterns);
        }
    }
}

fn overture(w: &mut World) {
    let y = w.ground(411, -206);
    // The older stone entrance turns around Fairchild at the east end.
    // Walk the surveyed State Street wall through the changes in setback.
    for x in 309..=417 {
        let z = match x {
            309..=321 => -209,
            322..=329 => -210,
            330..=402 => (-208.56 + (x as f64 - 329.83) * 0.05064).ceil() as i32,
            _ => (-205.26 + (x as f64 - 402.12) * 0.05).ceil() as i32,
        };
        let g = w.ground(x, z);
        let old = x >= 403;
        let lobby = (381..=390).contains(&x) || x <= 328;
        let max_h = if old {
            10
        } else if lobby && x >= 381 {
            18
        } else {
            11
        };
        let bay = if old { (x - 403) % 5 } else { (x - 309) % 4 };
        let entry = matches!(x, 322 | 323 | 385 | 386 | 410 | 411);
        for h in 1..=max_h {
            let block = if old {
                match (bay, h) {
                    (0, _) => "cut_sandstone",
                    (_, 4 | 5) => STONE,
                    (_, 9 | 10) => "smooth_sandstone",
                    (1 | 4, 8) => "chiseled_sandstone",
                    _ => "gray_stained_glass",
                }
            } else if lobby {
                if h == max_h {
                    "smooth_quartz"
                } else if bay == 0 {
                    "cyan_terracotta"
                } else {
                    "light_blue_stained_glass"
                }
            } else if h == 4 || h >= 9 || bay == 0 {
                "smooth_quartz"
            } else if h <= 3 && x < 365 {
                "white_concrete"
            } else {
                GLASS
            };
            w.set(x, g + h, z, block);
            if lobby && h % 4 == 0 && h < max_h {
                w.set(x, g + h, z - 1, "smooth_stone_slab[type=top]");
            }
        }
        if entry {
            w.set(x, g, z, "smooth_stone");
            for h in 1..=2 {
                w.set(x, g + h, z + 1, AIR)
            }
            door(
                w,
                x,
                g,
                z,
                "north",
                "dark_oak",
                if matches!(x, 322 | 385 | 410) {
                    "right"
                } else {
                    "left"
                },
            );
            w.set(x, g + 3, z, LAMP);
        }
        if old {
            w.set(
                x,
                g + 9,
                z - 1,
                "smooth_sandstone_stairs[facing=south,half=top]",
            );
            for i in 0..=4 {
                w.set(x, g + 10 + i, z + i, "deepslate_tile_stairs[facing=south]")
            }
            if bay == 0 {
                w.set(x, g + 4, z - 1, "waxed_oxidized_cut_copper_slab");
                w.set(x, g + 3, z - 1, "lantern[hanging=true]");
            }
        }
        if matches!(x, 322 | 385 | 410) {
            let title = match x {
                322 => "MMoCA",
                385 => "Overture Hall",
                _ => "OVERTURE",
            };
            w.sign(
                x,
                g + 3,
                z - 1,
                "north",
                ["", title, if x == 410 { "Center for Arts" } else { "" }, ""],
                "dark_oak",
                "white",
            );
        }
        if matches!(x, 339 | 350 | 361 | 372 | 396) {
            for h in 2..=4 {
                w.set(x, g + h, z - 1, BLACK)
            }
            let color = match x {
                339 => "magenta",
                350 => "cyan",
                361 => "red",
                372 => "orange",
                _ => "purple",
            };
            w.banner(
                x,
                g + 4,
                z - 2,
                "north",
                color,
                &[
                    ("circle", "white"),
                    ("stripe_downright", color),
                    ("border", color),
                ],
            );
        }
    }
    // Cylindrical skylight over the rotunda, centred on the lidar crown.
    for a in -6_i32..=6 {
        for b in -6_i32..=6 {
            let q = a * a + b * b;
            if q > 34 {
                continue;
            }
            let rim = q >= 23;
            for h in 15..=23 {
                let block = if h == 15 {
                    "smooth_quartz"
                } else if rim && (a == 0 || b == 0 || a.abs() == b.abs() || h == 22) {
                    "polished_andesite"
                } else if rim || h == 23 {
                    "light_blue_stained_glass"
                } else {
                    AIR
                };
                w.set(416 + a, y + h, -190 + b, block);
            }
        }
    }
    for h in 23..=29 {
        w.set(416, y + h, -190, "iron_bars")
    }
    for a in 1..=4 {
        w.set(
            416 + a,
            y + 29,
            -190,
            if a < 3 { "blue_concrete" } else { RED },
        );
        w.set(416 + a, y + 28, -190, "white_concrete");
        w.set(416 + a, y + 27, -190, RED);
    }
}

pub fn detail(w: &mut World) {
    for (d, tenants) in [(1, NORTH), (-1, SOUTH)] {
        for &tenant in tenants {
            shop(w, d, tenant)
        }
    }
    upper::detail(w);
    brats(w);
    orpheum(w);
    overture(w);
}
