use core::fmt;
use core::str::FromStr;

use crate::error::{Error, Notation};
use crate::format::padded;

/// An alteration of a natural note, in semitones.
///
/// Positive values are sharps and negative values are flats, so the type
/// holds the common five (double flat to double sharp) and any accidental
/// beyond them: a triple sharp is `Accidental::new(3)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Accidental(i8);

impl Accidental {
    /// Two semitones down: `bb`.
    pub const DOUBLE_FLAT: Self = Self(-2);
    /// One semitone down: `b`.
    pub const FLAT: Self = Self(-1);
    /// No alteration.
    pub const NATURAL: Self = Self(0);
    /// One semitone up: `#`.
    pub const SHARP: Self = Self(1);
    /// Two semitones up: `##`, also written `x`.
    pub const DOUBLE_SHARP: Self = Self(2);

    /// An accidental that alters a note by `semitones`.
    #[must_use]
    pub const fn new(semitones: i8) -> Self {
        Self(semitones)
    }

    /// The alteration in semitones: negative for flats.
    #[must_use]
    pub const fn semitones(self) -> i8 {
        self.0
    }

    /// Reads the accidental signs at the start of `s`, and returns the
    /// accidental with the rest of the string.
    ///
    /// Sharps and flats do not mix, and a natural sign stands alone. `None`
    /// if they do mix, or if the alteration does not fit the type.
    pub(crate) fn split_prefix(s: &str) -> Option<(Self, &str)> {
        let mut total: i32 = 0;
        let mut natural = false;
        let mut rest = s;
        for (position, character) in s.char_indices() {
            let step = match character {
                '#' | '♯' => 1,
                'x' | '𝄪' => 2,
                'b' | '♭' => -1,
                '𝄫' => -2,
                '♮' if position == 0 => {
                    natural = true;
                    rest = &s[character.len_utf8()..];
                    continue;
                }
                _ => break,
            };
            if natural || total.signum() * step < 0 {
                return None;
            }
            total += step;
            rest = &s[position + character.len_utf8()..];
        }
        Some((Self(i8::try_from(total).ok()?), rest))
    }
}

/// Writes the accidental in ASCII (`#`, `##`, `b`, `bb`); the alternate
/// form `{:#}` writes the Unicode signs (`♯`, `𝄪`, `♭`, `𝄫`). A natural
/// writes nothing in either form. Width, fill and alignment apply as they
/// do to a string.
impl fmt::Display for Accidental {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unicode = f.alternate();
        padded(f, self.length(unicode), |f| self.write(f, unicode))
    }
}

impl Accidental {
    /// Writes the signs with no padding: in Unicode, or in ASCII.
    pub(crate) fn write(self, f: &mut fmt::Formatter<'_>, unicode: bool) -> fmt::Result {
        use fmt::Write;
        let count = self.0.unsigned_abs();
        let sharp = self.0 > 0;
        if unicode {
            if count % 2 == 1 {
                f.write_char(if sharp { '♯' } else { '♭' })?;
            }
            for _ in 0..count / 2 {
                f.write_char(if sharp { '𝄪' } else { '𝄫' })?;
            }
        } else {
            for _ in 0..count {
                f.write_char(if sharp { '#' } else { 'b' })?;
            }
        }
        Ok(())
    }

    /// How many characters [`Self::write`] writes.
    pub(crate) fn length(self, unicode: bool) -> usize {
        let count = usize::from(self.0.unsigned_abs());
        if unicode {
            count / 2 + count % 2
        } else {
            count
        }
    }
}

impl FromStr for Accidental {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match Self::split_prefix(s) {
            Some((accidental, "")) => Ok(accidental),
            _ => Err(Error::parse(Notation::Accidental, s)),
        }
    }
}
