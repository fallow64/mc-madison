// Index each tile independently. The input LAS coordinates are NAD83 UTM 16N metres.
use rayon::prelude::*;
fn main() {
    let tiles = std::fs::read_to_string("references/tiles.txt").unwrap();
    tiles.par_lines().for_each(|line| {
        let (id, size) = line.split_once(' ').unwrap();
        if std::env::args().len() > 1 && !std::env::args().skip(1).any(|arg| arg == id) {
            return;
        }
        let path = format!("data/laz/{id}.laz");
        let out = format!("data/{id}.grid");
        if std::fs::metadata(&out).is_ok_and(|m| m.len() == 5000000) {
            return;
        }
        assert_eq!(
            std::fs::metadata(&path).unwrap().len(),
            size.parse::<u64>().unwrap()
        );
        let mut reader = las::Reader::from_path(path).unwrap();
        let mut grid = vec![[0u8; 5]; 1000000];
        let x0 = id[..3].parse::<i32>().unwrap() * 1000;
        let y0 = 4000000 + id[3..].parse::<i32>().unwrap() * 1000;
        let mut counts = [0u32; 256];
        for point in reader.points() {
            let p = point.unwrap();
            let c = u8::from(p.classification);
            if p.is_withheld || matches!(c, 7 | 18) || !(240.0..394.0).contains(&p.z) {
                continue;
            }
            let x = p.x.floor() as i32 - x0;
            let y = p.y.floor() as i32 - y0;
            if !(0..1000).contains(&x) || !(0..1000).contains(&y) {
                continue;
            }
            counts[c as usize] += 1;
            let cell = &mut grid[(y * 1000 + x) as usize];
            let h = ((p.z - 200.) * 100.).round() as u16;
            if matches!(c, 2 | 9 | 11) {
                cell[..2].copy_from_slice(&h.to_le_bytes());
            }
            if h > u16::from_le_bytes([cell[2], cell[3]]) {
                cell[2..4].copy_from_slice(&h.to_le_bytes());
                cell[4] = c;
            }
        }
        println!("{id} {:?}", &counts[..20]);
        std::fs::write(out, grid.as_flattened()).unwrap();
    });
}
