//! Build a summer day in Madison, one metre per block.
mod buildings;
mod campus;
mod downtown;
mod landscape;
mod save;
mod sports;
mod storefronts;
mod streets;
mod world;
use std::fs;
use world::{N, R, WEST, World, inside, ix};

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or("Minecraft Madison".into());
    assert!(
        !std::path::Path::new(&path).exists(),
        "Choose a fresh output directory"
    );
    let mut w = World::new();
    landscape::terrain(&mut w);

    eprintln!("Streets");
    streets::roads::pave(&mut w);

    eprintln!("Architecture");
    buildings::build_city(&mut w);
    downtown::skyline(&mut w);
    buildings::garages::detail(&mut w);
    campus::uw_paths::detail(&mut w);
    streets::furnish(&mut w);
    downtown::mansion_hill(&mut w);
    sports::venues(&mut w);
    downtown::monona::detail(&mut w);
    downtown::grand_terrace::detail(&mut w);
    downtown::cityhall::detail(&mut w);
    downtown::county::detail(&mut w);
    landscape::waterfront::detail(&mut w);

    // These decks share a footprint with Monona Terrace.
    streets::john_nolen::detail(&mut w);
    downtown::capitol::detail(&mut w);
    campus::landmarks(&mut w);
    downtown::libraries::detail(&mut w);
    campus::academic(&mut w);
    landscape::regatta::detail(&mut w);
    storefronts::detail(&mut w);
    downtown::landmarks(&mut w);
    landscape::parks::detail(&mut w);
    landscape::law_park::detail(&mut w);
    streets::fixtures(&mut w);

    // Leave clearance around entrances and fixtures first, then add the canopy.
    landscape::trees(&mut w);
    sports::memorial::detail(&mut w);
    campus::carts::detail(&mut w);
    landscape::shore_and_gardens(&mut w);
    campus::alumni_park::detail(&mut w);
    streets::grade::finish(&mut w);
    streets::rails::detail(&mut w);
    world::finish::complete(&mut w);
    w.finish_cars();

    let spawn = downtown::capitol::arrival(&w);
    eprintln!("Spawn {spawn:?}, {} states", w.palette.len());
    fs::create_dir(&path).unwrap();
    fs::write(
        format!("{path}/PLAY.txt"),
        include_str!("../assets/PLAY.txt"),
    )
    .unwrap();
    fs::write(
        format!("{path}/SOURCES.txt"),
        include_str!("../SOURCES.txt"),
    )
    .unwrap();
    fs::write(format!("{path}/REFERENCES.tsv"), buildings::survey::CATALOG).unwrap();
    landscape::overview(&w, &path);
    save::save(&path, spawn, &w);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mile_disk() {
        assert!(inside(1609, 0));
        assert!(!inside(1610, 0));
        assert!(inside(-1137, 1137));
        assert!(!inside(-1138, 1138));
    }
    #[test]
    fn grid_alignment() {
        let (n, e, _) = utm::to_utm_wgs84(43.072731, -89.393353, 16);
        assert!((e - 305148.088).abs() < 0.25 && (n - 4771671.624).abs() < 0.25);
        assert_eq!(ix(0, -1) + 2 * R as usize, ix(0, 0));
    }
    #[test]
    fn stadium_and_field_house() {
        for x in -1680..=-1475 {
            for z in 125..=450 {
                assert!(inside(x, z));
            }
        }
        assert!(inside(WEST, 230));
        assert!(!inside(WEST - 1, 230));
    }
}
