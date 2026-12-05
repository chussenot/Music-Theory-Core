//! Properties every public type promises: see
//! `docs/integration/api-compatibility.md`.

use music_theory_core::chord::{Chord, ChordMatch, ChordQuality, PartialChordMatch};
use music_theory_core::harmony::{Analysis, ChordScale, Function, RomanNumeral, Source};
use music_theory_core::key::{Degree, Key, KeyEstimate, KeySignature, Mode};
use music_theory_core::midi::{MidiNote, OctaveConvention, PitchBend, PitchBendRange};
use music_theory_core::pitch::PitchClassSet;
use music_theory_core::progression::{Cadence, CadenceKind, Progression};
use music_theory_core::scale::{Scale, ScaleMatch, ScalePattern};
use music_theory_core::tuning::{
    Cents, Frequency, KeyboardTuning, RegularTuning, TwelveToneEqualTemperament,
};
use music_theory_core::voicing::{
    Finding, FindingKind, Found, Led, Movement, RootlessForm, Search, VoiceLeading, Voicing,
};
use music_theory_core::{
    AbsolutePitch, Accidental, Consonance, Direction, Error, Interval, IntervalQuality, Notation,
    NoteLetter, NoteName, PitchClass, Quantity, SpelledPitch, SpellingPreference,
};

fn shared<T: Send + Sync + Clone + core::fmt::Debug + 'static>() {}
fn value<T: Send + Sync + Copy + PartialEq + core::fmt::Debug + 'static>() {}

/// Thread safety is part of the contract, and so is being a plain value:
/// a type that stops being `Copy` breaks every consumer that passes it.
#[test]
fn public_types_are_plain_thread_safe_values() {
    value::<NoteLetter>();
    value::<Accidental>();
    value::<NoteName>();
    value::<SpelledPitch>();
    value::<PitchClass>();
    value::<PitchClassSet>();
    value::<AbsolutePitch>();
    value::<SpellingPreference>();
    value::<Interval>();
    value::<IntervalQuality>();
    value::<Direction>();
    value::<Consonance>();
    value::<Notation>();
    value::<Quantity>();
    value::<MidiNote>();
    value::<OctaveConvention>();
    value::<PitchBend>();
    value::<PitchBendRange>();
    value::<Frequency>();
    value::<Cents>();
    value::<TwelveToneEqualTemperament>();
    value::<KeyboardTuning>();
    value::<RegularTuning>();
    value::<Chord>();
    value::<ChordQuality>();
    value::<ChordMatch>();
    value::<PartialChordMatch>();
    value::<ScalePattern>();
    value::<Scale>();
    value::<ScaleMatch>();
    value::<Mode>();
    value::<Degree>();
    value::<KeySignature>();
    value::<Key>();
    value::<KeyEstimate>();
    value::<RomanNumeral>();
    value::<Function>();
    value::<Source>();
    value::<Analysis>();
    value::<ChordScale>();
    value::<CadenceKind>();
    value::<Cadence>();
    value::<Voicing>();
    value::<RootlessForm>();
    value::<Search>();
    value::<Led>();
    value::<Movement>();
    value::<VoiceLeading>();
    value::<FindingKind>();
    value::<Finding>();
    // The three that own memory.
    shared::<Error>();
    shared::<Progression>();
    shared::<Found<Voicing>>();
}

/// The error type works with `?` in a function returning a boxed error.
#[test]
fn the_error_is_a_standard_error() {
    fn run() -> Result<SpelledPitch, Box<dyn std::error::Error + Send + Sync>> {
        Ok("H4".parse::<SpelledPitch>()?)
    }
    let error = run().expect_err("not a note");
    assert_eq!(error.to_string(), "\"H4\" is not a spelled pitch");
}
