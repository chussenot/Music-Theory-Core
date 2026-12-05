use super::{PitchClass, PitchClassSet, SpelledPitch, SpellingPreference};
use crate::error::{Error, Quantity};

/// A pitch class in an octave, with no spelling: the unspelled counterpart
/// of a [`SpelledPitch`].
///
/// It counts semitones from C0 in the twelve-tone system, so C4 (middle C)
/// is 48 and A4 is 57. It is not a MIDI note number, which is bounded and
/// carries a labelling convention ([`MidiNote`](crate::midi::MidiNote)),
/// and it is not a frequency, which takes a
/// [tuning](crate::tuning::Tuning).
///
/// The range is -2048 to 2047 semitones from C0, about 170 octaves either
/// way: every [`SpelledPitch`] converts, and every pitch in range has a
/// finite frequency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AbsolutePitch(i16);

impl AbsolutePitch {
    /// The lowest pitch: 2048 semitones below C0.
    pub const MIN: Self = Self(-2048);
    /// The highest pitch: 2047 semitones above C0.
    pub const MAX: Self = Self(2047);
    /// Middle C, C4.
    pub const C4: Self = Self(48);
    /// The A above middle C, the usual tuning reference.
    pub const A4: Self = Self(57);

    /// The pitch `semitones` above C0.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] outside [`Self::MIN`] to [`Self::MAX`].
    pub fn from_semitones_from_c0(semitones: i32) -> Result<Self, Error> {
        i16::try_from(semitones)
            .ok()
            .map(Self)
            .filter(|pitch| (Self::MIN..=Self::MAX).contains(pitch))
            .ok_or(Error::out_of_range(Quantity::AbsolutePitch))
    }

    /// The pitch class `class` in `octave`, in scientific pitch notation.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] outside [`Self::MIN`] to [`Self::MAX`].
    pub fn new(class: PitchClass, octave: i32) -> Result<Self, Error> {
        octave
            .checked_mul(12)
            .and_then(|semitones| semitones.checked_add(i32::from(class.number())))
            .ok_or(Error::out_of_range(Quantity::AbsolutePitch))
            .and_then(Self::from_semitones_from_c0)
    }

    pub(super) const fn from_spelled(pitch: SpelledPitch) -> Self {
        // An `i8` octave and an `i8` accidental reach at most 1662
        // semitones from C0 either way: inside the range, and inside `i16`.
        #[allow(clippy::cast_possible_truncation)]
        Self(pitch.semitones_from_c0() as i16)
    }

    /// Semitones above C0.
    #[must_use]
    pub const fn semitones_from_c0(self) -> i32 {
        self.0 as i32
    }

    /// The pitch class.
    #[must_use]
    pub const fn pitch_class(self) -> PitchClass {
        PitchClass::from_semitones(self.0 as i32)
    }

    /// The octave the pitch sounds in, in scientific pitch notation.
    #[must_use]
    pub const fn octave(self) -> i32 {
        (self.0 as i32).div_euclid(12)
    }

    /// Semitones from this pitch to `other`: negative if `other` is lower.
    #[must_use]
    pub const fn semitones_to(self, other: Self) -> i32 {
        other.0 as i32 - self.0 as i32
    }

    /// The pitch `semitones` away, or `None` if it leaves the range.
    #[must_use]
    pub fn transpose(self, semitones: i32) -> Option<Self> {
        i32::from(self.0)
            .checked_add(semitones)
            .and_then(|semitones| Self::from_semitones_from_c0(semitones).ok())
    }

    /// The pitch of class `class` at this pitch or the first above it.
    ///
    /// ```
    /// use music_theory_core::{AbsolutePitch, PitchClass};
    ///
    /// let g = PitchClass::from_semitones(7);
    /// let above = AbsolutePitch::C4.at_or_above(g).expect("in range");
    /// assert_eq!(above.semitones_to(AbsolutePitch::C4), -7);
    /// let c = PitchClass::from_semitones(0);
    /// assert_eq!(AbsolutePitch::C4.at_or_above(c), Some(AbsolutePitch::C4));
    /// ```
    ///
    /// `None` if that pitch is beyond the range.
    #[must_use]
    pub fn at_or_above(self, class: PitchClass) -> Option<Self> {
        self.transpose(i32::from(self.pitch_class().semitones_up_to(class)))
    }

    /// The pitch nearest to this one whose class is in `classes`: this
    /// pitch itself if its class is. Of two equally near, the higher.
    ///
    /// This snaps a note to a scale, a key or a chord:
    ///
    /// ```
    /// use music_theory_core::scale::{Scale, ScalePattern};
    /// use music_theory_core::{AbsolutePitch, NoteName};
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let scale = Scale::new(NoteName::C, ScalePattern::MAJOR_PENTATONIC)?;
    /// let f4 = AbsolutePitch::C4.transpose(5).expect("in range");
    /// let snapped = f4.nearest_in(scale.pitch_class_set()).expect("in range");
    /// // F is a semitone above E and two below G.
    /// assert_eq!(AbsolutePitch::C4.semitones_to(snapped), 4);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// `None` if `classes` is empty, or if the nearest pitch is beyond
    /// the range.
    #[must_use]
    pub fn nearest_in(self, classes: PitchClassSet) -> Option<Self> {
        (0..=6).find_map(|distance| {
            [distance, -distance].into_iter().find_map(|offset| {
                let class = self.pitch_class().transpose(offset);
                if classes.contains(class) {
                    self.transpose(offset)
                } else {
                    None
                }
            })
        })
    }

    /// The simplest spelling of this pitch: a natural, or one sharp or
    /// flat, as `preference` says.
    ///
    /// ```
    /// use music_theory_core::{AbsolutePitch, SpellingPreference};
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let pitch = AbsolutePitch::from_semitones_from_c0(49)?;
    /// assert_eq!(pitch.spell(SpellingPreference::Sharps)?.to_string(), "C#4");
    /// assert_eq!(pitch.spell(SpellingPreference::Flats)?.to_string(), "Db4");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if the octave does not fit a
    /// [`SpelledPitch`]: beyond octaves -128 to 127.
    pub fn spell(self, preference: SpellingPreference) -> Result<SpelledPitch, Error> {
        // The simple spellings never cross an octave: the letter's octave
        // is the sounding one.
        i8::try_from(self.octave())
            .map(|octave| self.pitch_class().spell(preference).in_octave(octave))
            .map_err(|_| Error::out_of_range(Quantity::Octave))
    }
}

impl From<SpelledPitch> for AbsolutePitch {
    fn from(pitch: SpelledPitch) -> Self {
        Self::from_spelled(pitch)
    }
}
