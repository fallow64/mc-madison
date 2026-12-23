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
    let asphalt = landscape::terrain(&mut w);

    eprintln!("Streets");
    let streets = streets::roads::pave(&mut w);

    eprintln!("Architecture");
    buildings::build_city(&mut w);
    downtown::skyline(&mut w);
    buildings::garages::detail(&mut w);
    buildings::washington_place::detail(&mut w);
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
    downtown::sites::detail(&mut w);
    downtown::works::detail(&mut w);
    landscape::parks::detail(&mut w);
    landscape::commons::detail(&mut w);
    landscape::law_park::detail(&mut w);
    streets::fixtures(&mut w);
    campus::east_mall::arcade(&mut w);

    // Leave clearance around entrances and fixtures first, then add the canopy.
    streets::edges::detail(&mut w);
    streets::courts::detail(&mut w);
    buildings::regent::detail(&mut w);
    buildings::regent_row::detail(&mut w);
    buildings::bassett::detail(&mut w);
    buildings::approaches::detail(&mut w);
    buildings::milton::detail(&mut w);
    buildings::fuel::detail(&mut w);
    campus::johnson::detail(&mut w);
    campus::agricultural::detail(&mut w);
    landscape::trees(&mut w);
    sports::memorial::detail(&mut w);
    campus::carts::detail(&mut w);
    landscape::shore_and_gardens(&mut w);
    campus::alumni_park::detail(&mut w);
    streets::bedford::connect(&mut w);
    streets::grade::finish(&mut w);
    downtown::capitol::approach(&mut w);
    streets::rails::detail(&mut w);
    streets::curb::detail(&mut w);
    streets::alleys::detail(&mut w);
    buildings::frontage::clothesline::detail(&mut w);
    streets::bookboxes::detail(&mut w);
    streets::grade::streetscape(&mut w, streets);
    streets::east_walks::detail(&mut w);
    streets::west_walks::detail(&mut w);
    streets::lotpaint::resurface(&mut w, asphalt);
    streets::arrivals::detail(&mut w);
    streets::fleet::detail(&mut w);
    streets::landings::detail(&mut w);
    streets::tree_bays::detail(&mut w);
    // The Broom court and park path meet the resurfaced lot material.
    streets::path_edges::detail(&mut w);
    campus::yard::detail(&mut w);
    buildings::roofscape::low_wings::detail(&mut w);
    landscape::parks::neighborhood::detail(&mut w);
    landscape::gardens::detours::detail(&mut w);
    buildings::halls::detail(&mut w);
    buildings::rooms::finish_windows(&mut w);
    streets::streetlife::landmark_buses(&mut w);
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
