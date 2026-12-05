//! Progressions: sequences of chords, written in Roman numerals so that
//! they belong to no key in particular.
//!
//! A [`Progression`] is the key-independent form of a chord sequence.
//! Putting it in a key gives chords, and transposing it is putting it in
//! another key:
//!
//! ```
//! use music_theory_core::progression::Progression;
//!
//! # fn main() -> Result<(), music_theory_core::Error> {
//! let progression: Progression = "I vi ii7 V7".parse()?;
//! let symbols = |key: &str| -> Result<Vec<String>, music_theory_core::Error> {
//!     let chords = progression.chords_in(key.parse()?)?;
//!     Ok(chords.iter().map(|chord| chord.to_string()).collect())
//! };
//! assert_eq!(symbols("C major")?, ["C", "Am", "Dm7", "G7"]);
//! assert_eq!(symbols("Ab major")?, ["Ab", "Fm", "Bbm7", "Eb7"]);
//! # Ok(())
//! # }
//! ```
//!
//! A progression holds chords in order and nothing about time: no
//! durations, bars or metre.

use core::fmt;
use core::str::FromStr;

use crate::chord::Chord;
use crate::error::{Error, Notation};
use crate::format::padded_measured;
use crate::harmony::RomanNumeral;
use crate::interval::Interval;
use crate::key::{Degree, Key};
use crate::pitch::Accidental;

/// A sequence of chords as Roman numerals.
///
/// Unlike the other types of the crate a progression has no fixed size:
/// it owns its numerals and building one allocates.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Progression {
    numerals: Vec<RomanNumeral>,
}

impl Progression {
    /// The progression of these numerals, in order.
    #[must_use]
    pub fn new(numerals: Vec<RomanNumeral>) -> Self {
        Self { numerals }
    }

    /// The numerals, in order.
    #[must_use]
    pub fn numerals(&self) -> &[RomanNumeral] {
        &self.numerals
    }

    /// How many chords the progression has.
    #[must_use]
    pub fn len(&self) -> usize {
        self.numerals.len()
    }

    /// Whether the progression has no chord.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.numerals.is_empty()
    }

    /// The chords of the progression in `key`, in root position, spelled
    /// as the key and each chord's intervals require.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if a note would need more accidentals than
    /// a note name holds.
    pub fn chords_in(&self, key: Key) -> Result<Vec<Chord>, Error> {
        self.numerals
            .iter()
            .map(|numeral| numeral.chord_in(key))
            .collect()
    }

    /// The progression that `chords` are in `key`: each chord read
    /// directly, by the degree of its root and its quality.
    ///
    /// This is the inverse of [`Self::chords_in`] for numerals that are
    /// not applied. A chromatic chord is not explained: A7 in C major
    /// comes back as `VI7`. For `V7/ii`, ask
    /// [`harmony::analyze`](crate::harmony::analyze) about that chord.
    ///
    /// ```
    /// use music_theory_core::chord::Chord;
    /// use music_theory_core::progression::Progression;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let chords: Vec<Chord> = ["Em", "C", "G", "D"]
    ///     .iter()
    ///     .map(|symbol| symbol.parse())
    ///     .collect::<Result<_, _>>()?;
    /// let in_g = Progression::from_chords(&chords, "G major".parse()?)?;
    /// assert_eq!(in_g.to_string(), "vi IV I V");
    /// let in_e_minor = Progression::from_chords(&chords, "E minor".parse()?)?;
    /// assert_eq!(in_e_minor.to_string(), "i bVI bIII bVII");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] for a root over a hundred accidentals from
    /// the key.
    pub fn from_chords(chords: &[Chord], key: Key) -> Result<Self, Error> {
        chords
            .iter()
            .map(|&chord| RomanNumeral::from_chord(chord, key))
            .collect::<Result<Vec<_>, _>>()
            .map(Self::new)
    }

    /// The cadences in the progression, in order of position.
    ///
    /// A cadence is recognized from two successive chords, by the
    /// degrees of their roots:
    ///
    /// | Cadence | From | To |
    /// |---|---|---|
    /// | Authentic | `V` with a major third | `I` or `i` |
    /// | Plagal | `IV` or `iv` | `I` or `i` |
    /// | Deceptive | `V` with a major third | `vi` or `bVI` |
    /// | Half | anything | `V` with a major third, as the last chord |
    ///
    /// Every such pair is reported. A progression says nothing of
    /// phrases, so whether a `V I` in its middle closes one is for the
    /// caller to judge; only the half cadence, which is defined by where
    /// the music stops, is limited to the end. Applied chords take no
    /// part, and the perfect and imperfect forms of the authentic
    /// cadence are not told apart, as that depends on the voicing.
    ///
    /// ```
    /// use music_theory_core::progression::{CadenceKind, Progression};
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let progression: Progression = "I IV V7 vi ii V7 I".parse()?;
    /// let cadences: Vec<(usize, CadenceKind)> = progression
    ///     .cadences()
    ///     .iter()
    ///     .map(|cadence| (cadence.index, cadence.kind))
    ///     .collect();
    /// assert_eq!(cadences, [(3, CadenceKind::Deceptive), (6, CadenceKind::Authentic)]);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn cadences(&self) -> Vec<Cadence> {
        let is = |numeral: &RomanNumeral, degree: Degree| {
            !numeral.is_applied() && numeral.degree() == degree
        };
        let is_dominant = |numeral: &RomanNumeral| {
            is(numeral, Degree::V) && numeral.quality().contains(Interval::MAJOR_THIRD)
        };
        let lowered_sixth = Degree::VI.with_alteration(Accidental::FLAT);

        let mut cadences = Vec::new();
        for (index, pair) in self.numerals.windows(2).enumerate() {
            let (from, to) = (&pair[0], &pair[1]);
            let last = index + 2 == self.numerals.len();
            let kind = if is_dominant(from) && is(to, Degree::I) {
                CadenceKind::Authentic
            } else if is(from, Degree::IV) && is(to, Degree::I) {
                CadenceKind::Plagal
            } else if is_dominant(from) && (is(to, Degree::VI) || is(to, lowered_sixth)) {
                CadenceKind::Deceptive
            } else if last && is_dominant(to) {
                CadenceKind::Half
            } else {
                continue;
            };
            cadences.push(Cadence {
                kind,
                index: index + 1,
            });
        }
        cadences
    }
}

impl FromIterator<RomanNumeral> for Progression {
    fn from_iter<T: IntoIterator<Item = RomanNumeral>>(numerals: T) -> Self {
        Self::new(numerals.into_iter().collect())
    }
}

impl From<Vec<RomanNumeral>> for Progression {
    fn from(numerals: Vec<RomanNumeral>) -> Self {
        Self::new(numerals)
    }
}

/// Writes the numerals separated by spaces: `I vi ii7 V7`. The alternate
/// form `{:#}` writes each in Unicode.
impl fmt::Display for Progression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unicode = f.alternate();
        padded_measured(f, |out| {
            for (index, numeral) in self.numerals.iter().enumerate() {
                if index > 0 {
                    out.write_char(' ')?;
                }
                if unicode {
                    write!(out, "{numeral:#}")?;
                } else {
                    write!(out, "{numeral}")?;
                }
            }
            Ok(())
        })
    }
}

/// Reads Roman numerals separated by spaces or bar lines:
/// `I vi ii7 V7`, `I | IV | V7 | I`. Text with no numeral is the empty
/// progression.
impl FromStr for Progression {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.split(|character: char| character.is_whitespace() || character == '|')
            .filter(|numeral| !numeral.is_empty())
            .map(str::parse)
            .collect::<Result<Vec<RomanNumeral>, _>>()
            .map(Self::new)
            .map_err(|_| Error::parse(Notation::Progression, s))
    }
}

/// The kinds of cadence [`Progression::cadences`] recognizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CadenceKind {
    /// Dominant to tonic: `V I`.
    Authentic,
    /// Subdominant to tonic: `IV I`.
    Plagal,
    /// A stop on the dominant.
    Half,
    /// Dominant to the sixth degree where the tonic was expected:
    /// `V vi`.
    Deceptive,
}

/// A cadence found in a progression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Cadence {
    /// Which cadence it is.
    pub kind: CadenceKind,
    /// The position, from 0, of the chord the cadence arrives on.
    pub index: usize,
}
