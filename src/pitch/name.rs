use core::fmt;
use core::str::FromStr;

use super::{Accidental, NoteLetter, PitchClass, SpelledPitch, SpellingPreference};
use crate::error::{Error, Notation, Quantity};
use crate::format::padded;
use crate::interval::Interval;

/// A note name without an octave: a letter and an accidental, such as C#
/// or Bb.
///
/// This is the spelled counterpart of a [`PitchClass`]. Two names are
/// equal only if they are spelled alike: C# and Db are different names
/// that are [enharmonic](Self::is_enharmonic_with).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NoteName {
    letter: NoteLetter,
    accidental: Accidental,
}

macro_rules! names {
    ($($(#[$doc:meta])* $name:ident = $letter:ident $accidental:ident;)*) => {
        $(
            $(#[$doc])*
            pub const $name: Self = Self::new(NoteLetter::$letter, Accidental::$accidental);
        )*
    };
}

impl NoteName {
    names! {
        /// C♭
        C_FLAT = C FLAT;
        /// C
        C = C NATURAL;
        /// C♯
        C_SHARP = C SHARP;
        /// D♭
        D_FLAT = D FLAT;
        /// D
        D = D NATURAL;
        /// D♯
        D_SHARP = D SHARP;
        /// E♭
        E_FLAT = E FLAT;
        /// E
        E = E NATURAL;
        /// E♯
        E_SHARP = E SHARP;
        /// F♭
        F_FLAT = F FLAT;
        /// F
        F = F NATURAL;
        /// F♯
        F_SHARP = F SHARP;
        /// G♭
        G_FLAT = G FLAT;
        /// G
        G = G NATURAL;
        /// G♯
        G_SHARP = G SHARP;
        /// A♭
        A_FLAT = A FLAT;
        /// A
        A = A NATURAL;
        /// A♯
        A_SHARP = A SHARP;
        /// B♭
        B_FLAT = B FLAT;
        /// B
        B = B NATURAL;
        /// B♯
        B_SHARP = B SHARP;
    }

    /// The name made of `letter` and `accidental`.
    #[must_use]
    pub const fn new(letter: NoteLetter, accidental: Accidental) -> Self {
        Self { letter, accidental }
    }

    /// The letter.
    #[must_use]
    pub const fn letter(self) -> NoteLetter {
        self.letter
    }

    /// The accidental.
    #[must_use]
    pub const fn accidental(self) -> Accidental {
        self.accidental
    }

    /// This name in octave `octave`, in scientific pitch notation.
    #[must_use]
    pub const fn in_octave(self, octave: i8) -> SpelledPitch {
        SpelledPitch::from_name(self, octave)
    }

    /// Semitones from C natural to this name, not reduced to an octave:
    /// -1 for Cb, 12 for B#.
    pub(crate) const fn semitones_from_c(self) -> i32 {
        self.letter.natural_semitones() as i32 + self.accidental.semitones() as i32
    }

    /// The pitch class this name sounds as.
    #[must_use]
    pub const fn pitch_class(self) -> PitchClass {
        PitchClass::from_semitones(self.semitones_from_c())
    }

    /// Whether the two names sound as the same pitch class, however they
    /// are spelled.
    ///
    /// ```
    /// use music_theory_core::NoteName;
    ///
    /// assert!(NoteName::C_SHARP.is_enharmonic_with(NoteName::D_FLAT));
    /// assert_ne!(NoteName::C_SHARP, NoteName::D_FLAT);
    /// ```
    #[must_use]
    pub const fn is_enharmonic_with(self, other: Self) -> bool {
        self.pitch_class().number() == other.pitch_class().number()
    }

    /// The simplest enharmonic name: a natural, or one sharp or flat.
    ///
    /// ```
    /// use music_theory_core::{NoteName, SpellingPreference};
    ///
    /// let e_sharp = NoteName::E_SHARP;
    /// assert_eq!(e_sharp.respell(SpellingPreference::Sharps), NoteName::F);
    /// ```
    #[must_use]
    pub const fn respell(self, preference: SpellingPreference) -> Self {
        self.pitch_class().spell(preference)
    }

    /// The name's position on the line of fifths: C is 0, G is 1, F is
    /// -1, and each sharp adds 7.
    ///
    /// The line of fifths orders names by the number of perfect fifths
    /// between them. Unlike the circle of fifths it never closes: F# is 6
    /// and Gb is -6.
    #[must_use]
    pub const fn fifths(self) -> i32 {
        7 * self.semitones_from_c() - 12 * self.letter.index() as i32
    }

    /// The name at `position` on the line of fifths.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if the name would need more accidentals than
    /// [`Accidental`] holds.
    pub fn from_fifths(position: i32) -> Result<Self, Error> {
        // F C G D A E B are positions -1 to 5; each further lap of seven
        // adds a sharp.
        const LETTERS: [NoteLetter; 7] = [
            NoteLetter::F,
            NoteLetter::C,
            NoteLetter::G,
            NoteLetter::D,
            NoteLetter::A,
            NoteLetter::E,
            NoteLetter::B,
        ];
        let shifted = i64::from(position) + 1;
        let letter = usize::try_from(shifted.rem_euclid(7))
            .ok()
            .and_then(|index| LETTERS.get(index).copied());
        let accidental = i8::try_from(shifted.div_euclid(7)).ok();
        match (letter, accidental) {
            (Some(letter), Some(accidental)) => Ok(Self::new(letter, Accidental::new(accidental))),
            _ => Err(Error::out_of_range(Quantity::LineOfFifths)),
        }
    }

    /// The name an interval away. The interval's direction counts: a
    /// descending third from C is A.
    ///
    /// The spelling follows the interval: the letter moves by its
    /// diatonic steps, and the accidental makes up the semitones.
    ///
    /// ```
    /// use music_theory_core::{Interval, NoteName};
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// assert_eq!(NoteName::C_SHARP.transpose(Interval::MAJOR_THIRD)?, NoteName::E_SHARP);
    /// assert_eq!(NoteName::D_FLAT.transpose(Interval::MAJOR_THIRD)?, NoteName::F);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if the result would need more accidentals
    /// than [`Accidental`] holds.
    pub fn transpose(self, interval: Interval) -> Result<Self, Error> {
        let position = i32::from(self.letter.index()) + interval.steps();
        let letter = self.letter.shifted(interval.steps());
        let natural = 12 * position.div_euclid(7) + i32::from(letter.natural_semitones());
        let accidental = self.semitones_from_c() + interval.semitones() - natural;
        i8::try_from(accidental)
            .map(|accidental| Self::new(letter, Accidental::new(accidental)))
            .map_err(|_| Error::out_of_range(Quantity::Accidental))
    }

    /// The ascending interval from this name up to the next `other`:
    /// between a unison and a seventh.
    ///
    /// Without octaves there is no telling which of the two names is
    /// higher, so the answer is always the one going up. For a signed
    /// interval between two pitches, use [`Interval::between`].
    ///
    /// Two names on the same letter are a unison apart, and a unison that
    /// lowers the note (C# to C) is a descending augmented unison: that
    /// one case is not ascending.
    ///
    /// ```
    /// use music_theory_core::{Interval, NoteName};
    ///
    /// assert_eq!(NoteName::C.interval_to(NoteName::E_FLAT), Interval::MINOR_THIRD);
    /// assert_eq!(NoteName::E_FLAT.interval_to(NoteName::C), Interval::MAJOR_SIXTH);
    /// ```
    #[must_use]
    pub fn interval_to(self, other: Self) -> Interval {
        let steps =
            (i32::from(other.letter.index()) - i32::from(self.letter.index())).rem_euclid(7);
        let wrapped = if other.letter.index() < self.letter.index() {
            12
        } else {
            0
        };
        let semitones = other.semitones_from_c() + wrapped - self.semitones_from_c();
        // Seven letters and two `i8` accidentals keep both far inside the
        // interval's range.
        Interval::from_parts(steps, semitones)
    }
}

/// Writes the name in ASCII (`C#`, `Bb`); the alternate form `{:#}` uses
/// the Unicode accidentals (`C♯`, `B♭`). Width, fill and alignment apply
/// as they do to a string.
impl fmt::Display for NoteName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unicode = f.alternate();
        padded(f, self.length(unicode), |f| self.write(f, unicode))
    }
}

impl NoteName {
    /// Writes the name with no padding: in Unicode, or in ASCII.
    pub(crate) fn write(self, f: &mut fmt::Formatter<'_>, unicode: bool) -> fmt::Result {
        fmt::Write::write_char(f, self.letter.to_char())?;
        self.accidental.write(f, unicode)
    }

    /// How many characters [`Self::write`] writes.
    pub(crate) fn length(self, unicode: bool) -> usize {
        1 + self.accidental.length(unicode)
    }

    /// Reads a note name at the start of `s` and returns it with the rest
    /// of the string.
    pub(crate) fn split_prefix(s: &str) -> Option<(Self, &str)> {
        let first = s.chars().next()?;
        let letter = NoteLetter::from_char(first)?;
        let (accidental, rest) = Accidental::split_prefix(&s[first.len_utf8()..])?;
        Some((Self::new(letter, accidental), rest))
    }
}

impl FromStr for NoteName {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match Self::split_prefix(s) {
            Some((name, "")) => Ok(name),
            _ => Err(Error::parse(Notation::NoteName, s)),
        }
    }
}
