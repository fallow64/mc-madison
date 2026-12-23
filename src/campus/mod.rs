//! UW–Madison landmarks and the pedestrian network.
pub(crate) mod agricultural;
pub(crate) mod alumni_park;
pub(crate) mod bascom;
pub(crate) mod carts;
mod chadbourne;
mod college_library;
mod computer_sciences;
pub(crate) mod discovery;
pub(crate) mod east_mall;
pub(crate) mod engineering;
mod geology;
pub(crate) mod grainger;
pub(crate) mod hilltops;
mod humanities;
pub(crate) mod johnson;
pub(crate) mod morgridge;
pub(crate) mod music;
mod physics;
mod rathskeller;
pub(crate) mod redbrick;
pub(crate) mod residence_halls;
mod sett;
pub(crate) mod society;
pub(crate) mod union;
pub(crate) mod uw_paths;
mod vilas;
pub(crate) mod yard;

use crate::World;

pub(crate) fn landmarks(w: &mut World) {
    bascom::detail(w);
    residence_halls::detail(w);
    discovery::detail(w);
    engineering::detail(w);
    morgridge::detail(w);
    hilltops::detail(w);
    union::detail(w);
    redbrick::detail(w);
}

pub(crate) fn academic(w: &mut World) {
    music::detail(w);
    grainger::detail(w);
    society::detail(w);
    computer_sciences::detail(w);
    vilas::detail(w);
    humanities::detail(w);
    chadbourne::detail(w);
    college_library::detail(w);
    sett::detail(w);
    geology::detail(w);
    physics::detail(w);
    east_mall::detail(w);
}
