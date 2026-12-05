//! Musical knowledge and musical transformations, with no audio and no
//! device I/O.
//!
//! The crate models music theory as small, deterministic value types:
//!
//! - [`pitch`]: note letters, accidentals, spelled note names and pitches,
//!   and the unspelled pitch classes and absolute pitches they sound as.
//! - [`interval`]: intervals as diatonic steps and semitones, with their
//!   qualities, inversion, and transposition of spelled pitches.
//! - [`chord`]: chord qualities, chords with a root and a bass, chord
//!   symbols, and identification of a chord from its notes.
//! - [`scale`]: scale patterns, scales on a tonic, degrees and modes, and
//!   identification of a scale from its notes.
//! - [`key`]: major and minor keys, their signatures and relations, scale
//!   degrees, and the spelling of notes by key.
//! - [`harmony`]: Roman numerals, the chords of a key, harmonic function,
//!   and the reading of a chord in a key.
//! - [`progression`]: chord sequences in Roman numerals, realized in any
//!   key.
//! - [`voicing`]: the tones of a chord placed in octaves, a bounded search
//!   for the voicings that fit a range, and voice-leading distance.
//! - [`tuning`]: frequencies; equal temperament, historical temperaments
//!   and just scales; tunings that tell G sharp from A flat.
//! - [`midi`]: MIDI note numbers under an explicit octave convention, and
//!   pitch bend.
//!
//! # Three things kept apart
//!
//! A note on a page, a key on a keyboard and a vibration in the air are
//! different things, and each has its own types:
//!
//! | What | Types | Example |
//! |---|---|---|
//! | Notation | [`NoteName`], [`SpelledPitch`], [`Interval`] | `C#4`, a minor third |
//! | The twelve tones | [`PitchClass`], [`AbsolutePitch`], [`midi::MidiNote`] | pitch class 1, note 61 |
//! | Sound | [`tuning::Frequency`], [`tuning::Cents`] | 277.18 Hz |
//!
//! Conversions go down the table and are explicit about what they need:
//! an octave convention to reach MIDI, a tuning to reach a frequency.
//! Going back up needs a decision the crate does not make for the caller:
//! which spelling.
//!
//! ```
//! use music_theory_core::midi::{MidiNote, OctaveConvention};
//! use music_theory_core::tuning::{Tuning, TwelveToneEqualTemperament};
//! use music_theory_core::{Interval, SpelledPitch};
//!
//! # fn main() -> Result<(), music_theory_core::Error> {
//! // Notation: a major third above C#4 is E#4, not F4.
//! let c_sharp: SpelledPitch = "C#4".parse()?;
//! let e_sharp = c_sharp.transpose(Interval::MAJOR_THIRD)?;
//! assert_eq!(e_sharp.to_string(), "E#4");
//!
//! // The twelve tones: E#4 is the same key as F4.
//! let note = MidiNote::from_pitch(e_sharp, OctaveConvention::MIDDLE_C4)?;
//! assert_eq!(note.number(), 65);
//!
//! // Sound: what that key is tuned to.
//! let frequency = TwelveToneEqualTemperament::A440.frequency(e_sharp.to_absolute());
//! assert!((frequency.hertz() - 349.228).abs() < 0.001);
//! # Ok(())
//! # }
//! ```
//!
//! # Conventions
//!
//! - Octaves are numbered as in scientific pitch notation: middle C is C4.
//! - Nothing is global: no default tuning, no default octave convention
//!   for MIDI, no default spelling of a black key.
//! - Every value type is `Copy`, at most a few dozen bytes wide, and its
//!   operations do not allocate. Parsing errors do, and so do the
//!   functions that return a list: identification, analysis, voicing
//!   search, and everything on a [`progression::Progression`], which
//!   owns its chords.
//! - Fallible operations return [`Error`]; nothing panics on bad input
//!   but the `+` and `-` of [`Interval`], which have checked forms.

#![forbid(unsafe_code)]

pub mod chord;
mod error;
mod format;
pub mod harmony;
pub mod interval;
pub mod key;
pub mod midi;
pub mod pitch;
pub mod progression;
pub mod scale;
pub mod tuning;
pub mod voicing;

pub use error::{Error, Notation, Quantity};
pub use interval::{Consonance, Direction, Interval, IntervalQuality};
pub use pitch::{
    AbsolutePitch, Accidental, NoteLetter, NoteName, PitchClass, PitchClassSet, SpelledPitch,
    SpellingPreference,
};

// The documentation site's Rust examples are compiled and run as doctests,
// so a page cannot drift from the API it describes.
#[cfg(doctest)]
mod documentation {
    macro_rules! pages {
        ($($name:ident = $path:literal;)*) => {
            $(
                #[doc = include_str!(concat!("../docs/", $path))]
                #[allow(dead_code)]
                struct $name;
            )*
        };
    }

    pages! {
        Readme = "../README.md";
        ArchitectureDataModel = "architecture/data-model.md";
        ArchitectureDependencyGraph = "architecture/dependency-graph.md";
        ArchitectureIntegration = "architecture/integration.md";
        ArchitectureModuleBoundaries = "architecture/module-boundaries.md";
        ArchitectureOverview = "architecture/overview.md";
        ArchitecturePrinciples = "architecture/principles.md";
        ArchitectureRealtime = "architecture/realtime.md";
        ConceptsChordStructures = "concepts/chord-structures.md";
        ConceptsIntervals = "concepts/intervals.md";
        ConceptsKeysAndFunctions = "concepts/keys-and-functions.md";
        ConceptsMidiConventions = "concepts/midi-conventions.md";
        ConceptsPitchClasses = "concepts/pitch-classes.md";
        ConceptsPitch = "concepts/pitch.md";
        ConceptsScaleStructures = "concepts/scale-structures.md";
        ConceptsSpelling = "concepts/spelling.md";
        ConceptsTemperaments = "concepts/temperaments.md";
        Development = "development.md";
        GuidesAnalyzingChords = "guides/analyzing-chords.md";
        GuidesBuildingChords = "guides/building-chords.md";
        GuidesBuildingProgressions = "guides/building-progressions.md";
        GuidesGettingStarted = "guides/getting-started.md";
        GuidesMidiInteroperability = "guides/midi-interoperability.md";
        GuidesTuningAndFrequency = "guides/tuning-and-frequency.md";
        GuidesWorkingWithKeys = "guides/working-with-keys.md";
        GuidesWorkingWithNotes = "guides/working-with-notes.md";
        GuidesWorkingWithScales = "guides/working-with-scales.md";
        GuidesWorkingWithVoicings = "guides/working-with-voicings.md";
        Index = "index.md";
        IntegrationApiCompatibility = "integration/api-compatibility.md";
        IntegrationApiReview = "integration/api-review.md";
        IntegrationFfi = "integration/ffi.md";
        IntegrationMidiBoundaries = "integration/midi-boundaries.md";
        IntegrationMstudio = "integration/mstudio.md";
        IntegrationSonomorph = "integration/sonomorph.md";
        ModulesAnalysis = "modules/analysis.md";
        ModulesChords = "modules/chords.md";
        ModulesHarmony = "modules/harmony.md";
        ModulesIntervals = "modules/intervals.md";
        ModulesKeys = "modules/keys.md";
        ModulesMidi = "modules/midi.md";
        ModulesPitch = "modules/pitch.md";
        ModulesProgressions = "modules/progressions.md";
        ModulesScales = "modules/scales.md";
        ModulesTuning = "modules/tuning.md";
        ModulesVoicings = "modules/voicings.md";
        ReferenceApiConventions = "reference/api-conventions.md";
        ReferenceChordSymbols = "reference/chord-symbols.md";
        ReferenceErrorHandling = "reference/error-handling.md";
        ReferenceMidiMapping = "reference/midi-mapping.md";
        ReferenceNotation = "reference/notation.md";
        ReferenceRomanNumerals = "reference/roman-numerals.md";
        ReferenceScales = "reference/scales.md";
        ReferenceTerminology = "reference/terminology.md";
        RoadmapFeatureStatus = "roadmap/feature-status.md";
        RoadmapResearch = "roadmap/research.md";
        RoadmapRoadmap = "roadmap/roadmap.md";
        RoadmapTechnicalDebt = "roadmap/technical-debt.md";
    }
}
