//! Vanilla block items in the "none" display context are unit cubes centered
//! on the origin. Keep the entity at the part center for chunk tracking.
use super::World;

pub(crate) struct Part {
    pub pos: [f64; 3],
    pub material: &'static str,
    pub transform: [f32; 16],
    pub range: f32,
}

impl Part {
    pub fn new(
        pos: [f64; 3],
        material: &'static str,
        size: [f32; 3],
        yaw: f32,
        tilt: f32,
        range: f32,
    ) -> Self {
        let [x, y, z] = size;
        let (s, c) = yaw.sin_cos();
        let (b, a) = tilt.sin_cos();
        // Scale, tilt in the local XY plane, then turn about world Y.
        #[rustfmt::skip]
        let transform = [
            c*a*x, -c*b*y, -s*z, 0.,
            b*x, a*y, 0., 0.,
            s*a*x, -s*b*y, c*z, 0.,
            0., 0., 0., 1.,
        ];
        Self {
            pos,
            material,
            transform,
            range,
        }
    }
}

pub(crate) struct Car {
    cells: Vec<(i32, i32)>,
    y: i32,
    yaw: f32,
    seed: u32,
}

impl World {
    pub fn park_car(&mut self, cells: Vec<(i32, i32)>, y: i32, yaw: f32, seed: u32) {
        for &(x, z) in &cells {
            self.set(x, y, z, "barrier");
        }
        self.cars.push(Car {
            cells,
            y,
            yaw,
            seed,
        });
    }

    // Later landmark passes can replace a parking lot. Don't leave a car
    // inside a building, or stray collision blocks from a removed car.
    pub fn finish_cars(&mut self) {
        let mut count = 0;
        for Car {
            cells,
            y,
            yaw,
            seed,
        } in std::mem::take(&mut self.cars)
        {
            if cells.iter().all(|&(x, z)| {
                self.get(x, y, z) == "barrier"
                    && self.get(x, y + 1, z) == "air"
                    && !matches!(self.get(x, y - 1, z), "air" | "water")
            }) {
                let n = cells.len() as f64;
                let x = cells.iter().map(|p| p.0).sum::<i32>() as f64 / n + 0.5;
                let z = cells.iter().map(|p| p.1).sum::<i32>() as f64 / n + 0.5;
                car(&mut self.parts, [x, y as f64, z], yaw, seed);
                count += 1;
            } else {
                for (x, z) in cells {
                    if self.get(x, y, z) == "barrier" {
                        self.set(x, y, z, "air");
                    }
                }
            }
        }
        eprintln!("{count} cars, {} item displays total", self.parts.len());
    }
}

// Local forward is north. Keep the six indices used by aerial paint sampling.
fn car(parts: &mut Vec<Part>, [x, y, z]: [f64; 3], yaw: f32, seed: u32) {
    let paint = [
        "white_concrete",
        "light_gray_concrete",
        "black_terracotta",
        "red_terracotta",
        "blue_terracotta",
        "gray_terracotta",
    ][(seed as usize >> 8) % 6];
    let (s, c) = (yaw as f64).sin_cos();
    let mut put = |right: f64, up: f64, forward: f64, size, material| {
        parts.push(Part::new(
            [
                x + c * right + s * forward,
                y + up,
                z + s * right - c * forward,
            ],
            material,
            size,
            yaw,
            0.,
            1.,
        ));
    };
    let (mid, len) = if seed.is_multiple_of(4) {
        (-0.42, 2.8)
    } else {
        (-0.12, 2.2)
    };
    put(0., 0.64, 0., [1.78, 0.68, 3.92], paint);
    put(0., 1.22, mid, [1.54, 0.48, len], "gray_concrete");
    put(0., 1.53, mid, [1.58, 0.14, len], paint);
    for side in [-1., 1.] {
        for end in [-1., 1.] {
            put(
                side * 0.8,
                0.34,
                end * 1.28,
                [0.3, 0.68, 0.68],
                "black_concrete",
            );
        }
        put(side * 0.61, 0.76, 1.96, [0.38, 0.2, 0.06], "smooth_quartz");
        put(side * 0.61, 0.76, -1.96, [0.38, 0.2, 0.06], "red_concrete");
    }
}

// Parts use metres relative to the center of the base block. The local
// X axis follows a vehicle's length, Z points towards its right side.
pub(crate) struct Model<'a> {
    parts: &'a mut Vec<Part>,
    origin: [f64; 3],
    yaw: f32,
    range: f32,
}

impl World {
    pub fn model(&mut self, x: i32, y: i32, z: i32, yaw: f32, range: f32) -> Model<'_> {
        Model {
            parts: &mut self.parts,
            origin: [x as f64 + 0.5, y as f64, z as f64 + 0.5],
            yaw,
            range,
        }
    }
}

impl Model<'_> {
    pub fn put(&mut self, material: &'static str, pos: [f32; 3], size: [f32; 3]) {
        self.angled(material, pos, size, 0., 0.);
    }
    pub fn angled(
        &mut self,
        material: &'static str,
        [u, h, v]: [f32; 3],
        size: [f32; 3],
        turn: f32,
        tilt: f32,
    ) {
        let [x, y, z] = self.origin;
        let (s, c) = self.yaw.sin_cos();
        self.parts.push(Part::new(
            [
                x + (u * c - v * s) as f64,
                y + h as f64,
                z + (u * s + v * c) as f64,
            ],
            material,
            size,
            self.yaw + turn,
            tilt,
            self.range,
        ));
    }
    pub fn rod(
        &mut self,
        material: &'static str,
        [x, y]: [f32; 2],
        [u, v]: [f32; 2],
        z: f32,
        width: f32,
    ) {
        self.angled(
            material,
            [(x + u) / 2., (y + v) / 2., z],
            [(u - x).hypot(v - y), width, width],
            0.,
            (v - y).atan2(u - x),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cars_turn_as_one_and_rest_on_the_pavement() {
        for heading in 0..8 {
            let yaw = heading as f32 * std::f32::consts::FRAC_PI_4;
            let mut parts = Vec::new();
            car(&mut parts, [0., 70., 0.], yaw, heading);
            let (s, c) = yaw.sin_cos();
            let mut tires = 0;
            for p in parts {
                let [x, y, z] = p.pos.map(|v| v as f32);
                let forward = x * s - z * c;
                let right = x * c + z * s;
                assert!(right.abs() + p.transform[0].hypot(p.transform[8]) / 2. <= 1.);
                assert!(forward.abs() + p.transform[2].hypot(p.transform[10]) / 2. <= 2.);
                match p.material {
                    "black_concrete" => {
                        assert!((y - p.transform[5] / 2. - 70.).abs() < 1e-5);
                        tires += 1;
                    }
                    "smooth_quartz" => assert!(forward > 1.9),
                    "red_concrete" => assert!(forward < -1.9),
                    _ => {}
                }
            }
            assert_eq!(tires, 4);
        }
    }

    #[test]
    fn local_frame_keeps_both_ends_of_a_turned_bike_tube_aligned() {
        let mut parts = Vec::new();
        let mut model = Model {
            parts: &mut parts,
            origin: [-16., 64., 32.],
            yaw: std::f32::consts::FRAC_PI_2,
            range: 1.,
        };
        model.rod("cyan_concrete", [0., 0.3], [1., 0.9], 0.25, 0.07);
        let p = &parts[0];
        for (end, expected) in [(-0.5, [-16.25, 64.3, 32.]), (0.5, [-16.25, 64.9, 33.])] {
            for (i, coord) in expected.into_iter().enumerate() {
                assert!((p.pos[i] + end * p.transform[4 * i] as f64 - coord).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn sloping_beam_spans_its_endpoints() {
        let p = Part::new(
            [0.; 3],
            "yellow_concrete",
            [5., 0.2, 0.2],
            std::f32::consts::FRAC_PI_2,
            4f32.atan2(3.),
            4.,
        );
        for (i, target) in [0., 4., 3.].into_iter().enumerate() {
            assert!((p.transform[i * 4] - target).abs() < 1e-5);
        }
    }
}
