//! Square notation, shared by the window and the save-file reader.
//!
//! Squares are named with a column letter and a one-based row number counted
//! from the top, so `"d3"` is row 2, column 3 — the same convention the Python
//! edition prints around its board.

/// Square name for an index on a board of *size*.
pub fn square_name(size: u8, index: u8) -> String {
    let row = index / size;
    let col = index % size;
    format!("{}{}", (b'a' + col) as char, row + 1)
}

/// Parse a square name on a board of *size*, rejecting anything off the board.
pub fn parse_square(size: u8, text: &str) -> Option<u8> {
    let mut chars = text.trim().chars();
    let letter = chars.next()?.to_ascii_lowercase();
    if !letter.is_ascii_lowercase() {
        return None;
    }
    let col = (letter as u8).wrapping_sub(b'a');
    let digits: String = chars.collect();
    let row: u8 = digits.parse::<u8>().ok()?.checked_sub(1)?;
    if col >= size || row >= size {
        return None;
    }
    Some(row * size + col)
}
