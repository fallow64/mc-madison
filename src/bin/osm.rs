use osmpbfreader::*;
use serde_json::json;
use std::{collections::HashMap, io::Write};
fn main() {
    let mut p = OsmPbfReader::new(std::fs::File::open("data/wi.pbf").unwrap());
    let mut nodes = HashMap::new();
    let mut ways = HashMap::new();
    let mut out = std::io::BufWriter::new(std::fs::File::create("data/ways.tmp").unwrap());
    for obj in p.par_iter() {
        match obj.unwrap() {
            OsmObj::Node(n)
                if (n.lat() - 43.072731).abs() < 0.023 && (n.lon() + 89.393353).abs() < 0.032 =>
            {
                let (y, x, _) = utm::to_utm_wgs84(n.lat(), n.lon(), 16);
                let pt = [x - 305148.088, 4771671.624 - y];
                nodes.insert(n.id, pt);
                if !n.tags.is_empty() {
                    writeln!(out,"{}",json!({"points":[pt],"tags":n.tags.iter().map(|(k,v)|(k.as_str(),v.as_str())).collect::<HashMap<_,_>>()})).unwrap();
                }
            }
            OsmObj::Way(w) if w.nodes.iter().any(|id| nodes.contains_key(id)) => {
                let pts: Vec<_> = w
                    .nodes
                    .iter()
                    .filter_map(|id| nodes.get(id).copied())
                    .collect();
                if !w.tags.is_empty() {
                    writeln!(out,"{}",json!({"points":pts,"tags":w.tags.iter().map(|(k,v)|(k.as_str(),v.as_str())).collect::<HashMap<_,_>>()})).unwrap();
                }
                ways.insert(w.id, pts);
            }
            OsmObj::Relation(r) if r.tags.contains_key("building") => {
                let rings = |role: &str| {
                    r.refs
                        .iter()
                        .filter(|a| a.role == role)
                        .filter_map(|a| {
                            if let OsmId::Way(id) = a.member {
                                ways.get(&id)
                            } else {
                                None
                            }
                        })
                        .collect::<Vec<_>>()
                };
                for pts in rings("outer") {
                    writeln!(out,"{}",json!({"points":pts,"tags":r.tags.iter().map(|(k,v)|(k.as_str(),v.as_str())).collect::<HashMap<_,_>>(),"holes":rings("inner")})).unwrap();
                }
            }
            _ => {}
        }
    }
    out.flush().unwrap();
    std::fs::rename("data/ways.tmp", "data/ways.jsonl").unwrap();
}
