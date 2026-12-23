//! Summer nights on the Terrace. Keep the lamps and instruments in scale
//! with the chairs, using light blocks for the pools of light on the plaza.
use super::column;
use crate::{World, world::models::Model};

const BLACK: &str = "black_concrete";
const CREAM: &str = "smooth_sandstone";
const RED: &str = "red_concrete";
const STEEL: &str = "polished_andesite";

pub(super) fn refreshments(m: &mut Model<'_>, n: usize, featured: bool) {
    if !featured && n % 3 != 1 {
        return;
    }
    // Rimmed paper cups, some still holding a scoop from the Dairy.
    for side in [-1., 1.] {
        let x = side * 0.24;
        let z = side * if n.is_multiple_of(2) { 0.21 } else { -0.21 };
        let dessert = n.is_multiple_of(3);
        let h = if dessert { 0.09 } else { 0.17 };
        m.put(RED, [x, 0.83 + h / 2., z], [0.12, h, 0.12]);
        m.put("white_concrete", [x, 0.84 + h, z], [0.14, 0.02, 0.14]);
        if dessert {
            let scoop = if side < 0. {
                "pink_concrete"
            } else {
                "brown_terracotta"
            };
            m.put(scoop, [x, 0.89 + h, z], [0.11, 0.09, 0.11]);
        }
    }
    if n % 3 == 1 {
        // Brat, split bun and mustard on a paper tray.
        m.put("white_concrete", [0., 0.84, 0.], [0.34, 0.02, 0.20]);
        for z in [-0.045, 0.045] {
            m.put("stripped_oak_wood", [0., 0.89, z], [0.23, 0.08, 0.06]);
        }
        m.put("terracotta", [0., 0.92, 0.], [0.29, 0.06, 0.06]);
        m.put("yellow_concrete", [0., 0.96, 0.], [0.22, 0.02, 0.02]);
    }
}

pub(super) fn lights(w: &mut World, z: i32) {
    for (x, base) in [(-517, "yellow"), (-501, "orange"), (-485, "cyan")] {
        column(w, x, z, w.ground(x, z) + 1, 68, "dark_oak_fence");
        w.set(x, 69, z, "dark_oak_log");
        w.set(x, 70, z, "lantern");
        w.banner(
            x,
            69,
            z - 1,
            "north",
            base,
            &[
                ("cross", "white"),
                ("straight_cross", "white"),
                ("circle", base),
                ("border", base),
            ],
        );
    }
    // Sample the same parabola for each socket and both adjacent wires.
    for center in [-509, -493] {
        let height = |u: f32| 1.48 + 0.028 * u * u;
        let mut cable = w.model(center, 66, z, 0., 1.75);
        let mut last = [-8., height(-8.)];
        for i in (-7..=7).step_by(2) {
            let u = i as f32;
            let h = height(u);
            cable.rod(BLACK, last, [u, h], 0., 0.046);
            last = [u, h];
            cable.put(BLACK, [u, h - 0.085, 0.], [0.10, 0.18, 0.10]);
            cable.put("ochre_froglight", [u, h - 0.28, 0.], [0.22, 0.24, 0.22]);
        }
        cable.rod(BLACK, last, [8., height(8.)], 0., 0.046);
        for i in (-7..=7).step_by(2) {
            let y = 66 + (height(i as f32) - 0.28).floor() as i32;
            let x = center + i;
            if w.get(x, y, z) == "air" {
                w.set(x, y, z, "light[level=14]");
            }
        }
    }
}

// An open view through the stage to Mendota, between sets.
pub(super) fn backline(w: &mut World) {
    for x in [-503, -499] {
        w.set(x, 66, -480, "light[level=14]");
    }
    // Gilded lettering on the audience side of the front truss.
    w.inscription(
        [-500.5, 67.21, -474.975],
        [0., 0.],
        [2.6, 2.6],
        "☀  T E R R A C E  ☀",
        "#FFE5A3",
        true,
    );
    let mut m = w.model(-501, 63, -480, 0., 1.);
    // Red shells with a cream kick head, chrome stands and brass cymbals.
    m.put(RED, [0., 0.36, 0.], [0.72, 0.72, 0.62]);
    m.put(CREAM, [0., 0.36, 0.33], [0.68, 0.68, 0.04]);
    for side in [-1., 1.] {
        let x = side * 0.20;
        m.put(RED, [x, 0.87, -0.04], [0.35, 0.30, 0.34]);
        m.put(CREAM, [x, 1.035, -0.04], [0.36, 0.03, 0.35]);
        let x = side * 0.83;
        let h = 1.28 + side * 0.16;
        m.put(STEEL, [x, h / 2., -0.18], [0.045, h, 0.045]);
        m.put(BLACK, [x, 0.025, -0.18], [0.38, 0.05, 0.38]);
        m.angled(
            "gold_block",
            [x, h, -0.18],
            [0.56, 0.04, 0.55],
            0.,
            side * 0.13,
        );
    }
    // Keyboard, with a repeating two-three pattern of black keys.
    for sign in [-1., 1.] {
        m.rod(
            BLACK,
            [-2.45 + sign * 0.56, 0.],
            [-2.45 - sign * 0.56, 0.87],
            0.86,
            0.07,
        );
    }
    m.put(BLACK, [-2.45, 0.92, 0.86], [1.65, 0.14, 0.43]);
    m.put("white_concrete", [-2.45, 1., 0.78], [1.44, 0.04, 0.25]);
    for i in 1..21 {
        if !matches!(i % 7, 0 | 3) {
            let x = -3.17 + i as f32 * 1.44 / 21.;
            m.put(BLACK, [x, 1.04, 0.84], [0.036, 0.04, 0.14]);
        }
    }
    for x in [-1.55, 1.55] {
        m.put(BLACK, [x, 0.025, 3.], [0.44, 0.05, 0.44]);
        m.put(STEEL, [x, 0.76, 3.], [0.046, 1.52, 0.046]);
        m.rod(BLACK, [x - 0.12, 1.47], [x + 0.18, 1.58], 3., 0.07);
        m.put(STEEL, [x + 0.18, 1.58, 3.], [0.10, 0.10, 0.10]);
    }
    w.inscription(
        [-500.5, 63.18, -479.14],
        [0., 0.],
        [1.7, 1.7],
        "☀",
        "#BB281C",
        false,
    );
}
