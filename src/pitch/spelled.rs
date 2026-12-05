use core::cmp::Ordering;
use core::fmt;
use core::str::FromStr;

use super::{AbsolutePitch, Accidental, NoteLetter, NoteName, PitchClass, SpellingPreference};
use crate::error::{Error, Notation, Quantity};
use crate::format::{decimal_length, padded};
use crate::interval::Interval;

/// A note name in an octave: C#4, Bb2. The spelled counterpart of an
/// [`AbsolutePitch`].
///
/// The octave is that of scientific pitch notation and belongs to the
/// letter: every C starts a new octave, whatever its accidental. So B#3
/// sounds as C4 does, and Cb4 as B3 does.
///
/// Three bytes, `Copy`, and no allocation in any operation but parsing
/// errors.
///
/// # Ordering
///
/// Pitches order by how high they sound, and two enharmonic pitches by
/// their staff position: C#4 < Db4. The order is total and agrees with
/// equality.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SpelledPitch {
    name: NoteName,
    octave: i8,
}

impl SpelledPitch {
    /// The pitch spelled with `letter` and `accidental` in `octave`.
    #[must_use]
    pub const fn new(letter: NoteLetter, accidental: Accidental, octave: i8) -> Self {
        Self::from_name(NoteName::new(letter, accidental), octave)
    }

    /// The pitch named `name` in `octave`.
    #[must_use]
    pub const fn from_name(name: NoteName, octave: i8) -> Self {
        Self { name, octave }
    }

    /// The note name, without the octave.
    #[must_use]
    pub const fn name(self) -> NoteName {
        self.name
    }

    /// The letter.
    #[must_use]
    pub const fn letter(self) -> NoteLetter {
        self.name.letter()
    }

    /// The accidental.
    #[must_use]
    pub const fn accidental(self) -> Accidental {
        self.name.accidental()
    }

    /// The octave the pitch is written in. For the octave it sounds in,
    /// which differs for a name like B#, convert
    /// [to an absolute pitch](Self::to_absolute).
    #[must_use]
    pub const fn octave(self) -> i8 {
        self.octave
    }

    /// The staff position: diatonic steps above C0, counting letters only.
    #[must_use]
    pub const fn diatonic_position(self) -> i32 {
        7 * self.octave as i32 + self.name.letter().index() as i32
    }

    /// Semitones above C0, in twelve-tone terms.
    #[must_use]
    pub const fn semitones_from_c0(self) -> i32 {
        12 * self.octave as i32 + self.name.semitones_from_c()
    }

    /// The unspelled pitch this sounds as.
    #[must_use]
    pub const fn to_absolute(self) -> AbsolutePitch {
        AbsolutePitch::from_spelled(self)
    }

    /// The pitch class this sounds as.
    #[must_use]
    pub const fn pitch_class(self) -> PitchClass {
        self.name.pitch_class()
    }

    /// Whether the two pitches sound alike in twelve-tone terms, however
    /// they are spelled.
    ///
    /// ```
    /// use music_theory_core::SpelledPitch;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let b_sharp: SpelledPitch = "B#3".parse()?;
    /// let c: SpelledPitch = "C4".parse()?;
    /// assert!(b_sharp.is_enharmonic_with(c));
    /// assert_ne!(b_sharp, c);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub const fn is_enharmonic_with(self, other: Self) -> bool {
        self.semitones_from_c0() == other.semitones_from_c0()
    }

    /// The simplest enharmonic spelling: a natural, or one sharp or flat.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if the respelled octave does not fit: only
    /// within an octave of the type's limits.
    pub fn respell(self, preference: SpellingPreference) -> Result<Self, Error> {
        self.to_absolute().spell(preference)
    }

    /// The pitch an interval away, in the interval's direction.
    ///
    /// The spelling follows the interval: the letter and octave move by
    /// its diatonic steps, and the accidental makes up the semitones. A
    /// major third above C#4 is E#4, never F4.
    ///
    /// ```
    /// use music_theory_core::{Interval, SpelledPitch};
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let pitch: SpelledPitch = "A4".parse()?;
    /// assert_eq!(pitch.transpose(Interval::MINOR_THIRD)?.to_string(), "C5");
    /// assert_eq!(pitch.transpose(-Interval::PERFECT_FIFTH)?.to_string(), "D4");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if the result would need an octave or an
    /// accidental the type cannot hold.
    pub fn transpose(self, interval: Interval) -> Result<Self, Error> {
        let position = self.diatonic_position() + interval.steps();
        let letter = self.letter().shifted(interval.steps());
        let octave = position.div_euclid(7);
        let natural = 12 * octave + i32::from(letter.natural_semitones());
        let accidental = self.semitones_from_c0() + interval.semitones() - natural;
        let octave = i8::try_from(octave).map_err(|_| Error::out_of_range(Quantity::Octave))?;
        let accidental =
            i8::try_from(accidental).map_err(|_| Error::out_of_range(Quantity::Accidental))?;
        Ok(Self::new(letter, Accidental::new(accidental), octave))
    }

    /// The interval from this pitch to `other`: descending if `other` is
    /// written lower. The same as [`Interval::between`].
    #[must_use]
    pub fn interval_to(self, other: Self) -> Interval {
        Interval::between(self, other)
    }
}

impl Ord for SpelledPitch {
    fn cmp(&self, other: &Self) -> Ordering {
        self.semitones_from_c0()
            .cmp(&other.semitones_from_c0())
            .then_with(|| self.diatonic_position().cmp(&other.diatonic_position()))
    }
}

impl PartialOrd for SpelledPitch {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Writes the pitch in ASCII (`C#4`, `Bb-1`); the alternate form `{:#}`
/// uses the Unicode accidentals (`C♯4`). Width, fill and alignment apply
/// as they do to a string.
impl fmt::Display for SpelledPitch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unicode = f.alternate();
        let length = self.name.length(unicode) + decimal_length(i32::from(self.octave));
        padded(f, length, |f| {
            self.name.write(f, unicode)?;
            write!(f, "{}", self.octave)
        })
    }
}

impl FromStr for SpelledPitch {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let error = || Error::parse(Notation::SpelledPitch, s);
        let (name, octave) = NoteName::split_prefix(s).ok_or_else(error)?;
        // `i8::from_str` would take "+4"; an octave is digits, or a minus
        // sign and digits.
        if octave.starts_with('+') {
            return Err(error());
        }
        let octave = octave.parse().map_err(|_| error())?;
        Ok(Self::from_name(name, octave))
    }
}
