//! Five-pixel capitals shared by the handheld atlas and the overhead plan.
//! M, N and W get extra width for their diagonals.
pub(crate) fn width(c: u8) -> i32 {
    if matches!(c, b'M' | b'N' | b'W') {
        5
    } else {
        3
    }
}
pub(crate) fn rows(c: u8) -> [u8; 5] {
    let glyph = match c {
        b' ' => [0; 5],
        b'0' => [7, 5, 5, 5, 7],
        b'1' => [2, 6, 2, 2, 7],
        b'2' => [7, 1, 7, 4, 7],
        b'3' => [7, 1, 7, 1, 7],
        b'5' => [7, 4, 7, 1, 7],
        b'6' => [7, 4, 7, 5, 7],
        b'7' => [7, 1, 2, 2, 2],
        b'8' => [7, 5, 7, 5, 7],
        b'9' => [7, 5, 7, 1, 7],
        b'4' => [5, 5, 7, 1, 1],
        b'B' => [6, 5, 6, 5, 6],
        b'F' => [7, 4, 6, 4, 4],
        b'G' => [7, 4, 5, 5, 7],
        b'J' => [1, 1, 1, 5, 7],
        b'Q' => [7, 5, 5, 7, 1],
        b'S' => [7, 4, 7, 1, 7],
        b'W' => [17, 17, 21, 21, 10],
        b'X' => [5, 5, 2, 5, 5],
        b'Y' => [5, 5, 2, 2, 2],
        b'A' => [2, 5, 7, 5, 5],
        b'C' => [7, 4, 4, 4, 7],
        b'D' => [6, 5, 5, 5, 6],
        b'E' => [7, 4, 6, 4, 7],
        b'H' => [5, 5, 7, 5, 5],
        b'I' => [7, 2, 2, 2, 7],
        b'K' => [5, 5, 6, 5, 5],
        b'L' => [4, 4, 4, 4, 7],
        b'M' => [17, 27, 21, 17, 17],
        b'N' => [17, 25, 21, 19, 17],
        b'O' => [7, 5, 5, 5, 7],
        b'P' => [6, 5, 6, 4, 4],
        b'R' => [6, 5, 6, 5, 5],
        b'T' => [7, 2, 2, 2, 2],
        b'U' => [5, 5, 5, 5, 7],
        b'V' => [5, 5, 5, 5, 2],
        b'Z' => [7, 1, 2, 4, 7],
        _ => unreachable!(),
    };

    glyph
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels_fit() {
        for c in (b'A'..=b'Z').chain(b'0'..=b'9') {
            let rows = rows(c);
            assert!(rows.iter().all(|&r| r > 0 && r < (1 << width(c))));
        }
    }
}
