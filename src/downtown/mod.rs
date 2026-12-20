//! Isthmus landmarks, Capitol Square and public art.
pub(crate) mod art;
pub(crate) mod bassett;
pub(crate) mod capitol;
mod centre;
pub(crate) mod childrens;
pub(crate) mod cityhall;
pub(crate) mod county;
pub(crate) mod east_wash;
pub(crate) mod grand_terrace;
pub(crate) mod heritage;
pub(crate) mod highrises;
pub(crate) mod hotels;
pub(crate) mod langdon;
pub(crate) mod libraries;
pub(crate) mod mansion;
pub(crate) mod monona;
mod nolen_shore;
mod possible_opolis;
mod regent;
pub(crate) mod spires;
mod west_main;
mod west_wash;

use crate::World;

pub(crate) fn skyline(w: &mut World) {
    hotels::detail(w);
    east_wash::detail(w);
    highrises::detail(w);
    bassett::detail(w);
    west_main::detail(w);
    west_wash::detail(w);
    nolen_shore::detail(w);
    centre::detail(w);
    regent::detail(w);
}

pub(crate) fn mansion_hill(w: &mut World) {
    mansion::detail(w);
    langdon::detail(w);
}

pub(crate) fn landmarks(w: &mut World) {
    spires::detail(w);
    heritage::detail(w);
    childrens::detail(w);
    possible_opolis::detail(w);
    art::detail(w);
}
