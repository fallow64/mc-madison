// The field uses unmodified Minecraft blocks. Number panels are added
// as native lettering separately so that the field itself is all wool.
pub fn turf(k: usize) -> String {
    match k {
        13 => "white_wool",
        14 => "green_concrete",
        _ => "green_wool",
    }
    .into()
}
