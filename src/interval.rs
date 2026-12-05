//! Intervals: the distance between two spelled pitches.
//!
//! An [`Interval`] is two signed numbers: how many diatonic steps
//! (letters) it spans, and how many semitones. Both are needed. The
//! semitones alone cannot tell an augmented fourth (C to F#) from a
//! diminished fifth (C to Gb), and it is the steps that decide which
//! letter a transposed note lands on.
//!
//! The familiar description, a [quality](IntervalQuality) and a number
//! ("minor third"), is derived from the two.

use core::fmt;
use core::ops::{Add, Neg, Sub};
use core::str::FromStr;

use crate::error::{Error, Notation, Quantity};
use crate::format::{decimal_length, padded};
use crate::pitch::SpelledPitch;

/// Semitones from the tonic to each degree of the major scale: the sizes
/// of the perfect and major intervals within an octave.
const MAJOR_SCALE: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

/// Whether intervals on this step of the scale (0 for unisons, 3 for
/// fourths) are perfect rather than major or minor.
const fn is_perfect_step(step: i32) -> bool {
    matches!(step, 0 | 3 | 4)
}

/// The quality of an interval: what, with its number, names it.
///
/// Unisons, fourths, fifths and their compounds are perfect, augmented or
/// diminished. Seconds, thirds, sixths, sevenths and their compounds are
/// major, minor, augmented or diminished.
///
/// Augmented and diminished carry a degree: 1 is augmented, 2 is doubly
/// augmented, and so on. A degree of 0 names no quality and is refused by
/// [`Interval::new`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntervalQuality {
    /// Narrower than perfect or minor, by this many semitones.
    Diminished(u16),
    /// A semitone narrower than major.
    Minor,
    /// The unaltered unison, fourth, fifth or octave.
    Perfect,
    /// The second, third, sixth or seventh of the major scale.
    Major,
    /// Wider than perfect or major, by this many semitones.
    Augmented(u16),
}

/// Which way an interval goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    /// The second pitch is higher.
    Ascending,
    /// The second pitch is lower.
    Descending,
    /// The two pitches are the same: a perfect unison.
    Level,
}

/// How an interval is classed between consonance and dissonance, from its
/// spelling alone. See [`Interval::consonance`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Consonance {
    /// Perfect unisons, fourths, fifths, octaves and their compounds.
    Perfect,
    /// Major and minor thirds and sixths and their compounds.
    Imperfect,
    /// Seconds, sevenths, and every augmented or diminished interval.
    Dissonant,
}

/// A musical interval: a signed number of diatonic steps and a signed
/// number of semitones.
///
/// A positive interval ascends and a negative one descends; negating an
/// interval turns it around. Four bytes and `Copy`.
///
/// ```
/// use music_theory_core::{Interval, IntervalQuality};
///
/// let tritone = Interval::AUGMENTED_FOURTH;
/// assert_eq!(tritone.steps(), 3);
/// assert_eq!(tritone.semitones(), 6);
/// assert_eq!(tritone.quality(), IntervalQuality::Augmented(1));
/// assert_eq!(tritone.number(), 4);
///
/// // The same six semitones, spelled across five letters.
/// assert_ne!(tritone, Interval::DIMINISHED_FIFTH);
/// assert!(tritone.is_enharmonic_with(Interval::DIMINISHED_FIFTH));
/// ```
///
/// # Range
///
/// An interval spans at most 1024 octaves ([`Self::MAX_STEPS`] diatonic
/// steps) and is at most 1024 times augmented or diminished
/// ([`Self::MAX_DEGREE`]). Every interval between two [`SpelledPitch`]
/// values is far inside that, and every method here stays inside it.
/// Constructors check it; the `+` and `-` operators panic beyond it, and
/// [`checked_add`](Self::checked_add) and
/// [`checked_sub`](Self::checked_sub) do not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Interval {
    steps: i16,
    semitones: i16,
}

macro_rules! intervals {
    ($($(#[$doc:meta])* $name:ident = $steps:literal, $semitones:literal;)*) => {
        $(
            $(#[$doc])*
            pub const $name: Self = Self { steps: $steps, semitones: $semitones };
        )*
    };
}

impl Interval {
    intervals! {
        /// P1: no distance at all.
        PERFECT_UNISON = 0, 0;
        /// A1: a chromatic semitone, C to C#.
        AUGMENTED_UNISON = 0, 1;
        /// m2: a diatonic semitone, C to Db.
        MINOR_SECOND = 1, 1;
        /// M2: a whole tone.
        MAJOR_SECOND = 1, 2;
        /// A2: C to D#.
        AUGMENTED_SECOND = 1, 3;
        /// m3
        MINOR_THIRD = 2, 3;
        /// M3
        MAJOR_THIRD = 2, 4;
        /// d4: C to Fb.
        DIMINISHED_FOURTH = 3, 4;
        /// P4
        PERFECT_FOURTH = 3, 5;
        /// A4: the tritone spelled as a fourth, C to F#.
        AUGMENTED_FOURTH = 3, 6;
        /// d5: the tritone spelled as a fifth, C to Gb.
        DIMINISHED_FIFTH = 4, 6;
        /// P5
        PERFECT_FIFTH = 4, 7;
        /// A5: C to G#.
        AUGMENTED_FIFTH = 4, 8;
        /// m6
        MINOR_SIXTH = 5, 8;
        /// M6
        MAJOR_SIXTH = 5, 9;
        /// A6: C to A#.
        AUGMENTED_SIXTH = 5, 10;
        /// d7: C to Bbb.
        DIMINISHED_SEVENTH = 6, 9;
        /// m7
        MINOR_SEVENTH = 6, 10;
        /// M7
        MAJOR_SEVENTH = 6, 11;
        /// P8
        PERFECT_OCTAVE = 7, 12;
        /// m9
        MINOR_NINTH = 8, 13;
        /// M9
        MAJOR_NINTH = 8, 14;
        /// A9: the "sharp nine", C to D# an octave up.
        AUGMENTED_NINTH = 8, 15;
        /// m10
        MINOR_TENTH = 9, 15;
        /// M10
        MAJOR_TENTH = 9, 16;
        /// P11
        PERFECT_ELEVENTH = 10, 17;
        /// A11: the "sharp eleven".
        AUGMENTED_ELEVENTH = 10, 18;
        /// P12
        PERFECT_TWELFTH = 11, 19;
        /// m13: the "flat thirteen".
        MINOR_THIRTEENTH = 12, 20;
        /// M13
        MAJOR_THIRTEENTH = 12, 21;
        /// P15: two octaves.
        PERFECT_FIFTEENTH = 14, 24;
    }

    /// The most diatonic steps an interval spans, in either direction:
    /// 1024 octaves.
    pub const MAX_STEPS: i32 = 7 * 1024;

    /// The highest degree of augmentation or diminution: an interval is at
    /// most 1024 times augmented or diminished.
    pub const MAX_DEGREE: u16 = 1024;

    /// Whether the two numbers make an interval inside the type's range.
    ///
    /// The range is stated on the name of the interval (its number and
    /// the degree of its quality) rather than on the raw semitones, so
    /// that negating, reducing and inverting an interval, which keep or
    /// mirror the quality, can never leave it.
    fn in_range(steps: i32, semitones: i32) -> bool {
        // `unsigned_abs`, because `i32::MIN` has no `abs`.
        if steps.unsigned_abs() > Self::MAX_STEPS.unsigned_abs()
            || semitones.unsigned_abs() > u32::from(i16::MAX.unsigned_abs())
        {
            return false;
        }
        // Measure the ascending form, as `quality` does.
        let descending = steps < 0 || (steps == 0 && semitones < 0);
        let (steps, semitones) = if descending {
            (-steps, -semitones)
        } else {
            (steps, semitones)
        };
        let offset = semitones - (12 * (steps / 7) + MAJOR_SCALE[Self::scale_index(steps)]);
        let degree = i32::from(Self::MAX_DEGREE);
        let lowest = if is_perfect_step(steps % 7) {
            -degree
        } else {
            -degree - 1
        };
        (lowest..=degree).contains(&offset)
    }

    /// The ascending interval with this quality and number: 1 is a unison,
    /// 3 a third, 9 a ninth.
    ///
    /// ```
    /// use music_theory_core::{Interval, IntervalQuality};
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// assert_eq!(Interval::new(IntervalQuality::Minor, 3)?, Interval::MINOR_THIRD);
    /// assert!(Interval::new(IntervalQuality::Perfect, 3).is_err());
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInterval`] if the number is 0, if the number does
    /// not take the quality (a perfect third, a major fifth), if an
    /// augmented or diminished degree is 0, or for a diminished unison,
    /// which would descend. [`Error::OutOfRange`] beyond the
    /// [range](Self#range) of the type.
    pub fn new(quality: IntervalQuality, number: u16) -> Result<Self, Error> {
        let invalid = Error::InvalidInterval { quality, number };
        if number == 0 {
            return Err(invalid);
        }
        let steps = i32::from(number) - 1;
        let perfect = is_perfect_step(steps % 7);
        let offset = match quality {
            IntervalQuality::Perfect if perfect => 0,
            IntervalQuality::Major if !perfect => 0,
            IntervalQuality::Minor if !perfect => -1,
            IntervalQuality::Augmented(degree) if degree > 0 => i32::from(degree),
            // A diminished unison would be narrower than nothing.
            IntervalQuality::Diminished(degree) if degree > 0 && steps > 0 => {
                -i32::from(degree) - i32::from(!perfect)
            }
            _ => return Err(invalid),
        };
        let reference = 12 * (steps / 7) + MAJOR_SCALE[Self::scale_index(steps)];
        Self::from_steps_and_semitones(steps, reference + offset)
    }

    /// The interval spanning `steps` diatonic steps and `semitones`
    /// semitones, both signed.
    ///
    /// This is the type's native form and names every interval, however
    /// unusual: 2 steps and 6 semitones is a doubly augmented third.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] beyond the [range](Self#range) of the type.
    pub fn from_steps_and_semitones(steps: i32, semitones: i32) -> Result<Self, Error> {
        if Self::in_range(steps, semitones) {
            Ok(Self::from_parts(steps, semitones))
        } else {
            Err(Error::out_of_range(Quantity::Interval))
        }
    }

    /// For callers inside the crate that have proved the interval in
    /// range.
    pub(crate) fn from_parts(steps: i32, semitones: i32) -> Self {
        debug_assert!(Self::in_range(steps, semitones));
        // In range: both numbers are well inside `i16`.
        #[allow(clippy::cast_possible_truncation)]
        Self {
            steps: steps as i16,
            semitones: semitones as i16,
        }
    }

    /// The interval from `from` to `to`: descending if `to` is written
    /// lower.
    ///
    /// ```
    /// use music_theory_core::{Interval, SpelledPitch};
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let (c4, e4): (SpelledPitch, SpelledPitch) = ("C4".parse()?, "E4".parse()?);
    /// assert_eq!(Interval::between(c4, e4), Interval::MAJOR_THIRD);
    /// assert_eq!(Interval::between(e4, c4), -Interval::MAJOR_THIRD);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn between(from: SpelledPitch, to: SpelledPitch) -> Self {
        // The full span of `SpelledPitch` is under 1800 steps, and two
        // `i8` accidentals differ by at most 255: inside the range.
        Self::from_parts(
            to.diatonic_position() - from.diatonic_position(),
            to.semitones_from_c0() - from.semitones_from_c0(),
        )
    }

    /// Diatonic steps spanned, signed: 2 for an ascending third, -2 for a
    /// descending one.
    #[must_use]
    pub const fn steps(self) -> i32 {
        self.steps as i32
    }

    /// Semitones spanned, signed.
    #[must_use]
    pub const fn semitones(self) -> i32 {
        self.semitones as i32
    }

    /// Which way the interval goes. The steps decide; for unisons, which
    /// span no step, the semitones do.
    #[must_use]
    pub const fn direction(self) -> Direction {
        let sign = if self.steps != 0 {
            self.steps
        } else {
            self.semitones
        };
        if sign > 0 {
            Direction::Ascending
        } else if sign < 0 {
            Direction::Descending
        } else {
            Direction::Level
        }
    }

    /// Whether the interval descends.
    #[must_use]
    pub const fn is_descending(self) -> bool {
        matches!(self.direction(), Direction::Descending)
    }

    /// The same interval, ascending.
    #[must_use]
    pub const fn abs(self) -> Self {
        if self.is_descending() {
            // Neither field is ever `i16::MIN`.
            Self {
                steps: -self.steps,
                semitones: -self.semitones,
            }
        } else {
            self
        }
    }

    /// The interval number, whatever the direction: 1 for a unison, 3 for
    /// a third, 8 for an octave, 9 for a ninth.
    #[must_use]
    pub const fn number(self) -> u16 {
        self.steps.unsigned_abs() + 1
    }

    /// The quality, whatever the direction.
    ///
    /// ```
    /// use music_theory_core::{Interval, IntervalQuality};
    ///
    /// assert_eq!(Interval::MAJOR_NINTH.quality(), IntervalQuality::Major);
    /// assert_eq!((-Interval::PERFECT_FIFTH).quality(), IntervalQuality::Perfect);
    /// assert_eq!(Interval::DIMINISHED_SEVENTH.quality(), IntervalQuality::Diminished(1));
    /// ```
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub const fn quality(self) -> IntervalQuality {
        let ascending = self.abs();
        let steps = ascending.steps as i32;
        let reference = 12 * (steps / 7) + MAJOR_SCALE[Self::scale_index(steps)];
        let offset = ascending.semitones as i32 - reference;
        match (offset, is_perfect_step(steps % 7)) {
            (0, true) => IntervalQuality::Perfect,
            (0, false) => IntervalQuality::Major,
            (-1, false) => IntervalQuality::Minor,
            // In range, so the degree is at most `MAX_DEGREE`.
            (1.., _) => IntervalQuality::Augmented(offset.unsigned_abs() as u16),
            (_, true) => IntervalQuality::Diminished(offset.unsigned_abs() as u16),
            (_, false) => IntervalQuality::Diminished(offset.unsigned_abs() as u16 - 1),
        }
    }

    /// The index into [`MAJOR_SCALE`] for a non-negative number of steps.
    const fn scale_index(steps: i32) -> usize {
        // Callers pass the steps of an ascending interval: 0 or more.
        #[allow(clippy::cast_sign_loss)]
        {
            (steps % 7) as usize
        }
    }

    /// Whether the interval is wider than an octave.
    #[must_use]
    pub const fn is_compound(self) -> bool {
        self.steps.unsigned_abs() > 7
    }

    /// The simple interval a compound one reduces to, in the same
    /// direction: a ninth becomes a second, a fifteenth an octave. An
    /// interval of an octave or less is returned as it is.
    #[must_use]
    pub const fn simple(self) -> Self {
        if !self.is_compound() {
            return self;
        }
        let octaves = (self.steps.abs() - 1) / 7 * self.steps.signum();
        Self {
            steps: self.steps - 7 * octaves,
            semitones: self.semitones - 12 * octaves,
        }
    }

    /// The inversion: what remains of the octave. A third inverts to a
    /// sixth, major to minor, augmented to diminished, and perfect stays
    /// perfect. The direction is kept.
    ///
    /// A compound interval is [reduced](Self::simple) first, so a major
    /// ninth inverts to a minor seventh.
    ///
    /// ```
    /// use music_theory_core::Interval;
    ///
    /// assert_eq!(Interval::MAJOR_THIRD.invert(), Interval::MINOR_SIXTH);
    /// assert_eq!(Interval::AUGMENTED_FOURTH.invert(), Interval::DIMINISHED_FIFTH);
    /// assert_eq!(Interval::PERFECT_UNISON.invert(), Interval::PERFECT_OCTAVE);
    /// ```
    ///
    /// One edge: the inversion of an augmented octave would be a
    /// diminished unison, which this model writes as an augmented unison
    /// in the opposite direction.
    #[must_use]
    pub const fn invert(self) -> Self {
        let simple = self.simple().abs();
        let inverted = Self {
            steps: 7 - simple.steps,
            semitones: 12 - simple.semitones,
        };
        if self.is_descending() {
            Self {
                steps: -inverted.steps,
                semitones: -inverted.semitones,
            }
        } else {
            inverted
        }
    }

    /// The interval class: the semitones of the interval or of its
    /// inversion, whichever is smaller, from 0 to 6. Octaves, direction
    /// and spelling are all ignored.
    #[must_use]
    pub const fn interval_class(self) -> u8 {
        let within_octave = self.semitones.rem_euclid(12);
        let class = if within_octave > 6 {
            12 - within_octave
        } else {
            within_octave
        };
        // 0 to 6.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        {
            class as u8
        }
    }

    /// Whether the interval sounds as a tritone: six semitones, in any
    /// octave, however it is spelled.
    #[must_use]
    pub const fn is_tritone(self) -> bool {
        self.interval_class() == 6
    }

    /// Whether the two intervals span the same number of semitones,
    /// however they are spelled.
    #[must_use]
    pub const fn is_enharmonic_with(self, other: Self) -> bool {
        self.semitones == other.semitones
    }

    /// The traditional class of the interval, from its spelling.
    ///
    /// The spelling matters: an augmented second is dissonant although it
    /// sounds like a minor third. Compound intervals class as their
    /// simple forms do.
    ///
    /// The perfect fourth is given as a perfect consonance, which is its
    /// acoustic class. Whether a fourth is treated as a dissonance depends
    /// on the voices around it: that judgement needs a harmonic context
    /// and is not made here.
    #[must_use]
    pub const fn consonance(self) -> Consonance {
        let simple = self.simple();
        match (simple.quality(), simple.number()) {
            (IntervalQuality::Perfect, _) => Consonance::Perfect,
            (IntervalQuality::Major | IntervalQuality::Minor, 3 | 6) => Consonance::Imperfect,
            _ => Consonance::Dissonant,
        }
    }

    /// The sum of two intervals, or `None` beyond the type's range.
    #[must_use]
    pub fn checked_add(self, other: Self) -> Option<Self> {
        Self::from_steps_and_semitones(
            self.steps() + other.steps(),
            self.semitones() + other.semitones(),
        )
        .ok()
    }

    /// The difference of two intervals, or `None` beyond the type's range.
    #[must_use]
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.checked_add(-other)
    }
}

/// Stacks two intervals: a major third and a minor third make a perfect
/// fifth.
///
/// # Panics
///
/// If the sum leaves the type's [range](Interval#range). Use
/// [`Interval::checked_add`] where that can happen.
impl Add for Interval {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        self.checked_add(other).expect("interval sum out of range")
    }
}

/// # Panics
///
/// If the difference leaves the type's range. Use
/// [`Interval::checked_sub`] where that can happen.
impl Sub for Interval {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        self.checked_sub(other)
            .expect("interval difference out of range")
    }
}

/// Turns the interval around: ascending becomes descending.
impl Neg for Interval {
    type Output = Self;

    fn neg(self) -> Self {
        // Neither field is ever `i16::MIN`.
        Self {
            steps: -self.steps,
            semitones: -self.semitones,
        }
    }
}

/// Writes the short name: `P5`, `m3`, `A4`, `dd7`, with a leading `-` for
/// a descending interval. Width, fill and alignment apply as they do to a
/// string.
impl fmt::Display for Interval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use fmt::Write;
        let (letter, count) = match self.quality() {
            IntervalQuality::Perfect => ('P', 1),
            IntervalQuality::Major => ('M', 1),
            IntervalQuality::Minor => ('m', 1),
            IntervalQuality::Augmented(degree) => ('A', degree),
            IntervalQuality::Diminished(degree) => ('d', degree),
        };
        let descending = self.is_descending();
        let number = self.number();
        let length =
            usize::from(descending) + usize::from(count) + decimal_length(i32::from(number));
        padded(f, length, |f| {
            if descending {
                f.write_char('-')?;
            }
            for _ in 0..count {
                f.write_char(letter)?;
            }
            write!(f, "{number}")
        })
    }
}

/// Reads the short name [`Display`](fmt::Display) writes: an optional `-`,
/// a quality (`P`, `M`, `m`, one or more `A`, one or more `d`) and a
/// number. The quality letters are case-sensitive: `M3` and `m3` differ.
impl FromStr for Interval {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let error = || Error::parse(Notation::Interval, s);
        let (descending, body) = match s.strip_prefix('-') {
            Some(body) => (true, body),
            None => (false, s),
        };
        let digits = body.find(|c: char| c.is_ascii_digit()).ok_or_else(error)?;
        let (quality, number) = body.split_at(digits);
        let degree = u16::try_from(quality.len()).map_err(|_| error())?;
        let quality = match quality {
            "P" => IntervalQuality::Perfect,
            "M" => IntervalQuality::Major,
            "m" => IntervalQuality::Minor,
            "" => return Err(error()),
            _ if quality.bytes().all(|b| b == b'A') => IntervalQuality::Augmented(degree),
            _ if quality.bytes().all(|b| b == b'd') => IntervalQuality::Diminished(degree),
            _ => return Err(error()),
        };
        if !number.bytes().all(|b| b.is_ascii_digit()) {
            return Err(error());
        }
        let number = number.parse().map_err(|_| error())?;
        let interval = Self::new(quality, number).map_err(|_| error())?;
        Ok(if descending { -interval } else { interval })
    }
}
