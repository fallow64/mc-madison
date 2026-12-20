//! Athletic venues and the Camp Randall grounds.
pub(crate) mod arena;
pub(crate) mod fieldhouse;
pub(crate) mod materials;
pub(crate) mod memorial;
pub(crate) mod randall;
pub(crate) mod recreation;
mod south_club;

use crate::World;

pub(crate) fn venues(w: &mut World) {
    arena::detail(w);
    recreation::detail(w);
    randall::detail(w);
    fieldhouse::detail(w);
    south_club::detail(w);
}
