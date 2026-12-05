//! Keys: a tonic and a mode, with their signatures, their neighbours on
//! the circle of fifths, scale degrees, and spelling by key.
//!
//! A [`Key`] is the context the rest of harmony is read in. It answers
//! three kinds of question:
//!
//! - what the key is made of: its [signature](Key::signature) and its
//!   [scale](Key::scale);
//! - how keys relate: [relative](Key::relative), [parallel](Key::parallel)
//!   and [neighbouring](Key::dominant) keys, and the
//!   [distance](Key::circle_distance) between two keys;
//! - how a note sits in the key: its [`Degree`], and the name a key
//!   gives to one of the twelve tones ([`Key::spell`]).
//!
//! ```
//! use music_theory_core::key::Key;
//! use music_theory_core::{NoteName, PitchClass};
//!
//! # fn main() -> Result<(), music_theory_core::Error> {
//! let key: Key = "Eb major".parse()?;
//! assert_eq!(key.signature().fifths(), -3);
//! assert_eq!(key.relative()?.to_string(), "C minor");
//!
//! // The black key between G and A is A flat here, not G sharp.
//! assert_eq!(key.spell(PitchClass::from_semitones(8))?, NoteName::A_FLAT);
//! # Ok(())
//! # }
//! ```

use core::fmt;
use core::str::FromStr;

use crate::error::{Error, Notation, Quantity};
use crate::format::padded_measured;
use crate::interval::Interval;
use crate::pitch::{
    AbsolutePitch, Accidental, NoteLetter, NoteName, PitchClass, PitchClassSet, SpelledPitch,
};
use crate::scale::{Scale, ScalePattern};

/// Semitones of each degree of the major scale above its tonic.
const MAJOR_SEMITONES: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

/// The letters in the order sharps are added to a signature. Flats are
/// added in the reverse order.
const SHARP_ORDER: [NoteLetter; 7] = [
    NoteLetter::F,
    NoteLetter::C,
    NoteLetter::G,
    NoteLetter::D,
    NoteLetter::A,
    NoteLetter::E,
    NoteLetter::B,
];

/// Whether a key is major or minor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    /// The major mode.
    Major,
    /// The minor mode. Its scale is the natural minor; the raised sixth
    /// and seventh degrees of the harmonic and melodic minor are
    /// alterations, not part of the key.
    Minor,
}

impl Mode {
    /// The other mode.
    #[must_use]
    pub const fn other(self) -> Self {
        match self {
            Self::Major => Self::Minor,
            Self::Minor => Self::Major,
        }
    }

    /// The scale pattern of the mode: major, or natural minor.
    #[must_use]
    pub const fn pattern(self) -> ScalePattern {
        match self {
            Self::Major => ScalePattern::MAJOR,
            Self::Minor => ScalePattern::NATURAL_MINOR,
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Major => "major",
            Self::Minor => "minor",
        }
    }
}

/// Writes `major` or `minor`.
impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.name())
    }
}

/// A scale degree as musicians name it: a number from 1 to 7, lowered or
/// raised against the **major** scale. `b3` is a minor third above the
/// tonic and `#4` an augmented fourth, in every key and both modes.
///
/// Measuring against the major scale, whatever the mode, makes a degree
/// mean one thing: the third of C minor is `b3`, as it is when a chord
/// symbol says `b9` or `#11`. It is the convention of jazz and popular
/// harmony. The position of a note *within* a scale, where the third
/// note of C minor is simply the third, is [`Scale::degree_of`].
///
/// ```
/// use music_theory_core::key::Degree;
/// use music_theory_core::{Interval, NoteName};
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let flat_seven: Degree = "b7".parse()?;
/// assert_eq!(flat_seven.interval()?, Interval::MINOR_SEVENTH);
/// assert_eq!(flat_seven.above(NoteName::D)?, NoteName::C);
/// assert_eq!(Degree::between(NoteName::D, NoteName::C)?, flat_seven);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Degree {
    number: u8,
    alteration: Accidental,
}

impl Degree {
    /// The first degree: the tonic.
    pub const I: Self = Self::natural(1);
    /// The second degree: the supertonic.
    pub const II: Self = Self::natural(2);
    /// The third degree: the mediant.
    pub const III: Self = Self::natural(3);
    /// The fourth degree: the subdominant.
    pub const IV: Self = Self::natural(4);
    /// The fifth degree: the dominant.
    pub const V: Self = Self::natural(5);
    /// The sixth degree: the submediant.
    pub const VI: Self = Self::natural(6);
    /// The seventh degree: the leading tone.
    pub const VII: Self = Self::natural(7);

    const fn natural(number: u8) -> Self {
        Self {
            number,
            alteration: Accidental::NATURAL,
        }
    }

    /// The degree `number`, from 1 to 7, altered by `alteration` against
    /// the major scale.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if `number` is not between 1 and 7.
    pub const fn new(number: u8, alteration: Accidental) -> Result<Self, Error> {
        if number >= 1 && number <= 7 {
            Ok(Self { number, alteration })
        } else {
            Err(Error::out_of_range(Quantity::Degree))
        }
    }

    /// The number of the degree, from 1 to 7.
    #[must_use]
    pub const fn number(self) -> u8 {
        self.number
    }

    /// How the degree is altered against the major scale.
    #[must_use]
    pub const fn alteration(self) -> Accidental {
        self.alteration
    }

    /// Whether the degree is one of the major scale's own.
    #[must_use]
    pub const fn is_natural(self) -> bool {
        self.alteration.semitones() == 0
    }

    /// The same degree number, altered by `alteration`.
    #[must_use]
    pub const fn with_alteration(self, alteration: Accidental) -> Self {
        Self {
            number: self.number,
            alteration,
        }
    }

    /// The interval from the tonic up to the degree.
    ///
    /// # Errors
    ///
    /// None for alterations a note name can carry.
    pub fn interval(self) -> Result<Interval, Error> {
        let steps = usize::from(self.number - 1);
        Interval::from_steps_and_semitones(
            i32::from(self.number) - 1,
            MAJOR_SEMITONES[steps] + i32::from(self.alteration.semitones()),
        )
    }

    /// The note on this degree above `tonic`.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if the note would need more accidentals than
    /// a note name holds.
    pub fn above(self, tonic: NoteName) -> Result<NoteName, Error> {
        tonic.transpose(self.interval()?)
    }

    /// The degree `note` is above `tonic`. Every note has one: the letter
    /// gives the number and the accidental the alteration.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if the alteration does not fit an
    /// [`Accidental`], which takes notes over a hundred accidentals
    /// apart.
    pub fn between(tonic: NoteName, note: NoteName) -> Result<Self, Error> {
        let interval = tonic.interval_to(note);
        let steps = usize::try_from(interval.steps())
            .ok()
            .filter(|&steps| steps < 7)
            .ok_or(Error::out_of_range(Quantity::Degree))?;
        let alteration = i8::try_from(interval.semitones() - MAJOR_SEMITONES[steps])
            .map_err(|_| Error::out_of_range(Quantity::Accidental))?;
        let number = u8::try_from(steps + 1).map_err(|_| Error::out_of_range(Quantity::Degree))?;
        Ok(Self {
            number,
            alteration: Accidental::new(alteration),
        })
    }

    pub(crate) fn write(self, out: &mut dyn fmt::Write, unicode: bool) -> fmt::Result {
        write_accidental(self.alteration, out, unicode)?;
        write!(out, "{}", self.number)
    }
}

/// Writes an accidental the way [`Accidental`]'s `Display` does, to any
/// writer.
pub(crate) fn write_accidental(
    accidental: Accidental,
    out: &mut dyn fmt::Write,
    unicode: bool,
) -> fmt::Result {
    if unicode {
        write!(out, "{accidental:#}")
    } else {
        write!(out, "{accidental}")
    }
}

/// Writes the alteration and the number: `1`, `b3`, `#4`. The alternate
/// form `{:#}` writes the accidental in Unicode: `♭3`.
impl fmt::Display for Degree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unicode = f.alternate();
        padded_measured(f, |out| self.write(out, unicode))
    }
}

/// Reads accidentals followed by a number from 1 to 7: `5`, `b3`, `#4`,
/// `♭7`.
impl FromStr for Degree {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let error = || Error::parse(Notation::Degree, s);
        let (alteration, rest) = Accidental::split_prefix(s).ok_or_else(error)?;
        let mut characters = rest.chars();
        let number = match (characters.next(), characters.next()) {
            (Some(digit @ '1'..='7'), None) => digit as u8 - b'0',
            _ => return Err(error()),
        };
        Self::new(number, alteration).map_err(|_| error())
    }
}

/// A key signature: how many sharps or flats a key is written with.
///
/// The signature is a position on the line of fifths: 0 for no
/// accidentals, 2 for two sharps, -3 for three flats. Signatures beyond
/// seven exist in theory and are representable: eight sharps is G sharp
/// major, with one double sharp.
///
/// ```
/// use music_theory_core::key::KeySignature;
/// use music_theory_core::{Accidental, NoteLetter};
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let signature = KeySignature::new(3)?;
/// let sharps: Vec<String> = signature.altered().map(|note| note.to_string()).collect();
/// assert_eq!(sharps, ["F#", "C#", "G#"]);
/// assert_eq!(signature.accidental_of(NoteLetter::C), Accidental::SHARP);
/// assert_eq!(signature.major_key()?.to_string(), "A major");
/// assert_eq!(signature.minor_key()?.to_string(), "F# minor");
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeySignature(i16);

impl KeySignature {
    /// The largest number of sharps or flats a signature can count:
    /// every letter carrying 127 of them.
    const LIMIT: i32 = 7 * 127;

    /// The signature with `fifths` sharps if positive, or that many flats
    /// if negative.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] beyond 889 sharps or flats, where a letter
    /// would need more accidentals than a note name holds.
    pub fn new(fifths: i32) -> Result<Self, Error> {
        if fifths.abs() <= Self::LIMIT {
            i16::try_from(fifths).ok().map(Self)
        } else {
            None
        }
        .ok_or(Error::out_of_range(Quantity::KeySignature))
    }

    /// The signature's position on the line of fifths: the number of
    /// sharps, or minus the number of flats.
    #[must_use]
    pub const fn fifths(self) -> i32 {
        self.0 as i32
    }

    /// How many sharps the signature has, counting a double sharp twice.
    /// Zero for a signature of flats.
    #[must_use]
    pub const fn sharps(self) -> u16 {
        if self.0 > 0 {
            self.0.unsigned_abs()
        } else {
            0
        }
    }

    /// How many flats the signature has, counting a double flat twice.
    /// Zero for a signature of sharps.
    #[must_use]
    pub const fn flats(self) -> u16 {
        if self.0 < 0 {
            self.0.unsigned_abs()
        } else {
            0
        }
    }

    /// Whether the signature is one in common use: at most seven sharps
    /// or flats, so no double accidental.
    #[must_use]
    pub const fn is_conventional(self) -> bool {
        self.0 >= -7 && self.0 <= 7
    }

    /// The accidental the signature gives to `letter`.
    #[must_use]
    pub fn accidental_of(self, letter: NoteLetter) -> Accidental {
        let position = SHARP_ORDER
            .iter()
            .position(|&candidate| candidate == letter)
            .and_then(|position| i32::try_from(position).ok())
            .unwrap_or(0);
        // The first sharp goes to F, the eighth to F again.
        let count = (self.fifths() - position + 6).div_euclid(7);
        // `new` keeps the count within an `i8`.
        Accidental::new(i8::try_from(count).unwrap_or(0))
    }

    /// The note the signature makes of `letter`: F sharp for F under two
    /// sharps.
    #[must_use]
    pub fn note(self, letter: NoteLetter) -> NoteName {
        NoteName::new(letter, self.accidental_of(letter))
    }

    /// The notes the signature alters, in the order they are written on
    /// the staff: F, C, G, D, A, E, B for sharps, the reverse for flats.
    pub fn altered(self) -> impl Iterator<Item = NoteName> {
        let flats = self.0 < 0;
        (0..7)
            .map(move |index| SHARP_ORDER[if flats { 6 - index } else { index }])
            .map(move |letter| self.note(letter))
            .filter(|note| note.accidental() != Accidental::NATURAL)
    }

    /// The major key with this signature.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] at the far end of the range, where the
    /// key's own notes cannot be named.
    pub fn major_key(self) -> Result<Key, Error> {
        Key::new(NoteName::from_fifths(self.fifths())?, Mode::Major)
    }

    /// The minor key with this signature.
    ///
    /// # Errors
    ///
    /// As [`Self::major_key`].
    pub fn minor_key(self) -> Result<Key, Error> {
        Key::new(NoteName::from_fifths(self.fifths() + 3)?, Mode::Minor)
    }
}

/// Writes the count: `2 sharps`, `1 flat`, `no sharps or flats`.
impl fmt::Display for KeySignature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        padded_measured(f, |out| match self.0 {
            0 => out.write_str("no sharps or flats"),
            1 => out.write_str("1 sharp"),
            -1 => out.write_str("1 flat"),
            count if count > 0 => write!(out, "{count} sharps"),
            count => write!(out, "{} flats", count.unsigned_abs()),
        })
    }
}

/// A key: a tonic and a mode, such as E flat major or F sharp minor.
///
/// Keys that sound alike are different keys: F sharp major and G flat
/// major have different tonics, signatures and note names. Compare them
/// with [`Key::is_enharmonic_with`].
///
/// A key is three bytes, `Copy`, and its operations do not allocate.
///
/// ```
/// use music_theory_core::key::{Key, Mode};
/// use music_theory_core::NoteName;
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let key = Key::new(NoteName::A, Mode::Major)?;
/// assert_eq!(key.signature().sharps(), 3);
///
/// let notes: Vec<String> = key.scale().notes().map(|note| note.to_string()).collect();
/// assert_eq!(notes, ["A", "B", "C#", "D", "E", "F#", "G#"]);
///
/// assert_eq!(key.relative()?.to_string(), "F# minor");
/// assert_eq!(key.parallel()?.to_string(), "A minor");
/// assert_eq!(key.dominant()?.to_string(), "E major");
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key {
    tonic: NoteName,
    mode: Mode,
}

macro_rules! conventional {
    ($($mode:ident: $($tonic:ident)*;)*) => {
        &[$($(Key { tonic: NoteName::$tonic, mode: Mode::$mode },)*)*]
    };
}

impl Key {
    /// The thirty keys in common use: the fifteen major keys from seven
    /// flats to seven sharps, then the fifteen minor keys in the same
    /// order.
    ///
    /// Six of them are three enharmonic pairs in each mode: B and C flat
    /// major, F sharp and G flat major, C sharp and D flat major, and
    /// their relative minors.
    pub const CONVENTIONAL: &'static [Self] = conventional! {
        Major: C_FLAT G_FLAT D_FLAT A_FLAT E_FLAT B_FLAT F C G D A E B F_SHARP C_SHARP;
        Minor: A_FLAT E_FLAT B_FLAT F C G D A E B F_SHARP C_SHARP G_SHARP D_SHARP A_SHARP;
    };

    /// The key of `mode` on `tonic`.
    ///
    /// Any tonic makes a key, including those no signature is printed
    /// for: G sharp major has eight sharps. [`Key::is_conventional`]
    /// tells them apart.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if a note of the key would need more
    /// accidentals than a note name holds, which takes a tonic with over
    /// a hundred sharps or flats.
    pub fn new(tonic: NoteName, mode: Mode) -> Result<Self, Error> {
        Scale::new(tonic, mode.pattern())?;
        Ok(Self { tonic, mode })
    }

    /// The major key on `tonic`.
    ///
    /// # Errors
    ///
    /// As [`Self::new`].
    pub fn major(tonic: NoteName) -> Result<Self, Error> {
        Self::new(tonic, Mode::Major)
    }

    /// The minor key on `tonic`.
    ///
    /// # Errors
    ///
    /// As [`Self::new`].
    pub fn minor(tonic: NoteName) -> Result<Self, Error> {
        Self::new(tonic, Mode::Minor)
    }

    /// The tonic: the note the key is named after.
    #[must_use]
    pub const fn tonic(self) -> NoteName {
        self.tonic
    }

    /// Whether the key is major or minor.
    #[must_use]
    pub const fn mode(self) -> Mode {
        self.mode
    }

    /// The key's signature.
    ///
    /// ```
    /// use music_theory_core::key::Key;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// assert_eq!("D major".parse::<Key>()?.signature().to_string(), "2 sharps");
    /// assert_eq!("G minor".parse::<Key>()?.signature().to_string(), "2 flats");
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn signature(self) -> KeySignature {
        let fifths = match self.mode {
            Mode::Major => self.tonic.fifths(),
            Mode::Minor => self.tonic.fifths() - 3,
        };
        // A key that exists has a signature in range: `new` named every
        // note of its scale.
        KeySignature(i16::try_from(fifths).unwrap_or(0))
    }

    /// Whether the key is one of the thirty in common use
    /// ([`Self::CONVENTIONAL`]): its signature has at most seven sharps
    /// or flats.
    #[must_use]
    pub fn is_conventional(self) -> bool {
        self.signature().is_conventional()
    }

    /// The key's scale: the major scale, or the natural minor.
    #[must_use]
    pub fn scale(self) -> Scale {
        Scale::from_validated(self.tonic, self.mode.pattern())
    }

    /// The pitch classes of the key's scale.
    #[must_use]
    pub fn pitch_class_set(self) -> PitchClassSet {
        self.scale().pitch_class_set()
    }

    /// Whether `note`, as spelled, belongs to the key's scale.
    #[must_use]
    pub fn contains(self, note: NoteName) -> bool {
        self.scale().contains(note)
    }

    /// The relative key: the one of the other mode with the same
    /// signature. A minor for C major, C major for A minor.
    ///
    /// # Errors
    ///
    /// As [`Self::new`], at the far end of the range.
    pub fn relative(self) -> Result<Self, Error> {
        let interval = match self.mode {
            Mode::Major => -Interval::MINOR_THIRD,
            Mode::Minor => Interval::MINOR_THIRD,
        };
        Self::new(self.tonic.transpose(interval)?, self.mode.other())
    }

    /// The parallel key: the one of the other mode on the same tonic.
    ///
    /// # Errors
    ///
    /// As [`Self::new`], at the far end of the range.
    pub fn parallel(self) -> Result<Self, Error> {
        Self::new(self.tonic, self.mode.other())
    }

    /// The key a fifth above, in the same mode: one more sharp, the next
    /// key clockwise on the circle of fifths.
    ///
    /// # Errors
    ///
    /// As [`Self::new`], at the far end of the range.
    pub fn dominant(self) -> Result<Self, Error> {
        self.transpose(Interval::PERFECT_FIFTH)
    }

    /// The key a fifth below, in the same mode: one more flat, the next
    /// key anticlockwise on the circle of fifths.
    ///
    /// # Errors
    ///
    /// As [`Self::new`], at the far end of the range.
    pub fn subdominant(self) -> Result<Self, Error> {
        self.transpose(-Interval::PERFECT_FIFTH)
    }

    /// The key of the same mode whose tonic is `interval` away.
    ///
    /// # Errors
    ///
    /// As [`Self::new`].
    pub fn transpose(self, interval: Interval) -> Result<Self, Error> {
        Self::new(self.tonic.transpose(interval)?, self.mode)
    }

    /// How many sharps `other` has more than this key: the signed number
    /// of steps from this key to `other` along the line of fifths.
    /// Negative towards the flats.
    ///
    /// Enharmonic keys are twelve apart. For the distance round the
    /// circle, where they coincide, see [`Self::circle_distance`].
    #[must_use]
    pub fn fifths_to(self, other: Self) -> i32 {
        other.signature().fifths() - self.signature().fifths()
    }

    /// The distance between the two keys on the circle of fifths: from 0
    /// for keys sharing a signature (a key and its relative, or
    /// enharmonic keys) to 6 for the most remote.
    ///
    /// ```
    /// use music_theory_core::key::Key;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let c: Key = "C major".parse()?;
    /// assert_eq!(c.circle_distance("A minor".parse()?), 0);
    /// assert_eq!(c.circle_distance("G major".parse()?), 1);
    /// assert_eq!(c.circle_distance("F# major".parse()?), 6);
    /// assert_eq!(c.circle_distance("Gb major".parse()?), 6);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn circle_distance(self, other: Self) -> u8 {
        let around = self.fifths_to(other).rem_euclid(12);
        u8::try_from(around.min(12 - around)).unwrap_or(0)
    }

    /// Whether the two keys sound alike: the same mode on tonics that
    /// are the same pitch class.
    #[must_use]
    pub fn is_enharmonic_with(self, other: Self) -> bool {
        self.mode == other.mode && self.tonic.is_enharmonic_with(other.tonic)
    }

    /// The enharmonic key with the fewest sharps or flats: A flat major
    /// for G sharp major. A key that is already the simplest is returned
    /// as it is, and so is each of two keys six sharps and six flats
    /// away from C.
    ///
    /// # Errors
    ///
    /// None in practice: the result is always a conventional key.
    pub fn simplest_enharmonic(self) -> Result<Self, Error> {
        let fifths = self.signature().fifths();
        let reduced = (fifths + 6).rem_euclid(12) - 6;
        // -6 and 6 are the same distance: keep the side the key is on.
        let simplest = if reduced == -6 && fifths > 0 {
            6
        } else {
            reduced
        };
        let signature = KeySignature::new(simplest)?;
        match self.mode {
            Mode::Major => signature.major_key(),
            Mode::Minor => signature.minor_key(),
        }
    }

    /// The note on `degree` of the key. Degrees are measured against the
    /// major scale in both modes: see [`Degree`].
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if the note would need more accidentals than
    /// a note name holds.
    pub fn note_at(self, degree: Degree) -> Result<NoteName, Error> {
        degree.above(self.tonic)
    }

    /// The degree of the key that `note` is.
    ///
    /// ```
    /// use music_theory_core::key::Key;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let key: Key = "C minor".parse()?;
    /// assert_eq!(key.degree_of("Eb".parse()?)?.to_string(), "b3");
    /// assert_eq!(key.degree_of("B".parse()?)?.to_string(), "7");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Degree::between`].
    pub fn degree_of(self, note: NoteName) -> Result<Degree, Error> {
        Degree::between(self.tonic, note)
    }

    /// The name this key gives to a pitch class.
    ///
    /// A note of the key takes its name from the key: in E flat major
    /// the black key above G is A flat. A note outside the key takes the
    /// name it has as a chromatic alteration there: the twelve names are
    /// those from five fifths below the tonic to six above, which gives
    /// `b2 b3 #4 b6 b7` in a major key and `b2 3 #4 6 7` in a minor
    /// one. So the leading tone of A minor is G sharp, and the lowered
    /// second of C major is D flat.
    ///
    /// One rule cannot be right for every passage: a chromatic line
    /// rising through C major is written with C sharp, not D flat. Where
    /// a chord is known, its own tones are the better guide.
    ///
    /// ```
    /// use music_theory_core::key::Key;
    /// use music_theory_core::PitchClass;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let black_keys = [1, 3, 6, 8, 10].map(PitchClass::from_semitones);
    /// let spell = |key: &str| -> Result<Vec<String>, music_theory_core::Error> {
    ///     let key: Key = key.parse()?;
    ///     black_keys.iter().map(|&class| Ok(key.spell(class)?.to_string())).collect()
    /// };
    /// assert_eq!(spell("E major")?, ["C#", "D#", "F#", "G#", "A#"]);
    /// assert_eq!(spell("Ab major")?, ["Db", "Eb", "Gb", "Ab", "Bb"]);
    /// assert_eq!(spell("A minor")?, ["C#", "D#", "F#", "G#", "Bb"]);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if the name would need more accidentals than
    /// a note name holds, which takes a key at the far end of the range.
    pub fn spell(self, class: PitchClass) -> Result<NoteName, Error> {
        // A fifth is seven semitones, and seven is its own inverse modulo
        // twelve: the pitch class `p` sits at the positions congruent to
        // `7p` on the line of fifths.
        let lowest = self.tonic.fifths() - 5;
        let position = lowest + (7 * i32::from(class.number()) - lowest).rem_euclid(12);
        NoteName::from_fifths(position)
    }

    /// The spelled pitch this key makes of an absolute pitch: the name
    /// from [`Self::spell`], in the octave that sounds as `pitch`.
    ///
    /// This is how a MIDI note becomes a note name in a known key.
    ///
    /// ```
    /// use music_theory_core::key::Key;
    /// use music_theory_core::midi::{MidiNote, OctaveConvention};
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let pitch = MidiNote::new(61)?.to_pitch(OctaveConvention::MIDDLE_C4)?;
    /// assert_eq!("A major".parse::<Key>()?.spell_pitch(pitch)?.to_string(), "C#4");
    /// assert_eq!("Ab major".parse::<Key>()?.spell_pitch(pitch)?.to_string(), "Db4");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] as [`Self::spell`], or if the octave does
    /// not fit a [`SpelledPitch`].
    pub fn spell_pitch(self, pitch: AbsolutePitch) -> Result<SpelledPitch, Error> {
        let name = self.spell(pitch.pitch_class())?;
        // A name such as C flat or B sharp sounds in the octave next to
        // the one its letter is written in.
        let natural =
            i32::from(name.letter().natural_semitones()) + i32::from(name.accidental().semitones());
        let octave = (pitch.semitones_from_c0() - natural).div_euclid(12);
        i8::try_from(octave)
            .map(|octave| name.in_octave(octave))
            .map_err(|_| Error::out_of_range(Quantity::Octave))
    }
}

/// Writes the tonic and the mode: `Eb major`, `F# minor`. The alternate
/// form `{:#}` writes the tonic with Unicode accidentals.
impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unicode = f.alternate();
        padded_measured(f, |out| {
            if unicode {
                write!(out, "{:#} ", self.tonic)?;
            } else {
                write!(out, "{} ", self.tonic)?;
            }
            out.write_str(self.mode.name())
        })
    }
}

/// Reads a tonic followed by a mode: `Eb major`, `F# minor`. The mode
/// may be shortened and the space left out: `Eb maj`, `F#min`, `F#m`. A
/// tonic alone is a major key.
impl FromStr for Key {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let error = || Error::parse(Notation::Key, s);
        let (tonic, rest) = NoteName::split_prefix(s).ok_or_else(error)?;
        let mode = match rest.strip_prefix(' ').unwrap_or(rest) {
            "" if rest.is_empty() => Mode::Major,
            "major" | "Major" | "maj" | "M" => Mode::Major,
            "minor" | "Minor" | "min" | "m" => Mode::Minor,
            _ => return Err(error()),
        };
        Self::new(tonic, mode).map_err(|_| error())
    }
}

/// One candidate of [`estimate`]: a key, and how well the notes fit it.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct KeyEstimate {
    /// The candidate key, under its simplest name.
    pub key: Key,
    /// The correlation between the notes and the profile of the key,
    /// from -1 to 1. Higher fits better.
    pub correlation: f64,
}

/// How much each degree of a major key is heard to belong to it, from
/// the tonic upward by semitone: the probe-tone ratings of Krumhansl and
/// Kessler (1982).
const MAJOR_PROFILE: [f64; 12] = [
    6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88,
];

/// The same for a minor key.
const MINOR_PROFILE: [f64; 12] = [
    6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17,
];

/// The correlation of `weights`, read from `tonic` upward, with
/// `profile`.
fn correlation(weights: &[f64; 12], tonic: usize, profile: &[f64; 12]) -> f64 {
    let mean = |values: &[f64; 12]| values.iter().sum::<f64>() / 12.0;
    let (weight_mean, profile_mean) = (mean(weights), mean(profile));
    let (mut product, mut weight_spread, mut profile_spread) = (0.0, 0.0, 0.0);
    for (degree, rating) in profile.iter().enumerate() {
        let weight = weights[(tonic + degree) % 12] - weight_mean;
        let rating = rating - profile_mean;
        product += weight * rating;
        weight_spread += weight * weight;
        profile_spread += rating * rating;
    }
    product / (weight_spread * profile_spread).sqrt()
}

/// The twenty-four major and minor keys, from the one the notes fit
/// best.
///
/// `weights` says how much of each pitch class there is, from C upward
/// by semitone: total duration, or a count of notes. Only the proportions
/// matter.
///
/// This is the Krumhansl–Schmuckler method: each key has a profile of
/// how strongly each of the twelve tones belongs to it, and the estimate
/// is the correlation of the weights with that profile. It reads a
/// distribution, not a sequence: it does not hear a cadence, follow a
/// modulation, or know which note came last. Relative keys share their
/// notes and are separated only by which are dwelt on, so compare the
/// first two results before trusting the first.
///
/// Returns an empty list when the weights carry no information: all
/// equal, or not all finite and non-negative. Ties keep the order major
/// before minor, then the tonic from C upward. The result is allocated.
///
/// ```
/// use music_theory_core::key::estimate;
/// use music_theory_core::SpelledPitch;
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// // The opening of "Ode to Joy" in D: count each note.
/// let melody = "F#4 F#4 G4 A4 A4 G4 F#4 E4 D4 D4 E4 F#4 F#4 E4 E4";
/// let mut weights = [0.0; 12];
/// for note in melody.split_whitespace() {
///     let pitch: SpelledPitch = note.parse()?;
///     weights[usize::from(pitch.pitch_class().number())] += 1.0;
/// }
/// let estimates = estimate(&weights);
/// assert_eq!(estimates.len(), 24);
/// assert_eq!(estimates[0].key.to_string(), "D major");
/// assert!(estimates[0].correlation > estimates[1].correlation);
/// # Ok(())
/// # }
/// ```
#[must_use]
pub fn estimate(weights: &[f64; 12]) -> Vec<KeyEstimate> {
    let usable = weights
        .iter()
        .all(|weight| weight.is_finite() && *weight >= 0.0);
    let flat = weights.iter().all(|weight| *weight == weights[0]);
    if !usable || flat {
        return Vec::new();
    }
    let mut estimates = Vec::with_capacity(24);
    for (mode, profile) in [(Mode::Major, &MAJOR_PROFILE), (Mode::Minor, &MINOR_PROFILE)] {
        for tonic in PitchClass::ALL {
            let name = tonic.spell(crate::pitch::SpellingPreference::Sharps);
            let Ok(key) = Key::new(name, mode).and_then(Key::simplest_enharmonic) else {
                continue;
            };
            estimates.push(KeyEstimate {
                key,
                correlation: correlation(weights, usize::from(tonic.number()), profile),
            });
        }
    }
    // Stable: equal correlations keep the order they were made in.
    estimates.sort_by(|a, b| b.correlation.total_cmp(&a.correlation));
    estimates
}
