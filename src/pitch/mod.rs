//! Pitch: letters, accidentals, note names, spelled pitches, and the
//! unspelled pitch classes and absolute pitches they sound as.
//!
//! The module keeps two families of types apart:
//!
//! | | without octave | with octave |
//! |---|---|---|
//! | **spelled** (notation) | [`NoteName`] | [`SpelledPitch`] |
//! | **unspelled** (12 tones) | [`PitchClass`] | [`AbsolutePitch`] |
//!
//! Going from spelled to unspelled is a total function and loses the
//! spelling: `C#4` and `Db4` are different [`SpelledPitch`] values with
//! the same [`AbsolutePitch`]. Going back needs a decision, which the
//! caller makes with a [`SpellingPreference`].
//!
//! A [`PitchClassSet`] holds several pitch classes at once: the form in
//! which collections of notes are compared.
//!
//! Octave numbers are those of scientific pitch notation: middle C is C4,
//! and the octave changes between B and C. The octave of a spelled pitch
//! belongs to its letter, so `B#3` sounds as C4 and `Cb4` sounds as B3.

mod absolute;
mod accidental;
mod class;
mod letter;
mod name;
mod set;
mod spelled;

pub use absolute::AbsolutePitch;
pub use accidental::Accidental;
pub use class::PitchClass;
pub use letter::NoteLetter;
pub use name::NoteName;
pub use set::{PitchClassSet, PitchClasses};
pub use spelled::SpelledPitch;

/// How to name an unspelled pitch whose natural spelling is ambiguous.
///
/// The five pitch classes between the naturals have two simple names
/// each. This crate never picks one silently: every conversion from an
/// unspelled to a spelled type takes a preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpellingPreference {
    /// Name the black keys with sharps: C#, D#, F#, G#, A#.
    Sharps,
    /// Name the black keys with flats: Db, Eb, Gb, Ab, Bb.
    Flats,
}
