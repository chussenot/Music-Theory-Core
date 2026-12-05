//! Scales: interval patterns, the scales they make on a tonic, modes,
//! degrees, and identification of a scale from its notes.
//!
//! Two types keep two ideas apart:
//!
//! - A [`ScalePattern`] is a shape: the intervals of "Dorian" or "minor
//!   pentatonic" above any tonic.
//! - A [`Scale`] is a pattern placed on a tonic: D Dorian.
//!
//! A pattern is a list of spelled [`Interval`]s, which is what makes the
//! notes of a scale come out correctly spelled on every tonic: there is
//! no table of scales by key anywhere.
//!
//! ```
//! use music_theory_core::scale::{Scale, ScalePattern};
//! use music_theory_core::NoteName;
//!
//! # fn main() -> Result<(), music_theory_core::Error> {
//! let scale = Scale::new(NoteName::E_FLAT, ScalePattern::MAJOR)?;
//! let notes: Vec<String> = scale.notes().map(|note| note.to_string()).collect();
//! assert_eq!(notes, ["Eb", "F", "G", "Ab", "Bb", "C", "D"]);
//!
//! // Its second mode is F Dorian.
//! let mode = scale.mode(2).expect("a major scale has seven modes");
//! assert_eq!(mode.to_string(), "F dorian");
//! # Ok(())
//! # }
//! ```

use core::fmt;
use core::str::FromStr;

use crate::error::{Error, Notation};
use crate::format::padded_measured;
use crate::interval::Interval;
use crate::pitch::{NoteName, PitchClass, PitchClassSet, SpelledPitch, SpellingPreference};

/// The shape of a scale: its notes as intervals above the tonic, within
/// one octave.
///
/// The common patterns are constants ([`ScalePattern::MAJOR`],
/// [`ScalePattern::DORIAN`], ...). Any other is built with
/// [`ScalePattern::new`] and is as much a pattern as the built-in ones.
///
/// A pattern holds up to twelve intervals inline: it is `Copy` and never
/// allocates.
///
/// ```
/// use music_theory_core::scale::ScalePattern;
/// use music_theory_core::Interval;
///
/// let pattern = ScalePattern::MINOR_PENTATONIC;
/// assert_eq!(pattern.len(), 5);
/// assert_eq!(pattern.intervals()[1], Interval::MINOR_THIRD);
/// assert_eq!(pattern.name(), Some("minor pentatonic"));
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ScalePattern {
    /// The intervals, then padding with unisons.
    intervals: [Interval; ScalePattern::MAX_LEN],
    len: u8,
}

use Interval as I;

macro_rules! patterns {
    ($($(#[$doc:meta])* $constant:ident, $name:literal = [$($interval:ident),+];)*) => {
        impl ScalePattern {
            $(
                $(#[$doc])*
                pub const $constant: Self = Self::from_valid(&[$(I::$interval),+]);
            )*

            /// The built-in patterns with their names, most common first.
            ///
            /// This is the list [`identify`] searches and the list
            /// [`ScalePattern::from_name`] reads.
            pub const NAMED: &'static [(&'static str, Self)] = &[
                $(($name, Self::$constant),)*
            ];
        }
    };
}

patterns! {
    /// The major scale; the Ionian mode.
    MAJOR, "major" = [PERFECT_UNISON, MAJOR_SECOND, MAJOR_THIRD, PERFECT_FOURTH, PERFECT_FIFTH, MAJOR_SIXTH, MAJOR_SEVENTH];
    /// The natural minor scale; the Aeolian mode.
    NATURAL_MINOR, "natural minor" = [PERFECT_UNISON, MAJOR_SECOND, MINOR_THIRD, PERFECT_FOURTH, PERFECT_FIFTH, MINOR_SIXTH, MINOR_SEVENTH];
    /// Natural minor with a raised seventh.
    HARMONIC_MINOR, "harmonic minor" = [PERFECT_UNISON, MAJOR_SECOND, MINOR_THIRD, PERFECT_FOURTH, PERFECT_FIFTH, MINOR_SIXTH, MAJOR_SEVENTH];
    /// The ascending melodic minor: natural minor with raised sixth and
    /// seventh. The descending form of classical practice is
    /// [`Self::NATURAL_MINOR`].
    MELODIC_MINOR, "melodic minor" = [PERFECT_UNISON, MAJOR_SECOND, MINOR_THIRD, PERFECT_FOURTH, PERFECT_FIFTH, MAJOR_SIXTH, MAJOR_SEVENTH];
    /// The second mode of the major scale.
    DORIAN, "dorian" = [PERFECT_UNISON, MAJOR_SECOND, MINOR_THIRD, PERFECT_FOURTH, PERFECT_FIFTH, MAJOR_SIXTH, MINOR_SEVENTH];
    /// The third mode of the major scale.
    PHRYGIAN, "phrygian" = [PERFECT_UNISON, MINOR_SECOND, MINOR_THIRD, PERFECT_FOURTH, PERFECT_FIFTH, MINOR_SIXTH, MINOR_SEVENTH];
    /// The fourth mode of the major scale.
    LYDIAN, "lydian" = [PERFECT_UNISON, MAJOR_SECOND, MAJOR_THIRD, AUGMENTED_FOURTH, PERFECT_FIFTH, MAJOR_SIXTH, MAJOR_SEVENTH];
    /// The fifth mode of the major scale.
    MIXOLYDIAN, "mixolydian" = [PERFECT_UNISON, MAJOR_SECOND, MAJOR_THIRD, PERFECT_FOURTH, PERFECT_FIFTH, MAJOR_SIXTH, MINOR_SEVENTH];
    /// The seventh mode of the major scale.
    LOCRIAN, "locrian" = [PERFECT_UNISON, MINOR_SECOND, MINOR_THIRD, PERFECT_FOURTH, DIMINISHED_FIFTH, MINOR_SIXTH, MINOR_SEVENTH];
    /// Five notes: the major scale without its fourth and seventh.
    MAJOR_PENTATONIC, "major pentatonic" = [PERFECT_UNISON, MAJOR_SECOND, MAJOR_THIRD, PERFECT_FIFTH, MAJOR_SIXTH];
    /// Five notes: the natural minor scale without its second and sixth.
    MINOR_PENTATONIC, "minor pentatonic" = [PERFECT_UNISON, MINOR_THIRD, PERFECT_FOURTH, PERFECT_FIFTH, MINOR_SEVENTH];
    /// The minor pentatonic with an added diminished fifth.
    MINOR_BLUES, "minor blues" = [PERFECT_UNISON, MINOR_THIRD, PERFECT_FOURTH, DIMINISHED_FIFTH, PERFECT_FIFTH, MINOR_SEVENTH];
    /// The major pentatonic with an added minor third.
    MAJOR_BLUES, "major blues" = [PERFECT_UNISON, MAJOR_SECOND, MINOR_THIRD, MAJOR_THIRD, PERFECT_FIFTH, MAJOR_SIXTH];
    /// The major scale with a lowered sixth.
    HARMONIC_MAJOR, "harmonic major" = [PERFECT_UNISON, MAJOR_SECOND, MAJOR_THIRD, PERFECT_FOURTH, PERFECT_FIFTH, MINOR_SIXTH, MAJOR_SEVENTH];
    /// The fifth mode of the harmonic minor scale.
    PHRYGIAN_DOMINANT, "phrygian dominant" = [PERFECT_UNISON, MINOR_SECOND, MAJOR_THIRD, PERFECT_FOURTH, PERFECT_FIFTH, MINOR_SIXTH, MINOR_SEVENTH];
    /// The fourth mode of the melodic minor scale.
    LYDIAN_DOMINANT, "lydian dominant" = [PERFECT_UNISON, MAJOR_SECOND, MAJOR_THIRD, AUGMENTED_FOURTH, PERFECT_FIFTH, MAJOR_SIXTH, MINOR_SEVENTH];
    /// The seventh mode of the melodic minor scale.
    ALTERED, "altered" = [PERFECT_UNISON, MINOR_SECOND, MINOR_THIRD, DIMINISHED_FOURTH, DIMINISHED_FIFTH, MINOR_SIXTH, MINOR_SEVENTH];
    /// The major scale with lowered second and sixth.
    DOUBLE_HARMONIC, "double harmonic" = [PERFECT_UNISON, MINOR_SECOND, MAJOR_THIRD, PERFECT_FOURTH, PERFECT_FIFTH, MINOR_SIXTH, MAJOR_SEVENTH];
    /// The harmonic minor scale with a raised fourth.
    HUNGARIAN_MINOR, "hungarian minor" = [PERFECT_UNISON, MAJOR_SECOND, MINOR_THIRD, AUGMENTED_FOURTH, PERFECT_FIFTH, MINOR_SIXTH, MAJOR_SEVENTH];
    /// Six notes a whole tone apart. Spelled over six letters: the sixth
    /// note is a minor seventh above the tonic.
    WHOLE_TONE, "whole tone" = [PERFECT_UNISON, MAJOR_SECOND, MAJOR_THIRD, AUGMENTED_FOURTH, AUGMENTED_FIFTH, MINOR_SEVENTH];
    /// Eight notes alternating whole and half steps, starting with a
    /// whole step. The sixth letter is used twice.
    DIMINISHED_WHOLE_HALF, "diminished whole-half" = [PERFECT_UNISON, MAJOR_SECOND, MINOR_THIRD, PERFECT_FOURTH, DIMINISHED_FIFTH, MINOR_SIXTH, MAJOR_SIXTH, MAJOR_SEVENTH];
    /// Eight notes alternating half and whole steps, starting with a half
    /// step. The third letter is used twice.
    DIMINISHED_HALF_WHOLE, "diminished half-whole" = [PERFECT_UNISON, MINOR_SECOND, MINOR_THIRD, MAJOR_THIRD, AUGMENTED_FOURTH, PERFECT_FIFTH, MAJOR_SIXTH, MINOR_SEVENTH];
    /// All twelve notes, the raised ones spelled with sharps.
    CHROMATIC, "chromatic" = [PERFECT_UNISON, AUGMENTED_UNISON, MAJOR_SECOND, AUGMENTED_SECOND, MAJOR_THIRD, PERFECT_FOURTH, AUGMENTED_FOURTH, PERFECT_FIFTH, AUGMENTED_FIFTH, MAJOR_SIXTH, AUGMENTED_SIXTH, MAJOR_SEVENTH];
}

/// Other names [`ScalePattern::from_name`] reads.
const ALIASES: [(&str, ScalePattern); 5] = [
    ("pentatonic", ScalePattern::MAJOR_PENTATONIC),
    ("ionian", ScalePattern::MAJOR),
    ("aeolian", ScalePattern::NATURAL_MINOR),
    ("minor", ScalePattern::NATURAL_MINOR),
    ("blues", ScalePattern::MINOR_BLUES),
];

impl ScalePattern {
    /// The most notes a pattern can have.
    pub const MAX_LEN: usize = 12;

    /// For the constants above, which a test passes through
    /// [`Self::new`].
    const fn from_valid(intervals: &[Interval]) -> Self {
        let mut stored = [Interval::PERFECT_UNISON; Self::MAX_LEN];
        let mut index = 0;
        while index < intervals.len() {
            stored[index] = intervals[index];
            index += 1;
        }
        // The constants have at most twelve intervals.
        #[allow(clippy::cast_possible_truncation)]
        Self {
            intervals: stored,
            len: intervals.len() as u8,
        }
    }

    /// The pattern with these intervals above the tonic.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidScalePattern`] unless the intervals:
    ///
    /// - number between 1 and [`Self::MAX_LEN`];
    /// - start with a perfect unison, the tonic itself;
    /// - rise: each is more semitones than the one before, on the same
    ///   letter or a later one;
    /// - stay within the octave: under 12 semitones, and no wider in name
    ///   than an octave (a diminished octave is allowed, as the last note
    ///   of a mode that starts on a raised tonic).
    ///
    /// ```
    /// use music_theory_core::scale::ScalePattern;
    /// use music_theory_core::{Error, Interval};
    ///
    /// // The Hirajoshi scale, which is not built in.
    /// let hirajoshi = ScalePattern::new(&[
    ///     Interval::PERFECT_UNISON,
    ///     Interval::MAJOR_SECOND,
    ///     Interval::MINOR_THIRD,
    ///     Interval::PERFECT_FIFTH,
    ///     Interval::MINOR_SIXTH,
    /// ])?;
    /// assert_eq!(hirajoshi.len(), 5);
    /// assert_eq!(hirajoshi.name(), None);
    ///
    /// let unordered = [Interval::PERFECT_UNISON, Interval::PERFECT_FIFTH, Interval::MAJOR_THIRD];
    /// assert_eq!(ScalePattern::new(&unordered), Err(Error::InvalidScalePattern));
    /// # Ok::<(), Error>(())
    /// ```
    pub fn new(intervals: &[Interval]) -> Result<Self, Error> {
        let valid = (1..=Self::MAX_LEN).contains(&intervals.len())
            && intervals[0] == Interval::PERFECT_UNISON
            && intervals.windows(2).all(|pair| {
                pair[1].semitones() > pair[0].semitones() && pair[1].steps() >= pair[0].steps()
            })
            && intervals
                .iter()
                .all(|interval| interval.semitones() < 12 && interval.steps() <= 7);
        if valid {
            Ok(Self::from_valid(intervals))
        } else {
            Err(Error::InvalidScalePattern)
        }
    }

    /// The built-in pattern called `name`, ignoring case and reading
    /// hyphens and underscores as spaces. Besides the names in
    /// [`Self::NAMED`], this reads `ionian`, `aeolian`, `minor` (the
    /// natural minor) and `blues` (the minor blues).
    ///
    /// ```
    /// use music_theory_core::scale::ScalePattern;
    ///
    /// assert_eq!(ScalePattern::from_name("Dorian"), Some(ScalePattern::DORIAN));
    /// assert_eq!(ScalePattern::from_name("harmonic_minor"), Some(ScalePattern::HARMONIC_MINOR));
    /// assert_eq!(ScalePattern::from_name("aeolian"), Some(ScalePattern::NATURAL_MINOR));
    /// assert_eq!(ScalePattern::from_name("bebop"), None);
    /// ```
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        let normalized = |text: &'static str| text.chars().map(normalize);
        Self::NAMED
            .iter()
            .chain(&ALIASES)
            .find(|(known, _)| normalized(known).eq(name.chars().map(normalize)))
            .map(|&(_, pattern)| pattern)
    }

    /// The name of the pattern, if it is one of [`Self::NAMED`].
    #[must_use]
    pub fn name(self) -> Option<&'static str> {
        Self::NAMED
            .iter()
            .find(|(_, pattern)| *pattern == self)
            .map(|&(name, _)| name)
    }

    /// The intervals above the tonic, starting with the unison.
    #[must_use]
    pub fn intervals(&self) -> &[Interval] {
        &self.intervals[..usize::from(self.len)]
    }

    /// How many notes the pattern has in an octave.
    #[must_use]
    #[allow(clippy::len_without_is_empty)] // A pattern is never empty.
    pub const fn len(self) -> usize {
        self.len as usize
    }

    /// The pitch classes of the pattern on a tonic of C. Transpose the
    /// set for another tonic.
    #[must_use]
    pub fn pitch_class_set(self) -> PitchClassSet {
        self.intervals()
            .iter()
            .map(|interval| PitchClass::from_semitones(interval.semitones()))
            .collect()
    }

    /// The pattern that starts on the `degree`-th note of this one and
    /// continues through the same notes: its mode. Degree 1 is the
    /// pattern itself. `None` if the pattern has no such degree.
    ///
    /// ```
    /// use music_theory_core::scale::ScalePattern;
    ///
    /// assert_eq!(ScalePattern::MAJOR.mode(2), Some(ScalePattern::DORIAN));
    /// assert_eq!(ScalePattern::MAJOR.mode(6), Some(ScalePattern::NATURAL_MINOR));
    /// assert_eq!(ScalePattern::MELODIC_MINOR.mode(7), Some(ScalePattern::ALTERED));
    /// assert_eq!(ScalePattern::MAJOR.mode(8), None);
    /// ```
    #[must_use]
    pub fn mode(self, degree: usize) -> Option<Self> {
        let length = self.len();
        let start = degree.checked_sub(1).filter(|&start| start < length)?;
        let origin = self.intervals[start];
        let mut rotated = [Interval::PERFECT_UNISON; Self::MAX_LEN];
        for (index, slot) in rotated.iter_mut().enumerate().take(length) {
            let source = (start + index) % length;
            let wrapped = i32::from(source < start);
            let interval = self.intervals[source];
            // Differences of intervals within one octave: in range.
            *slot = Interval::from_parts(
                interval.steps() - origin.steps() + 7 * wrapped,
                interval.semitones() - origin.semitones() + 12 * wrapped,
            );
        }
        Some(Self {
            intervals: rotated,
            len: self.len,
        })
    }

    /// The degree of `parent` this pattern starts on, if it is one of
    /// `parent`'s modes: 1 if the two are equal.
    ///
    /// ```
    /// use music_theory_core::scale::ScalePattern;
    ///
    /// assert_eq!(ScalePattern::LYDIAN.mode_of(ScalePattern::MAJOR), Some(4));
    /// assert_eq!(ScalePattern::LYDIAN.mode_of(ScalePattern::HARMONIC_MINOR), None);
    /// ```
    #[must_use]
    pub fn mode_of(self, parent: Self) -> Option<usize> {
        (1..=parent.len()).find(|&degree| parent.mode(degree) == Some(self))
    }
}

/// Lower-case, with hyphens and underscores as spaces.
fn normalize(character: char) -> char {
    match character {
        '-' | '_' => ' ',
        other => other.to_ascii_lowercase(),
    }
}

/// Writes the name of a built-in pattern (`dorian`), or the intervals of
/// any other (`P1 M2 m3 P5 m6`).
impl fmt::Display for ScalePattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        padded_measured(f, |out| self.write(out))
    }
}

impl ScalePattern {
    fn write(self, out: &mut dyn fmt::Write) -> fmt::Result {
        if let Some(name) = self.name() {
            return out.write_str(name);
        }
        for (index, interval) in self.intervals().iter().enumerate() {
            if index > 0 {
                out.write_char(' ')?;
            }
            write!(out, "{interval}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for ScalePattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScalePattern(")?;
        self.write(f)?;
        f.write_str(")")
    }
}

/// Reads the name of a built-in pattern, as [`ScalePattern::from_name`]
/// does.
impl FromStr for ScalePattern {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_name(s).ok_or_else(|| Error::parse(Notation::ScalePattern, s))
    }
}

/// A scale: a [`ScalePattern`] on a tonic.
///
/// The notes are spelled as the pattern's intervals dictate, so a scale
/// of seven notes uses each letter once whatever its tonic.
///
/// ```
/// use music_theory_core::scale::{Scale, ScalePattern};
/// use music_theory_core::NoteName;
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let scale = Scale::new(NoteName::F_SHARP, ScalePattern::HARMONIC_MINOR)?;
/// let notes: Vec<String> = scale.notes().map(|note| note.to_string()).collect();
/// assert_eq!(notes, ["F#", "G#", "A", "B", "C#", "D", "E#"]);
///
/// assert_eq!(scale.note(7), Some("E#".parse()?));
/// assert_eq!(scale.degree_of("C#".parse()?), Some(5));
/// // F is the same key as E#, but it is not a note of this scale.
/// assert_eq!(scale.degree_of(NoteName::F), None);
/// assert_eq!(scale.degree_of_pitch_class(NoteName::F.pitch_class()), Some(7));
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Scale {
    tonic: NoteName,
    pattern: ScalePattern,
}

impl Scale {
    /// The scale with this pattern on this tonic.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if a note of the scale would need more
    /// accidentals than a note name holds, which takes a tonic with over
    /// a hundred sharps or flats.
    pub fn new(tonic: NoteName, pattern: ScalePattern) -> Result<Self, Error> {
        for &interval in pattern.intervals() {
            tonic.transpose(interval)?;
        }
        Ok(Self { tonic, pattern })
    }

    /// The scale of a tonic and pattern already known to be nameable.
    pub(crate) const fn from_validated(tonic: NoteName, pattern: ScalePattern) -> Self {
        Self { tonic, pattern }
    }

    /// The first note of the scale.
    #[must_use]
    pub const fn tonic(self) -> NoteName {
        self.tonic
    }

    /// The pattern of the scale.
    #[must_use]
    pub const fn pattern(self) -> ScalePattern {
        self.pattern
    }

    /// How many notes the scale has in an octave.
    #[must_use]
    #[allow(clippy::len_without_is_empty)] // A scale is never empty.
    pub const fn len(self) -> usize {
        self.pattern.len()
    }

    /// The note at a zero-based index below `len`.
    fn at(self, index: usize) -> NoteName {
        // `new` checked that every note of the scale exists.
        self.tonic
            .transpose(self.pattern.intervals[index])
            .unwrap_or(self.tonic)
    }

    /// The notes of the scale, upward from the tonic.
    #[must_use]
    pub fn notes(self) -> ScaleNotes {
        ScaleNotes {
            scale: self,
            next: 0,
        }
    }

    /// The note on `degree`: 1 is the tonic. `None` if the scale has no
    /// such degree.
    #[must_use]
    pub fn note(self, degree: usize) -> Option<NoteName> {
        let index = degree.checked_sub(1).filter(|&index| index < self.len())?;
        Some(self.at(index))
    }

    /// The degree `note` falls on, if the scale has that note with that
    /// spelling: 1 for the tonic.
    #[must_use]
    pub fn degree_of(self, note: NoteName) -> Option<usize> {
        self.notes()
            .position(|member| member == note)
            .map(|index| index + 1)
    }

    /// The degree that sounds as `class`, whatever its spelling.
    #[must_use]
    pub fn degree_of_pitch_class(self, class: PitchClass) -> Option<usize> {
        self.notes()
            .position(|member| member.pitch_class() == class)
            .map(|index| index + 1)
    }

    /// Whether the scale has `note`, with that spelling.
    #[must_use]
    pub fn contains(self, note: NoteName) -> bool {
        self.degree_of(note).is_some()
    }

    /// The pitch classes of the scale.
    #[must_use]
    pub fn pitch_class_set(self) -> PitchClassSet {
        self.pattern
            .pitch_class_set()
            .transpose(i32::from(self.tonic.pitch_class().number()))
    }

    /// The pitch `offset` scale steps from the tonic in octave
    /// `tonic_octave`: 0 is that tonic, `len()` is the tonic an octave
    /// higher, and -1 is the note below the tonic.
    ///
    /// This is the lookup a keyboard mapping or a step sequencer needs:
    /// consecutive offsets walk the scale across octaves.
    ///
    /// ```
    /// use music_theory_core::scale::{Scale, ScalePattern};
    /// use music_theory_core::NoteName;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let scale = Scale::new(NoteName::A, ScalePattern::MINOR_PENTATONIC)?;
    /// let pitches: Vec<String> = (-1..=6)
    ///     .map(|offset| scale.pitch_at(3, offset).map(|pitch| pitch.to_string()))
    ///     .collect::<Result<_, _>>()?;
    /// assert_eq!(pitches, ["G3", "A3", "C4", "D4", "E4", "G4", "A4", "C5"]);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if the pitch is beyond the octaves a
    /// [`SpelledPitch`] holds.
    pub fn pitch_at(self, tonic_octave: i8, offset: i32) -> Result<SpelledPitch, Error> {
        // At most twelve.
        #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
        let length = self.len() as i32;
        let octaves = offset.div_euclid(length);
        // `rem_euclid` of a positive length: 0 or more, below the length.
        #[allow(clippy::cast_sign_loss)]
        let within = self.pattern.intervals[offset.rem_euclid(length) as usize];
        let interval = octaves
            .checked_mul(7)
            .zip(octaves.checked_mul(12))
            .ok_or(Error::out_of_range(crate::Quantity::Interval))
            .and_then(|(steps, semitones)| {
                Interval::from_steps_and_semitones(
                    within.steps() + steps,
                    within.semitones() + semitones,
                )
            })?;
        self.tonic.in_octave(tonic_octave).transpose(interval)
    }

    /// The same pattern on the tonic moved by `interval`.
    ///
    /// # Errors
    ///
    /// As [`Scale::new`].
    pub fn transpose(self, interval: Interval) -> Result<Self, Error> {
        Self::new(self.tonic.transpose(interval)?, self.pattern)
    }

    /// The scale through the same notes that starts on `degree`: D
    /// Dorian is the second mode of C major. `None` if the scale has no
    /// such degree.
    #[must_use]
    pub fn mode(self, degree: usize) -> Option<Self> {
        Some(Self {
            tonic: self.note(degree)?,
            pattern: self.pattern.mode(degree)?,
        })
    }
}

/// Writes the tonic and the pattern: `D dorian`, `F# harmonic minor`. The
/// alternate form `{:#}` writes the tonic with Unicode accidentals.
impl fmt::Display for Scale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unicode = f.alternate();
        padded_measured(f, |out| {
            if unicode {
                write!(out, "{:#} ", self.tonic)?;
            } else {
                write!(out, "{} ", self.tonic)?;
            }
            self.pattern.write(out)
        })
    }
}

/// The notes of a [`Scale`], upward from the tonic.
#[derive(Debug, Clone)]
pub struct ScaleNotes {
    scale: Scale,
    next: usize,
}

impl Iterator for ScaleNotes {
    type Item = NoteName;

    fn next(&mut self) -> Option<NoteName> {
        let note = self.scale.note(self.next + 1)?;
        self.next += 1;
        Some(note)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.scale.len() - self.next;
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for ScaleNotes {}

/// One way of reading a collection of notes as a scale: a result of
/// [`identify`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ScaleMatch {
    /// The tonic of the candidate scale.
    pub tonic: PitchClass,
    /// Its pattern, one of [`ScalePattern::NAMED`].
    pub pattern: ScalePattern,
    /// How many notes of the candidate scale the collection does not
    /// have: 0 if the collection is the whole scale.
    pub unused: usize,
}

impl ScaleMatch {
    /// The candidate as a [`Scale`], its tonic named as `preference`
    /// says when it is a black key.
    ///
    /// # Errors
    ///
    /// None in practice: as [`Scale::new`], which cannot fail on a tonic
    /// with at most one accidental.
    pub fn scale(self, preference: SpellingPreference) -> Result<Scale, Error> {
        Scale::new(self.tonic.spell(preference), self.pattern)
    }
}

/// The built-in scales that contain every pitch class of `notes`, best
/// first.
///
/// Candidates are ranked by fixed rules, so the same notes always give
/// the same list:
///
/// 1. how completely the notes fill the scale: fewest
///    [`unused`](ScaleMatch::unused) notes first;
/// 2. scales whose tonic is one of the notes, before scales whose tonic
///    is not played;
/// 3. the more common pattern, in the order of [`ScalePattern::NAMED`];
/// 4. the tonic, from C upward.
///
/// A set of notes rarely names one scale. The seven notes of C major are
/// also D Dorian, E Phrygian and so on, and all of them are returned:
/// which one is meant depends on the tonal centre, which the notes alone
/// do not give. Filter on [`ScaleMatch::tonic`] if it is known.
///
/// The result is allocated, and the search visits every built-in pattern
/// on every tonic: call this from a control thread, not an audio
/// callback.
///
/// ```
/// use music_theory_core::scale::{identify, ScalePattern};
/// use music_theory_core::{NoteName, PitchClassSet};
///
/// // C D E G A, which is all of two pentatonic scales.
/// let notes: PitchClassSet = [NoteName::C, NoteName::D, NoteName::E, NoteName::G, NoteName::A]
///     .iter()
///     .map(|name| name.pitch_class())
///     .collect();
/// let candidates = identify(notes);
///
/// assert_eq!(candidates[0].pattern, ScalePattern::MAJOR_PENTATONIC);
/// assert_eq!(candidates[0].tonic, NoteName::C.pitch_class());
/// assert_eq!(candidates[1].pattern, ScalePattern::MINOR_PENTATONIC);
/// assert_eq!(candidates[1].tonic, NoteName::A.pitch_class());
/// // Then the larger scales that contain those five notes.
/// assert!(candidates[2].unused > 0);
/// ```
#[must_use]
pub fn identify(notes: PitchClassSet) -> Vec<ScaleMatch> {
    let mut candidates: Vec<(bool, usize, ScaleMatch)> = Vec::new();
    for (rank, &(_, pattern)) in ScalePattern::NAMED.iter().enumerate() {
        let shape = pattern.pitch_class_set();
        for tonic in PitchClass::ALL {
            let members = shape.transpose(i32::from(tonic.number()));
            if notes.is_subset_of(members) {
                let unused = members.len() - notes.len();
                candidates.push((
                    !notes.contains(tonic),
                    rank,
                    ScaleMatch {
                        tonic,
                        pattern,
                        unused,
                    },
                ));
            }
        }
    }
    candidates.sort_by_key(|&(silent_tonic, rank, candidate)| {
        (candidate.unused, silent_tonic, rank, candidate.tonic)
    });
    candidates
        .into_iter()
        .map(|(_, _, candidate)| candidate)
        .collect()
}
