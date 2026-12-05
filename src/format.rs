//! Formatting helpers shared by the notation types.

use core::fmt::{self, Alignment, Write};

/// Writes `body`, padded to the formatter's width as a string would be:
/// left-aligned unless asked otherwise. `length` is how many characters
/// `body` writes.
///
/// The notation types build their text piece by piece without allocating,
/// so they cannot hand it to [`fmt::Formatter::pad`].
pub(crate) fn padded(
    f: &mut fmt::Formatter<'_>,
    length: usize,
    body: impl FnOnce(&mut fmt::Formatter<'_>) -> fmt::Result,
) -> fmt::Result {
    let padding = f.width().map_or(0, |width| width.saturating_sub(length));
    let (before, after) = match f.align() {
        Some(Alignment::Right) => (padding, 0),
        Some(Alignment::Center) => (padding / 2, padding - padding / 2),
        Some(Alignment::Left) | None => (0, padding),
    };
    let fill = f.fill();
    for _ in 0..before {
        f.write_char(fill)?;
    }
    body(f)?;
    for _ in 0..after {
        f.write_char(fill)?;
    }
    Ok(())
}

/// How many characters `number` takes in decimal, sign included.
pub(crate) fn decimal_length(number: i32) -> usize {
    let mut digits = 1;
    let mut rest = number.unsigned_abs() / 10;
    while rest > 0 {
        digits += 1;
        rest /= 10;
    }
    digits + usize::from(number < 0)
}
