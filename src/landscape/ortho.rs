//! Optional WisDOT / WROC Dane County 2024 leaf-off orthophotos.
//! Cached by ortho.sh in UTM zone 16N. Edges match the metre cells of
//! the LiDAR grid (at x=0,z=0 the NW corner is 305148 E, 4771672 N).
use image::RgbImage;
use std::sync::OnceLock;

const SIZE: u32 = 3456;
const WEST: i32 = -1844;
const NORTH: i32 = -1728;
static TILES: [OnceLock<Option<RgbImage>>; 9] = [const { OnceLock::new() }; 9];

fn tile(i: u32, j: u32) -> Option<&'static RgbImage> {
    if i >= 3 || j >= 3 {
        return None;
    }
    TILES[(j * 3 + i) as usize]
        .get_or_init(|| {
            let file = format!("data/ortho/dane2024-{i}-{j}.jpg");
            if !std::path::Path::new(&file).exists() {
                return None;
            }
            match image::open(&file) {
                Ok(im) if im.width() == SIZE && im.height() == SIZE => Some(im.into_rgb8()),
                _ => {
                    eprintln!("Skipping invalid ortho tile {file}");
                    None
                }
            }
        })
        .as_ref()
}

fn locate(x: i32, z: i32) -> Option<(u32, u32, u32, u32)> {
    let u = x.checked_sub(WEST)? as u32;
    let v = z.checked_sub(NORTH)? as u32;
    let width = SIZE / 3;
    if u >= width * 3 || v >= width * 3 {
        return None;
    }
    Some((u / width, v / width, (u % width) * 3, (v % width) * 3))
}

/// Sample any fractional position in world metres. Integer coordinates
/// are block centers. Missing imagery never falls through to a nearby tile.
#[allow(dead_code)] // For detail passes that need one subpixel.
pub fn pixel(x: f64, z: f64) -> Option<[u8; 3]> {
    if !x.is_finite() || !z.is_finite() {
        return None;
    }
    let (cx, cz) = ((x + 0.5).floor(), (z + 0.5).floor());
    let (i, j, u, v) = locate(cx as i32, cz as i32)?;
    let offset = |delta: f64| ((delta + 0.5) * 3.).floor().clamp(0., 2.) as u32;
    Some(
        tile(i, j)?
            .get_pixel(u + offset(x - cx), v + offset(z - cz))
            .0,
    )
}

pub(crate) fn block(x: i32, z: i32) -> Option<[[u8; 3]; 9]> {
    let (i, j, u, v) = locate(x, z)?;
    let im = tile(i, j)?;
    Some(std::array::from_fn(|k| {
        im.get_pixel(u + k as u32 % 3, v + k as u32 / 3).0
    }))
}

/// Median color of one square metre. This resists narrow cast shadows,
/// isolated reflections and wire returns.
#[allow(dead_code)] // Single-color alternative to the full roof patch.
pub fn rgb(x: i32, z: i32) -> Option<[u8; 3]> {
    let pixels = block(x, z)?;
    Some(std::array::from_fn(|channel| {
        *pixels.map(|p| p[channel]).select_nth_unstable(4).1
    }))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn covers_disk_and_extra_western_arc() {
        assert_eq!(locate(-1844, -1728), Some((0, 0, 0, 0)));
        assert_eq!(locate(-693, -577), Some((0, 0, 3453, 3453)));
        assert_eq!(locate(-692, -576), Some((1, 1, 0, 0)));
        assert_eq!(locate(1611, 1727), Some((2, 2, 3453, 3453)));
        assert!(locate(1612, 0).is_none());
        assert!(locate(-1845, 0).is_none());
        assert!(locate(i32::MAX, i32::MIN).is_none());
    }
}
