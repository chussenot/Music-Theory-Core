//! MIDI interoperability: note numbers, octave labelling conventions and
//! pitch bend.
//!
//! This module converts between musical pitches and the numbers MIDI
//! carries. It opens no port, discovers no device and parses no byte
//! stream: that belongs to the application.
//!
//! # Octave conventions
//!
//! MIDI note 60 is middle C, and that much is universal. What the MIDI
//! specification does not fix is the octave *number* middle C is labelled
//! with. Scientific pitch notation calls it C4; some manufacturers and
//! sequencers call it C3, and a few C5. A note name crossing the MIDI
//! boundary therefore means nothing without its convention, and every
//! conversion here takes an [`OctaveConvention`] instead of assuming one.
//!
//! Inside this crate octave numbers are always scientific: use
//! [`OctaveConvention::MIDDLE_C4`] unless the names come from, or go to, a
//! system that labels otherwise.

use core::fmt;

use crate::error::{Error, Quantity};
use crate::pitch::{AbsolutePitch, PitchClass, SpelledPitch, SpellingPreference};
use crate::tuning::Cents;

/// Which octave number a system gives middle C, MIDI note 60.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OctaveConvention {
    middle_c_octave: i8,
}

impl OctaveConvention {
    /// Middle C is C3: note 0 is C-2 and note 127 is G8.
    pub const MIDDLE_C3: Self = Self::new(3);
    /// Middle C is C4, as in scientific pitch notation: note 0 is C-1 and
    /// note 127 is G9. The convention of this crate's own octave numbers.
    pub const MIDDLE_C4: Self = Self::new(4);
    /// Middle C is C5: note 0 is C0 and note 127 is G10.
    pub const MIDDLE_C5: Self = Self::new(5);

    /// The convention that labels middle C with `octave`.
    #[must_use]
    pub const fn new(octave: i8) -> Self {
        Self {
            middle_c_octave: octave,
        }
    }

    /// The octave number this convention gives middle C.
    #[must_use]
    pub const fn middle_c_octave(self) -> i8 {
        self.middle_c_octave
    }

    /// Semitones from C0 of MIDI note 0, as this convention labels it.
    const fn note_zero(self) -> i32 {
        12 * self.middle_c_octave as i32 - 60
    }
}

/// A MIDI note number: 0 to 127.
///
/// A note number is a key, not a name: it carries no spelling, and no
/// octave label until an [`OctaveConvention`] gives it one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MidiNote(u8);

impl MidiNote {
    /// Note 0, the lowest.
    pub const MIN: Self = Self(0);
    /// Note 127, the highest.
    pub const MAX: Self = Self(127);
    /// Note 60, middle C.
    pub const MIDDLE_C: Self = Self(60);
    /// Note 69, the A above middle C.
    pub const A440: Self = Self(69);

    /// The note numbered `number`.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] above 127.
    pub const fn new(number: u8) -> Result<Self, Error> {
        if number <= 127 {
            Ok(Self(number))
        } else {
            Err(Error::out_of_range(Quantity::MidiNote))
        }
    }

    /// The note number.
    #[must_use]
    pub const fn number(self) -> u8 {
        self.0
    }

    /// The pitch class of the key, which no convention changes.
    #[must_use]
    pub const fn pitch_class(self) -> PitchClass {
        PitchClass::from_semitones(self.0 as i32)
    }

    /// The note for a pitch, spelled or not, whose octave is numbered as
    /// `convention` says.
    ///
    /// ```
    /// use music_theory_core::midi::{MidiNote, OctaveConvention};
    /// use music_theory_core::SpelledPitch;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let c4: SpelledPitch = "C4".parse()?;
    /// assert_eq!(MidiNote::from_pitch(c4, OctaveConvention::MIDDLE_C4)?.number(), 60);
    /// // The same label read from a system where middle C is C3.
    /// assert_eq!(MidiNote::from_pitch(c4, OctaveConvention::MIDDLE_C3)?.number(), 72);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// Enharmonic pitches give the same note: the spelling does not cross
    /// the MIDI boundary.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if the pitch is below note 0 or above 127.
    pub fn from_pitch(
        pitch: impl Into<AbsolutePitch>,
        convention: OctaveConvention,
    ) -> Result<Self, Error> {
        let number = pitch.into().semitones_from_c0() - convention.note_zero();
        u8::try_from(number)
            .map_err(|_| Error::out_of_range(Quantity::MidiNote))
            .and_then(Self::new)
    }

    /// The unspelled pitch of this note, its octave numbered as
    /// `convention` says.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] only for a convention so extreme that the
    /// pitch leaves the range of [`AbsolutePitch`]; never for the three
    /// named conventions.
    pub fn to_pitch(self, convention: OctaveConvention) -> Result<AbsolutePitch, Error> {
        AbsolutePitch::from_semitones_from_c0(i32::from(self.0) + convention.note_zero())
    }

    /// The simplest spelling of this note, its octave numbered as
    /// `convention` says and its black keys named as `preference` says.
    ///
    /// ```
    /// use music_theory_core::midi::{MidiNote, OctaveConvention};
    /// use music_theory_core::SpellingPreference;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let note = MidiNote::new(61)?;
    /// let sharp = note.to_spelled(OctaveConvention::MIDDLE_C4, SpellingPreference::Sharps)?;
    /// let flat = note.to_spelled(OctaveConvention::MIDDLE_C3, SpellingPreference::Flats)?;
    /// assert_eq!(sharp.to_string(), "C#4");
    /// assert_eq!(flat.to_string(), "Db3");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] only for a convention so extreme that the
    /// octave does not fit a [`SpelledPitch`].
    pub fn to_spelled(
        self,
        convention: OctaveConvention,
        preference: SpellingPreference,
    ) -> Result<SpelledPitch, Error> {
        self.to_pitch(convention)?.spell(preference)
    }
}

impl From<MidiNote> for u8 {
    fn from(note: MidiNote) -> Self {
        note.0
    }
}

impl TryFrom<u8> for MidiNote {
    type Error = Error;

    fn try_from(number: u8) -> Result<Self, Error> {
        Self::new(number)
    }
}

/// Writes the note number.
impl fmt::Display for MidiNote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

/// How far a full pitch bend moves a note, in each direction.
///
/// MIDI's pitch bend message carries a position, not an amount: what it
/// means in pitch is set on the receiver, by registered parameter 0, as a
/// number of semitones and a number of cents. A bend converts to pitch
/// only with the range both ends agreed on, so every conversion takes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PitchBendRange {
    semitones: u8,
    cents: u8,
}

impl PitchBendRange {
    /// Two semitones each way: the General MIDI default, and what a
    /// receiver that was never told otherwise most often uses.
    pub const GENERAL_MIDI: Self = Self {
        semitones: 2,
        cents: 0,
    };

    /// A range of `semitones` and `cents` each way, as registered
    /// parameter 0 carries them.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if `semitones` is above 127, `cents` above
    /// 99, or both are 0.
    pub const fn new(semitones: u8, cents: u8) -> Result<Self, Error> {
        if semitones > 127 || cents > 99 || (semitones == 0 && cents == 0) {
            Err(Error::out_of_range(Quantity::PitchBendRange))
        } else {
            Ok(Self { semitones, cents })
        }
    }

    /// The semitones part.
    #[must_use]
    pub const fn semitones(self) -> u8 {
        self.semitones
    }

    /// The cents part, 0 to 99.
    #[must_use]
    pub const fn cents(self) -> u8 {
        self.cents
    }

    /// The whole range in cents.
    #[must_use]
    pub fn total_cents(self) -> Cents {
        Cents::new(f64::from(self.semitones) * 100.0 + f64::from(self.cents))
    }
}

/// A pitch bend position: 14 bits, 0 to 16383, where 8192 is the centre
/// and bends nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PitchBend(u16);

impl PitchBend {
    /// Fully down: 0.
    pub const MIN: Self = Self(0);
    /// No bend: 8192.
    pub const CENTER: Self = Self(8192);
    /// Fully up: 16383.
    pub const MAX: Self = Self(16383);

    /// The bend at position `value`.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] above 16383.
    pub const fn new(value: u16) -> Result<Self, Error> {
        if value <= 16383 {
            Ok(Self(value))
        } else {
            Err(Error::out_of_range(Quantity::PitchBend))
        }
    }

    /// The position: 0 to 16383.
    #[must_use]
    pub const fn value(self) -> u16 {
        self.0
    }

    /// The position relative to the centre: -8192 to 8191.
    #[must_use]
    pub const fn offset(self) -> i16 {
        // 0..=16383 fits an `i16`.
        #[allow(clippy::cast_possible_wrap)]
        {
            self.0 as i16 - 8192
        }
    }

    /// The two data bytes of the pitch bend message, least significant
    /// first, as they go on the wire. Each is 7 bits.
    #[must_use]
    pub const fn to_data_bytes(self) -> (u8, u8) {
        // Fourteen bits: each half is seven.
        #[allow(clippy::cast_possible_truncation)]
        ((self.0 & 0x7F) as u8, (self.0 >> 7) as u8)
    }

    /// The bend from the two data bytes of a pitch bend message, least
    /// significant first.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if either byte has its high bit set: it is
    /// then not a data byte.
    pub const fn from_data_bytes(lsb: u8, msb: u8) -> Result<Self, Error> {
        if lsb > 0x7F || msb > 0x7F {
            Err(Error::out_of_range(Quantity::PitchBend))
        } else {
            Ok(Self((msb as u16) << 7 | lsb as u16))
        }
    }

    /// The pitch change this bend makes on a receiver set to `range`.
    ///
    /// The scale is linear: the full range is 8192 positions away from
    /// the centre. Downwards that position exists; upwards the highest is
    /// 8191, so the top of the range is approached but never reached.
    #[must_use]
    pub fn to_cents(self, range: PitchBendRange) -> Cents {
        Cents::new(f64::from(self.offset()) / 8192.0 * range.total_cents().value())
    }

    /// The bend that changes the pitch by `cents` on a receiver set to
    /// `range`, rounded to the nearest position.
    ///
    /// A bend of exactly the full range upwards gives [`Self::MAX`], one
    /// position short of it: the closest the message can carry.
    ///
    /// ```
    /// use music_theory_core::midi::{PitchBend, PitchBendRange};
    /// use music_theory_core::tuning::Cents;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// // A quarter tone up, with the default range of two semitones.
    /// let bend = PitchBend::from_cents(Cents::new(50.0), PitchBendRange::GENERAL_MIDI)?;
    /// assert_eq!(bend.value(), 8192 + 2048);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if `cents` is beyond the range, or is not a
    /// number.
    pub fn from_cents(cents: Cents, range: PitchBendRange) -> Result<Self, Error> {
        let ratio = cents.value() / range.total_cents().value();
        if !(-1.0..=1.0).contains(&ratio) {
            return Err(Error::out_of_range(Quantity::PitchBend));
        }
        // `ratio` is in -1..=1, so the position is in 0..=16384.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let position = (8192.0 + ratio * 8192.0).round() as u16;
        Ok(Self(position.min(Self::MAX.0)))
    }
}
