use core::fmt;
use core::str::FromStr;

use super::symbol;
use crate::error::{Error, Notation};
use crate::format::padded_measured;
use crate::interval::{Interval, IntervalQuality};
use crate::pitch::{PitchClass, PitchClassSet};

/// The structure of a chord: its tones as intervals above the root.
///
/// "Minor seventh" is a quality; "D minor seventh" is a
/// [`Chord`](super::Chord). The common qualities are constants
/// ([`ChordQuality::MAJOR`], [`ChordQuality::MINOR_SEVENTH`], ...), and
/// any other is built with [`ChordQuality::new`] or parsed from the
/// suffix of a chord symbol.
///
/// A quality is a set of spelled intervals, not of pitch classes: a
/// diminished seventh chord has a diminished seventh, not a major sixth,
/// and so its top note on C is B𝄫, not A. Two qualities are equal only if
/// they are spelled alike; [`pitch_class_set`](Self::pitch_class_set)
/// compares them by sound.
///
/// A quality holds up to [`MAX_TONES`](Self::MAX_TONES) intervals inline:
/// it is `Copy` and never allocates.
///
/// ```
/// use music_theory_core::chord::ChordQuality;
/// use music_theory_core::Interval;
///
/// let quality = ChordQuality::HALF_DIMINISHED;
/// assert_eq!(quality.to_string(), "m7b5");
/// assert_eq!(
///     quality.intervals(),
///     [
///         Interval::PERFECT_UNISON,
///         Interval::MINOR_THIRD,
///         Interval::DIMINISHED_FIFTH,
///         Interval::MINOR_SEVENTH
///     ]
/// );
/// assert_eq!("m7b5".parse(), Ok(quality));
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChordQuality {
    /// The intervals in ascending order, then padding with unisons.
    intervals: [Interval; ChordQuality::MAX_TONES],
    len: u8,
}

use Interval as I;

macro_rules! qualities {
    ($($(#[$doc:meta])* $constant:ident, $name:literal = [$($interval:ident),+];)*) => {
        impl ChordQuality {
            $(
                $(#[$doc])*
                pub const $constant: Self = Self::from_valid(&[$(I::$interval),+]);
            )*

            /// The built-in qualities with their names, most common
            /// first.
            ///
            /// This is the list [`identify`](super::identify) searches.
            pub const NAMED: &'static [(&'static str, Self)] = &[
                $(($name, Self::$constant),)*
            ];
        }
    };
}

qualities! {
    /// A major triad: `C`.
    MAJOR, "major" = [PERFECT_UNISON, MAJOR_THIRD, PERFECT_FIFTH];
    /// A minor triad: `Cm`.
    MINOR, "minor" = [PERFECT_UNISON, MINOR_THIRD, PERFECT_FIFTH];
    /// A dominant seventh: `C7`.
    DOMINANT_SEVENTH, "dominant seventh" = [PERFECT_UNISON, MAJOR_THIRD, PERFECT_FIFTH, MINOR_SEVENTH];
    /// A major seventh: `Cmaj7`.
    MAJOR_SEVENTH, "major seventh" = [PERFECT_UNISON, MAJOR_THIRD, PERFECT_FIFTH, MAJOR_SEVENTH];
    /// A minor seventh: `Cm7`.
    MINOR_SEVENTH, "minor seventh" = [PERFECT_UNISON, MINOR_THIRD, PERFECT_FIFTH, MINOR_SEVENTH];
    /// A diminished triad: `Cdim`.
    DIMINISHED, "diminished" = [PERFECT_UNISON, MINOR_THIRD, DIMINISHED_FIFTH];
    /// An augmented triad: `Caug`.
    AUGMENTED, "augmented" = [PERFECT_UNISON, MAJOR_THIRD, AUGMENTED_FIFTH];
    /// A suspended fourth: `Csus4`.
    SUSPENDED_FOURTH, "suspended fourth" = [PERFECT_UNISON, PERFECT_FOURTH, PERFECT_FIFTH];
    /// A suspended second: `Csus2`.
    SUSPENDED_SECOND, "suspended second" = [PERFECT_UNISON, MAJOR_SECOND, PERFECT_FIFTH];
    /// A half-diminished seventh: `Cm7b5`.
    HALF_DIMINISHED, "half-diminished seventh" = [PERFECT_UNISON, MINOR_THIRD, DIMINISHED_FIFTH, MINOR_SEVENTH];
    /// A diminished seventh: `Cdim7`.
    DIMINISHED_SEVENTH, "diminished seventh" = [PERFECT_UNISON, MINOR_THIRD, DIMINISHED_FIFTH, DIMINISHED_SEVENTH];
    /// A minor triad with a major seventh: `Cm(maj7)`.
    MINOR_MAJOR_SEVENTH, "minor-major seventh" = [PERFECT_UNISON, MINOR_THIRD, PERFECT_FIFTH, MAJOR_SEVENTH];
    /// A major triad with a major sixth: `C6`.
    MAJOR_SIXTH, "major sixth" = [PERFECT_UNISON, MAJOR_THIRD, PERFECT_FIFTH, MAJOR_SIXTH];
    /// A minor triad with a major sixth: `Cm6`.
    MINOR_SIXTH, "minor sixth" = [PERFECT_UNISON, MINOR_THIRD, PERFECT_FIFTH, MAJOR_SIXTH];
    /// A dominant seventh with a raised fifth: `C7#5`.
    AUGMENTED_SEVENTH, "augmented seventh" = [PERFECT_UNISON, MAJOR_THIRD, AUGMENTED_FIFTH, MINOR_SEVENTH];
    /// A major seventh with a raised fifth: `Cmaj7#5`.
    AUGMENTED_MAJOR_SEVENTH, "augmented major seventh" = [PERFECT_UNISON, MAJOR_THIRD, AUGMENTED_FIFTH, MAJOR_SEVENTH];
    /// A dominant seventh with a suspended fourth: `C7sus4`.
    DOMINANT_SEVENTH_SUSPENDED_FOURTH, "dominant seventh suspended fourth" = [PERFECT_UNISON, PERFECT_FOURTH, PERFECT_FIFTH, MINOR_SEVENTH];
    /// A major triad with an added ninth: `Cadd9`.
    ADDED_NINTH, "added ninth" = [PERFECT_UNISON, MAJOR_THIRD, PERFECT_FIFTH, MAJOR_NINTH];
    /// A minor triad with an added ninth: `Cmadd9`.
    MINOR_ADDED_NINTH, "minor added ninth" = [PERFECT_UNISON, MINOR_THIRD, PERFECT_FIFTH, MAJOR_NINTH];
    /// A major triad with a sixth and a ninth: `C6/9`.
    SIX_NINE, "six-nine" = [PERFECT_UNISON, MAJOR_THIRD, PERFECT_FIFTH, MAJOR_SIXTH, MAJOR_NINTH];
    /// A dominant ninth: `C9`.
    DOMINANT_NINTH, "dominant ninth" = [PERFECT_UNISON, MAJOR_THIRD, PERFECT_FIFTH, MINOR_SEVENTH, MAJOR_NINTH];
    /// A major ninth: `Cmaj9`.
    MAJOR_NINTH, "major ninth" = [PERFECT_UNISON, MAJOR_THIRD, PERFECT_FIFTH, MAJOR_SEVENTH, MAJOR_NINTH];
    /// A minor ninth: `Cm9`.
    MINOR_NINTH, "minor ninth" = [PERFECT_UNISON, MINOR_THIRD, PERFECT_FIFTH, MINOR_SEVENTH, MAJOR_NINTH];
    /// A dominant seventh with a lowered ninth: `C7b9`.
    DOMINANT_SEVENTH_FLAT_NINE, "dominant seventh flat nine" = [PERFECT_UNISON, MAJOR_THIRD, PERFECT_FIFTH, MINOR_SEVENTH, MINOR_NINTH];
    /// A dominant seventh with a raised ninth: `C7#9`.
    DOMINANT_SEVENTH_SHARP_NINE, "dominant seventh sharp nine" = [PERFECT_UNISON, MAJOR_THIRD, PERFECT_FIFTH, MINOR_SEVENTH, AUGMENTED_NINTH];
    /// A dominant seventh with a raised eleventh: `C7#11`.
    DOMINANT_SEVENTH_SHARP_ELEVEN, "dominant seventh sharp eleven" = [PERFECT_UNISON, MAJOR_THIRD, PERFECT_FIFTH, MINOR_SEVENTH, AUGMENTED_ELEVENTH];
    /// A dominant seventh with a lowered thirteenth: `C7b13`.
    DOMINANT_SEVENTH_FLAT_THIRTEEN, "dominant seventh flat thirteen" = [PERFECT_UNISON, MAJOR_THIRD, PERFECT_FIFTH, MINOR_SEVENTH, MINOR_THIRTEENTH];
    /// A dominant eleventh, with every third up to the eleventh: `C11`.
    DOMINANT_ELEVENTH, "dominant eleventh" = [PERFECT_UNISON, MAJOR_THIRD, PERFECT_FIFTH, MINOR_SEVENTH, MAJOR_NINTH, PERFECT_ELEVENTH];
    /// A minor eleventh: `Cm11`.
    MINOR_ELEVENTH, "minor eleventh" = [PERFECT_UNISON, MINOR_THIRD, PERFECT_FIFTH, MINOR_SEVENTH, MAJOR_NINTH, PERFECT_ELEVENTH];
    /// A dominant thirteenth, with every third up to the thirteenth:
    /// `C13`.
    DOMINANT_THIRTEENTH, "dominant thirteenth" = [PERFECT_UNISON, MAJOR_THIRD, PERFECT_FIFTH, MINOR_SEVENTH, MAJOR_NINTH, PERFECT_ELEVENTH, MAJOR_THIRTEENTH];
    /// A major thirteenth: `Cmaj13`.
    MAJOR_THIRTEENTH, "major thirteenth" = [PERFECT_UNISON, MAJOR_THIRD, PERFECT_FIFTH, MAJOR_SEVENTH, MAJOR_NINTH, PERFECT_ELEVENTH, MAJOR_THIRTEENTH];
    /// A minor thirteenth: `Cm13`.
    MINOR_THIRTEENTH, "minor thirteenth" = [PERFECT_UNISON, MINOR_THIRD, PERFECT_FIFTH, MINOR_SEVENTH, MAJOR_NINTH, PERFECT_ELEVENTH, MAJOR_THIRTEENTH];
    /// A root and its fifth, with no third: `C5`.
    POWER, "power chord" = [PERFECT_UNISON, PERFECT_FIFTH];
}

impl ChordQuality {
    /// The most tones a quality can have, the root included: enough for
    /// a thirteenth chord with one doubled alteration.
    pub const MAX_TONES: usize = 8;

    /// For the constants above, which a test passes through
    /// [`Self::new`].
    const fn from_valid(intervals: &[Interval]) -> Self {
        let mut stored = [Interval::PERFECT_UNISON; Self::MAX_TONES];
        let mut index = 0;
        while index < intervals.len() {
            stored[index] = intervals[index];
            index += 1;
        }
        // The constants have at most eight intervals.
        #[allow(clippy::cast_possible_truncation)]
        Self {
            intervals: stored,
            len: intervals.len() as u8,
        }
    }

    /// The quality with these intervals above the root, in any order.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidChordQuality`] unless the intervals:
    ///
    /// - number between 2 and [`Self::MAX_TONES`];
    /// - include the perfect unison, the root itself;
    /// - are otherwise between a second and a fourteenth, and at most
    ///   doubly augmented or doubly diminished (a diminished seventh
    ///   counts as doubly lowered from the major seventh, and is
    ///   allowed);
    /// - all sound as different pitch classes: no two tones an octave
    ///   apart or enharmonic to each other.
    ///
    /// ```
    /// use music_theory_core::chord::ChordQuality;
    /// use music_theory_core::{Error, Interval};
    ///
    /// // A quartal chord, which has no conventional symbol.
    /// let quartal = ChordQuality::new(&[
    ///     Interval::PERFECT_UNISON,
    ///     Interval::PERFECT_FOURTH,
    ///     Interval::MINOR_SEVENTH,
    /// ])?;
    /// assert_eq!(quartal.to_string(), "7sus4no5");
    ///
    /// // An octave doubles the root: that is a voicing, not a quality.
    /// let doubled = [Interval::PERFECT_UNISON, Interval::MAJOR_THIRD, Interval::PERFECT_OCTAVE];
    /// assert_eq!(ChordQuality::new(&doubled), Err(Error::InvalidChordQuality));
    /// # Ok::<(), Error>(())
    /// ```
    pub fn new(intervals: &[Interval]) -> Result<Self, Error> {
        if !(2..=Self::MAX_TONES).contains(&intervals.len()) {
            return Err(Error::InvalidChordQuality);
        }
        let mut stored = [Interval::PERFECT_UNISON; Self::MAX_TONES];
        stored[..intervals.len()].copy_from_slice(intervals);
        let tones = &mut stored[..intervals.len()];
        tones.sort_unstable_by_key(|interval| (interval.steps(), interval.semitones()));

        let mut sounding = PitchClassSet::EMPTY;
        for (index, interval) in tones.iter().enumerate() {
            let allowed = if index == 0 {
                *interval == Interval::PERFECT_UNISON
            } else {
                (1..=13).contains(&interval.steps()) && alteration(*interval).abs() <= 2
            };
            let class = PitchClass::from_semitones(interval.semitones());
            if !allowed || sounding.contains(class) {
                return Err(Error::InvalidChordQuality);
            }
            sounding = sounding.with(class);
        }
        // Between 2 and 8.
        #[allow(clippy::cast_possible_truncation)]
        Ok(Self {
            intervals: stored,
            len: intervals.len() as u8,
        })
    }

    /// The name of the quality, if it is one of [`Self::NAMED`].
    ///
    /// ```
    /// use music_theory_core::chord::ChordQuality;
    ///
    /// assert_eq!(ChordQuality::HALF_DIMINISHED.name(), Some("half-diminished seventh"));
    /// ```
    #[must_use]
    pub fn name(self) -> Option<&'static str> {
        Self::NAMED
            .iter()
            .find(|(_, quality)| *quality == self)
            .map(|&(name, _)| name)
    }

    /// The intervals above the root, in ascending order, starting with
    /// the unison.
    #[must_use]
    pub fn intervals(&self) -> &[Interval] {
        &self.intervals[..usize::from(self.len)]
    }

    /// How many tones the quality has, the root included.
    #[must_use]
    #[allow(clippy::len_without_is_empty)] // A quality is never empty.
    pub const fn len(self) -> usize {
        self.len as usize
    }

    /// Whether the quality has this interval above the root, spelled this
    /// way.
    #[must_use]
    pub fn contains(self, interval: Interval) -> bool {
        self.intervals().contains(&interval)
    }

    /// The pitch classes of the quality on a root of C. Transpose the set
    /// for another root.
    ///
    /// Qualities that sound alike have the same set, however they are
    /// spelled:
    ///
    /// ```
    /// use music_theory_core::chord::ChordQuality;
    ///
    /// // C6 and Am7 are the same four notes; A is 9 semitones above C.
    /// let c6 = ChordQuality::MAJOR_SIXTH.pitch_class_set();
    /// let am7 = ChordQuality::MINOR_SEVENTH.pitch_class_set().transpose(9);
    /// assert_eq!(c6, am7);
    /// ```
    #[must_use]
    pub fn pitch_class_set(self) -> PitchClassSet {
        self.intervals()
            .iter()
            .map(|interval| PitchClass::from_semitones(interval.semitones()))
            .collect()
    }
}

/// How far `interval` is from the major or perfect interval of its
/// number, in semitones: -1 for a minor third or a diminished fifth, 1
/// for an augmented fourth.
pub(super) fn alteration(interval: Interval) -> i32 {
    let perfect = matches!(interval.steps().rem_euclid(7), 0 | 3 | 4);
    match interval.quality() {
        IntervalQuality::Perfect | IntervalQuality::Major => 0,
        IntervalQuality::Minor => -1,
        IntervalQuality::Augmented(degree) => i32::from(degree),
        IntervalQuality::Diminished(degree) => -i32::from(degree) - i32::from(!perfect),
    }
}

/// Writes the quality as the suffix of a chord symbol: nothing for a
/// major triad, `m7` for a minor seventh, `7b9` for a dominant seventh
/// with a lowered ninth. The alternate form `{:#}` writes `♭` and `♯`.
///
/// Every quality has a suffix, and parsing the suffix gives the quality
/// back. The reference page on chord symbols has the full rules.
impl fmt::Display for ChordQuality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unicode = f.alternate();
        padded_measured(f, |out| symbol::write_quality(*self, out, unicode))
    }
}

impl fmt::Debug for ChordQuality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ChordQuality(")?;
        for (index, interval) in self.intervals().iter().enumerate() {
            if index > 0 {
                f.write_str(" ")?;
            }
            write!(f, "{interval}")?;
        }
        f.write_str(")")
    }
}

/// Reads the suffix of a chord symbol: what follows the root and comes
/// before any slash.
impl FromStr for ChordQuality {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        symbol::parse_quality(s).ok_or_else(|| Error::parse(Notation::ChordQuality, s))
    }
}
