//! Frequencies, cents and twelve-tone equal temperament.

use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::tuning::{Cents, Frequency, Tuning, TwelveToneEqualTemperament};
use music_theory_core::{AbsolutePitch, Error, Quantity, SpelledPitch};

fn pitch(s: &str) -> AbsolutePitch {
    s.parse::<SpelledPitch>()
        .unwrap_or_else(|error| panic!("{s}: {error}"))
        .to_absolute()
}

fn hertz(value: f64) -> Frequency {
    Frequency::new(value).expect("a valid frequency")
}

fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} is not within {tolerance} of {expected}"
    );
}

#[test]
fn a_frequency_is_finite_and_positive() {
    for invalid in [
        0.0,
        -0.0,
        -440.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert_eq!(
            Frequency::new(invalid),
            Err(Error::InvalidFrequency),
            "{invalid}"
        );
    }
    assert_eq!(hertz(440.0), Frequency::A440);
    assert!(Frequency::new(f64::MIN_POSITIVE).is_ok());
}

/// Published equal-tempered frequencies at A4 = 440 Hz, to the hundredth
/// of a hertz: values this crate did not compute.
#[test]
fn equal_temperament_at_440_matches_the_published_table() {
    let tuning = TwelveToneEqualTemperament::A440;
    for (name, expected) in [
        ("A0", 27.50),
        ("C1", 32.70),
        ("E2", 82.41),
        ("A3", 220.00),
        ("C4", 261.63),
        ("C#4", 277.18),
        ("D4", 293.66),
        ("E4", 329.63),
        ("F#4", 369.99),
        ("G4", 392.00),
        ("A4", 440.00),
        ("B4", 493.88),
        ("C5", 523.25),
        ("A5", 880.00),
        ("C8", 4186.01),
    ] {
        assert_close(tuning.frequency(pitch(name)).hertz(), expected, 0.005);
    }
}

#[test]
fn the_reference_frequency_is_the_callers() {
    let baroque = TwelveToneEqualTemperament::new(hertz(415.0));
    assert_eq!(baroque.a4(), hertz(415.0));
    assert_eq!(baroque.frequency(AbsolutePitch::A4), hertz(415.0));
    assert_close(baroque.frequency(pitch("A5")).hertz(), 830.0, 1e-9);
    // Every pitch scales with the reference.
    let standard = TwelveToneEqualTemperament::A440;
    for name in ["C2", "F#4", "Bb6"] {
        let ratio =
            baroque.frequency(pitch(name)).hertz() / standard.frequency(pitch(name)).hertz();
        assert_close(ratio, 415.0 / 440.0, 1e-12);
    }
}

#[test]
fn enharmonic_spellings_share_a_frequency_in_equal_temperament() {
    let tuning = TwelveToneEqualTemperament::A440;
    assert_eq!(
        tuning.frequency(pitch("C#4")),
        tuning.frequency(pitch("Db4"))
    );
    assert_eq!(
        tuning.frequency(pitch("B#3")),
        tuning.frequency(pitch("C4"))
    );
}

#[test]
fn every_pitch_in_range_has_a_valid_frequency() {
    let tuning = TwelveToneEqualTemperament::A440;
    for extreme in [AbsolutePitch::MIN, AbsolutePitch::MAX] {
        let frequency = tuning.frequency(extreme).hertz();
        assert!(frequency.is_finite() && frequency > 0.0, "{frequency}");
    }
    // Even from a reference at the edge of what a float holds.
    for reference in [f64::MIN_POSITIVE, f64::MAX] {
        let tuning = TwelveToneEqualTemperament::new(hertz(reference));
        for extreme in [AbsolutePitch::MIN, AbsolutePitch::MAX] {
            assert!(Frequency::new(tuning.frequency(extreme).hertz()).is_ok());
        }
    }
}

#[test]
fn cents_measure_ratios_on_a_logarithmic_scale() {
    let a4 = Frequency::A440;
    assert_close(a4.cents_to(hertz(880.0)).value(), 1200.0, 1e-9);
    assert_close(a4.cents_to(hertz(220.0)).value(), -1200.0, 1e-9);
    assert_eq!(a4.cents_to(a4), Cents::ZERO);
    // A just perfect fifth (3:2) is about 1.955 cents wider than a tempered one.
    assert_close(a4.cents_to(hertz(660.0)).value(), 701.955, 0.001);
    assert_close(
        a4.shifted_by(Cents::new(1200.0)).expect("valid").hertz(),
        880.0,
        1e-9,
    );
    assert_close(
        a4.shifted_by(Cents::new(-100.0)).expect("valid").hertz(),
        415.305,
        0.001,
    );
    assert_eq!(
        a4.shifted_by(Cents::new(f64::NAN)),
        Err(Error::InvalidFrequency)
    );
    assert_eq!(a4.shifted_by(Cents::new(1e9)), Err(Error::InvalidFrequency));
}

#[test]
fn cents_add_subtract_and_negate() {
    assert_eq!(Cents::new(30.0) + Cents::new(20.0), Cents::new(50.0));
    assert_eq!(Cents::new(30.0) - Cents::new(50.0), Cents::new(-20.0));
    assert_eq!(-Cents::new(30.0), Cents::new(-30.0));
    assert!(Cents::new(-1.0) < Cents::ZERO);
}

#[test]
fn the_nearest_pitch_comes_with_its_deviation() {
    let tuning = TwelveToneEqualTemperament::A440;
    let (nearest, deviation) = tuning.nearest_pitch(hertz(440.0)).expect("in range");
    assert_eq!(nearest, AbsolutePitch::A4);
    assert_close(deviation.value(), 0.0, 1e-9);

    // 450 Hz is A4, 38.9 cents sharp.
    let (nearest, deviation) = tuning.nearest_pitch(hertz(450.0)).expect("in range");
    assert_eq!(nearest, AbsolutePitch::A4);
    assert_close(deviation.value(), 38.906, 0.001);

    // 430 Hz is A4, 39.8 cents flat.
    let (nearest, deviation) = tuning.nearest_pitch(hertz(430.0)).expect("in range");
    assert_eq!(nearest, AbsolutePitch::A4);
    assert_close(deviation.value(), -39.80, 0.01);

    // Mains hum at 50 Hz sits between G1 and G#1, nearer G1.
    let (nearest, deviation) = tuning.nearest_pitch(hertz(50.0)).expect("in range");
    assert_eq!(nearest, pitch("G1"));
    assert_close(deviation.value(), 35.0, 0.1);
}

#[test]
fn a_frequency_halfway_between_two_pitches_goes_to_the_higher() {
    let tuning = TwelveToneEqualTemperament::A440;
    // A quarter tone above A4, built in the same arithmetic the tuning uses.
    let quarter_tone = Frequency::A440.shifted_by(Cents::new(50.0)).expect("valid");
    let exact = tuning.semitones_from_c0(quarter_tone);
    assert_close(exact, 57.5, 1e-9);
    let (_, deviation) = tuning.nearest_pitch(quarter_tone).expect("in range");
    assert!((-50.0..50.0).contains(&deviation.value()), "{deviation}");
    // Deviations stay inside half a semitone for a sweep of frequencies.
    for step in 0..2000 {
        let frequency = hertz(20.0 * 1.005_f64.powi(step));
        let (nearest, deviation) = tuning.nearest_pitch(frequency).expect("in range");
        assert!((-50.0..50.0).contains(&deviation.value()), "{frequency}");
        let rebuilt = tuning
            .frequency(nearest)
            .shifted_by(deviation)
            .expect("valid");
        assert_close(rebuilt.hertz() / frequency.hertz(), 1.0, 1e-12);
    }
}

#[test]
fn a_frequency_beyond_the_pitch_range_is_refused() {
    let tuning = TwelveToneEqualTemperament::A440;
    let out_of_range = Err(Error::OutOfRange {
        quantity: Quantity::AbsolutePitch,
    });
    assert_eq!(tuning.nearest_pitch(hertz(f64::MAX)), out_of_range);
    assert_eq!(tuning.nearest_pitch(hertz(f64::MIN_POSITIVE)), out_of_range);
}

#[test]
fn the_fractional_position_is_a_fractional_midi_note_under_c4() {
    // An engine that takes a float note number gets it by subtracting the
    // convention's offset: C4 is 48 semitones from C0 and MIDI note 60.
    let tuning = TwelveToneEqualTemperament::A440;
    let offset = f64::from(MidiNote::MIDDLE_C.number())
        - f64::from(
            MidiNote::MIDDLE_C
                .to_pitch(OctaveConvention::MIDDLE_C4)
                .expect("in range")
                .semitones_from_c0(),
        );
    assert_close(tuning.semitones_from_c0(hertz(440.0)) + offset, 69.0, 1e-9);
    assert_close(
        tuning.semitones_from_c0(hertz(261.6256)) + offset,
        60.0,
        1e-5,
    );
}

#[test]
fn quantities_format_with_their_units() {
    assert_eq!(format!("{:.2}", hertz(261.6256)), "261.63 Hz");
    assert_eq!(hertz(440.0).to_string(), "440 Hz");
    assert_eq!(format!("{:+.1}", Cents::new(13.68)), "+13.7 cents");
    assert_eq!(format!("{:.0}", Cents::new(-50.0)), "-50 cents");
    assert_eq!(Cents::new(2.5).to_string(), "2.5 cents");
    // A width pads the number and leaves the unit attached.
    assert_eq!(format!("[{:>8.2}]", hertz(27.5)), "[   27.50 Hz]");
}

#[test]
fn a_tuning_is_usable_as_a_trait_object() {
    let tunings: [&dyn Tuning; 2] = [
        &TwelveToneEqualTemperament::A440,
        &TwelveToneEqualTemperament::new(hertz(432.0)),
    ];
    let a4: Vec<f64> = tunings
        .iter()
        .map(|tuning| tuning.frequency(AbsolutePitch::A4).hertz())
        .collect();
    assert_eq!(a4, [440.0, 432.0]);
}
