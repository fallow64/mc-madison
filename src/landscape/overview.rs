//! A north-up relief print of the finished city, one block per pixel.
//! The atlas draws streets from survey geometry. This image instead shows
//! every rooftop, rail, dock and canopy that actually made it into the save.
use crate::{N, R, WEST, World, inside, ix, world::glyph};
use image::{Rgb, RgbImage};

const WIDTH: usize = 2 * R as usize;
const EAST: i32 = 1609;
const OFFSET: i32 = -(WEST + EAST) / 2;
const INK: [u8; 3] = [239, 239, 215];
const GOLD: [u8; 3] = [255, 184, 96];

#[derive(Clone, Copy, Default)]
struct Sample {
    rgb: [u8; 3],
    half: bool,
    water: bool,
    ignore: bool,
}

fn material(state: &str) -> Sample {
    let s = state.split('[').next().unwrap();
    let half =
        s.ends_with("_slab") && !state.contains("type=top") && !state.contains("type=double")
            || s.ends_with("_stairs") && !state.contains("half=top");
    // Thin railings and signs shouldn't obscure the whole surface underneath.
    let ignore = matches!(
        s,
        "air"
            | "light"
            | "iron_chain"
            | "iron_bars"
            | "short_grass"
            | "end_rod"
            | "lightning_rod"
            | "fern"
            | "tall_grass"
    ) || ["_pane", "_sign", "_banner", "_button", "_fence", "_wall"]
        .iter()
        .any(|end| s.ends_with(end));
    let water = matches!(s, "water" | "bubble_column");
    let rgb = match s {
        "birch_leaves" => [98, 149, 71],
        "oak_leaves" => [68, 129, 75],
        "flowering_azalea_leaves" | "flowering_azalea" => [125, 154, 88],
        "spruce_leaves" => [38, 98, 80],
        "dark_oak_leaves" => [47, 107, 65],
        s if s.ends_with("_leaves") || s == "azalea" => [77, 141, 73],
        "grass_block" => [151, 190, 95],
        "moss_block" | "moss_carpet" => [129, 169, 84],
        "green_wool" => [120, 161, 62],
        "green_terracotta" | "green_concrete" => [90, 143, 65],
        "rail" | "powered_rail" => [113, 89, 72],
        "gravel" | "andesite" => [162, 156, 151],
        "coarse_dirt" | "dirt" | "rooted_dirt" | "dirt_path" | "packed_mud" => [161, 129, 87],
        "sand" => [238, 210, 151],
        "stone" | "cobblestone" => [148, 149, 146],
        "smooth_stone" | "smooth_stone_slab" => [198, 195, 184],
        "bricks" | "cinnabar_bricks" | "terracotta" | "brick_slab" | "brick_stairs"
        | "red_terracotta" => [188, 102, 72],
        "sea_lantern" | "ochre_froglight" | "glowstone" => [255, 241, 199],
        "redstone_block" | "red_wool" | "red_concrete" | "red_carpet" => [202, 52, 50],
        "gold_block" | "yellow_concrete" | "yellow_wool" => [247, 181, 45],
        "cyan_terracotta" => [97, 111, 117],
        "white_terracotta" => [218, 186, 164],
        s if s.contains("glass") => [101, 155, 172],
        s if s.contains("prismarine") || s.contains("oxidized") || s.contains("weathered") => {
            [67, 152, 135]
        }
        s if s.contains("copper") => [194, 123, 84],
        s if s.contains("red_nether") => [133, 46, 53],
        s if s.starts_with("smooth_red") || s.starts_with("orange") => [215, 116, 49],
        s if s.contains("quartz")
            || s.contains("white")
            || s.contains("diorite")
            || s == "calcite" =>
        {
            [246, 239, 218]
        }
        s if s.contains("sandstone") || s.starts_with("end_stone") => [226, 204, 162],
        s if s.contains("deepslate") || s.starts_with("gray_terracotta") => [70, 76, 87],
        s if s.contains("black") || s.contains("nether_brick") => [51, 55, 69],
        s if s.starts_with("gray_") => [82, 88, 101],
        s if s.starts_with("light_gray") => [174, 174, 168],
        s if s.starts_with("birch_") || s.starts_with("pale_oak") => [218, 197, 150],
        s if s.starts_with("dark_oak") || s.starts_with("spruce") || s.starts_with("brown") => {
            [113, 81, 58]
        }
        s if s.starts_with("oak_") || s.contains("wood") || s.contains("planks") => [173, 129, 79],
        s if s.starts_with("light_blue") || s.starts_with("cyan") => [59, 166, 191],
        s if s.starts_with("blue_") => [59, 95, 160],
        s if s.starts_with("lime_") => [148, 190, 59],
        s if s.starts_with("magenta_") || s.starts_with("purple_") || s.starts_with("pink_") => {
            [185, 90, 145]
        }
        _ => [159, 158, 154],
    };
    Sample {
        rgb,
        half,
        water,
        ignore,
    }
}

fn label(im: &mut RgbImage, mut x: i32, y: i32, text: &str, size: i32, track: i32, color: [u8; 3]) {
    for c in text.bytes() {
        let w = glyph::width(c);
        for (row, bits) in glyph::rows(c).into_iter().enumerate() {
            for col in 0..w {
                if bits & (1 << (w - 1 - col)) == 0 {
                    continue;
                }
                for i in 0..size {
                    for j in 0..size {
                        im.put_pixel(
                            (x + col * size + i) as u32,
                            (y + row as i32 * size + j) as u32,
                            Rgb(color),
                        );
                    }
                }
            }
        }
        x += w * size + track;
    }
}

fn margin(im: &mut RgbImage) {
    let edge = WIDTH as i32;
    label(im, 166, 162, "MADISON", 20, 20, INK);
    label(im, 167, 306, "WISCONSIN", 8, 16, GOLD);
    let x0 = edge - 226;
    label(im, x0 - 22, 160, "N", 9, 0, INK);
    for dz in 0i32..155 {
        for dx in -dz / 3..=dz / 3 {
            if dz > 113 + dx.abs() * 4 / 5 {
                continue;
            }
            im.put_pixel(
                (x0 + dx) as u32,
                (237 + dz) as u32,
                Rgb(if dx <= 0 { INK } else { GOLD }),
            );
        }
    }
    let x0 = edge - 664;
    let z0 = edge - 181;
    for x in 0..500 {
        for z in 0..16 {
            im.put_pixel(
                (x + x0) as u32,
                (z + z0) as u32,
                Rgb(if x / 100 % 2 == 0 { INK } else { GOLD }),
            );
        }
    }
    label(im, x0, z0 - 75, "0", 8, 8, INK);
    label(im, x0 + 329, z0 - 75, "500 M", 8, 8, INK);
}

// The lake bed is modeled, not surveyed bathymetry. Show the nearshore
// shelves and give open water a subtle north-to-south shift in hue.
fn lake(depth: usize, z: i32) -> [u8; 3] {
    let shallow = (15 - depth.min(15)) as i32;
    let sky = (EAST - z) / 224;
    [
        (25 + shallow * 3 + sky) as u8,
        (97 + shallow * 5 + sky) as u8,
        (144 + shallow * 3 + sky) as u8,
    ]
}

pub(crate) fn render(w: &World, path: &str) {
    let table: Vec<_> = w.palette.iter().map(|name| material(name)).collect();
    let mut im = RgbImage::from_fn(WIDTH as u32, WIDTH as u32, |x, z| {
        let (a, b) = (x as i32 - R - OFFSET, z as i32 - R);
        let grid = if a % 256 == 0 || b % 256 == 0 { 5 } else { 0 };
        let tone = ((WIDTH as u32 - z) / 300) as u8 + grid;
        Rgb([13 + tone, 28 + tone, 41 + tone])
    });
    let mut height = vec![0u16; N];
    let mut sun = vec![0u16; N];
    // Elevations in half metres. Propagate the highest occluder from
    // the northwest, so even the Capitol dome casts its full shadow.
    for z in -EAST..=EAST {
        for x in WEST..=EAST {
            if !inside(x, z) {
                continue;
            }
            let i = ix(x, z);
            let col = &w.blocks[i];
            let Some(y) = col.iter().rposition(|&id| !table[id as usize].ignore) else {
                continue;
            };
            let sample = table[col[y] as usize];
            height[i] = 2 * (y as u16 + 1) - u16::from(sample.half);
            sun[i] = height[i].max(sun[i - WIDTH - 1].saturating_sub(3));
            let rgb = if sample.water {
                let depth = col[..=y]
                    .iter()
                    .rev()
                    .take_while(|&&id| table[id as usize].water)
                    .count();
                lake(depth, z)
            } else {
                sample.rgb
            };
            im.put_pixel((x + R + OFFSET) as u32, (z + R) as u32, Rgb(rgb));
        }
    }
    for z in -EAST..=EAST {
        for x in WEST..=EAST {
            let i = ix(x, z);
            let y = height[i] as i32;
            if y == 0 {
                continue;
            }
            let shade = (sun[i] as i32 - y).clamp(0, 5);
            let slope = |j: usize| {
                if height[j] == 0 {
                    0
                } else {
                    (y - height[j] as i32).clamp(-3, 3)
                }
            };
            let edge =
                (slope(i - 1) + slope(i - WIDTH)) * 4 - (slope(i + 1) + slope(i + WIDTH)) * 2;
            let pixel = im.get_pixel_mut((x + R + OFFSET) as u32, (z + R) as u32);
            for (v, falloff) in pixel.0.iter_mut().zip([9, 8, 6]) {
                *v = ((i32::from(*v) + edge) * (100 - shade * falloff) / 100).clamp(0, 255) as u8;
            }
        }
    }
    margin(&mut im);
    im.save(format!("{path}/overview.png")).unwrap();
    std::fs::write(
        format!("{path}/icon.png"),
        include_bytes!("../../assets/icon.png"),
    )
    .unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stadium_and_street_materials() {
        assert_eq!(
            material("gray_concrete").rgb,
            material("gray_concrete_slab").rgb
        );
        assert_ne!(material("red_wool").rgb, material("green_wool").rgb);
        assert!(material("smooth_stone_slab").half);
        assert!(!material("smooth_stone_slab[type=top]").half);
        assert!(material("light").ignore);
        assert_ne!(lake(1, 60), lake(14, 60));
    }
    #[test]
    fn menu_thumbnail() {
        let icon = image::load_from_memory(include_bytes!("../../assets/icon.png")).unwrap();
        assert_eq!((icon.width(), icon.height()), (64, 64));
    }
}
