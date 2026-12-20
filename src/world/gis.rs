//! Iterate the same cached ArcGIS pages that the fetch scripts validated.
//! A terminal page wins over any stale later files from a larger survey.
use serde_json::Value;
use std::fs;

pub(crate) fn read(path: &str) -> Value {
    let data =
        fs::read(path).unwrap_or_else(|e| panic!("{path} ({e}). Run bash scripts/fetch.sh first"));
    let doc: Value =
        serde_json::from_slice(&data).unwrap_or_else(|e| panic!("Bad GIS page {path} ({e})"));
    assert!(
        doc["features"].is_array(),
        "Missing features in {path}. Run bash scripts/fetch.sh"
    );
    doc
}

pub(crate) fn pages(prefix: &str, suffix: &'static str) -> impl Iterator<Item = Value> + use<> {
    let prefix = prefix.to_string();
    let mut next = Some(0usize);
    std::iter::from_fn(move || {
        let start = next?;
        let page = read(&format!("{prefix}{start}{suffix}"));
        next = (page["exceededTransferLimit"] == true).then_some(start + 1000);
        Some(page)
    })
}

pub(crate) fn civic(layer: &str) -> impl Iterator<Item = Value> {
    pages(&format!("data/civic/{layer}"), ".json")
}

pub(crate) fn features(layer: &str) -> impl Iterator<Item = Value> {
    civic(layer).flat_map(|mut page| std::mem::take(page["features"].as_array_mut().unwrap()))
}
