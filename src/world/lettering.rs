//! Hand-painted lettering at a few prominent sites, using ordinary Java
//! text displays. World materials keep their unmodified vanilla textures.
use crate::World;
pub struct Lettering {
    pub pos: [f64; 3],
    pub angles: [f32; 2],
    pub scale: [f32; 2],
    pub text: String,
    pub color: String,
    pub shadow: bool,
}
impl World {
    pub fn inscription(
        &mut self,
        pos: [f64; 3],
        angles: [f32; 2],
        scale: [f32; 2],
        text: &str,
        color: &str,
        shadow: bool,
    ) {
        self.lettering.push(Lettering {
            pos,
            angles,
            scale,
            text: text.into(),
            color: color.into(),
            shadow,
        });
    }
}
