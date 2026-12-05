use core::fmt;
use core::str::FromStr;

use super::Function;
use crate::chord::symbol::{self, Context};
use crate::chord::{Chord, ChordQuality};
use crate::error::{Error, Notation};
use crate::format::padded_measured;
use crate::key::{write_accidental, Degree, Key, Mode};
use crate::pitch::Accidental;

/// The numerals of the seven degrees, each before any it is a prefix of.
const NUMERALS: [(&str, &str, u8); 7] = [
    ("VII", "vii", 7),
    ("VI", "vi", 6),
    ("IV", "iv", 4),
    ("V", "v", 5),
    ("III", "iii", 3),
    ("II", "ii", 2),
    ("I", "i", 1),
];

fn numeral_text(number: u8, lower: bool) -> &'static str {
    NUMERALS
        .iter()
        .find(|&&(_, _, candidate)| candidate == number)
        .map_or(
            "",
            |&(upper, lowered, _)| if lower { lowered } else { upper },
        )
}

/// A chord named by its place in a key: `V7`, `ii`, `bVII`, `V7/ii`.
///
/// A Roman numeral is a chord with its root left relative. It holds:
///
/// - the [`Degree`] of the root, measured against the major scale in
///   both modes, so the chord on the third of a minor key is `bIII`;
/// - the [`ChordQuality`], any quality a chord can have;
/// - optionally the degree it is *applied to*: `V7/ii` is the dominant
///   seventh of the key of the second degree.
///
/// It is the key-independent form of a chord:
/// [`chord_in`](Self::chord_in) gives the chord in a key, and
/// [`from_chord`](Self::from_chord) reads a chord back.
///
/// # Notation
///
/// The numeral is upper-case, or lower-case when the chord has a minor
/// third. The quality follows as in a chord symbol, without the `m` that
/// the case already says: `ii7` is a minor seventh, `V7` a dominant
/// seventh, `IVmaj7` a major seventh, `viio7` a diminished seventh.
/// Accidentals come first: `bVII`, `#ivo`.
///
/// Reading is more lenient than writing. The jazz style that keeps every
/// numeral upper-case is read (`IIm7`), as are `°`, `ø` and `dim`.
///
/// Figured bass is **not** part of this notation: `I6` is a chord with
/// an added sixth, as `C6` is, not a first inversion. A numeral carries
/// no inversion; the chord it becomes can be given a bass.
///
/// ```
/// use music_theory_core::harmony::RomanNumeral;
/// use music_theory_core::key::Key;
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let numeral: RomanNumeral = "ii7".parse()?;
/// assert_eq!(numeral.chord_in("Bb major".parse()?)?.to_string(), "Cm7");
/// assert_eq!(numeral.chord_in("E major".parse()?)?.to_string(), "F#m7");
///
/// // And back.
/// let key: Key = "A minor".parse()?;
/// assert_eq!(RomanNumeral::from_chord("E7".parse()?, key)?.to_string(), "V7");
/// assert_eq!(RomanNumeral::from_chord("C".parse()?, key)?.to_string(), "bIII");
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RomanNumeral {
    degree: Degree,
    quality: ChordQuality,
    target: Option<(Degree, Mode)>,
}

impl RomanNumeral {
    /// The chord of `quality` on `degree`.
    #[must_use]
    pub const fn new(degree: Degree, quality: ChordQuality) -> Self {
        Self {
            degree,
            quality,
            target: None,
        }
    }

    /// This numeral applied to another degree: read in the key of
    /// `target` instead of the home key. `V7` applied to the second
    /// degree is `V7/ii`.
    ///
    /// `mode` is the mode of the key applied to. It decides how the
    /// target is written (`V/ii` or `V/II`) and nothing else: degrees
    /// are measured against the major scale, so the chord is the same.
    #[must_use]
    pub const fn applied_to(self, target: Degree, mode: Mode) -> Self {
        Self {
            degree: self.degree,
            quality: self.quality,
            target: Some((target, mode)),
        }
    }

    /// The degree of the chord's root: in the home key, or in the key it
    /// is applied to.
    #[must_use]
    pub const fn degree(self) -> Degree {
        self.degree
    }

    /// The quality of the chord.
    #[must_use]
    pub const fn quality(self) -> ChordQuality {
        self.quality
    }

    /// The degree the numeral is applied to and the mode of that key, if
    /// it is applied: the second degree, minor, for `V7/ii`.
    #[must_use]
    pub const fn target(self) -> Option<(Degree, Mode)> {
        self.target
    }

    /// Whether the numeral is applied to a degree other than the tonic.
    #[must_use]
    pub const fn is_applied(self) -> bool {
        self.target.is_some()
    }

    /// The chord this numeral is in `key`, in root position.
    ///
    /// The spelling follows from the key and the intervals: `bVI` in C
    /// major is A flat, and `V7/ii` in E major is C sharp seventh with
    /// an E sharp.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] if a note would need more accidentals than
    /// a note name holds.
    pub fn chord_in(self, key: Key) -> Result<Chord, Error> {
        let tonic = match self.target {
            Some((target, _)) => key.note_at(target)?,
            None => key.tonic(),
        };
        Chord::new(self.degree.above(tonic)?, self.quality)
    }

    /// The numeral of `chord` in `key`, read directly: the degree of its
    /// root and its quality. The result is never applied, and the bass
    /// is not recorded.
    ///
    /// This is the inverse of [`Self::chord_in`]. For readings that
    /// explain a chromatic chord, such as a secondary dominant, see
    /// [`analyze`](super::analyze).
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] for a root over a hundred accidentals from
    /// the key.
    pub fn from_chord(chord: Chord, key: Key) -> Result<Self, Error> {
        Ok(Self::new(key.degree_of(chord.root())?, chord.quality()))
    }

    /// The harmonic function of the chord, read from the degree of its
    /// root: tonic for `I`, `iii`, `vi` and `bIII`, predominant for
    /// `ii`, `IV`, `bII` and `bVI`, dominant for `V` and `vii`.
    ///
    /// `None` for the other altered degrees, and for `bVII`, which
    /// theories of function do not agree on.
    ///
    /// An applied numeral has its function in the key it is applied to:
    /// `V7/ii` is a dominant.
    #[must_use]
    pub const fn function(self) -> Option<Function> {
        match (self.degree.number(), self.degree.alteration().semitones()) {
            (1 | 3 | 6, 0) | (3, -1) => Some(Function::Tonic),
            (2 | 4, 0) | (2 | 6, -1) => Some(Function::Predominant),
            (5 | 7, 0) => Some(Function::Dominant),
            _ => None,
        }
    }

    fn write(self, out: &mut dyn fmt::Write, unicode: bool) -> fmt::Result {
        // The chord symbol's suffix says "m" or "dim" first when the
        // third is minor. The numeral says it with its case.
        let mut probe = Probe::default();
        symbol::write_quality(self.quality, &mut probe, false)?;
        let (lower, skip, diminished) = match probe.start() {
            start if start.starts_with("dim") => (true, 3, true),
            start if start.starts_with('m') && !start.starts_with("maj") => (true, 1, false),
            _ => (false, 0, false),
        };
        write_accidental(self.degree.alteration(), out, unicode)?;
        out.write_str(numeral_text(self.degree.number(), lower))?;
        if diminished {
            out.write_char(if unicode { '°' } else { 'o' })?;
        }
        symbol::write_quality(self.quality, &mut Skip { out, skip }, unicode)?;
        if let Some((target, mode)) = self.target {
            out.write_char('/')?;
            write_accidental(target.alteration(), out, unicode)?;
            out.write_str(numeral_text(target.number(), mode == Mode::Minor))?;
        }
        Ok(())
    }
}

/// Keeps the first characters written to it.
#[derive(Default)]
struct Probe {
    bytes: [u8; 3],
    len: usize,
}

impl Probe {
    fn start(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len]).unwrap_or("")
    }
}

impl fmt::Write for Probe {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        // The ASCII form of a quality is asked for, so bytes are
        // characters.
        for byte in s.bytes().take(self.bytes.len() - self.len) {
            self.bytes[self.len] = byte;
            self.len += 1;
        }
        Ok(())
    }
}

/// Drops the first `skip` characters written to it and passes the rest
/// on.
struct Skip<'a> {
    out: &'a mut dyn fmt::Write,
    skip: usize,
}

impl fmt::Write for Skip<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for character in s.chars() {
            if self.skip > 0 {
                self.skip -= 1;
            } else {
                self.out.write_char(character)?;
            }
        }
        Ok(())
    }
}

/// Writes the numeral in ASCII: `bVII`, `viio7`, `V7/ii`. The alternate
/// form `{:#}` writes `♭VII` and `vii°7`.
impl fmt::Display for RomanNumeral {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unicode = f.alternate();
        padded_measured(f, |out| self.write(out, unicode))
    }
}

/// Reads accidentals and a numeral at the start of `text`: the degree,
/// whether it is lower-case, and what follows.
fn split_degree(text: &str) -> Option<(Degree, bool, &str)> {
    let (alteration, rest) = Accidental::split_prefix(text)?;
    NUMERALS.iter().find_map(|&(upper, lower, number)| {
        let (is_lower, rest) = match rest.strip_prefix(upper) {
            Some(rest) => (false, rest),
            None => (true, rest.strip_prefix(lower)?),
        };
        Some((Degree::new(number, alteration).ok()?, is_lower, rest))
    })
}

/// Reads a Roman numeral: see [`RomanNumeral`] for the notation.
impl FromStr for RomanNumeral {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let error = || Error::parse(Notation::RomanNumeral, s);
        // A slash before a numeral applies the chord; any other slash
        // belongs to the quality, as in "6/9".
        let (chord, target) = match s.rsplit_once('/') {
            Some((chord, target)) => match split_degree(target) {
                Some((degree, lower, "")) => {
                    let mode = if lower { Mode::Minor } else { Mode::Major };
                    (chord, Some((degree, mode)))
                }
                _ => (s, None),
            },
            None => (s, None),
        };
        let (degree, lower, quality) = split_degree(chord).ok_or_else(error)?;
        let context = if lower {
            Context::LowerNumeral
        } else {
            Context::UpperNumeral
        };
        let quality = symbol::parse_quality_in(quality, context).ok_or_else(error)?;
        Ok(Self {
            degree,
            quality,
            target,
        })
    }
}
