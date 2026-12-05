//! Harmony: chords in the context of a key.
//!
//! The module relates the three things below it: a [`Chord`], a
//! [`Scale`] and a [`Key`].
//!
//! - [`RomanNumeral`] names a chord by its place in a key, and turns
//!   back into a chord in any key.
//! - [`diatonic_chord`] builds the chord a scale has on one of its
//!   degrees; [`borrowed_chords`] lists what the parallel key lends.
//! - [`dominant_of`] and [`tritone_substitute`] apply two named rules of
//!   substitution.
//! - [`analyze`] reads a chord in a key and says where it comes from;
//!   [`identify`] does the same starting from bare notes.
//!
//! Every rule here is stated and named. Nothing is a table of
//! progressions that are known to sound good.
//!
//! ```
//! use music_theory_core::harmony::{analyze, Source};
//! use music_theory_core::key::Key;
//!
//! # fn main() -> Result<(), music_theory_core::Error> {
//! let key: Key = "C major".parse()?;
//! let reading = analyze("A7".parse()?, key)?[0];
//! assert_eq!(reading.numeral.to_string(), "V7/ii");
//! assert_eq!(reading.source, Source::SecondaryDominant);
//! # Ok(())
//! # }
//! ```

mod numeral;

use crate::chord::{self, Chord, ChordQuality};
use crate::error::{Error, Quantity};
use crate::interval::Interval;
use crate::key::{Degree, Key, Mode};
use crate::pitch::{Accidental, NoteName, PitchClass, PitchClassSet};
use crate::scale::{Scale, ScalePattern};

pub use numeral::RomanNumeral;

/// The role of a chord in a key, in the three-function model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Function {
    /// Rest: the tonic chord and those that can stand for it.
    Tonic,
    /// Departure: chords that lead to the dominant, also called
    /// subdominant.
    Predominant,
    /// Tension: chords that lead back to the tonic.
    Dominant,
}

/// The chord a scale has on one of its degrees, made of `tones` notes a
/// third apart: 3 for a triad, 4 for a seventh chord, up to 7 for a
/// thirteenth.
///
/// "A third apart" means every other note of the scale, so the chord
/// uses the scale's notes only and takes their spelling. `degree` counts
/// the notes of the scale from 1, as [`Scale::note`] does.
///
/// ```
/// use music_theory_core::harmony::diatonic_chord;
/// use music_theory_core::scale::{Scale, ScalePattern};
/// use music_theory_core::NoteName;
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let scale = Scale::new(NoteName::A, ScalePattern::HARMONIC_MINOR)?;
/// let sevenths: Vec<String> = (1..=7)
///     .map(|degree| diatonic_chord(scale, degree, 4).map(|chord| chord.to_string()))
///     .collect::<Result<_, _>>()?;
/// assert_eq!(sevenths, ["Am(maj7)", "Bm7b5", "Cmaj7#5", "Dm7", "E7", "Fmaj7", "G#dim7"]);
/// # Ok(())
/// # }
/// ```
///
/// # Errors
///
/// [`Error::OutOfRange`] if the scale has no such degree.
/// [`Error::InvalidChordQuality`] if the notes do not make a chord:
/// fewer than two or more than the scale has, or, in a scale that is not
/// of seven notes, a stack that does not stay within a thirteenth.
pub fn diatonic_chord(scale: Scale, degree: usize, tones: usize) -> Result<Chord, Error> {
    let length = scale.len();
    let root = scale
        .note(degree)
        .ok_or(Error::out_of_range(Quantity::Degree))?;
    if tones > length.min(ChordQuality::MAX_TONES) {
        return Err(Error::InvalidChordQuality);
    }
    let mut intervals = [Interval::PERFECT_UNISON; ChordQuality::MAX_TONES];
    let mut previous = Interval::PERFECT_UNISON;
    for (index, slot) in intervals.iter_mut().enumerate().take(tones).skip(1) {
        let note = scale
            .note((degree - 1 + 2 * index) % length + 1)
            .ok_or(Error::InvalidChordQuality)?;
        let mut interval = root.interval_to(note);
        while interval.semitones() <= previous.semitones() {
            interval = interval
                .checked_add(Interval::PERFECT_OCTAVE)
                .ok_or(Error::InvalidChordQuality)?;
        }
        *slot = interval;
        previous = interval;
    }
    Chord::new(root, ChordQuality::new(&intervals[..tones])?)
}

/// The dominant seventh chord that leads to `target`: the one whose root
/// is a perfect fifth above the target's root. Applied to a chord other
/// than the tonic, it is that chord's secondary dominant.
///
/// ```
/// use music_theory_core::harmony::dominant_of;
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// assert_eq!(dominant_of("Dm7".parse()?)?.to_string(), "A7");
/// assert_eq!(dominant_of("F#m".parse()?)?.to_string(), "C#7");
/// # Ok(())
/// # }
/// ```
///
/// # Errors
///
/// [`Error::OutOfRange`] if a note would need more accidentals than a
/// note name holds.
pub fn dominant_of(target: Chord) -> Result<Chord, Error> {
    Chord::new(
        target.root().transpose(Interval::PERFECT_FIFTH)?,
        ChordQuality::DOMINANT_SEVENTH,
    )
}

/// Whether the quality has the tritone of a dominant seventh: a major
/// third and a minor seventh.
fn has_dominant_tritone(quality: ChordQuality) -> bool {
    quality.contains(Interval::MAJOR_THIRD) && quality.contains(Interval::MINOR_SEVENTH)
}

/// The tritone substitute of a dominant chord: the chord of the same
/// quality whose root is a diminished fifth above. D flat seventh for G
/// seventh.
///
/// The two chords share their third and seventh, exchanged: the B and F
/// of G7 are the C flat and F of D♭7. That only holds for a chord with
/// a major third and a minor seventh, so any other chord has no tritone
/// substitute and gives `None`.
///
/// ```
/// use music_theory_core::harmony::tritone_substitute;
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let substitute = tritone_substitute("G7".parse()?)?.expect("a dominant seventh");
/// assert_eq!(substitute.to_string(), "Db7");
/// assert_eq!(tritone_substitute("Gmaj7".parse()?)?, None);
/// # Ok(())
/// # }
/// ```
///
/// # Errors
///
/// [`Error::OutOfRange`] if a note would need more accidentals than a
/// note name holds.
pub fn tritone_substitute(chord: Chord) -> Result<Option<Chord>, Error> {
    if !has_dominant_tritone(chord.quality()) {
        return Ok(None);
    }
    Chord::new(
        chord.root().transpose(Interval::DIMINISHED_FIFTH)?,
        chord.quality(),
    )
    .map(Some)
}

/// Where a chord comes from, relative to a key: the explanation an
/// [`Analysis`] gives. The order of the variants is the order readings
/// are ranked in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Source {
    /// Every note of the chord belongs to the key's scale: the major
    /// scale, or the natural minor.
    Diatonic,
    /// In a minor key: the chord uses the raised seventh degree of the
    /// harmonic minor, as the major dominant does.
    HarmonicMinor,
    /// In a minor key: the chord uses the raised sixth degree of the
    /// melodic minor, as the major subdominant does.
    MelodicMinor,
    /// The chord belongs to the parallel key: modal interchange.
    Borrowed,
    /// A dominant chord a fifth above a degree of the key other than the
    /// tonic: `V7/ii`.
    SecondaryDominant,
    /// A diminished chord a semitone below a degree of the key other
    /// than the tonic: `viio7/V`.
    SecondaryLeadingTone,
    /// A dominant seventh chord a semitone above the tonic or another
    /// degree, standing for the dominant a tritone away: `bII7`.
    TritoneSubstitution,
    /// None of the above. The numeral states the chord's root and
    /// quality and explains nothing.
    Chromatic,
}

/// One reading of a chord in a key: a result of [`analyze`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Analysis {
    /// The chord that was read.
    pub chord: Chord,
    /// The key it was read in.
    pub key: Key,
    /// Its Roman numeral in that key.
    pub numeral: RomanNumeral,
    /// Where the chord comes from.
    pub source: Source,
}

impl Analysis {
    /// The chord's harmonic function: see [`RomanNumeral::function`].
    #[must_use]
    pub const fn function(self) -> Option<Function> {
        self.numeral.function()
    }
}

/// Whether every tone of `chord`, as spelled, is a note of `scale`.
fn is_within(chord: Chord, scale: Scale) -> bool {
    chord.tones().all(|tone| scale.contains(tone))
}

/// Where a chord read directly on its own degree comes from.
fn direct_source(chord: Chord, key: Key, degree: Degree) -> Result<Source, Error> {
    if is_within(chord, key.scale()) {
        return Ok(Source::Diatonic);
    }
    if key.mode() == Mode::Minor {
        for (pattern, source) in [
            (ScalePattern::HARMONIC_MINOR, Source::HarmonicMinor),
            (ScalePattern::MELODIC_MINOR, Source::MelodicMinor),
        ] {
            if is_within(chord, Scale::new(key.tonic(), pattern)?) {
                return Ok(source);
            }
        }
    }
    if is_within(chord, key.parallel()?.scale()) {
        return Ok(Source::Borrowed);
    }
    let lowered_second = Degree::II.with_alteration(Accidental::FLAT);
    if degree == lowered_second && has_dominant_tritone(chord.quality()) {
        return Ok(Source::TritoneSubstitution);
    }
    Ok(Source::Chromatic)
}

/// The degrees of `key` a chord can be applied to: those other than the
/// tonic that carry a major or a minor triad, with the note on each and
/// the mode of its key.
fn targets(key: Key) -> Result<Vec<(Degree, NoteName, Mode)>, Error> {
    let scale = key.scale();
    let mut targets = Vec::with_capacity(6);
    for position in 2..=scale.len() {
        let triad = diatonic_chord(scale, position, 3)?;
        let degree = key.degree_of(triad.root())?;
        let mode = if triad.quality() == ChordQuality::MAJOR {
            Mode::Major
        } else if triad.quality() == ChordQuality::MINOR {
            // The dominant of a minor key is tonicized as a major chord.
            if degree == Degree::V {
                Mode::Major
            } else {
                Mode::Minor
            }
        } else {
            continue;
        };
        targets.push((degree, triad.root(), mode));
    }
    Ok(targets)
}

/// The readings of `chord` in `key`, best first. There is always at
/// least one.
///
/// The chord is first read directly, on the degree of its root, and
/// that reading says where the chord comes from: the key, the harmonic
/// or melodic minor, the parallel key, or nowhere in particular. Then
/// it is read as applied to each other degree that carries a major or a
/// minor triad:
///
/// - a chord with a major third and no major seventh, a fifth above the
///   degree, is its secondary dominant;
/// - a diminished or half-diminished chord, a semitone below, is its
///   secondary leading-tone chord;
/// - a chord with a major third and a minor seventh, a semitone above,
///   is the tritone substitute of its dominant.
///
/// The readings are ranked in the order of [`Source`], so a chord of the
/// key is read as such before anything else, and a chromatic chord is
/// explained when a rule explains it. Roots are compared as spelled: in
/// C major, A♭7 is `bII7/V` and G♯7 is not.
///
/// The bass of the chord takes no part: an inversion has the numeral of
/// its root position.
///
/// The result is allocated: call this from a control thread, not an
/// audio callback.
///
/// ```
/// use music_theory_core::harmony::{analyze, Function, Source};
/// use music_theory_core::key::Key;
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let key: Key = "C minor".parse()?;
///
/// let dominant = analyze("G7".parse()?, key)?[0];
/// assert_eq!(dominant.numeral.to_string(), "V7");
/// assert_eq!(dominant.source, Source::HarmonicMinor);
/// assert_eq!(dominant.function(), Some(Function::Dominant));
///
/// // B flat major is the chord on the lowered seventh degree, and also
/// // the dominant of E flat.
/// let readings: Vec<String> = analyze("Bb".parse()?, key)?
///     .iter()
///     .map(|reading| reading.numeral.to_string())
///     .collect();
/// assert_eq!(readings, ["bVII", "V/bIII"]);
/// # Ok(())
/// # }
/// ```
///
/// # Errors
///
/// [`Error::OutOfRange`] for a chord or key at the far end of the range
/// of note names.
pub fn analyze(chord: Chord, key: Key) -> Result<Vec<Analysis>, Error> {
    let direct = RomanNumeral::from_chord(chord, key)?;
    let mut readings = vec![Analysis {
        chord,
        key,
        numeral: direct,
        source: direct_source(chord, key, direct.degree())?,
    }];

    let quality = chord.quality();
    let has = |interval| quality.contains(interval);
    let dominant =
        has(Interval::MAJOR_THIRD) && !has(Interval::MINOR_THIRD) && !has(Interval::MAJOR_SEVENTH);
    let leading_tone = has(Interval::MINOR_THIRD)
        && has(Interval::DIMINISHED_FIFTH)
        && !has(Interval::PERFECT_FIFTH);
    let substitute = has_dominant_tritone(quality);
    let rules = [
        (
            dominant,
            Interval::PERFECT_FIFTH,
            Degree::V,
            Source::SecondaryDominant,
        ),
        (
            leading_tone,
            -Interval::MINOR_SECOND,
            Degree::VII,
            Source::SecondaryLeadingTone,
        ),
        (
            substitute,
            Interval::MINOR_SECOND,
            Degree::II.with_alteration(Accidental::FLAT),
            Source::TritoneSubstitution,
        ),
    ];
    if rules.iter().any(|&(applies, ..)| applies) {
        for (target, note, mode) in targets(key)? {
            for &(applies, interval, degree, source) in &rules {
                if applies && note.transpose(interval)? == chord.root() {
                    readings.push(Analysis {
                        chord,
                        key,
                        numeral: RomanNumeral::new(degree, quality).applied_to(target, mode),
                        source,
                    });
                }
            }
        }
    }
    readings.sort_by_key(|reading| reading.source);
    Ok(readings)
}

/// The chords of `tones` notes that the parallel key has and `key` does
/// not: what a major key borrows from its minor, and the reverse. Each
/// is given with its numeral in `key`, in the order of the degrees.
///
/// ```
/// use music_theory_core::harmony::borrowed_chords;
/// use music_theory_core::key::Key;
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let key: Key = "C major".parse()?;
/// let borrowed: Vec<String> = borrowed_chords(key, 3)?
///     .iter()
///     .map(|reading| format!("{} {}", reading.numeral, reading.chord))
///     .collect();
/// assert_eq!(
///     borrowed,
///     ["i Cm", "iio Ddim", "bIII Eb", "iv Fm", "v Gm", "bVI Ab", "bVII Bb"]
/// );
/// # Ok(())
/// # }
/// ```
///
/// # Errors
///
/// As [`diatonic_chord`] for `tones`, and [`Error::OutOfRange`] for a
/// key at the far end of the range of note names.
pub fn borrowed_chords(key: Key, tones: usize) -> Result<Vec<Analysis>, Error> {
    let own = key.scale();
    let parallel = key.parallel()?.scale();
    let mut borrowed = Vec::new();
    for degree in 1..=parallel.len() {
        let chord = diatonic_chord(parallel, degree, tones)?;
        if !is_within(chord, own) {
            borrowed.push(Analysis {
                chord,
                key,
                numeral: RomanNumeral::from_chord(chord, key)?,
                source: Source::Borrowed,
            });
        }
    }
    Ok(borrowed)
}

/// The chords that `notes` can be, read in `key`: each candidate of
/// [`chord::identify`] spelled as the key spells it and given its best
/// reading from [`analyze`].
///
/// Knowing the key changes two things. The chords are named as the key
/// names them: the same four keys are G sharp diminished seventh in A
/// minor and something else in another key. And the candidates are
/// ranked by how well they fit: chords of the key first, in the order of
/// [`Source`], and among equals in the order `chord::identify` gave.
///
/// As there, only complete chords are found, and the result is
/// allocated.
///
/// ```
/// use music_theory_core::harmony::identify;
/// use music_theory_core::key::Key;
/// use music_theory_core::{NoteName, PitchClassSet};
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// // C, E, G and A with no bass given: C6 or A minor seventh.
/// let notes: PitchClassSet = [NoteName::C, NoteName::E, NoteName::G, NoteName::A]
///     .iter()
///     .map(|name| name.pitch_class())
///     .collect();
///
/// // In G major, where neither note is foreign, both are chords of the
/// // key and the order of the qualities stands.
/// let key: Key = "G major".parse()?;
/// let readings: Vec<String> = identify(notes, None, key)?
///     .iter()
///     .map(|reading| format!("{} = {}", reading.chord, reading.numeral))
///     .collect();
/// assert_eq!(readings, ["Am7 = ii7", "C6 = IV6"]);
/// # Ok(())
/// # }
/// ```
///
/// # Errors
///
/// [`Error::OutOfRange`] for a key at the far end of the range of note
/// names.
pub fn identify(
    notes: PitchClassSet,
    bass: Option<PitchClass>,
    key: Key,
) -> Result<Vec<Analysis>, Error> {
    let mut readings = Vec::new();
    for candidate in chord::identify(notes, bass) {
        let chord = Chord::new(key.spell(candidate.root)?, candidate.quality)?;
        let chord = match candidate.bass {
            Some(bass) => chord.with_bass(
                match chord.tones().find(|tone| tone.pitch_class() == bass) {
                    Some(tone) => tone,
                    None => key.spell(bass)?,
                },
            ),
            None => chord,
        };
        if let Some(&best) = analyze(chord, key)?.first() {
            readings.push(best);
        }
    }
    readings.sort_by_key(|reading| reading.source);
    Ok(readings)
}

/// A scale that goes with a chord: a result of [`scales_for`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ChordScale {
    /// The scale, on the root of the chord.
    pub scale: Scale,
    /// The notes of the scale to pass through and not rest on: those a
    /// semitone above a chord tone, which clash with it when held. The
    /// fourth of the major scale over a major chord is the usual example.
    pub avoid: PitchClassSet,
}

/// The built-in scales on the root of `chord` that contain every tone of
/// it: what chord-scale theory offers an improviser over that chord.
///
/// Scales are ordered by fixed rules:
///
/// 1. the fewest [avoid notes](ChordScale::avoid);
/// 2. the more common pattern, in the order of
///    [`ScalePattern::NAMED`](crate::scale::ScalePattern::NAMED).
///
/// The bass of the chord plays no part. A scale the root cannot spell is
/// left out. The choice among the results depends on the key and on
/// taste, which this function does not know: in C major a D minor
/// seventh chord takes the Dorian mode because that is the scale of the
/// key, not because it comes first here.
///
/// The result is allocated.
///
/// ```
/// use music_theory_core::chord::Chord;
/// use music_theory_core::harmony::scales_for;
///
/// # fn main() -> Result<(), music_theory_core::Error> {
/// let chord: Chord = "G7".parse()?;
/// let scales = scales_for(chord);
/// let names: Vec<&str> = scales
///     .iter()
///     .filter_map(|found| found.scale.pattern().name())
///     .collect();
/// assert!(names.contains(&"mixolydian"));
/// assert!(!names.contains(&"major"));
/// # Ok(())
/// # }
/// ```
#[must_use]
pub fn scales_for(chord: Chord) -> Vec<ChordScale> {
    let tones = chord.pitch_class_set();
    let mut found: Vec<(usize, ChordScale)> = Vec::new();
    for (rank, &(_, pattern)) in ScalePattern::NAMED.iter().enumerate() {
        let Ok(scale) = Scale::new(chord.root(), pattern) else {
            continue;
        };
        let notes = scale.pitch_class_set();
        if !tones.is_subset_of(notes) {
            continue;
        }
        let avoid = notes.difference(tones).intersection(tones.transpose(1));
        found.push((rank, ChordScale { scale, avoid }));
    }
    found.sort_by_key(|&(rank, found)| (found.avoid.len(), rank));
    found.into_iter().map(|(_, found)| found).collect()
}
