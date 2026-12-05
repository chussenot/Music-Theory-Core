//! What the two consumers do with pitch today, done with the library.
//!
//! Each case is taken from the consumer's own code as surveyed for the
//! API review (`docs/integration/api-review.md`): if one of these stops
//! passing, adoption gets harder.

use music_theory_core::chord::Chord;
use music_theory_core::key::Key;
use music_theory_core::midi::{MidiNote, OctaveConvention, PitchBend, PitchBendRange};
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::tuning::{Frequency, Tuning, TwelveToneEqualTemperament};
use music_theory_core::voicing::{Search, Voicing};
use music_theory_core::{
    AbsolutePitch, NoteLetter, PitchClass, PitchClassSet, SpelledPitch, SpellingPreference,
};

/// M Studio's nine scales, as semitones above the root, in its order.
const STUDIO_SCALES: [(&str, &[u8]); 9] = [
    ("chromatic", &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
    ("major", &[0, 2, 4, 5, 7, 9, 11]),
    ("minor", &[0, 2, 3, 5, 7, 8, 10]),
    ("pentatonic", &[0, 2, 4, 7, 9]),
    ("minor pentatonic", &[0, 3, 5, 7, 10]),
    ("dorian", &[0, 2, 3, 5, 7, 9, 10]),
    ("mixolydian", &[0, 2, 4, 5, 7, 9, 10]),
    ("major blues", &[0, 2, 3, 4, 7, 9]),
    ("minor blues", &[0, 3, 5, 6, 7, 10]),
];

#[test]
fn the_studio_scales_are_all_here() {
    for (name, semitones) in STUDIO_SCALES {
        let pattern = ScalePattern::from_name(name).unwrap_or_else(|| panic!("{name}"));
        let found: Vec<u8> = pattern
            .intervals()
            .iter()
            .map(|interval| u8::try_from(interval.semitones()).expect("within an octave"))
            .collect();
        assert_eq!(found, semitones, "{name}");
    }
}

/// M Studio's pad mapping: `LOWEST + root + scale[step % len] + 12 * (step / len)`.
#[test]
fn a_pad_step_becomes_a_midi_note() {
    let convention = OctaveConvention::MIDDLE_C4;
    for (name, semitones) in STUDIO_SCALES {
        let pattern = ScalePattern::from_name(name).expect("named");
        for root in 0..12_u8 {
            let tonic =
                PitchClass::from_semitones(i32::from(root)).spell(SpellingPreference::Sharps);
            let scale = Scale::new(tonic, pattern).expect("spellable");
            for step in 0..32_usize {
                let theirs = 48
                    + usize::from(root)
                    + usize::from(semitones[step % semitones.len()])
                    + 12 * (step / semitones.len());
                // Past the top of MIDI the studio has no note either.
                if theirs > 127 {
                    continue;
                }
                let pitch = scale
                    .pitch_at(3, i32::try_from(step).expect("small"))
                    .expect("in range");
                let ours = MidiNote::from_pitch(pitch.to_absolute(), convention).expect("in MIDI");
                assert_eq!(
                    usize::from(ours.number()),
                    theirs,
                    "{name} on {root}, step {step}"
                );
            }
        }
    }
}

#[test]
fn the_studio_bend_scaling_is_a_two_semitone_range() {
    let range = PitchBendRange::new(2, 0).expect("valid");
    for raw in [-8192_i32, -4096, 0, 4096, 8191] {
        let value = u16::try_from(raw + 8192).expect("14 bits");
        let ours = PitchBend::new(value)
            .expect("14 bits")
            .to_cents(range)
            .value();
        let theirs = 200.0 * f64::from(raw) / 8192.0;
        assert!(
            (ours - theirs).abs() < 1e-9,
            "{raw}: {ours} against {theirs}"
        );
    }
}

/// Every chord symbol in the Filament composition's quality table.
#[test]
fn the_composer_chord_symbols_parse() {
    let cases: [(&str, &[u8]); 14] = [
        ("F", &[5, 9, 0]),
        ("Dm", &[2, 5, 9]),
        ("Csus", &[0, 5, 7]),
        ("Bbmaj7", &[10, 2, 5, 9]),
        ("Fmaj9", &[5, 9, 0, 4, 7]),
        ("Cadd9", &[0, 4, 7, 2]),
        ("Am7", &[9, 0, 4, 7]),
        ("Dm9", &[2, 5, 9, 0, 4]),
        ("C7", &[0, 4, 7, 10]),
        ("G9", &[7, 11, 2, 5, 9]),
        ("C7sus", &[0, 5, 7, 10]),
        ("C9sus", &[0, 5, 7, 10, 2]),
        ("Em7b5", &[4, 7, 10, 2]),
        ("Dm7/C", &[2, 5, 9, 0]),
    ];
    for (symbol, classes) in cases {
        let chord: Chord = symbol.parse().unwrap_or_else(|_| panic!("{symbol}"));
        let expected: PitchClassSet = classes
            .iter()
            .map(|&class| PitchClass::from_semitones(i32::from(class)))
            .collect();
        assert_eq!(chord.pitch_class_set(), expected, "{symbol}");
    }
    let slash: Chord = "Dm7/C".parse().expect("valid");
    assert_eq!(slash.bass().to_string(), "C");
}

/// The composer voices each chord as near the last as it can.
#[test]
fn chords_are_led_to_the_nearest_voicing() {
    let from: Voicing = "A3 C4 E4 G4".parse().expect("valid");
    let chord: Chord = "Dm7".parse().expect("valid");
    let low: SpelledPitch = "G3".parse().expect("valid");
    let high: SpelledPitch = "A4".parse().expect("valid");
    let led = Search::new(chord, 4, low, high)
        .expect("a range")
        .any_bass()
        .leading_from(&from);
    let best = led.items.first().expect("some voicing fits");
    assert_eq!(best.voicing.to_string(), "A3 C4 D4 F4");
    assert_eq!(best.distance, 4);
}

/// `near()` and `above()` in the composer, and its snapping to a key.
#[test]
fn a_pitch_is_moved_to_a_class_or_into_a_key() {
    let c4 = AbsolutePitch::C4;
    let class = |semitones| PitchClass::from_semitones(semitones);
    let from_c4 = |pitch: AbsolutePitch| c4.semitones_to(pitch);
    assert_eq!(c4.at_or_above(class(0)).map(from_c4), Some(0));
    assert_eq!(c4.at_or_above(class(11)).map(from_c4), Some(11));
    assert_eq!(c4.nearest_in(class(11).into()).map(from_c4), Some(-1));
    assert_eq!(c4.nearest_in(class(5).into()).map(from_c4), Some(5));
    // A tritone is equally near both ways: the higher wins.
    assert_eq!(c4.nearest_in(class(6).into()).map(from_c4), Some(6));
    assert_eq!(c4.nearest_in(PitchClassSet::default()), None);

    let key: Key = "F major".parse().expect("valid");
    let b3 = c4.transpose(-1).expect("in range");
    // B natural is not in F major; B flat and C are equally near.
    assert_eq!(b3.nearest_in(key.pitch_class_set()), Some(c4));
    for semitones in 0..48 {
        let pitch = c4.transpose(semitones - 24).expect("in range");
        let snapped = pitch.nearest_in(key.pitch_class_set()).expect("in range");
        assert!(key.pitch_class_set().contains(snapped.pitch_class()));
        assert!(pitch.semitones_to(snapped).abs() <= 1);
    }
    assert_eq!(AbsolutePitch::MAX.at_or_above(class(0)), None);
}

/// The keys an ABC `K:` field names, which Sonomorph's parser gets wrong
/// for flat keys and for C sharp.
#[test]
fn key_names_give_their_signatures() {
    for (name, fifths) in [
        ("C", 0),
        ("F", -1),
        ("Bb", -2),
        ("Eb", -3),
        ("Ab", -4),
        ("C#", 7),
    ] {
        let key: Key = name.parse().unwrap_or_else(|_| panic!("{name}"));
        assert_eq!(key.signature().fifths(), fifths, "{name}");
    }
    for (name, fifths) in [("Am", 0), ("Dm", -1), ("F#m", 3), ("Cm", -3)] {
        let key: Key = name.parse().unwrap_or_else(|_| panic!("{name}"));
        assert_eq!(key.signature().fifths(), fifths, "{name}");
    }
    let key: Key = "Eb".parse().expect("valid");
    let flats: Vec<String> = key
        .signature()
        .altered()
        .map(|note| note.to_string())
        .collect();
    assert_eq!(flats, ["Bb", "Eb", "Ab"]);
    assert_eq!(key.signature().accidental_of(NoteLetter::F).semitones(), 0);
}

/// Sonomorph's pitch is a fractional MIDI note number in `f32`; its
/// synth computes `440 * 2^((pitch - 69) / 12)`.
#[test]
fn a_fractional_midi_pitch_has_a_frequency() {
    let tuning = TwelveToneEqualTemperament::A440;
    for pitch in [0.0_f32, 36.0, 59.5, 60.0, 61.5, 69.0, 69.25, 127.0] {
        let theirs = 440.0 * ((f64::from(pitch) - 69.0) / 12.0).exp2();
        let ours = tuning
            .frequency_at(f64::from(pitch) - 12.0)
            .expect("finite")
            .hertz();
        assert!((ours - theirs).abs() < 1e-9 * theirs, "{pitch}");
    }
    // Whole numbers agree with the tuning of whole pitches.
    for note in 0..=127_u8 {
        let pitch = MidiNote::new(note)
            .and_then(|note| note.to_pitch(OctaveConvention::MIDDLE_C4))
            .expect("in range");
        let whole = tuning.frequency(pitch).hertz();
        let at = tuning
            .frequency_at(f64::from(pitch.semitones_from_c0()))
            .expect("finite")
            .hertz();
        assert!((whole - at).abs() < 1e-9 * whole);
        // And back.
        let frequency = Frequency::new(at).expect("valid");
        assert!(
            (tuning.semitones_from_c0(frequency) - f64::from(pitch.semitones_from_c0())).abs()
                < 1e-9
        );
    }
    assert!(tuning.frequency_at(f64::NAN).is_err());
    assert!(tuning.frequency_at(f64::INFINITY).is_err());
    assert!(tuning.frequency_at(1.0e9).is_err());
}

/// The spellings the consumers read: scientific names and SFZ's lowercase.
#[test]
fn the_consumers_note_names_parse() {
    for (name, midi) in [
        ("F#3", 54),
        ("Bb2", 46),
        ("c4", 60),
        ("c#4", 61),
        ("db4", 61),
        ("a-1", 9),
    ] {
        let pitch: SpelledPitch = name.parse().unwrap_or_else(|_| panic!("{name}"));
        let note = MidiNote::from_pitch(pitch.to_absolute(), OctaveConvention::MIDDLE_C4)
            .expect("in MIDI");
        assert_eq!(note.number(), midi, "{name}");
    }
}
