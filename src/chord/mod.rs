//! Chords: qualities, chords on a root, chord symbols, inversions, and
//! identification of a chord from its notes.
//!
//! Three facts make a chord, and each has its own place:
//!
//! - its **quality**, a [`ChordQuality`]: the intervals above the root;
//! - its **root**, a [`NoteName`];
//! - its **bass**, when that is not the root: an inversion or a slash
//!   chord.
//!
//! Octaves and doubling are not part of a chord. A chord says which notes
//! sound, not where on the keyboard.
//!
//! ```
//! use music_theory_core::chord::{Chord, ChordQuality};
//! use music_theory_core::NoteName;
//!
//! # fn main() -> Result<(), music_theory_core::Error> {
//! let chord: Chord = "F#m7b5".parse()?;
//! assert_eq!(chord.root(), NoteName::F_SHARP);
//! assert_eq!(chord.quality(), ChordQuality::HALF_DIMINISHED);
//!
//! let tones: Vec<String> = chord.tones().map(|tone| tone.to_string()).collect();
//! assert_eq!(tones, ["F#", "A", "C", "E"]);
//!
//! // The first inversion puts the third in the bass.
//! let inverted = chord.inversion(1).expect("the chord has a third");
//! assert_eq!(inverted.to_string(), "F#m7b5/A");
//! # Ok(())
//! # }
//! ```

mod quality;
pub(crate) mod symbol;

use core::fmt;
use core::str::FromStr;

use crate::error::{Error, Notation};
use crate::format::padded_measured;
use crate::interval::Interval;
use crate::pitch::{NoteName, PitchClass, PitchClassSet, SpellingPreference};

pub use quality::ChordQuality;

/// A chord: a [`ChordQuality`] on a root, with an optional bass note.
///
/// The tones are spelled as the quality's intervals dictate: the third of
/// E major is G♯, and the seventh of C diminished seventh is B𝄫.
///
/// ```
/// use music_theory_core::chord::{Chord, ChordQuality};
/// use music_theory_core::{Interval, NoteName};
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let chord = Chord::new(NoteName::E, ChordQuality::DOMINANT_SEVENTH)?;
/// assert_eq!(chord.to_string(), "E7");
/// assert!(chord.contains("G#".parse()?));
///
/// // Up a fourth: the same quality on A.
/// assert_eq!(chord.transpose(Interval::PERFECT_FOURTH)?.to_string(), "A7");
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Chord {
    root: NoteName,
    quality: ChordQuality,
    /// The bass note when it is not the root.
    bass: Option<NoteName>,
}

impl Chord {
    /// The chord of this quality on this root, in root position.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if a tone of the chord would need more
    /// accidentals than a note name holds, which takes a root with over a
    /// hundred sharps or flats.
    pub fn new(root: NoteName, quality: ChordQuality) -> Result<Self, Error> {
        for &interval in quality.intervals() {
            root.transpose(interval)?;
        }
        Ok(Self {
            root,
            quality,
            bass: None,
        })
    }

    /// The same chord over `bass`, which need not be one of its tones:
    /// `C/E` is an inversion, `C/D` is not. A bass equal to the root
    /// gives the chord in root position.
    #[must_use]
    pub fn with_bass(self, bass: NoteName) -> Self {
        Self {
            bass: Some(bass).filter(|&bass| bass != self.root),
            ..self
        }
    }

    /// The note the chord is built on and named after.
    #[must_use]
    pub const fn root(self) -> NoteName {
        self.root
    }

    /// The structure of the chord.
    #[must_use]
    pub const fn quality(self) -> ChordQuality {
        self.quality
    }

    /// The lowest note: the root, unless the chord has another bass.
    #[must_use]
    pub fn bass(self) -> NoteName {
        self.bass.unwrap_or(self.root)
    }

    /// Whether the root is in the bass.
    #[must_use]
    pub const fn is_root_position(self) -> bool {
        self.bass.is_none()
    }

    /// How many tones the chord has. A bass that is not a chord tone is
    /// not counted.
    #[must_use]
    #[allow(clippy::len_without_is_empty)] // A chord is never empty.
    pub const fn len(self) -> usize {
        self.quality.len()
    }

    /// The tone at an index below `len`.
    fn at(self, index: usize) -> NoteName {
        // `new` checked that every tone of the chord exists.
        self.root
            .transpose(self.quality.intervals()[index])
            .unwrap_or(self.root)
    }

    /// The tones of the chord from the root upward: root, third, fifth
    /// and so on, whatever the bass.
    #[must_use]
    pub fn tones(self) -> ChordTones {
        ChordTones {
            chord: self,
            next: 0,
        }
    }

    /// Whether the chord has the tone `note`, with that spelling.
    #[must_use]
    pub fn contains(self, note: NoteName) -> bool {
        self.tones().any(|tone| tone == note)
    }

    /// The pitch classes that sound, the bass included.
    #[must_use]
    pub fn pitch_class_set(self) -> PitchClassSet {
        self.quality
            .pitch_class_set()
            .transpose(i32::from(self.root.pitch_class().number()))
            .with(self.bass().pitch_class())
    }

    /// The chord with its `number`-th tone above the root in the bass: 0
    /// is root position, 1 the first inversion (the third in the bass, in
    /// a chord that has one), 2 the second. `None` if the chord has fewer
    /// tones.
    ///
    /// ```
    /// use music_theory_core::chord::Chord;
    ///
    /// # fn main() -> Result<(), music_theory_core::Error> {
    /// let chord: Chord = "Cmaj7".parse()?;
    /// let inversions: Vec<String> =
    ///     (0..4).filter_map(|n| chord.inversion(n)).map(|c| c.to_string()).collect();
    /// assert_eq!(inversions, ["Cmaj7", "Cmaj7/E", "Cmaj7/G", "Cmaj7/B"]);
    /// assert_eq!(chord.inversion(4), None);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn inversion(self, number: usize) -> Option<Self> {
        (number < self.len()).then(|| self.with_bass(self.at(number)))
    }

    /// Which inversion the chord is in: 0 in root position. `None` if the
    /// bass is not a tone of the chord, spelled as the chord spells it.
    #[must_use]
    pub fn inversion_number(self) -> Option<usize> {
        let bass = self.bass();
        self.tones().position(|tone| tone == bass)
    }

    /// The chord moved by `interval`: root and bass alike.
    ///
    /// # Errors
    ///
    /// As [`Chord::new`].
    pub fn transpose(self, interval: Interval) -> Result<Self, Error> {
        let moved = Self::new(self.root.transpose(interval)?, self.quality)?;
        Ok(match self.bass {
            Some(bass) => moved.with_bass(bass.transpose(interval)?),
            None => moved,
        })
    }

    /// Whether the two chords sound the same notes over the same bass,
    /// however they are spelled or named: C6 and Am7/C do, C♯ and D♭ do.
    #[must_use]
    pub fn is_enharmonic_with(self, other: Self) -> bool {
        self.pitch_class_set() == other.pitch_class_set()
            && self.bass().pitch_class() == other.bass().pitch_class()
    }
}

/// Writes the chord symbol: `C`, `F#m7b5`, `Bbmaj9/D`. The alternate form
/// `{:#}` writes the accidentals in Unicode: `F♯m7♭5`.
impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unicode = f.alternate();
        let name = |out: &mut dyn fmt::Write, name: NoteName| {
            if unicode {
                write!(out, "{name:#}")
            } else {
                write!(out, "{name}")
            }
        };
        padded_measured(f, |out| {
            name(out, self.root)?;
            symbol::write_quality(self.quality, out, unicode)?;
            if let Some(bass) = self.bass {
                out.write_char('/')?;
                name(out, bass)?;
            }
            Ok(())
        })
    }
}

/// Reads a chord symbol: a root, a quality and an optional bass after a
/// slash. The root and bass letters are upper-case; accidentals belong to
/// the root as far as they can, so `Bb5` is a B♭ power chord and a B
/// major triad with a lowered fifth is written `B(b5)`.
///
/// The reference page on chord symbols lists what is read.
impl FromStr for Chord {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let error = || Error::parse(Notation::Chord, s);
        let starts_with_letter = |text: &str| text.starts_with(|c| ('A'..='G').contains(&c));
        if !starts_with_letter(s) {
            return Err(error());
        }
        let (root, rest) = NoteName::split_prefix(s).ok_or_else(error)?;
        let (quality, bass) = match rest.rsplit_once('/') {
            Some((quality, bass)) if starts_with_letter(bass) => (
                quality,
                Some(bass.parse::<NoteName>().map_err(|_| error())?),
            ),
            _ => (rest, None),
        };
        let quality = symbol::parse_quality(quality).ok_or_else(error)?;
        let chord = Self::new(root, quality).map_err(|_| error())?;
        Ok(bass.map_or(chord, |bass| chord.with_bass(bass)))
    }
}

/// The tones of a [`Chord`], from the root upward.
#[derive(Debug, Clone)]
pub struct ChordTones {
    chord: Chord,
    next: usize,
}

impl Iterator for ChordTones {
    type Item = NoteName;

    fn next(&mut self) -> Option<NoteName> {
        if self.next == self.chord.len() {
            return None;
        }
        let tone = self.chord.at(self.next);
        self.next += 1;
        Some(tone)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.chord.len() - self.next;
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for ChordTones {}

/// One way of reading a collection of notes as a chord: a result of
/// [`identify`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ChordMatch {
    /// The root of the candidate chord.
    pub root: PitchClass,
    /// Its quality, one of [`ChordQuality::NAMED`].
    pub quality: ChordQuality,
    /// The bass note, if one was given and it is not the root.
    pub bass: Option<PitchClass>,
}

impl ChordMatch {
    /// The candidate as a [`Chord`], its root named as `preference` says
    /// when it is a black key. The bass takes the spelling the chord
    /// gives that tone.
    ///
    /// # Errors
    ///
    /// None in practice: as [`Chord::new`], which cannot fail on a root
    /// with at most one accidental.
    pub fn chord(self, preference: SpellingPreference) -> Result<Chord, Error> {
        let chord = Chord::new(self.root.spell(preference), self.quality)?;
        Ok(match self.bass {
            Some(bass) => chord.with_bass(
                chord
                    .tones()
                    .find(|tone| tone.pitch_class() == bass)
                    .unwrap_or_else(|| bass.spell(preference)),
            ),
            None => chord,
        })
    }
}

/// The built-in chords made of exactly the pitch classes of `notes`, best
/// first. `bass` is the lowest note, if it is known; it counts as one of
/// the notes whether or not `notes` has it.
///
/// A set of notes rarely names one chord: C, E, G and A are C6 and also
/// Am7. Every reading is returned, ranked by fixed rules:
///
/// 1. readings whose root is the bass, when a bass is given;
/// 2. the more common quality, in the order of [`ChordQuality::NAMED`];
/// 3. the root, from C upward.
///
/// The same input always gives the same list. Only complete chords are
/// found: a seventh chord played without its fifth is not recognized as
/// that seventh chord.
///
/// The result is allocated: call this from a control thread, not an
/// audio callback.
///
/// ```
/// use music_theory_core::chord::identify;
/// use music_theory_core::{NoteName, PitchClassSet, SpellingPreference};
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let notes: PitchClassSet = [NoteName::C, NoteName::E, NoteName::G, NoteName::A]
///     .iter()
///     .map(|name| name.pitch_class())
///     .collect();
///
/// // With C in the bass, C6 comes first and A minor seventh second.
/// let symbols: Vec<String> = identify(notes, Some(NoteName::C.pitch_class()))
///     .into_iter()
///     .map(|candidate| candidate.chord(SpellingPreference::Flats).map(|c| c.to_string()))
///     .collect::<Result<_, _>>()?;
/// assert_eq!(symbols, ["C6", "Am7/C"]);
///
/// // With A in the bass, the other way round.
/// let symbols: Vec<String> = identify(notes, Some(NoteName::A.pitch_class()))
///     .into_iter()
///     .map(|candidate| candidate.chord(SpellingPreference::Flats).map(|c| c.to_string()))
///     .collect::<Result<_, _>>()?;
/// assert_eq!(symbols, ["Am7", "C6/A"]);
/// # Ok(())
/// # }
/// ```
#[must_use]
pub fn identify(notes: PitchClassSet, bass: Option<PitchClass>) -> Vec<ChordMatch> {
    let notes = bass.map_or(notes, |bass| notes.with(bass));
    let mut candidates: Vec<(bool, usize, ChordMatch)> = Vec::new();
    for (rank, &(_, quality)) in ChordQuality::NAMED.iter().enumerate() {
        let shape = quality.pitch_class_set();
        if shape.len() != notes.len() {
            continue;
        }
        for root in notes {
            if shape.transpose(i32::from(root.number())) == notes {
                let bass = bass.filter(|&bass| bass != root);
                candidates.push((
                    bass.is_some(),
                    rank,
                    ChordMatch {
                        root,
                        quality,
                        bass,
                    },
                ));
            }
        }
    }
    candidates.sort_by_key(|&(inverted, rank, candidate)| (inverted, rank, candidate.root));
    candidates
        .into_iter()
        .map(|(_, _, candidate)| candidate)
        .collect()
}

/// One way of reading a collection of notes as a chord that may have
/// tones left out: a result of [`identify_partial`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct PartialChordMatch {
    /// The candidate chord.
    pub chord: ChordMatch,
    /// The tones of that chord the notes do not have. Empty when the
    /// notes are the whole chord.
    pub omitted: PitchClassSet,
}

/// The tones of `quality` that players leave out, as pitch classes
/// above a root on C.
fn omissible(quality: ChordQuality) -> PitchClassSet {
    let mut set = PitchClassSet::EMPTY;
    let intervals = quality.intervals();
    let class = |interval: &Interval| PitchClass::from_semitones(interval.semitones());
    if intervals.len() >= 4 && quality.contains(Interval::PERFECT_FIFTH) {
        set = set.with(class(&Interval::PERFECT_FIFTH));
    }
    let eleventh = intervals
        .iter()
        .find(|interval| interval.number() == 11 && interval.semitones() == 17);
    if let (Some(eleventh), true) = (
        eleventh,
        intervals.iter().any(|interval| interval.number() == 13),
    ) {
        set = set.with(class(eleventh));
    }
    set
}

/// The built-in chords that `notes` are, or would be with the tones
/// players commonly leave out, best first. `bass` is the lowest note, if
/// it is known, as for [`identify`].
///
/// Two omissions are recognized, and no others:
///
/// - the perfect fifth of a chord of four or more tones: C, E and B♭
///   are C7;
/// - the perfect eleventh of a thirteenth chord, which is how that chord
///   is usually played.
///
/// The root is never taken to be missing, and at least three notes must
/// sound for an incomplete reading. Candidates are ranked by fixed
/// rules:
///
/// 1. the fewest omitted tones: complete chords first, in the order
///    [`identify`] gives them;
/// 2. readings whose root is the bass, when a bass is given;
/// 3. the more common quality, in the order of [`ChordQuality::NAMED`];
/// 4. the root, from C upward.
///
/// Leaving tones out makes more readings fit: expect several, and take
/// the order as a default, not a verdict. The result is allocated.
///
/// ```
/// use music_theory_core::chord::identify_partial;
/// use music_theory_core::{NoteName, PitchClassSet, SpellingPreference};
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let notes: PitchClassSet = [NoteName::C, NoteName::E, NoteName::B_FLAT]
///     .iter()
///     .map(|name| name.pitch_class())
///     .collect();
/// let found = identify_partial(notes, Some(NoteName::C.pitch_class()));
/// let best = found[0];
/// assert_eq!(best.chord.chord(SpellingPreference::Flats)?.to_string(), "C7");
/// assert_eq!(best.omitted.len(), 1);
/// assert!(best.omitted.contains(NoteName::G.pitch_class()));
/// # Ok(())
/// # }
/// ```
#[must_use]
pub fn identify_partial(notes: PitchClassSet, bass: Option<PitchClass>) -> Vec<PartialChordMatch> {
    let notes = bass.map_or(notes, |bass| notes.with(bass));
    let mut candidates: Vec<(bool, usize, PartialChordMatch)> = Vec::new();
    for (rank, &(_, quality)) in ChordQuality::NAMED.iter().enumerate() {
        let shape = quality.pitch_class_set();
        let optional = omissible(quality);
        for root in notes {
            let shift = i32::from(root.number());
            let tones = shape.transpose(shift);
            if !notes.is_subset_of(tones) {
                continue;
            }
            let omitted = tones.difference(notes);
            let allowed = notes.len() >= 3 && omitted.is_subset_of(optional.transpose(shift));
            if omitted.is_empty() || allowed {
                let bass = bass.filter(|&bass| bass != root);
                candidates.push((
                    bass.is_some(),
                    rank,
                    PartialChordMatch {
                        chord: ChordMatch {
                            root,
                            quality,
                            bass,
                        },
                        omitted,
                    },
                ));
            }
        }
    }
    candidates.sort_by_key(|&(inverted, rank, candidate)| {
        (
            candidate.omitted.len(),
            inverted,
            rank,
            candidate.chord.root,
        )
    });
    candidates
        .into_iter()
        .map(|(_, _, candidate)| candidate)
        .collect()
}
