//! The crate's single error type.

use core::fmt;

use crate::interval::IntervalQuality;

/// Which notation a string failed to parse as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Notation {
    /// A note letter: `A` to `G`.
    NoteLetter,
    /// An accidental: `#`, `b`, `##`, `x`, `bb` and their Unicode signs.
    Accidental,
    /// A note name without an octave: `C#`, `Bb`.
    NoteName,
    /// A note name with an octave: `C#4`, `Bb-1`.
    SpelledPitch,
    /// An interval: `m3`, `P5`, `-M2`.
    Interval,
    /// A chord quality as the suffix of a chord symbol: `m7`, `maj9`,
    /// `7b9`.
    ChordQuality,
    /// A chord symbol: `Cm7`, `F#maj9`, `Bb7/D`.
    Chord,
    /// The name of a scale pattern: `dorian`, `harmonic minor`.
    ScalePattern,
    /// A key: `Eb major`, `F# minor`.
    Key,
    /// A scale degree: `5`, `b3`, `#4`.
    Degree,
    /// A Roman numeral: `V7`, `bVII`, `iio7`, `V7/ii`.
    RomanNumeral,
    /// A progression of Roman numerals: `I vi ii7 V7`.
    Progression,
    /// A voicing: spelled pitches separated by spaces, such as `C3 G3 E4`.
    Voicing,
}

impl fmt::Display for Notation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoteLetter => "a note letter",
            Self::Accidental => "an accidental",
            Self::NoteName => "a note name",
            Self::SpelledPitch => "a spelled pitch",
            Self::Interval => "an interval",
            Self::ChordQuality => "a chord quality",
            Self::Chord => "a chord symbol",
            Self::ScalePattern => "the name of a scale",
            Self::Key => "a key",
            Self::Degree => "a scale degree",
            Self::RomanNumeral => "a Roman numeral",
            Self::Progression => "a progression of Roman numerals",
            Self::Voicing => "a voicing",
        })
    }
}

/// Which quantity fell outside the range its type can represent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Quantity {
    /// An accidental beyond what [`Accidental`](crate::Accidental) holds.
    Accidental,
    /// An octave number beyond what [`SpelledPitch`](crate::SpelledPitch)
    /// holds.
    Octave,
    /// A pitch beyond the range of [`AbsolutePitch`](crate::AbsolutePitch).
    AbsolutePitch,
    /// An interval beyond the range of [`Interval`](crate::Interval).
    Interval,
    /// A position beyond the line of fifths a note name can sit on.
    LineOfFifths,
    /// A note number outside MIDI's 0 to 127.
    MidiNote,
    /// A pitch bend outside MIDI's 14 bits, or beyond the bend range.
    PitchBend,
    /// A pitch bend range the registered parameter cannot express.
    PitchBendRange,
    /// A scale degree outside 1 to 7, or one a scale does not have.
    Degree,
    /// A key signature with more sharps or flats than note names can
    /// carry.
    KeySignature,
}

impl fmt::Display for Quantity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Accidental => "accidental",
            Self::Octave => "octave",
            Self::AbsolutePitch => "absolute pitch",
            Self::Interval => "interval",
            Self::LineOfFifths => "line-of-fifths position",
            Self::MidiNote => "MIDI note number",
            Self::PitchBend => "pitch bend",
            Self::PitchBendRange => "pitch bend range",
            Self::Degree => "scale degree",
            Self::KeySignature => "key signature",
        })
    }
}

/// Everything that can go wrong in this crate.
///
/// Every fallible operation returns this type. No operation panics on
/// invalid input, except the arithmetic operators on
/// [`Interval`](crate::Interval), which say so and have checked
/// counterparts.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// A string is not valid notation for the type asked for.
    Parse {
        /// The notation the string was read as.
        expected: Notation,
        /// The string, as given.
        input: String,
    },
    /// A result does not fit the type that would hold it.
    OutOfRange {
        /// The quantity that overflowed.
        quantity: Quantity,
    },
    /// A quality that the interval number does not take: a "perfect
    /// third", a "major fifth", a diminished unison, or an augmented or
    /// diminished quality of degree zero.
    InvalidInterval {
        /// The quality asked for.
        quality: IntervalQuality,
        /// The interval number asked for (1 is a unison).
        number: u16,
    },
    /// A frequency that is not a finite, strictly positive number of hertz.
    InvalidFrequency,
    /// Intervals that do not form a scale pattern: see
    /// [`ScalePattern::new`](crate::scale::ScalePattern::new) for the
    /// rules.
    InvalidScalePattern,
    /// Intervals that do not form a chord quality: see
    /// [`ChordQuality::new`](crate::chord::ChordQuality::new) for the
    /// rules.
    InvalidChordQuality,
    /// Pitches that do not form a voicing, or a number of voices a
    /// voicing cannot have: see
    /// [`Voicing::new`](crate::voicing::Voicing::new) for the rules.
    InvalidVoicing,
    /// Sizes that do not form a tuning: see the constructors of
    /// [`KeyboardTuning`](crate::tuning::KeyboardTuning) and
    /// [`RegularTuning`](crate::tuning::RegularTuning) for the rules.
    InvalidTuning,
}

impl Error {
    pub(crate) fn parse(expected: Notation, input: &str) -> Self {
        Self::Parse {
            expected,
            input: input.to_owned(),
        }
    }

    pub(crate) const fn out_of_range(quantity: Quantity) -> Self {
        Self::OutOfRange { quantity }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse { expected, input } => {
                write!(f, "{input:?} is not {expected}")
            }
            Self::OutOfRange { quantity } => write!(f, "{quantity} out of range"),
            Self::InvalidInterval { quality, number } => {
                write!(f, "no interval of number {number} has quality {quality:?}")
            }
            Self::InvalidFrequency => {
                f.write_str("a frequency must be finite and greater than zero")
            }
            Self::InvalidScalePattern => f.write_str("the intervals do not form a scale pattern"),
            Self::InvalidChordQuality => f.write_str("the intervals do not form a chord quality"),
            Self::InvalidVoicing => f.write_str("the pitches do not form a voicing"),
            Self::InvalidTuning => f.write_str("the sizes do not form a tuning"),
        }
    }
}

impl std::error::Error for Error {}
