//! Goodman's Jewelers. The State Street windows step up and back to the
//! east, while the oak door opens onto a low landing between the cases.
use crate::World;

const WALNUT: &str = "dark_oak_planks";
const LIGHT: &str = "ochre_froglight";
const BLACK: &str = "polished_blackstone";
const JEWELS: [&str; 3] = ["emerald", "diamond", "emerald"];
const WATCHES: [&str; 3] = ["clock", "gold_ingot", "clock"];
const STONES: [&str; 3] = ["diamond", "amethyst_shard", "diamond"];

pub(super) fn detail(w: &mut World) {
    // Keep the door, lintels and blade sign. Clear glass and concealed
    // downlights let the small pieces read through both bays at dusk.
    for (start, y, z) in [(364, 69, -225), (369, 70, -227)] {
        for (i, items) in [STONES, JEWELS, WATCHES].into_iter().enumerate() {
            let x = start + i as i32;
            w.set(x, y - 1, z, BLACK);
            w.set(x, y, z, "glass_pane[east=true,west=true]");
            w.set(x, y - 1, z - 1, "smooth_quartz");
            w.shelf([x, y, z - 1], "south", "dark_oak", items);
            w.set(x, y + 1, z - 1, LIGHT);
        }
    }

    // Inlaid floor and recessed lights. Leave the existing quartz column
    // and the cross aisle behind the windows in place.
    for (y, half) in [(68, "lower"), (69, "upper")] {
        w.set(
            367,
            y,
            -225,
            &format!("oak_door[facing=south,half={half},hinge=left,open=true]"),
        );
    }
    for z in -237..=-228 {
        for x in 364..=371 {
            let tile = match (x, z) {
                (367..=368, -230..=-228) => "red_wool",
                (365 | 370, -236 | -229) => "gold_block",
                (365 | 370, -236..=-229) | (366..=369, -236 | -229) => BLACK,
                _ => "smooth_quartz",
            };
            w.set(x, 68, z, tile);
            let ceiling = match (x, z) {
                (365 | 368 | 370, -236 | -232 | -229) => LIGHT,
                (_, -236 | -232 | -229) => WALNUT,
                _ => "smooth_sandstone",
            };
            w.set(x, 72, z, ceiling);
        }
    }
    w.set(367, 68, -227, "smooth_quartz_stairs[facing=north]");

    // Wall cases opposite the counter. Brass dividers punctuate the run
    // of watches, stones and cut crystal behind clear panes.
    for z in -236..=-230 {
        w.set(364, 69, z, WALNUT);
        if z % 2 == 0 {
            w.set(364, 70, z, WALNUT);
            w.set(364, 71, z, WALNUT);
            w.set(365, 69, z, WALNUT);
            w.set(365, 70, z, "waxed_cut_copper");
        } else {
            let items = match z {
                -235 => JEWELS,
                -233 => STONES,
                _ => WATCHES,
            };
            w.shelf([364, 70, z], "east", "dark_oak", items);
            w.set(364, 71, z, LIGHT);
            w.set(365, 70, z, "glass_pane[north=true,south=true]");
            w.set(365, 69, z, "dark_oak_slab[type=top]");
        }
    }

    // L-shaped sales counter. The clerk enters at the back. Leave a
    // full aisle between the return and the quartz column at x=367.
    for (x, z, face, items) in [
        (369, -232, "south", JEWELS),
        (370, -232, "south", STONES),
        (369, -233, "west", WATCHES),
        (369, -234, "west", JEWELS),
    ] {
        w.shelf([x, 69, z], face, "dark_oak", items);
        w.set(x, 70, z, "light_blue_carpet");
    }
    w.set(371, 69, -232, WALNUT);
    w.set(371, 70, -232, "polished_blackstone_stairs[facing=south]");
    w.set(369, 69, -235, "barrel[facing=east]");
    w.set(369, 70, -235, "light_weighted_pressure_plate");

    // Repair bench and a pair of gilt diamond motifs on the back wall.
    // Leave both ends open into the rest of the building.
    for x in 365..=370 {
        for y in 69..=71 {
            w.set(x, y, -238, WALNUT);
        }
    }
    for x in [365, 370] {
        w.banner(
            x,
            71,
            -237,
            "south",
            "black",
            &[("rhombus", "light_blue"), ("border", "yellow")],
        );
    }
    for (x, tool) in [
        (366, "lantern"),
        (367, "grindstone[face=floor,facing=south]"),
        (368, "heavy_weighted_pressure_plate"),
        (369, "lantern"),
    ] {
        w.set(x, 69, -237, "barrel[facing=south]");
        w.set(x, 70, -237, tool);
    }
}
