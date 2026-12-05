//! MIDI note numbers, octave conventions and pitch bend.

use music_theory_core::midi::{MidiNote, OctaveConvention, PitchBend, PitchBendRange};
use music_theory_core::tuning::Cents;
use music_theory_core::{AbsolutePitch, Error, Quantity, SpelledPitch, SpellingPreference};

const CONVENTIONS: [OctaveConvention; 3] = [
    OctaveConvention::MIDDLE_C3,
    OctaveConvention::MIDDLE_C4,
    OctaveConvention::MIDDLE_C5,
];

fn pitch(s: &str) -> SpelledPitch {
    s.parse().unwrap_or_else(|error| panic!("{s}: {error}"))
}

fn note(number: u8) -> MidiNote {
    MidiNote::new(number).expect("a valid note number")
}

const MIDI_RANGE: Error = Error::OutOfRange {
    quantity: Quantity::MidiNote,
};

#[test]
fn note_numbers_stop_at_127() {
    assert_eq!(MidiNote::new(127), Ok(MidiNote::MAX));
    assert_eq!(MidiNote::new(128), Err(MIDI_RANGE));
    assert_eq!(MidiNote::try_from(255), Err(MIDI_RANGE));
    assert_eq!(u8::from(MidiNote::MIDDLE_C), 60);
    assert_eq!(MidiNote::A440.to_string(), "69");
}

#[test]
fn middle_c_is_note_60_under_every_convention() {
    for (convention, label) in CONVENTIONS.into_iter().zip(["C3", "C4", "C5"]) {
        assert_eq!(
            MidiNote::from_pitch(pitch(label), convention),
            Ok(MidiNote::MIDDLE_C)
        );
        assert_eq!(
            MidiNote::MIDDLE_C
                .to_spelled(convention, SpellingPreference::Sharps)
                .map(|p| p.to_string()),
            Ok(label.to_owned())
        );
    }
}

#[test]
fn each_convention_labels_the_ends_of_the_keyboard_as_documented() {
    for (convention, lowest, highest) in [
        (OctaveConvention::MIDDLE_C3, "C-2", "G8"),
        (OctaveConvention::MIDDLE_C4, "C-1", "G9"),
        (OctaveConvention::MIDDLE_C5, "C0", "G10"),
    ] {
        assert_eq!(
            MidiNote::from_pitch(pitch(lowest), convention),
            Ok(MidiNote::MIN)
        );
        assert_eq!(
            MidiNote::from_pitch(pitch(highest), convention),
            Ok(MidiNote::MAX)
        );
    }
}

#[test]
fn the_scientific_convention_matches_the_reference_points() {
    let c4 = OctaveConvention::MIDDLE_C4;
    for (label, number) in [
        ("C-1", 0),
        ("A0", 21),
        ("C4", 60),
        ("A4", 69),
        ("C8", 108),
        ("G9", 127),
    ] {
        assert_eq!(
            MidiNote::from_pitch(pitch(label), c4),
            Ok(note(number)),
            "{label}"
        );
    }
    assert_eq!(MidiNote::A440.to_pitch(c4), Ok(AbsolutePitch::A4));
    assert_eq!(c4.middle_c_octave(), 4);
}

#[test]
fn pitches_off_the_keyboard_are_refused() {
    let c4 = OctaveConvention::MIDDLE_C4;
    assert_eq!(MidiNote::from_pitch(pitch("B-2"), c4), Err(MIDI_RANGE));
    assert_eq!(MidiNote::from_pitch(pitch("G#9"), c4), Err(MIDI_RANGE));
    assert_eq!(MidiNote::from_pitch(pitch("Ab9"), c4), Err(MIDI_RANGE));
    assert_eq!(
        MidiNote::from_pitch(AbsolutePitch::MAX, c4),
        Err(MIDI_RANGE)
    );
    assert_eq!(
        MidiNote::from_pitch(AbsolutePitch::MIN, c4),
        Err(MIDI_RANGE)
    );
    // Spelled below the keyboard, sounding on it.
    assert_eq!(MidiNote::from_pitch(pitch("B#-2"), c4), Ok(MidiNote::MIN));
}

#[test]
fn enharmonic_spellings_are_one_key() {
    let c4 = OctaveConvention::MIDDLE_C4;
    for (a, b) in [("C#4", "Db4"), ("B#3", "C4"), ("Cb4", "B3"), ("Fx4", "G4")] {
        assert_eq!(
            MidiNote::from_pitch(pitch(a), c4),
            MidiNote::from_pitch(pitch(b), c4),
            "{a} and {b}"
        );
    }
}

#[test]
fn every_note_round_trips_through_a_pitch_under_every_convention() {
    for convention in CONVENTIONS {
        for number in 0..=127 {
            let original = note(number);
            let unspelled = original.to_pitch(convention).expect("in range");
            assert_eq!(MidiNote::from_pitch(unspelled, convention), Ok(original));
            assert_eq!(unspelled.pitch_class(), original.pitch_class());
            for preference in [SpellingPreference::Sharps, SpellingPreference::Flats] {
                let spelled = original
                    .to_spelled(convention, preference)
                    .expect("in range");
                assert_eq!(MidiNote::from_pitch(spelled, convention), Ok(original));
                // The simple spellings carry at most one accidental.
                assert!(spelled.accidental().semitones().abs() <= 1);
            }
        }
    }
}

#[test]
fn an_extreme_convention_fails_cleanly_instead_of_wrapping() {
    let extreme = OctaveConvention::new(i8::MAX);
    assert_eq!(
        MidiNote::MAX.to_spelled(extreme, SpellingPreference::Sharps),
        Err(Error::OutOfRange {
            quantity: Quantity::Octave
        })
    );
    assert!(MidiNote::MIN
        .to_pitch(OctaveConvention::new(i8::MIN))
        .is_ok());
}

const BEND_RANGE: Error = Error::OutOfRange {
    quantity: Quantity::PitchBend,
};

#[test]
fn a_pitch_bend_is_fourteen_bits_around_a_centre() {
    assert_eq!(PitchBend::CENTER.value(), 8192);
    assert_eq!(PitchBend::CENTER.offset(), 0);
    assert_eq!(PitchBend::MIN.offset(), -8192);
    assert_eq!(PitchBend::MAX.offset(), 8191);
    assert_eq!(PitchBend::new(16383), Ok(PitchBend::MAX));
    assert_eq!(PitchBend::new(16384), Err(BEND_RANGE));
}

#[test]
fn a_pitch_bend_splits_into_the_two_data_bytes_of_the_message() {
    assert_eq!(PitchBend::CENTER.to_data_bytes(), (0x00, 0x40));
    assert_eq!(PitchBend::MAX.to_data_bytes(), (0x7F, 0x7F));
    assert_eq!(PitchBend::MIN.to_data_bytes(), (0x00, 0x00));
    assert_eq!(
        PitchBend::from_data_bytes(0x00, 0x40),
        Ok(PitchBend::CENTER)
    );
    assert_eq!(PitchBend::from_data_bytes(0x80, 0x00), Err(BEND_RANGE));
    assert_eq!(PitchBend::from_data_bytes(0x00, 0x80), Err(BEND_RANGE));
    for value in 0..=16383 {
        let bend = PitchBend::new(value).expect("in range");
        let (lsb, msb) = bend.to_data_bytes();
        assert_eq!(PitchBend::from_data_bytes(lsb, msb), Ok(bend));
    }
}

#[test]
fn a_bend_range_is_what_registered_parameter_zero_can_carry() {
    let range_error = Err(Error::OutOfRange {
        quantity: Quantity::PitchBendRange,
    });
    assert_eq!(PitchBendRange::new(2, 0), Ok(PitchBendRange::GENERAL_MIDI));
    assert_eq!(PitchBendRange::new(0, 0), range_error);
    assert_eq!(PitchBendRange::new(128, 0), range_error);
    assert_eq!(PitchBendRange::new(2, 100), range_error);
    let wide = PitchBendRange::new(12, 50).expect("valid");
    assert_eq!((wide.semitones(), wide.cents()), (12, 50));
    assert_eq!(wide.total_cents(), Cents::new(1250.0));
}

#[test]
fn bends_convert_to_cents_linearly_over_the_range() {
    let range = PitchBendRange::GENERAL_MIDI;
    assert_eq!(PitchBend::CENTER.to_cents(range), Cents::ZERO);
    assert_eq!(PitchBend::MIN.to_cents(range), Cents::new(-200.0));
    // The top position is one step short of the full range.
    let top = PitchBend::MAX.to_cents(range).value();
    assert!(top < 200.0 && top > 199.97, "{top}");
    let half = PitchBend::new(8192 + 4096).expect("in range");
    assert_eq!(half.to_cents(range), Cents::new(100.0));
    // The same position means more on a wider range.
    let octave = PitchBendRange::new(12, 0).expect("valid");
    assert_eq!(half.to_cents(octave), Cents::new(600.0));
}

#[test]
fn cents_convert_to_the_nearest_bend_or_are_refused() {
    let range = PitchBendRange::GENERAL_MIDI;
    let bend = |cents| PitchBend::from_cents(Cents::new(cents), range);
    assert_eq!(bend(0.0), Ok(PitchBend::CENTER));
    assert_eq!(bend(-200.0), Ok(PitchBend::MIN));
    // Exactly the full range upwards saturates one position short.
    assert_eq!(bend(200.0), Ok(PitchBend::MAX));
    assert_eq!(bend(100.0).map(PitchBend::value), Ok(8192 + 4096));
    assert_eq!(bend(-50.0).map(PitchBend::value), Ok(8192 - 2048));
    assert_eq!(bend(200.01), Err(BEND_RANGE));
    assert_eq!(bend(-200.01), Err(BEND_RANGE));
    assert_eq!(bend(f64::NAN), Err(BEND_RANGE));
    assert_eq!(bend(f64::INFINITY), Err(BEND_RANGE));
}

#[test]
fn every_bend_survives_a_round_trip_through_cents() {
    for range in [
        PitchBendRange::GENERAL_MIDI,
        PitchBendRange::new(12, 0).expect("valid"),
        PitchBendRange::new(0, 50).expect("valid"),
        PitchBendRange::new(127, 99).expect("valid"),
    ] {
        for value in 0..=16383 {
            let bend = PitchBend::new(value).expect("in range");
            assert_eq!(PitchBend::from_cents(bend.to_cents(range), range), Ok(bend));
        }
    }
}
