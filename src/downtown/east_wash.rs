//! East Washington. OSM outlines from data/ways.jsonl, in generator coordinates.
//! Continental roof wings checked against WisDOT Dane 2024 tile 2-0/2-1.
//! https://continentalmadison.com/wp-content/uploads/2023/10/Conti-Dusk.png
//! https://continentalmadison.com/ (terraces and clubhouse)
//! Porchlight postdates that flight. Opening photographs:
//! https://www.wmtv15news.com/2025/11/15/porchlight-prepares-open-70-new-supportive-housing-units-east-washington/
//! https://www.wmtv15news.com/2025/11/21/porchlight-opens-new-facility-east-washington-avenue/
use crate::{World, buildings::raster};
use std::collections::BTreeMap;
const CONTINENTAL: &[[f64; 2]] = &[
    [1085.3278133611893, -576.986151416786],
    [1070.0731863680994, -563.1258838828653],
    [1077.5406660996377, -554.9558230983093],
    [1067.1116771075176, -545.4821949126199],
    [1058.1979103714111, -555.227146293968],
    [1042.6506760342163, -541.108492154628],
    [1044.9421934802085, -538.5982120651752],
    [1046.2457276753848, -537.1607587561011],
    [1051.093896980863, -531.7214338872582],
    [1051.6395455377642, -531.1390961734578],
    [1052.0906552355736, -530.6705888183787],
    [1053.3009148660349, -529.3913898346946],
    [1053.9955673437798, -528.6047588083893],
    [1054.5265110172913, -528.0784118529409],
    [1058.8647611382185, -523.3315621782094],
    [1059.506211548869, -522.6798174837604],
    [1059.964202099247, -522.166656985879],
    [1061.8368702079752, -520.1128595853224],
    [1062.4933420142042, -519.4162303442135],
    [1063.062154406216, -518.7887776196003],
    [1065.4488571524853, -516.186886110343],
    [1065.708166513592, -516.4240446854383],
    [1066.0524414887186, -515.6362485475838],
    [1066.373611798219, -515.1825461452827],
    [1066.8526151903206, -514.8355084350333],
    [1067.5217005375307, -514.5831052409485],
    [1068.2318635322154, -514.6296297833323],
    [1068.9245402020751, -514.9211718607694],
    [1069.5990998560446, -515.435520186089],
    [1070.057691860944, -516.3783547058702],
    [1070.3262893834035, -516.0817494038492],
    [1080.2451541296323, -525.0919396756217],
    [1082.5617020936916, -527.1935173645616],
    [1081.9218265329837, -527.9007880296558],
    [1084.7485331127536, -530.4658102560788],
    [1085.206840164261, -529.9637571265921],
    [1088.201094365213, -532.6907428689301],
    [1091.2701917693485, -535.4711780250072],
    [1090.8278514665435, -535.9616628792137],
    [1093.4372100465116, -538.332796013914],
    [1092.5124550850596, -539.337132319808],
    [1093.2484115215484, -540.0053440136835],
    [1094.9867849049042, -538.099858013913],
    [1095.2286052977433, -538.5820350311697],
    [1103.194119388354, -545.6581964781508],
    [1106.1783271041932, -548.3187869824469],
    [1106.9548751636758, -548.4078892124817],
    [1107.6741764210165, -548.7764812484384],
    [1108.7687607265543, -550.0235873935744],
    [1109.0452016739291, -551.4384073987603],
    [1108.9326550664846, -552.3529983460903],
    [1108.5276075164438, -553.0091422637925],
    [1107.9393598043825, -553.5259969960898],
    [1107.2709076478495, -553.8006075937301],
    [1106.4427325123688, -553.9019188806415],
    [1106.1268654229352, -554.2554375510663],
    [1104.6332983524771, -555.8872213931754],
    [1099.2676080968813, -561.7524380972609],
    [1098.500946570537, -562.5855670114979],
    [1097.821313956636, -563.3273087255657],
    [1093.474925178918, -568.074364989996],
    [1090.867220983142, -570.9270424423739],
    [1085.3278133611893, -576.986151416786],
];
const PORCH: &[[f64; 2]] = &[
    [1211.4968149866327, -583.4640640979633],
    [1193.552069794794, -567.2457679277286],
    [1197.2655220810557, -563.1613836986944],
    [1196.5129816965782, -562.4825175246224],
    [1208.0562682346208, -549.7844771044329],
    [1209.0095491239917, -550.6465970035642],
    [1214.0344117913628, -545.1134650511667],
    [1231.2341324947774, -560.6305027091876],
    [1226.5016637999215, -565.8441188866273],
    [1227.505046255188, -566.7492780685425],
    [1215.3218738477444, -580.1545436196029],
    [1214.6529522970086, -579.5511053362861],
    [1214.139228580054, -580.1102945907041],
    [1213.461850869062, -579.4959817538038],
    [1211.415412911214, -581.7436140561476],
    [1212.3185831573792, -582.5626975819468],
    [1211.4968149866327, -583.4640640979633],
];
const DARK: &str = "polished_blackstone";
const STONE: &str = "smooth_sandstone";
const GLASS: &str = "gray_stained_glass";
const LIGHT: &str = "ochre_froglight";
type Point = (i32, i32);
const DIR: [Point; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

#[derive(Clone, Copy, PartialEq)]
enum Site {
    Continental,
    Porchlight,
}
#[derive(Clone, Copy)]
struct Bay {
    u: i32,
    d: i32,
    top: i32,
}
type Plan = BTreeMap<Point, Bay>;

impl Site {
    fn plan(self) -> Plan {
        let (ring, x0, z0, sign) = match self {
            Self::Continental => (CONTINENTAL, 1066, -513, -1),
            Self::Porchlight => (PORCH, 1194, -567, 1),
        };
        let rings = [ring.to_vec()];
        let mut cuts = vec![];
        let mut plan = Plan::new();
        for z in -584..=-514 {
            raster(&rings, z, &mut cuts);
            for span in cuts.chunks_exact(2) {
                for x in span[0]..span[1] {
                    // Avenue station and inward depth in metres.
                    let u = (0.74 * (x - x0) as f64 - 0.673 * (z - z0) as f64).round() as i32;
                    let d =
                        sign * (0.673 * (x - x0) as f64 + 0.74 * (z - z0) as f64).round() as i32;
                    let top = match self {
                        Self::Porchlight => 26,
                        Self::Continental if d >= 21 && u < 24 => 17,
                        Self::Continental if d >= 19 => 20,
                        Self::Continental if d >= 16 || (23..=35).contains(&u) => 29,
                        Self::Continental => 32,
                    };
                    plan.insert((x, z), Bay { u, d, top });
                }
            }
        }
        plan
    }
}

fn finish(site: Site, b: Bay, h: i32) -> &'static str {
    let Bay { u, d, top } = b;
    let avenue = d <= 3;
    let station = if avenue || d >= top.min(22) { u } else { d };
    if h <= 4 {
        if h == 4 {
            return DARK;
        }
        if station.rem_euclid(5) == 0 {
            return if site == Site::Continental {
                STONE
            } else {
                DARK
            };
        }
        return "light_gray_stained_glass";
    }
    let sill = (h - 5) % 3 == 0;
    match site {
        Site::Porchlight => {
            let panel = if u <= 11 {
                "red_terracotta"
            } else {
                "light_gray_concrete"
            };
            let projecting = avenue && (u <= 8 || u >= 17) && h < 23;
            let window = if avenue {
                matches!(u, 2 | 3 | 6 | 10 | 14 | 19 | 20)
            } else {
                station.rem_euclid(5) < 2
            };
            if window && !sill {
                GLASS
            } else if projecting {
                if window { DARK } else { "gray_concrete" }
            } else {
                panel
            }
        }
        Site::Continental => {
            if !sill && station.rem_euclid(4) < 2 {
                GLASS
            } else if d >= 19 && h > 5 && h < top - 1 {
                "yellow_terracotta"
            } else if h == 11 || h == top - 3 {
                "cut_sandstone"
            } else {
                STONE
            }
        }
    }
}

fn tower(w: &mut World, site: Site) {
    let plan = site.plan();
    let porch = site == Site::Porchlight;
    let (ex, step, face, label) = if porch {
        (1208, 1, "north", "PORCHLIGHT")
    } else {
        (1086, -1, "south", "CONTINENTAL")
    };
    let ez = plan
        .keys()
        .filter(|&&(x, _)| x == ex)
        .map(|&(_, z)| z)
        .min_by_key(|z| step * z)
        .unwrap();
    let base = w.ground(ex, ez - step);
    for (&(x, z), &b) in &plan {
        let Bay { u, d, top } = b;
        let adjacent = |r| {
            DIR.iter()
                .map(|&(dx, dz)| plan.get(&(x + r * dx, z + r * dz)).map_or(0, |a| a.top))
                .min()
                .unwrap()
        };
        let near = adjacent(1);
        let recess =
            |a: &Bay| !porch && matches!(a.u, 9..=12 | 21..=24 | 34..=37 | 46..=49) && a.d < 2;
        let balcony = recess(&b);
        let return_wall = DIR
            .iter()
            .any(|&(dx, dz)| plan.get(&(x + dx, z + dz)).is_some_and(recess));
        let setback = porch && d <= 2 && (9..17).contains(&u);
        let edge = near < top;
        let g = w.ground(x, z);
        // Remove the generic roof, including equipment above the lower wings.
        for h in (g - base + 1).min(0)..=48 {
            let block = if h <= 0 {
                "stone_bricks"
            } else if h > top {
                if h == top + 1 && edge {
                    if porch { DARK } else { "smooth_quartz" }
                } else if !porch && top == 32 && h <= 36 && adjacent(h - top - 1) >= 32 {
                    "deepslate_tiles"
                } else if porch && (9..=14).contains(&u) && (12..=17).contains(&d) && h <= top + 3 {
                    if h == top + 3 {
                        DARK
                    } else {
                        "polished_andesite"
                    }
                } else if !porch
                    && !edge
                    && h == top + 1
                    && d >= 24
                    && u.rem_euclid(11) < 3
                    && d % 8 < 2
                {
                    "iron_trapdoor[half=top]"
                } else {
                    "air"
                }
            } else if h == top {
                if edge {
                    if porch { DARK } else { STONE }
                } else {
                    "stone"
                }
            } else if balcony && h >= 5 {
                match (h - 5) % 3 {
                    0 => "smooth_quartz",
                    1 if edge => "gray_stained_glass",
                    _ => "air",
                }
            } else if setback && h >= 5 && d < 1 {
                "air"
            } else if h > near || (return_wall && h >= 5) || (setback && h >= 5) {
                finish(site, b, h)
            } else if h >= 5 && (h - 5) % 3 == 0 {
                if adjacent(3) == 0 && (u + 2 * d + h).rem_euclid(13) == 0 {
                    LIGHT
                } else {
                    "birch_planks"
                }
            } else if h == 4 {
                if (u + d).rem_euclid(6) == 0 {
                    LIGHT
                } else {
                    "smooth_quartz"
                }
            } else {
                "air"
            };
            let old = w.get(x, base + h, z);
            if old.ends_with("_log") || old.contains("_leaves") || old.contains("_sign") {
                continue;
            }
            if block != "air" || old != "air" {
                w.set(x, base + h, z, block)
            }
        }
    }
    // Carve a square vestibule behind the diagonal glass. Keep even the
    // lettering and the canopy wholly inside the scan-converted perimeter.
    for dx in -2i32..=2 {
        for depth in -2..=5 {
            let (x, z) = (ex + dx, ez + step * depth);
            if !plan.contains_key(&(x, z)) {
                continue;
            }
            w.set(x, base, z, "polished_andesite");
            for h in 1..=4 {
                let block = if h == 4 {
                    if depth == 1 && dx.abs() == 1 {
                        LIGHT
                    } else {
                        DARK
                    }
                } else if dx.abs() == 2 {
                    DARK
                } else if depth == 3 && (dx != 0 || h == 3) {
                    GLASS
                } else {
                    "air"
                };
                w.set(x, base + h, z, block);
            }
        }
    }
    for (h, half) in [(1, "lower"), (2, "upper")] {
        w.set(
            ex,
            base + h,
            ez + 3 * step,
            &format!("dark_oak_door[facing={face},half={half}]"),
        );
    }
    // Cut back the old generic porch eave at the center of the new fascia.
    if w.get(ex, base + 4, ez - step).ends_with("_slab[type=top]") {
        w.set(ex, base + 4, ez - step, "air");
    }
    w.sign(
        ex,
        base + 4,
        ez,
        face,
        ["", label, "", ""],
        "dark_oak",
        "white",
    );
}

pub fn detail(w: &mut World) {
    tower(w, Site::Continental);
    tower(w, Site::Porchlight);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinct_wings_and_entrances() {
        for (site, x, step, levels) in [
            (Site::Continental, 1086, -1, &[17, 20, 29, 32][..]),
            (Site::Porchlight, 1208, 1, &[26][..]),
        ] {
            let plan = site.plan();
            for &h in levels {
                assert!(plan.values().filter(|b| b.top == h).count() > 80)
            }
            assert!(plan.keys().all(|&(x, z)| x * x + z * z < 2589988));
            let z = plan
                .keys()
                .filter(|&&(a, _)| a == x)
                .map(|&(_, z)| z)
                .min_by_key(|z| step * z)
                .unwrap();
            assert!(!plan.contains_key(&(x, z - step)));
            assert!((0..=6).all(|i| plan.contains_key(&(x, z + i * step))));
        }
    }

    #[test]
    fn porchlight_bays() {
        let panel = |u, h| finish(Site::Porchlight, Bay { u, d: 1, top: 26 }, h);
        assert_eq!(panel(2, 6), GLASS);
        assert_eq!(panel(4, 6), "gray_concrete");
        assert_eq!(panel(4, 24), "red_terracotta");
        assert_eq!(panel(16, 6), "light_gray_concrete");
    }
}
