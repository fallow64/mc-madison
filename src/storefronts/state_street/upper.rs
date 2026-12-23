//! North side of State. A single elevation often spans two unrelated shops.
//! Keep the bay spacing continuous across their signs and step the wall back
//! at the actual turns in ways.jsonl. Elevations start at the sidewalk.
use super::{AIR, RED, STONE, World};

const SASH: &str = "gray_stained_glass_pane[east=true,west=true]";
const STONE_CAP: &str = "smooth_sandstone_slab";
const CORBEL: &str = "smooth_sandstone_stairs[facing=north,half=top]";
const COPPER_CAP: &str = "waxed_weathered_cut_copper_slab";
const COPPER_BRACKET: &str = "waxed_weathered_cut_copper_stairs[facing=north,half=top]";

struct Column<'a> {
    w: &'a mut World,
    x: i32,
    y: i32,
    z: i32,
}

impl Column<'_> {
    fn face(&mut self, h: i32, material: &str) {
        // Pane ends would hang in air at a one-block jog in the wall.
        let material = if material == SASH && matches!(self.x, 332 | 333 | 369) {
            "gray_stained_glass"
        } else {
            material
        };
        self.w.set(self.x, self.y + h, self.z, material);
    }

    fn trim(&mut self, h: i32, material: &str) {
        let (x, y, z) = (self.x, self.y + h, self.z + 1);
        if self.w.get(x, y, z) == AIR {
            self.w.set(x, y, z, material);
        }
    }

    // Only use the strip immediately behind the glass. Require an open
    // aisle behind it and a solid floor under the furniture, even where
    // the upstairs floor steps up by a metre at the jeweller.
    fn furnish(&mut self) {
        let (floor, base, item) = match self.x {
            194 => (4, "spruce_planks", "potted_red_tulip"),
            196 => (4, "bookshelf", "lantern"),
            205 => (4, "dark_oak_planks", "potted_bamboo"),
            206 => (4, "dark_oak_planks", "lantern"),
            329 => (4, "bookshelf", "potted_fern"),
            336 => (4, "bookshelf", "lantern"),
            337 => (4, "bookshelf", "potted_azalea_bush"),
            345 => (4, "mangrove_planks", "potted_orange_tulip"),
            // Opposite apartments are awake on different floors.
            350 => (8, "birch_planks", "lantern"),
            352 => (8, "bookshelf", "potted_fern"),
            356 => (4, "bookshelf", "potted_bamboo"),
            357 => (4, "bookshelf", "lantern"),
            358 => (4, "bookshelf", "potted_flowering_azalea_bush"),
            // A watchmaker's bench below and a plant upstairs.
            364 => (5, "dark_oak_planks", "potted_fern"),
            365 => (5, "dark_oak_planks", "lantern"),
            366 => (5, "dark_oak_planks", "grindstone[face=floor,facing=east]"),
            370 => (9, "spruce_planks", "potted_poppy"),
            _ => return,
        };
        let (x, y, z) = (self.x, self.y + floor, self.z - 1);
        if !self.w.get(x, y + 2, self.z).contains("glass")
            || !(z - 1..=z).all(|u| {
                matches!(self.w.get(x, y, u), "oak_planks" | "smooth_stone")
                    && (1..=2).all(|h| self.w.get(x, y + h, u) == AIR)
            })
        {
            return;
        }
        self.w.set(x, y + 1, z, base);
        self.w.set(x, y + 2, z, item);
    }

    // 228–230 State, brick with light stone trim. Use paired lights with
    // recessed sashes, a central pier and a common pressed-metal cornice.
    // https://www.loopnet.com/Listing/228-230-State-St-Madison-WI/20544449/
    fn anthology(&mut self) {
        let bay = (self.x - 328) % 7;
        let window = matches!(bay, 1 | 2 | 4 | 5);
        for h in 5..=9 {
            self.face(
                h,
                match h {
                    5 | 8 if window => STONE,
                    6 | 7 if window => SASH,
                    9 if bay == 3 => "chiseled_sandstone",
                    9 => "cut_sandstone",
                    _ => "bricks",
                },
            );
        }
        if window {
            self.trim(6, "dark_oak_trapdoor");
            self.trim(8, STONE_CAP);
        } else {
            self.trim(9, COPPER_BRACKET);
        }
        self.trim(10, COPPER_CAP);
    }

    // The narrower 226 State has its own brick parapet. Run a single hood
    // over the three vertical openings, with pale blocks at the spring line.
    fn aguila(&mut self) {
        let light = matches!(self.x, 343 | 345 | 346);
        for h in 5..=10 {
            self.face(
                h,
                match h {
                    6..=8 if light => SASH,
                    5 | 9 => "cut_sandstone",
                    10 if light => "chiseled_sandstone",
                    _ => "bricks",
                },
            );
        }
        if light {
            self.trim(6, "birch_trapdoor");
        }
        self.trim(9, if light { STONE_CAP } else { CORBEL });
        self.trim(11, "brick_slab");
    }

    // 222–224 and the adjoining jeweller, from the street elevation in
    // https://www.zillow.com/apartments/madison-wi/222-state-st/CqF295/
    // The two pale boxes project past the dark balcony rails. Leave the
    // reveals in the shell so nothing intrudes on the upstairs landings.
    fn sencha(&mut self) {
        let jamb = matches!(self.x, 349 | 353 | 355 | 359);
        let balcony = matches!(self.x, 354 | 360);
        for h in 5..=14 {
            let floor = matches!(h, 5 | 9 | 13);
            let block = match self.x {
                348 | 361 => RED,
                _ if balcony && floor => "bricks",
                _ if balcony => "black_stained_glass",
                _ if jamb || h == 5 || h == 14 => "smooth_quartz",
                351 | 357 if !floor => "gray_stained_glass",
                _ if floor => "gray_concrete",
                _ => "black_stained_glass",
            };
            self.face(h, block);
            if jamb || matches!(self.x, 348 | 361) {
                self.trim(h, block);
            } else if !balcony && matches!(h, 5 | 14) {
                self.trim(h, "smooth_quartz_slab[type=top]");
            }
        }
        if balcony {
            for h in [6, 10] {
                self.trim(h - 1, "polished_blackstone_slab[type=top]");
                self.trim(h, "iron_bars[east=true,west=true]");
            }
        }
        self.trim(15, "polished_blackstone_slab");
    }

    // Goodman's. Two tripartite windows, a patterned brick spandrel,
    // cut-stone stops and a continuous stone band under the coping.
    fn goodmans(&mut self) {
        let window = matches!(self.x, 364..=366 | 369..=371);
        let center = matches!(self.x, 365 | 370);
        for h in 6..=12 {
            self.face(
                h,
                match h {
                    7 | 8 | 10 | 11 if center => "gray_stained_glass",
                    7 | 8 | 10 | 11 if window => SASH,
                    9 if window => "waxed_exposed_copper_grate",
                    6 | 12 => STONE,
                    9 => "cut_sandstone",
                    _ => "mud_bricks",
                },
            );
        }
        self.trim(9, if window { STONE_CAP } else { CORBEL });
        if !center {
            self.trim(12, if window { STONE_CAP } else { CORBEL });
        }
        self.trim(13, STONE_CAP);
    }

    fn royal(&mut self) {
        let window = matches!(self.x, 194 | 196 | 198);
        for h in 5..=9 {
            self.face(
                h,
                match h {
                    6 | 7 if window => SASH,
                    5 | 8 if window => STONE,
                    9 => "cut_sandstone",
                    _ => "bricks",
                },
            );
        }
        if window {
            self.trim(6, "dark_oak_trapdoor");
            self.trim(8, "brick_slab");
        } else {
            self.trim(9, CORBEL);
        }
        self.trim(10, STONE_CAP);
    }

    fn ru_yi(&mut self) {
        let post = (self.x - 200) % 4 == 0;
        for h in 5..=11 {
            self.face(
                h,
                match h {
                    6..=8 if !post => SASH,
                    5 | 9 => "cut_sandstone",
                    11 if post => "chiseled_sandstone",
                    _ => "cinnabar_bricks",
                },
            );
        }
        if post {
            self.trim(9, CORBEL);
            self.trim(11, "polished_blackstone_stairs[facing=north,half=top]");
        } else {
            self.trim(6, "spruce_trapdoor");
            self.trim(9, STONE_CAP);
        }
        self.trim(12, "polished_blackstone_slab");
    }
}

pub(super) fn detail(w: &mut World) {
    for x in (193..=208).chain(328..=372) {
        // Use a shared vertical datum across each lot, including the step
        // up in the sidewalk at the east end of Goodman's.
        let (z, cap) = match x {
            193..=199 => (-235, 10),
            200..=208 => (-235, 12),
            328..=332 => (-229, 10),
            333..=341 => (-228, 10),
            342..=347 => (-228, 11),
            348..=354 => (-228, 15),
            355..=356 => (-227, 15),
            357..=361 => (-226, 15),
            362..=367 => (-225, 13),
            368 => (-226, 13),
            _ => (-227, 13),
        };
        let y = match x {
            193..=208 => w.ground(195, -235),
            328..=347 => w.ground(337, -228),
            348..=361 => w.ground(358, -226),
            _ => w.ground(367, -225),
        };
        if !(5..=cap).all(|h| w.get(x, y + h, z) != AIR) || w.get(x, y + cap + 1, z) != AIR {
            continue;
        }
        let mut col = Column { w, x, y, z };
        match x {
            193..=199 => col.royal(),
            200..=208 => col.ru_yi(),
            328..=341 => col.anthology(),
            342..=347 => col.aguila(),
            348..=361 => col.sencha(),
            _ => col.goodmans(),
        }
        col.furnish();
    }
}
