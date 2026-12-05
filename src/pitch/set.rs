use core::fmt;
use core::ops::{BitAnd, BitOr, Not, Sub};

use super::PitchClass;

/// A set of pitch classes: which of the twelve tones are present,
/// regardless of octave, spelling, order or doubling.
///
/// This is the form in which two collections of notes are compared: a
/// chord and the keys held down, a melody and a scale. It is one `u16`
/// and every operation is a few bit operations.
///
/// ```
/// use music_theory_core::{NoteName, PitchClassSet};
///
/// let c_major: PitchClassSet =
///     [NoteName::C, NoteName::E, NoteName::G].iter().map(|name| name.pitch_class()).collect();
/// assert_eq!(c_major.len(), 3);
/// assert!(c_major.contains(NoteName::E.pitch_class()));
///
/// // D major is the same shape, two semitones up.
/// let d_major = c_major.transpose(2);
/// assert!(d_major.contains(NoteName::F_SHARP.pitch_class()));
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct PitchClassSet(u16);

const MASK: u16 = 0x0FFF;

impl PitchClassSet {
    /// The set with no pitch class.
    pub const EMPTY: Self = Self(0);

    /// The set of all twelve pitch classes.
    pub const CHROMATIC: Self = Self(MASK);

    /// The set whose members are the bits set in `bits`: bit 0 is C, bit
    /// 11 is B. `None` if a bit above 11 is set.
    #[must_use]
    pub const fn from_bits(bits: u16) -> Option<Self> {
        if bits & !MASK == 0 {
            Some(Self(bits))
        } else {
            None
        }
    }

    /// The set as bits: bit 0 is C, bit 11 is B.
    #[must_use]
    pub const fn bits(self) -> u16 {
        self.0
    }

    /// The set with `class` added.
    #[must_use]
    pub const fn with(self, class: PitchClass) -> Self {
        Self(self.0 | 1 << class.number())
    }

    /// The set with `class` removed.
    #[must_use]
    pub const fn without(self, class: PitchClass) -> Self {
        Self(self.0 & !(1 << class.number()))
    }

    /// Whether `class` is in the set.
    #[must_use]
    pub const fn contains(self, class: PitchClass) -> bool {
        self.0 & 1 << class.number() != 0
    }

    /// How many pitch classes the set holds: 0 to 12.
    #[must_use]
    pub const fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    /// Whether the set holds nothing.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Whether every member of this set is in `other`.
    #[must_use]
    pub const fn is_subset_of(self, other: Self) -> bool {
        self.0 & !other.0 == 0
    }

    /// The pitch classes in both sets.
    #[must_use]
    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    /// The pitch classes in either set.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// The pitch classes of this set that are not in `other`.
    #[must_use]
    pub const fn difference(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// The pitch classes that are not in this set.
    #[must_use]
    pub const fn complement(self) -> Self {
        Self(!self.0 & MASK)
    }

    /// The set moved by `semitones`, wrapping around the octave.
    ///
    /// ```
    /// use music_theory_core::PitchClassSet;
    ///
    /// let c_and_e = PitchClassSet::from_bits(0b1_0001).unwrap();
    /// assert_eq!(c_and_e.transpose(-1).bits(), 0b1000_0000_1000); // B and D#
    /// assert_eq!(c_and_e.transpose(12), c_and_e);
    /// ```
    #[must_use]
    pub const fn transpose(self, semitones: i32) -> Self {
        let shift = semitones.rem_euclid(12);
        Self((self.0 << shift | self.0 >> (12 - shift)) & MASK)
    }

    /// How many times each interval class occurs between members of the
    /// set: index 0 counts semitones (and major sevenths), index 5 counts
    /// tritones.
    ///
    /// The vector is the same for every transposition of a set, which
    /// makes it a quick test of whether two sets could be the same shape.
    ///
    /// ```
    /// use music_theory_core::PitchClassSet;
    ///
    /// // A major triad: one minor third, one major third, one fifth.
    /// let triad = PitchClassSet::from_bits(0b1001_0001).unwrap();
    /// assert_eq!(triad.interval_vector(), [0, 0, 1, 1, 1, 0]);
    /// ```
    #[must_use]
    pub const fn interval_vector(self) -> [u8; 6] {
        let mut vector = [0; 6];
        let mut index = 0;
        while index < 6 {
            // Members that have another member `index + 1` semitones
            // above. The index is below 6, and the count fits a `u8`:
            // there are at most 12 members.
            #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
            let pairs = (self.0 & self.transpose(index as i32 + 1).0).count_ones() as u8;
            // A tritone pairs each of its two members with the other.
            vector[index] = if index == 5 { pairs / 2 } else { pairs };
            index += 1;
        }
        vector
    }

    /// The members, from C upward.
    #[must_use]
    pub const fn iter(self) -> PitchClasses {
        PitchClasses(self.0)
    }
}

/// The members of a [`PitchClassSet`], from C upward.
#[derive(Debug, Clone)]
pub struct PitchClasses(u16);

impl Iterator for PitchClasses {
    type Item = PitchClass;

    fn next(&mut self) -> Option<PitchClass> {
        if self.0 == 0 {
            return None;
        }
        let lowest = self.0.trailing_zeros();
        self.0 &= self.0 - 1;
        // At most 11: only the low twelve bits are ever set.
        #[allow(clippy::cast_possible_wrap)]
        Some(PitchClass::from_semitones(lowest as i32))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let length = self.0.count_ones() as usize;
        (length, Some(length))
    }
}

impl ExactSizeIterator for PitchClasses {}

impl IntoIterator for PitchClassSet {
    type Item = PitchClass;
    type IntoIter = PitchClasses;

    fn into_iter(self) -> PitchClasses {
        self.iter()
    }
}

impl FromIterator<PitchClass> for PitchClassSet {
    fn from_iter<I: IntoIterator<Item = PitchClass>>(classes: I) -> Self {
        classes.into_iter().fold(Self::EMPTY, Self::with)
    }
}

impl Extend<PitchClass> for PitchClassSet {
    fn extend<I: IntoIterator<Item = PitchClass>>(&mut self, classes: I) {
        *self = classes.into_iter().fold(*self, Self::with);
    }
}

impl From<PitchClass> for PitchClassSet {
    fn from(class: PitchClass) -> Self {
        Self::EMPTY.with(class)
    }
}

/// Union.
impl BitOr for PitchClassSet {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        self.union(other)
    }
}

/// Intersection.
impl BitAnd for PitchClassSet {
    type Output = Self;

    fn bitand(self, other: Self) -> Self {
        self.intersection(other)
    }
}

/// Difference.
impl Sub for PitchClassSet {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        self.difference(other)
    }
}

/// Complement.
impl Not for PitchClassSet {
    type Output = Self;

    fn not(self) -> Self {
        self.complement()
    }
}

/// Writes the members as numbers: `{0, 4, 7}`.
impl fmt::Display for PitchClassSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("{")?;
        for (index, class) in self.iter().enumerate() {
            if index > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{}", class.number())?;
        }
        f.write_str("}")
    }
}

impl fmt::Debug for PitchClassSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PitchClassSet{self}")
    }
}
