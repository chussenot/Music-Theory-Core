//! Voicings: the tones of a chord placed in specific octaves.
//!
//! A [`Chord`] says which notes sound; a [`Voicing`] says where. It is a
//! list of spelled pitches, lowest first, and it is where octave,
//! doubling and omission live:
//!
//! ```
//! use music_theory_core::chord::Chord;
//! use music_theory_core::voicing::Voicing;
//!
//! # fn main() -> Result<(), music_theory_core::Error> {
//! let chord: Chord = "Cmaj7".parse()?;
//! let close = Voicing::close(chord, 4)?;
//! assert_eq!(close.to_string(), "C4 E4 G4 B4");
//!
//! // Drop 2: the second voice from the top, an octave lower.
//! let drop2 = close.drop2().ok_or(music_theory_core::Error::InvalidVoicing)?;
//! assert_eq!(drop2.to_string(), "G3 C4 E4 B4");
//! # Ok(())
//! # }
//! ```
//!
//! Three things are built on that type:
//!
//! - constructions from a chord ([`Voicing::close`], [`Voicing::open`],
//!   [`Voicing::stacked`], [`Voicing::rootless`]) and transformations of
//!   a voicing (the drops, the rotations);
//! - [`Search`], which lists the voicings of a chord that fit explicit
//!   constraints, and ranks them by how little they move from a voicing;
//! - the movement between two voicings: [`Voicing::leading_to`] measures
//!   it and [`check`] reports parallel fifths, parallel octaves and
//!   overlaps.
//!
//! Nothing here knows an instrument. Ranges, the number of voices and
//! the largest gap between neighbours are parameters of the search.

mod motion;
mod search;

use core::fmt;
use core::str::FromStr;

use crate::chord::Chord;
use crate::error::{Error, Notation, Quantity};
use crate::format::padded_measured;
use crate::interval::Interval;
use crate::pitch::{Accidental, NoteLetter, NoteName, PitchClassSet, SpelledPitch};

pub use motion::{check, Finding, FindingKind, Movement, VoiceLeading};
pub use search::{Found, Led, Search};

/// What the unused slots of a voicing hold, so that equal voicings are
/// equal bit for bit.
const FILL: SpelledPitch = SpelledPitch::new(NoteLetter::C, Accidental::NATURAL, 0);

/// The lowest pitch named `name` that sounds at or above `floor`
/// semitones from C0.
fn at_or_above(name: NoteName, floor: i32) -> Result<SpelledPitch, Error> {
    let base = name.in_octave(0).semitones_from_c0();
    let octave = -(base - floor).div_euclid(12);
    let octave = i8::try_from(octave).map_err(|_| Error::out_of_range(Quantity::Octave))?;
    Ok(name.in_octave(octave))
}

/// The pitch named `name` that sounds `semitones` above C0, if the name
/// has that pitch class and the octave can be written.
pub(crate) fn sounding_at(name: NoteName, semitones: i32) -> Option<SpelledPitch> {
    let pitch = at_or_above(name, semitones).ok()?;
    (pitch.semitones_from_c0() == semitones).then_some(pitch)
}

/// `pitch`, `octaves` higher.
fn shifted(pitch: SpelledPitch, octaves: i8) -> Option<SpelledPitch> {
    let octave = pitch.octave().checked_add(octaves)?;
    Some(SpelledPitch::from_name(pitch.name(), octave))
}

/// The two rootless voicings of jazz piano: [`Voicing::rootless`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RootlessForm {
    /// The third at the bottom: 3–5–7–9 on a ninth chord.
    A,
    /// The seventh at the bottom: 7–9–3–5 on a ninth chord.
    B,
}

/// Pitches sounding together, lowest first.
///
/// A voicing has between one and [`Voicing::MAX_VOICES`] pitches. It
/// keeps them sorted from the lowest to the highest, so a voice is a
/// position counted from the bottom, and two voices may share a pitch.
/// It is `Copy`, has a fixed size, and its operations do not allocate.
///
/// ```
/// use music_theory_core::voicing::Voicing;
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let voicing: Voicing = "E4 C3 G3".parse()?;
/// assert_eq!(voicing.to_string(), "C3 G3 E4");
/// assert_eq!(voicing.len(), 3);
/// assert_eq!(voicing.bass().to_string(), "C3");
/// assert_eq!(voicing.top().to_string(), "E4");
/// assert_eq!(voicing.span().to_string(), "M10");
/// assert!(!voicing.is_close());
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Voicing {
    pitches: [SpelledPitch; Self::MAX_VOICES],
    len: u8,
}

impl Voicing {
    /// The most voices a voicing can have.
    pub const MAX_VOICES: usize = 12;

    /// The voicing of these pitches, which may come in any order.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidVoicing`] if there is no pitch, or more than
    /// [`Self::MAX_VOICES`].
    pub fn new(pitches: &[SpelledPitch]) -> Result<Self, Error> {
        if pitches.is_empty() || pitches.len() > Self::MAX_VOICES {
            return Err(Error::InvalidVoicing);
        }
        let len = u8::try_from(pitches.len()).map_err(|_| Error::InvalidVoicing)?;
        let mut slots = [FILL; Self::MAX_VOICES];
        slots[..pitches.len()].copy_from_slice(pitches);
        slots[..pitches.len()].sort_unstable();
        Ok(Self {
            pitches: slots,
            len,
        })
    }

    /// Every tone of the chord once, in close position: the bass in
    /// `octave` and the other tones within the octave above it.
    ///
    /// The bass is the chord's: an inversion is the close voicing of the
    /// inverted chord, and a bass that is not a chord tone goes below
    /// the tones.
    ///
    /// ```
    /// use music_theory_core::chord::Chord;
    /// use music_theory_core::voicing::Voicing;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let voice = |symbol: &str| -> Result<String, music_theory_core::Error> {
    ///     Ok(Voicing::close(symbol.parse()?, 3)?.to_string())
    /// };
    /// assert_eq!(voice("C")?, "C3 E3 G3");
    /// assert_eq!(voice("C/E")?, "E3 G3 C4");
    /// assert_eq!(voice("C/D")?, "D3 E3 G3 C4");
    /// assert_eq!(voice("C9")?, "C3 D3 E3 G3 Bb3");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if a pitch would need an octave that cannot
    /// be written.
    pub fn close(chord: Chord, octave: i8) -> Result<Self, Error> {
        let bass = chord.bass().in_octave(octave);
        let mut pitches = [FILL; Self::MAX_VOICES];
        let mut len = 1;
        pitches[0] = bass;
        for tone in chord.tones() {
            if tone.pitch_class() != bass.pitch_class() {
                pitches[len] = at_or_above(tone, bass.semitones_from_c0() + 1)?;
                len += 1;
            }
        }
        Self::new(&pitches[..len])
    }

    /// Every tone of the chord once, each above the one before: the
    /// bass in `octave`, then the tones in the order of the chord,
    /// starting after the bass and coming round to the root.
    ///
    /// For a triad or a seventh chord this is the close voicing. For an
    /// extended chord it is the stack of thirds, where
    /// [`close`](Self::close) folds the extensions into one octave.
    ///
    /// ```
    /// use music_theory_core::chord::Chord;
    /// use music_theory_core::voicing::Voicing;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let chord: Chord = "C13".parse()?;
    /// assert_eq!(Voicing::stacked(chord, 2)?.to_string(), "C2 E2 G2 Bb2 D3 F3 A3");
    /// assert_eq!(Voicing::close(chord, 2)?.to_string(), "C2 D2 E2 F2 G2 A2 Bb2");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if a pitch would need an octave that cannot
    /// be written.
    pub fn stacked(chord: Chord, octave: i8) -> Result<Self, Error> {
        let bass = chord.bass().in_octave(octave);
        let mut pitches = [FILL; Self::MAX_VOICES];
        let mut len = 1;
        pitches[0] = bass;
        let start = chord
            .tones()
            .position(|tone| tone.pitch_class() == bass.pitch_class())
            .map_or(0, |index| index + 1);
        for offset in 0..chord.len() {
            let Some(tone) = chord.tones().nth((start + offset) % chord.len()) else {
                continue;
            };
            if tone.pitch_class() != bass.pitch_class() {
                pitches[len] = at_or_above(tone, pitches[len - 1].semitones_from_c0() + 1)?;
                len += 1;
            }
        }
        Self::new(&pitches[..len])
    }

    /// Every tone of the chord once, in open position: the
    /// [close](Self::close) voicing with its second, fourth and further
    /// even voices from the bottom raised an octave.
    ///
    /// For a triad this is the open position of the textbooks: root,
    /// fifth, then the third a tenth above the root.
    ///
    /// ```
    /// use music_theory_core::chord::Chord;
    /// use music_theory_core::voicing::Voicing;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let voice = |symbol: &str| -> Result<String, music_theory_core::Error> {
    ///     Ok(Voicing::open(symbol.parse()?, 3)?.to_string())
    /// };
    /// assert_eq!(voice("C")?, "C3 G3 E4");
    /// assert_eq!(voice("Cmaj7")?, "C3 G3 E4 B4");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if a pitch would need an octave that cannot
    /// be written.
    pub fn open(chord: Chord, octave: i8) -> Result<Self, Error> {
        let mut voicing = Self::close(chord, octave)?;
        let len = voicing.len();
        for index in (1..len).step_by(2) {
            voicing.pitches[index] =
                shifted(voicing.pitches[index], 1).ok_or(Error::out_of_range(Quantity::Octave))?;
        }
        voicing.pitches[..len].sort_unstable();
        Ok(voicing)
    }

    /// The chord without its root, in close position from the third
    /// ([`RootlessForm::A`]) or from the seventh ([`RootlessForm::B`]),
    /// which is placed in `octave`.
    ///
    /// The tones are the chord's: a ninth appears if the chord has one.
    /// Returns `None` for a chord with no third or no seventh.
    ///
    /// ```
    /// use music_theory_core::chord::Chord;
    /// use music_theory_core::voicing::{RootlessForm, Voicing};
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let voice = |symbol: &str, form| -> Result<Option<String>, music_theory_core::Error> {
    ///     let voicing = Voicing::rootless(symbol.parse()?, form, 3)?;
    ///     Ok(voicing.map(|voicing| voicing.to_string()))
    /// };
    /// assert_eq!(voice("Dm9", RootlessForm::A)?.as_deref(), Some("F3 A3 C4 E4"));
    /// assert_eq!(voice("G13", RootlessForm::B)?.as_deref(), Some("F3 A3 B3 C4 D4 E4"));
    /// assert_eq!(voice("C7", RootlessForm::A)?.as_deref(), Some("E3 G3 Bb3"));
    /// assert_eq!(voice("C6", RootlessForm::A)?, None);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if a pitch would need an octave that cannot
    /// be written.
    pub fn rootless(chord: Chord, form: RootlessForm, octave: i8) -> Result<Option<Self>, Error> {
        let quality = chord.quality();
        let tone_numbered = |number: u16| {
            quality
                .intervals()
                .iter()
                .position(|interval| interval.number() == number)
                .and_then(|index| chord.tones().nth(index))
        };
        let (Some(third), Some(seventh)) = (tone_numbered(3), tone_numbered(7)) else {
            return Ok(None);
        };
        let lowest = match form {
            RootlessForm::A => third,
            RootlessForm::B => seventh,
        }
        .in_octave(octave);
        let mut pitches = [FILL; Self::MAX_VOICES];
        let mut len = 1;
        pitches[0] = lowest;
        for tone in chord.tones().skip(1) {
            if tone.pitch_class() != lowest.pitch_class() {
                pitches[len] = at_or_above(tone, lowest.semitones_from_c0() + 1)?;
                len += 1;
            }
        }
        Self::new(&pitches[..len]).map(Some)
    }

    /// The pitches, lowest first.
    #[must_use]
    pub fn pitches(&self) -> &[SpelledPitch] {
        &self.pitches[..usize::from(self.len)]
    }

    /// How many voices there are.
    #[must_use]
    #[allow(clippy::len_without_is_empty)] // A voicing is never empty.
    pub const fn len(&self) -> usize {
        self.len as usize
    }

    /// The lowest pitch.
    #[must_use]
    pub const fn bass(&self) -> SpelledPitch {
        self.pitches[0]
    }

    /// The highest pitch.
    #[must_use]
    pub const fn top(&self) -> SpelledPitch {
        self.pitches[self.len as usize - 1]
    }

    /// The interval from the lowest pitch to the highest.
    #[must_use]
    pub fn span(&self) -> Interval {
        self.bass().interval_to(self.top())
    }

    /// Whether the voicing fits within an octave: its outer pitches are
    /// less than twelve semitones apart.
    #[must_use]
    pub const fn is_close(&self) -> bool {
        self.top().semitones_from_c0() - self.bass().semitones_from_c0() < 12
    }

    /// The pitch classes that sound.
    #[must_use]
    pub fn pitch_class_set(&self) -> PitchClassSet {
        self.pitches()
            .iter()
            .fold(PitchClassSet::EMPTY, |set, pitch| {
                set.with(pitch.pitch_class())
            })
    }

    /// The voicing with every pitch moved by `interval`.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if a pitch cannot be written.
    pub fn transpose(&self, interval: Interval) -> Result<Self, Error> {
        let mut voicing = *self;
        for pitch in &mut voicing.pitches[..self.len()] {
            *pitch = pitch.transpose(interval)?;
        }
        voicing.pitches[..self.len()].sort_unstable();
        Ok(voicing)
    }

    /// The voicing with one voice an octave lower: the voice numbered
    /// `voice` from the top, where 1 is the top voice.
    ///
    /// Returns `None` if there is no such voice, or if the octave cannot
    /// be written.
    ///
    /// ```
    /// use music_theory_core::voicing::Voicing;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let close: Voicing = "C4 E4 G4 B4".parse()?;
    /// let text = |voicing: Option<Voicing>| voicing.map(|voicing| voicing.to_string());
    /// assert_eq!(text(close.drop(2)).as_deref(), Some("G3 C4 E4 B4"));
    /// assert_eq!(text(close.drop(3)).as_deref(), Some("E3 C4 G4 B4"));
    /// assert_eq!(text(close.drop(5)), None);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn drop(&self, voice: usize) -> Option<Self> {
        self.dropping(&[voice])
    }

    /// Drop 2: the second voice from the top, an octave lower.
    #[must_use]
    pub fn drop2(&self) -> Option<Self> {
        self.dropping(&[2])
    }

    /// Drop 3: the third voice from the top, an octave lower.
    #[must_use]
    pub fn drop3(&self) -> Option<Self> {
        self.dropping(&[3])
    }

    /// Drop 2 and 4: the second and fourth voices from the top, each an
    /// octave lower.
    #[must_use]
    pub fn drop2_and_4(&self) -> Option<Self> {
        self.dropping(&[2, 4])
    }

    fn dropping(&self, voices: &[usize]) -> Option<Self> {
        let len = self.len();
        let mut voicing = *self;
        for &voice in voices {
            let index = len.checked_sub(voice).filter(|_| voice > 0)?;
            voicing.pitches[index] = shifted(self.pitches[index], -1)?;
        }
        voicing.pitches[..len].sort_unstable();
        Some(voicing)
    }

    /// The next inversion upward: the lowest voice moved to the first
    /// octave in which it is above the top voice.
    ///
    /// Returns `None` if the octave cannot be written.
    ///
    /// ```
    /// use music_theory_core::voicing::Voicing;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let root: Voicing = "C4 E4 G4".parse()?;
    /// let first = root.rotate_up().ok_or(music_theory_core::Error::InvalidVoicing)?;
    /// assert_eq!(first.to_string(), "E4 G4 C5");
    /// assert_eq!(first.rotate_down(), Some(root));
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn rotate_up(&self) -> Option<Self> {
        let len = self.len();
        let moved = at_or_above(self.bass().name(), self.top().semitones_from_c0() + 1).ok()?;
        let mut voicing = *self;
        voicing.pitches.copy_within(1..len, 0);
        voicing.pitches[len - 1] = moved;
        Some(voicing)
    }

    /// The next inversion downward: the highest voice moved to the
    /// first octave in which it is below the lowest voice.
    ///
    /// Returns `None` if the octave cannot be written.
    #[must_use]
    pub fn rotate_down(&self) -> Option<Self> {
        let len = self.len();
        let above = at_or_above(self.top().name(), self.bass().semitones_from_c0()).ok()?;
        let moved = shifted(above, -1)?;
        let mut voicing = *self;
        voicing.pitches.copy_within(0..len - 1, 1);
        voicing.pitches[0] = moved;
        Some(voicing)
    }
}

impl fmt::Debug for Voicing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Voicing({self})")
    }
}

/// Writes the pitches from the lowest, separated by spaces: `C3 G3 E4`.
/// The alternate form `{:#}` writes the accidentals in Unicode.
impl fmt::Display for Voicing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unicode = f.alternate();
        padded_measured(f, |out| {
            for (index, pitch) in self.pitches().iter().enumerate() {
                if index > 0 {
                    out.write_char(' ')?;
                }
                if unicode {
                    write!(out, "{pitch:#}")?;
                } else {
                    write!(out, "{pitch}")?;
                }
            }
            Ok(())
        })
    }
}

/// Reads spelled pitches separated by white space, in any order.
impl FromStr for Voicing {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let error = || Error::parse(Notation::Voicing, s);
        let mut pitches = [FILL; Self::MAX_VOICES];
        let mut len = 0;
        for word in s.split_whitespace() {
            if len == Self::MAX_VOICES {
                return Err(error());
            }
            pitches[len] = word.parse().map_err(|_| error())?;
            len += 1;
        }
        Self::new(&pitches[..len]).map_err(|_| error())
    }
}
