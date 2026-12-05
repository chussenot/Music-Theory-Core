use core::fmt;

use super::{Accidental, NoteLetter, NoteName, SpellingPreference};

/// One of the twelve pitch classes of the chromatic scale: a pitch with
/// neither octave nor spelling. C is 0 and B is 11.
///
/// Enharmonic names share a pitch class: C#, Db and B## are all 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PitchClass(u8);

impl PitchClass {
    /// The twelve pitch classes, from C (0) to B (11).
    pub const ALL: [Self; 12] = [
        Self(0),
        Self(1),
        Self(2),
        Self(3),
        Self(4),
        Self(5),
        Self(6),
        Self(7),
        Self(8),
        Self(9),
        Self(10),
        Self(11),
    ];

    /// The pitch class numbered `number`, or `None` above 11.
    #[must_use]
    pub const fn new(number: u8) -> Option<Self> {
        if number < 12 {
            Some(Self(number))
        } else {
            None
        }
    }

    /// The pitch class `semitones` above C, wrapping around the octave in
    /// both directions: 12 is C again and -1 is B.
    #[must_use]
    pub const fn from_semitones(semitones: i32) -> Self {
        // `rem_euclid(12)` is in 0..12 and fits a `u8`.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        Self(semitones.rem_euclid(12) as u8)
    }

    /// The pitch class number: 0 for C, up to 11 for B.
    #[must_use]
    pub const fn number(self) -> u8 {
        self.0
    }

    /// The pitch class `semitones` away, wrapping around the octave.
    #[must_use]
    pub const fn transpose(self, semitones: i32) -> Self {
        Self::from_semitones(self.0 as i32 + semitones.rem_euclid(12))
    }

    /// Semitones from this pitch class up to `other`: 0 to 11.
    ///
    /// ```
    /// use music_theory_core::NoteName;
    ///
    /// let (a, c) = (NoteName::A.pitch_class(), NoteName::C.pitch_class());
    /// assert_eq!(a.semitones_up_to(c), 3);
    /// assert_eq!(c.semitones_up_to(a), 9);
    /// ```
    #[must_use]
    pub const fn semitones_up_to(self, other: Self) -> u8 {
        (other.0 + 12 - self.0) % 12
    }

    /// The simplest name for this pitch class: a natural where there is
    /// one, and otherwise a single sharp or flat, as `preference` says.
    ///
    /// ```
    /// use music_theory_core::{NoteName, PitchClass, SpellingPreference};
    ///
    /// let class = PitchClass::from_semitones(1);
    /// assert_eq!(class.spell(SpellingPreference::Sharps), NoteName::C_SHARP);
    /// assert_eq!(class.spell(SpellingPreference::Flats), NoteName::D_FLAT);
    /// ```
    #[must_use]
    pub const fn spell(self, preference: SpellingPreference) -> NoteName {
        use NoteLetter::{A, B, C, D, E, F, G};
        const NATURAL: Accidental = Accidental::NATURAL;
        const SHARP: Accidental = Accidental::SHARP;
        const FLAT: Accidental = Accidental::FLAT;
        let sharps = matches!(preference, SpellingPreference::Sharps);
        let (letter, accidental) = match (self.0, sharps) {
            (0, _) => (C, NATURAL),
            (1, true) => (C, SHARP),
            (1, false) => (D, FLAT),
            (2, _) => (D, NATURAL),
            (3, true) => (D, SHARP),
            (3, false) => (E, FLAT),
            (4, _) => (E, NATURAL),
            (5, _) => (F, NATURAL),
            (6, true) => (F, SHARP),
            (6, false) => (G, FLAT),
            (7, _) => (G, NATURAL),
            (8, true) => (G, SHARP),
            (8, false) => (A, FLAT),
            (9, _) => (A, NATURAL),
            (10, true) => (A, SHARP),
            (10, false) => (B, FLAT),
            _ => (B, NATURAL),
        };
        NoteName::new(letter, accidental)
    }
}

/// Writes the pitch class number, 0 to 11. A pitch class has no name of
/// its own: [`PitchClass::spell`] gives it one.
impl fmt::Display for PitchClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}
