//! Street fronts, signs, shop floors and theaters.
mod anthology;
pub(crate) mod avenue;
mod bookstore;
pub(crate) mod brunch;
mod echo;
mod goodmans;
mod grocer;
mod hardware;
pub(crate) mod king;
pub(crate) mod locals;
mod mactaggarts;
pub(crate) mod mifflin;
mod mmoca;
mod sencha;
pub(crate) mod square;
pub(crate) mod state_street;
mod tempest;
pub(crate) mod theaters;
mod wash;
mod wort;

use crate::World;

pub(crate) fn detail(w: &mut World) {
    state_street::detail(w);
    grocer::detail(w);
    anthology::detail(w);
    sencha::detail(w);
    goodmans::detail(w);
    bookstore::detail(w);
    theaters::detail(w);
    mmoca::detail(w);
    brunch::detail(w);
    locals::detail(w);
    avenue::detail(w);
    square::detail(w);
    king::detail(w);
    tempest::detail(w);
    mifflin::detail(w);
    mactaggarts::detail(w);
    wash::detail(w);
    hardware::detail(w);
    echo::detail(w);
    wort::detail(w);
}
