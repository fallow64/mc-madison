//! Make a second, independent height estimate for roofs. A first return
//! may hit a branch. The final returns of several neighbouring pulses
//! striking a hard surface should agree to within about one riser.
use rayon::prelude::*;
use std::fs;

fn surface(points: &mut [u16]) -> (u16, u8) {
    if points.is_empty() {
        return (0, 0);
    }
    points.sort_unstable();
    let mut best = 0..0;
    let mut start = 0;
    for (i, &h) in points.iter().enumerate() {
        // A 45-degree roof spans at most sqrt(2) m across one cell.
        while h - points[start] > 130 {
            start += 1
        }
        if i + 1 - start > best.len() {
            best = start..i + 1;
        }
    }
    let n = best.len();
    let sample = &points[best];
    // Median, with three independent hits preferred to a single one.
    let cm = sample[n / 2].midpoint(sample[(n - 1) / 2]);
    (cm, (100 * n * n.min(3) / (points.len() * 3)) as u8)
}
fn main() {
    let tiles = fs::read_to_string("references/tiles.txt").unwrap();
    let args: Vec<String> = std::env::args().skip(1).collect();
    tiles.par_lines().for_each(|line| {
        let (id, sz) = line.split_once(' ').unwrap();
        if !args.is_empty() && !args.iter().any(|arg| arg == id) {
            return;
        }
        let path = format!("data/laz/{id}.laz");
        let out = format!("data/{id}.surface");
        if fs::metadata(&out).is_ok_and(|m| m.len() == 4_000_000) {
            return;
        }
        assert_eq!(
            fs::metadata(&path).unwrap().len(),
            sz.parse::<u64>().unwrap()
        );
        let mut reader = las::Reader::from_path(path).unwrap();
        let mut hits = vec![Vec::new(); 1_000_000];
        let mut counts = vec![[0u16; 2]; 1_000_000];
        let (ox, oy) = (
            id[..3].parse::<i32>().unwrap() * 1000,
            4000000 + id[3..].parse::<i32>().unwrap() * 1000,
        );
        let mut classes = [0u64; 256];
        for point in reader.points() {
            let p = point.unwrap();
            let class = u8::from(p.classification);
            if p.is_withheld || matches!(class, 7 | 18) || !(240.0..394.0).contains(&p.z) {
                continue;
            }
            let (x, y) = (p.x.floor() as i32 - ox, p.y.floor() as i32 - oy);
            if !(0..1000).contains(&x) || !(0..1000).contains(&y) {
                continue;
            }
            classes[class as usize] += 1;
            let i = (y * 1000 + x) as usize;
            counts[i][0] += 1;
            if p.number_of_returns > 1 {
                counts[i][1] += 1;
            }
            if p.return_number == p.number_of_returns && !matches!(class, 2..=5 | 9 | 11) {
                hits[i].push(((p.z - 200.) * 100.).round() as u16);
            }
        }
        let mut data = Vec::with_capacity(4_000_000);
        let mut n = 0;
        for (mut points, [all, multiple]) in hits.into_iter().zip(counts) {
            let (cm, conf) = surface(&mut points);
            n += usize::from(conf >= 60);
            data.extend(cm.to_le_bytes());
            data.push(conf);
            data.push((u32::from(multiple) * 100 / u32::from(all.max(1))) as u8);
        }
        println!("{id}: {n} reliable surfaces. Classes {:?}", &classes[..20]);
        let temp = format!("{out}.part");
        fs::write(&temp, data).unwrap();
        fs::rename(temp, out).unwrap();
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn even_median_rounds_down_without_overflow() {
        assert_eq!(surface(&mut [u16::MAX, u16::MAX - 1]), (u16::MAX - 1, 66));
    }

    #[test]
    fn consensus_beats_overhanging_branches() {
        assert_eq!(surface(&mut [7235, 7105, 7172, 8186, 8860]), (7172, 60));
        assert_eq!(surface(&mut [7200]), (7200, 33));
        assert_eq!(surface(&mut []), (0, 0));
    }
}
