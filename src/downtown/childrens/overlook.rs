//! Roof route to Capitol Point. The designers describe a tamarack tunnel
//! between gardens. Use narrow trunks on alternating sides of the walk.
//! https://www.rasmith.com/projects/madison-childrens-museum-parents-magazine-top-5-u-s-childrens-museums/
use super::*;

const NEEDLES: &str = "spruce_leaves[persistent=true]";
const TIPS: &str = "birch_leaves[persistent=true]";
const DECK: &str = "spruce_planks";

pub(super) fn detail(w: &mut World) {
    // Protect the ladder hatch by the door. Leave the south face of the
    // ladder open, beside the two-wide passage from the stairs.
    w.set(746, 91, -446, "yellow_stained_glass");
    w.set(746, 92, -446, "oak_fence");
    w.sign(
        745,
        92,
        -446,
        "south",
        ["Down", "↓", "Exhibits", ""],
        "dark_oak",
        "white",
    );

    // Young trees meet over the packed-mud path. Leave the lower canopy
    // clear of the acorn climber at the pond end and the glass parapet.
    for (i, (x, z, inward)) in [
        (744, -435, 1),
        (748, -433, -1),
        (743, -431, 1),
        (747, -429, -1),
        (742, -427, 1),
        (746, -425, -1),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 95 + (i % 2) as i32;
        w.set(x, 90, z, "rooted_dirt");
        post(w, x, z, 91, y, "spruce_log");
        w.set(x + inward, y, z, "spruce_log[axis=x]");
        for u in -1i32..=3 {
            for d in -2i32..=2 {
                let radius = (u - 1).pow(2) + d * d;
                if radius > 5 {
                    continue;
                }
                for h in 0..=2 {
                    if radius + h * h > 5 {
                        continue;
                    }
                    let a = x + inward * u;
                    let b = z + d;
                    if w.get(a, y + h, b) == AIR {
                        w.set(
                            a,
                            y + h,
                            b,
                            if (a + b + h).rem_euclid(4) == 0 {
                                TIPS
                            } else {
                                NEEDLES
                            },
                        );
                    }
                }
            }
        }
        if i % 2 == 0 {
            w.set(x + inward, y - 1, z, "lantern[hanging=true]");
        }
        for d in [-1, 1] {
            if w.get(x, 90, z + d) == "grass_block" {
                w.set(
                    x,
                    91,
                    z + d,
                    if d == 1 { "fern" } else { "lily_of_the_valley" },
                );
            }
        }
    }
    // Cross the garden on timber sleepers and continue between the
    // Lovebirds' legs. The last two blocks project beyond the stone prow.
    for (z, lo, hi) in [
        (-419, 747, 750),
        (-418, 748, 751),
        (-417, 750, 750),
        (-416, 749, 752),
        (-415, 750, 750),
        (-414, 749, 752),
        (-413, 750, 752),
        (-412, 751, 752),
        (-411, 751, 752),
    ] {
        for x in lo..=hi {
            w.set(x, 90, z, DECK);
            w.set(x, 91, z, AIR);
        }
    }
    // Taper the high windscreen down to a copper-capped parapet at
    // the turn, before the sightline crosses the east face of the deck.
    for (x, start) in [(750, -412), (753, -415)] {
        for z in start..=-411 {
            w.set(x, 92, z, "waxed_oxidized_cut_copper_slab");
            w.set(x, 93, z, AIR);
        }
    }
    for x in 751..=753 {
        for z in -410..=-407 {
            w.set(x, 90, z, DECK);
            let edge = x != 752 || z == -407;
            let rail = if edge {
                "light_gray_stained_glass"
            } else {
                AIR
            };
            // Keep a guard along the entire edge, below a standing
            // visitor's sight line to the dome from the boardwalk.
            w.set(x, 91, z, rail);
            post(w, x, z, 92, 93, AIR);
        }
    }
    for x in [751, 753] {
        w.set(x, 91, -407, LIGHT);
        w.set(x, 92, -407, "waxed_oxidized_cut_copper_slab");
        w.set(
            x,
            89,
            -409,
            "smooth_sandstone_stairs[facing=north,half=top]",
        );
    }
    w.sign(
        751,
        91,
        -411,
        "north",
        ["Capitol", "Overlook", "", "Dome ↑"],
        "dark_oak",
        "white",
    );
}
