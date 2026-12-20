//! Street fronts, signs, shop floors and theaters.
pub(crate) mod avenue;
mod bookstore;
pub(crate) mod brunch;
pub(crate) mod king;
pub(crate) mod locals;
pub(crate) mod mifflin;
mod mmoca;
pub(crate) mod square;
pub(crate) mod state_street;
pub(crate) mod theaters;

use crate::World;

pub(crate) fn detail(w: &mut World) {
    state_street::detail(w);
    bookstore::detail(w);
    theaters::detail(w);
    mmoca::detail(w);
    brunch::detail(w);
    locals::detail(w);
    avenue::detail(w);
    square::detail(w);
    king::detail(w);
    mifflin::detail(w);
}
