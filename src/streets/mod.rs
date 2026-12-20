//! Transport, paving, bridges, signage and street furniture.
pub(crate) mod grade;
pub(crate) mod john_nolen;
pub(crate) mod lighting;
pub(crate) mod lotpaint;
pub(crate) mod medians;
pub(crate) mod rails;
pub(crate) mod railway;
pub(crate) mod roads;
pub(crate) mod signage;
pub(crate) mod streetlife;
pub(crate) mod transit;
pub(crate) mod underpasses;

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
