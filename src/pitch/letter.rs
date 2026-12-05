use core::fmt;
use core::str::FromStr;

use crate::error::{Error, Notation};
use crate::format::padded;

/// One of the seven note letters, in the order of the C major scale.
///
/// A letter is a position on the staff, not a sound: it becomes a note
/// name with an [`Accidental`](crate::Accidental) and a pitch with an
/// octave.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NoteLetter {
    /// C
    C,
    /// D
    D,
    /// E
    E,
    /// F
    F,
    /// G
    G,
    /// A
    A,
    /// B
    B,
}

impl NoteLetter {
    /// The seven letters, from C to B.
    pub const ALL: [Self; 7] = [
        Self::C,
        Self::D,
        Self::E,
        Self::F,
        Self::G,
        Self::A,
        Self::B,
    ];

    /// Semitones from C to each natural letter, within one octave.
    const NATURAL_SEMITONES: [u8; 7] = [0, 2, 4, 5, 7, 9, 11];

    /// The letter's index in the octave: C is 0 and B is 6.
    #[must_use]
    pub const fn index(self) -> u8 {
        self as u8
    }

    /// The letter at `index`, where C is 0 and B is 6.
    #[must_use]
    pub const fn from_index(index: u8) -> Option<Self> {
        match index {
            0 => Some(Self::C),
            1 => Some(Self::D),
            2 => Some(Self::E),
            3 => Some(Self::F),
            4 => Some(Self::G),
            5 => Some(Self::A),
            6 => Some(Self::B),
            _ => None,
        }
    }

    /// Semitones from C up to this letter's natural note: 0 for C, 2 for
    /// D, up to 11 for B.
    #[must_use]
    pub const fn natural_semitones(self) -> u8 {
        Self::NATURAL_SEMITONES[self as usize]
    }

    /// The letter `steps` diatonic steps away, wrapping around the octave.
    ///
    /// ```
    /// use music_theory_core::NoteLetter;
    ///
    /// assert_eq!(NoteLetter::A.shifted(2), NoteLetter::C);
    /// assert_eq!(NoteLetter::C.shifted(-1), NoteLetter::B);
    /// ```
    #[must_use]
    pub const fn shifted(self, steps: i32) -> Self {
        // `rem_euclid(7)` is in 0..7, so the index is always a letter.
        Self::ALL[(self as i32 + steps.rem_euclid(7)).rem_euclid(7) as usize]
    }

    /// The letter a character names, in either case.
    #[must_use]
    pub const fn from_char(character: char) -> Option<Self> {
        match character {
            'C' | 'c' => Some(Self::C),
            'D' | 'd' => Some(Self::D),
            'E' | 'e' => Some(Self::E),
            'F' | 'f' => Some(Self::F),
            'G' | 'g' => Some(Self::G),
            'A' | 'a' => Some(Self::A),
            'B' | 'b' => Some(Self::B),
            _ => None,
        }
    }

    /// The letter as an upper-case character.
    #[must_use]
    pub const fn to_char(self) -> char {
        match self {
            Self::C => 'C',
            Self::D => 'D',
            Self::E => 'E',
            Self::F => 'F',
            Self::G => 'G',
            Self::A => 'A',
            Self::B => 'B',
        }
    }
}

impl fmt::Display for NoteLetter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        padded(f, 1, |f| fmt::Write::write_char(f, self.to_char()))
    }
}

impl FromStr for NoteLetter {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut characters = s.chars();
        match (
            characters.next().and_then(Self::from_char),
            characters.next(),
        ) {
            (Some(letter), None) => Ok(letter),
            _ => Err(Error::parse(Notation::NoteLetter, s)),
        }
    }
}
