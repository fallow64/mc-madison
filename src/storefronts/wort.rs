//! WORT, 118 S Bedford. White block, arched rust-colored surround, painted
//! music on the street wall, small side windows and the dish above the roof.
//! https://isthmus.com/news/news/wort-fm-lays-off-staff-cites-public-funding-cuts/
//! The painted notes are a block-scale interpretation of the colorful wall.
mod studio;
use crate::World;

const PAINT: &str = "white_concrete";
const RUST: &str = "red_terracotta";
const CAP: &str = "polished_blackstone_slab";
const PANE: &str = "light_gray_stained_glass";

fn street(w: &mut World) {
    // A pair of linked notes on bands of teal, lavender and blue. Each
    // column wraps over a tread in the diagonal facade, so the painting
    // survives the view from either end of the sidewalk.
    let score = [b"vvbbttw", b"vb###tw", b"bt#t#ww", b"t##w#ww", b"ttw##ww"];
    for x in 188..=194 {
        let z = x + 403;
        for (i, line) in score.iter().enumerate() {
            let b = match line[(x - 188) as usize] {
                b'v' => "purple_terracotta",
                b'b' => "light_blue_concrete",
                b't' => "waxed_oxidized_copper",
                b'#' => "polished_blackstone",
                _ => PAINT,
            };
            w.set(x, 66 - i as i32, z, b);
        }
        w.set(x, 67, z, CAP);
    }
    for x in 194..=201 {
        let z = x + 404;
        for y in 62..=66 {
            let b = match (x, y) {
                (196, 63..=65) => "air",
                (196, 62) => "stone_bricks",
                (195..=197, 66) => "bricks",
                (195..=197, _) | (194 | 198, 63..=65) => RUST,
                (199..=200, 64..=65) => PANE,
                _ => PAINT,
            };
            w.set(x, y, z, b);
        }
        w.set(x, 67, z, if x == 196 { "brick_slab" } else { CAP });
    }
    // Light the reveal from inside the arch, clear of the alley to the
    // right and the approach through the existing tree on the left.
    // Clear both sections of the generated canopy over the old door.
    for x in 196..=197 {
        w.set(x, 65, 599, "air");
    }
    w.set(196, 65, 600, "lantern[hanging=true]");
    w.set(196, 62, 599, "smooth_stone");
    w.sign(
        197,
        64,
        600,
        "north",
        ["", "118", "S BEDFORD", ""],
        "dark_oak",
        "white",
    );
    w.inscription(
        [197.16, 66.05, 599.84],
        [-135., 0.],
        [2.4, 2.55],
        "WORT  89.9 FM",
        "#f7daad",
        true,
    );
}

// Follow the two differently angled wings down Doty. Retain a pair of
// narrow windows per room so the light is only visible at intervals.
fn returns(w: &mut World) {
    for x in 174..=201 {
        for z in 591..=614 {
            if z - x <= 404 || w.get(x, 66, z) != PAINT || w.get(x, 67, z) != "smooth_stone_slab" {
                continue;
            }
            let pane = if x + z >= 804 {
                matches!(x, 193 | 194 | 198 | 199)
            } else if x + z <= 779 {
                matches!(x, 179 | 180 | 185 | 186)
            } else {
                matches!(x, 178 | 179 | 186 | 187)
            };
            for y in 63..=65 {
                w.set(x, y, z, if pane && y >= 64 { PANE } else { PAINT });
            }
            w.set(x, 67, z, CAP);
        }
    }
}

// Low, south-facing receiver on the flat roof, with the feed set out
// from the shallow bowl. Its silhouette just clears the street parapet.
fn receiver(w: &mut World) {
    for x in 187..=189 {
        w.set(x, 67, 601, "polished_andesite_slab");
    }
    w.set(188, 67, 601, "polished_andesite");
    w.set(188, 68, 601, "andesite_wall");
    for x in 187..=189 {
        w.set(
            x,
            69,
            601,
            if x == 188 {
                "light_gray_concrete"
            } else {
                "smooth_quartz_stairs[facing=north]"
            },
        );
        w.set(x, 69, 602, "smooth_quartz_slab");
    }
    w.set(188, 70, 601, "smooth_quartz_slab");
    w.set(188, 70, 602, "end_rod[facing=south]");
}

pub(super) fn detail(w: &mut World) {
    street(w);
    returns(w);
    receiver(w);
    studio::detail(w);
}
