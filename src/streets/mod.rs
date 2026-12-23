//! Transport, paving, bridges, signage and street furniture.
pub(crate) mod alleys;
pub(crate) mod arrivals;
pub(crate) mod bedford;
pub(crate) mod bookboxes;
pub(crate) mod courts;
pub(crate) mod curb;
pub(crate) mod east_walks;
pub(crate) mod edges;
pub(crate) mod fleet;
pub(crate) mod grade;
pub(crate) mod john_nolen;
pub(crate) mod landings;
pub(crate) mod lighting;
pub(crate) mod lotpaint;
pub(crate) mod medians;
pub(crate) mod path_edges;
pub(crate) mod rails;
pub(crate) mod railway;
pub(crate) mod roads;
pub(crate) mod signage;
pub(crate) mod streetlife;
pub(crate) mod transit;
pub(crate) mod tree_bays;
pub(crate) mod underpasses;
pub(crate) mod west_walks;

use crate::World;

pub(crate) fn furnish(w: &mut World) {
    streetlife::detail(w);
    transit::detail(w);
    medians::detail(w);
    lotpaint::detail(w);
    railway::detail(w);
}

pub(crate) fn fixtures(w: &mut World) {
    signage::detail(w);
    lighting::detail(w);
    underpasses::detail(w);
}
