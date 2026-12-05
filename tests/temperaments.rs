//! The tunings other than equal temperament, checked against published
//! tables and against the ratios that define them.

use music_theory_core::tuning::{
    Cents, Frequency, KeyboardTuning, RegularTuning, SpelledTuning, Tuning,
    TwelveToneEqualTemperament,
};
use music_theory_core::{AbsolutePitch, Error, NoteName, PitchClass, PitchClassSet, SpelledPitch};

const A440: Frequency = Frequency::A440;

fn pitch(text: &str) -> SpelledPitch {
    text.parse().expect("a pitch")
}

fn class(number: i32) -> PitchClass {
    PitchClass::from_semitones(number)
}

/// Cents of each pitch class above C, within the octave.
fn above_c(tuning: KeyboardTuning) -> [f64; 12] {
    let c = tuning.frequency(AbsolutePitch::C4);
    let mut cents = [0.0; 12];
    for (step, slot) in cents.iter_mut().enumerate() {
        let note = AbsolutePitch::C4
            .transpose(i32::try_from(step).expect("small"))
            .expect("in range");
        *slot = c.cents_to(tuning.frequency(note)).value();
    }
    cents
}

fn assert_table(tuning: KeyboardTuning, expected: [f64; 12], name: &str) {
    for (step, (found, expected)) in above_c(tuning).iter().zip(expected).enumerate() {
        assert!(
            (found - expected).abs() < 0.005,
            "{name}, step {step}: {found} is not {expected}"
        );
    }
}

fn ratio(tuning: &dyn SpelledTuning, low: &str, high: &str) -> f64 {
    tuning.frequency_of(pitch(high)).hertz() / tuning.frequency_of(pitch(low)).hertz()
}

#[test]
fn the_commas_are_what_their_ratios_say() {
    let cents = |numerator: f64, denominator: f64| 1200.0 * (numerator / denominator).log2();
    assert!((Cents::PURE_FIFTH.value() - cents(3.0, 2.0)).abs() < 1e-12);
    assert!((Cents::PURE_MAJOR_THIRD.value() - cents(5.0, 4.0)).abs() < 1e-12);
    assert!((Cents::SYNTONIC_COMMA.value() - cents(81.0, 80.0)).abs() < 1e-12);
    assert!((Cents::PYTHAGOREAN_COMMA.value() - cents(531_441.0, 524_288.0)).abs() < 1e-12);
    assert_eq!(Cents::OCTAVE, Cents::from_ratio(2, 1).expect("a ratio"));
    assert_eq!(Cents::from_ratio(0, 1), None);
    assert_eq!(Cents::from_ratio(1, 0), None);
}

#[test]
fn historical_temperaments_match_their_published_tables() {
    assert_table(
        KeyboardTuning::werckmeister_iii(A440),
        [
            0.0, 90.225, 192.180, 294.135, 390.225, 498.045, 588.270, 696.090, 792.180, 888.270,
            996.090, 1092.180,
        ],
        "Werckmeister III",
    );
    assert_table(
        KeyboardTuning::kirnberger_iii(A440),
        [
            0.0, 90.225, 193.157, 294.135, 386.314, 498.045, 590.224, 696.578, 792.180, 889.735,
            996.090, 1088.269,
        ],
        "Kirnberger III",
    );
    assert_table(
        KeyboardTuning::vallotti(A440),
        [
            0.0, 94.135, 196.090, 298.045, 392.180, 501.955, 592.180, 698.045, 796.090, 894.135,
            1000.0, 1090.225,
        ],
        "Vallotti",
    );
    assert_table(
        KeyboardTuning::quarter_comma_meantone(A440),
        [
            0.0, 76.049, 193.157, 310.265, 386.314, 503.422, 579.471, 696.578, 772.627, 889.735,
            1006.843, 1082.892,
        ],
        "quarter-comma meantone",
    );
    assert_table(
        KeyboardTuning::pythagorean(A440),
        [
            0.0, 113.685, 203.910, 294.135, 407.820, 498.045, 611.730, 701.955, 815.640, 905.865,
            996.090, 1109.775,
        ],
        "Pythagorean",
    );
    assert_table(
        KeyboardTuning::equal(A440),
        [
            0.0, 100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0, 800.0, 900.0, 1000.0, 1100.0,
        ],
        "equal",
    );
}

#[test]
fn every_keyboard_tuning_sounds_a4_at_the_reference_and_repeats_at_the_octave() {
    let reference = Frequency::new(415.0).expect("a frequency");
    let tunings = [
        KeyboardTuning::equal(reference),
        KeyboardTuning::pythagorean(reference),
        KeyboardTuning::quarter_comma_meantone(reference),
        KeyboardTuning::werckmeister_iii(reference),
        KeyboardTuning::kirnberger_iii(reference),
        KeyboardTuning::vallotti(reference),
        KeyboardTuning::just(reference),
        KeyboardTuning::just(reference).transposed_to(class(2)),
    ];
    for tuning in tunings {
        assert_eq!(tuning.a4(), reference);
        assert_eq!(tuning.frequency(AbsolutePitch::A4).hertz(), 415.0);
        assert_eq!(tuning.deviation(class(9)), Cents::ZERO);
        for semitones in -30..30 {
            let low = AbsolutePitch::from_semitones_from_c0(40 + semitones).expect("in range");
            let high = low.transpose(12).expect("in range");
            let octave = tuning.frequency(high).hertz() / tuning.frequency(low).hertz();
            assert!((octave - 2.0).abs() < 1e-12);
            assert!(tuning.frequency(low) < tuning.frequency(low.transpose(1).expect("in range")));
        }
    }
    let equal = KeyboardTuning::equal(A440);
    for semitones in 0..100 {
        let note = AbsolutePitch::from_semitones_from_c0(semitones).expect("in range");
        let reference = TwelveToneEqualTemperament::A440.frequency(note);
        assert_eq!(equal.frequency(note), reference);
    }
}

#[test]
fn the_just_scale_has_pure_triads() {
    let just = KeyboardTuning::just(A440);
    let triad = |root: &str, third: &str, fifth: &str| {
        (ratio(&just, root, third), ratio(&just, root, fifth))
    };
    for (root, third, fifth) in [("C4", "E4", "G4"), ("F4", "A4", "C5"), ("G4", "B4", "D5")] {
        let (third, fifth) = triad(root, third, fifth);
        assert!(
            (third - 1.25).abs() < 1e-12 && (fifth - 1.5).abs() < 1e-12,
            "{root}"
        );
    }
    for (root, third, fifth) in [("A4", "C5", "E5"), ("E4", "G4", "B4")] {
        let (third, fifth) = triad(root, third, fifth);
        assert!(
            (third - 1.2).abs() < 1e-12 && (fifth - 1.5).abs() < 1e-12,
            "{root}"
        );
    }
    // The fifth on D is a syntonic comma narrow.
    let wolf = 1200.0 * ratio(&just, "D4", "A4").log2();
    assert!((Cents::PURE_FIFTH.value() - wolf - Cents::SYNTONIC_COMMA.value()).abs() < 1e-9);

    // Moved to D, the pure triads are on D, G and A.
    let in_d = just.transposed_to(class(2));
    assert!((ratio(&in_d, "D4", "F#4") - 1.25).abs() < 1e-12);
    assert!((ratio(&in_d, "D4", "A4") - 1.5).abs() < 1e-12);
    assert_eq!(in_d.frequency(AbsolutePitch::A4).hertz(), 440.0);
    assert_eq!(in_d.transposed_to(class(0)), in_d);
    let back = in_d.transposed_to(class(10));
    for number in 0..12 {
        let difference = back.deviation(class(number)) - just.deviation(class(number));
        assert!(difference.value().abs() < 1e-9);
    }
}

#[test]
fn a_temperament_is_given_by_its_fifths_or_its_notes() {
    let equal = [Cents::new(700.0); 12];
    let built = KeyboardTuning::from_circle_of_fifths(&equal, A440).expect("a tuning");
    for number in 0..12 {
        assert!(built.deviation(class(number)).value().abs() < 1e-9);
    }
    let mut short = equal;
    short[3] = Cents::new(699.0);
    for bad in [short, [Cents::new(f64::NAN); 12], [Cents::new(900.0); 12]] {
        assert_eq!(
            KeyboardTuning::from_circle_of_fifths(&bad, A440),
            Err(Error::InvalidTuning)
        );
    }

    let ratios = [
        (1, 1),
        (16, 15),
        (9, 8),
        (6, 5),
        (5, 4),
        (4, 3),
        (45, 32),
        (3, 2),
        (8, 5),
        (5, 3),
        (9, 5),
        (15, 8),
    ];
    let notes = ratios.map(|(n, d)| Cents::from_ratio(n, d).expect("a ratio"));
    for tonic in 0..12 {
        let built = KeyboardTuning::from_cents(class(tonic), &notes, A440).expect("a tuning");
        let moved = KeyboardTuning::just(A440).transposed_to(class(tonic));
        for number in 0..12 {
            let difference = built.deviation(class(number)) - moved.deviation(class(number));
            assert!(
                difference.value().abs() < 1e-9,
                "tonic {tonic}, class {number}"
            );
        }
    }
    let mut falling = notes;
    falling.swap(3, 4);
    let mut late = notes;
    late[0] = Cents::new(1.0);
    let mut wide = notes;
    wide[11] = Cents::new(1200.0);
    for bad in [falling, late, wide, [Cents::new(f64::NAN); 12]] {
        assert_eq!(
            KeyboardTuning::from_cents(class(0), &bad, A440),
            Err(Error::InvalidTuning)
        );
    }
}

#[test]
fn the_nearest_pitch_of_a_keyboard_tuning_uses_its_own_notes() {
    let meantone = KeyboardTuning::quarter_comma_meantone(A440);
    for semitones in 20..90 {
        let note = AbsolutePitch::from_semitones_from_c0(semitones).expect("in range");
        let exact = meantone.frequency(note);
        let (found, deviation) = meantone.nearest_pitch(exact).expect("in range");
        assert_eq!(found, note);
        assert!(deviation.value().abs() < 1e-9);
        let sharp = exact.shifted_by(Cents::new(20.0)).expect("a frequency");
        let (found, deviation) = meantone.nearest_pitch(sharp).expect("in range");
        assert_eq!(found, note);
        assert!((deviation.value() - 20.0).abs() < 1e-9);
    }
}

#[test]
fn a_regular_tuning_tunes_notes_as_they_are_written() {
    let pythagorean = RegularTuning::pythagorean(A440);
    assert_eq!(pythagorean.frequency_of(pitch("A4")).hertz(), 440.0);
    assert!((ratio(&pythagorean, "C4", "G4") - 1.5).abs() < 1e-12);
    assert!((ratio(&pythagorean, "C4", "C5") - 2.0).abs() < 1e-12);
    assert!((ratio(&pythagorean, "C4", "E4") - 81.0 / 64.0).abs() < 1e-12);
    assert!((ratio(&pythagorean, "B3", "C4") - 256.0 / 243.0).abs() < 1e-12);
    // G# is a Pythagorean comma above Ab.
    let comma = 1200.0 * ratio(&pythagorean, "Ab4", "G#4").log2();
    assert!((comma - Cents::PYTHAGOREAN_COMMA.value()).abs() < 1e-9);
    // B#3 is written below C4 and sounds above it.
    assert!(ratio(&pythagorean, "C4", "B#3") > 1.0);

    let meantone = RegularTuning::quarter_comma_meantone(A440);
    assert!((ratio(&meantone, "C4", "E4") - 1.25).abs() < 1e-12);
    assert!((ratio(&meantone, "Ab4", "C5") - 1.25).abs() < 1e-12);
    // In meantone the flat is the higher of the two.
    let diesis = 1200.0 * ratio(&meantone, "G#4", "Ab4").log2();
    assert!((diesis - 41.059).abs() < 0.001);

    let equal = RegularTuning::equal(A440);
    for text in ["C4", "F#2", "Gb2", "B#5", "Cbb7", "E-1"] {
        let expected = TwelveToneEqualTemperament::A440.frequency(pitch(text).to_absolute());
        let found = equal.frequency_of(pitch(text));
        assert!(
            (found.hertz() / expected.hertz() - 1.0).abs() < 1e-12,
            "{text}"
        );
    }
}

#[test]
fn a_regular_tuning_has_a_fifth_that_keeps_the_letters_in_order() {
    assert_eq!(RegularTuning::pythagorean(A440).fifth(), Cents::PURE_FIFTH);
    assert_eq!(
        RegularTuning::meantone(0.25, A440),
        Ok(RegularTuning::quarter_comma_meantone(A440))
    );
    assert_eq!(
        RegularTuning::meantone(0.0, A440),
        Ok(RegularTuning::pythagorean(A440))
    );
    assert!(RegularTuning::new(Cents::new(697.0), A440).is_ok());
    for bad in [685.0, 720.0, 0.0, -700.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            RegularTuning::new(Cents::new(bad), A440),
            Err(Error::InvalidTuning),
            "{bad}"
        );
    }
    // Within the range every scale rises, however it is spelled.
    for size in [686.0, 696.578, 700.0, 701.955, 719.0] {
        let tuning = RegularTuning::new(Cents::new(size), A440).expect("in range");
        let scale = ["C4", "D4", "E4", "F4", "G4", "A4", "B4", "C5"];
        for pair in scale.windows(2) {
            assert!(ratio(&tuning, pair[0], pair[1]) > 1.0, "{size}: {pair:?}");
        }
    }
}

#[test]
fn twelve_notes_of_a_regular_tuning_make_a_keyboard() {
    let name = |text: &str| text.parse::<NoteName>().expect("a note name");
    let cases = [
        (
            RegularTuning::quarter_comma_meantone(A440),
            KeyboardTuning::quarter_comma_meantone(A440),
        ),
        (
            RegularTuning::pythagorean(A440),
            KeyboardTuning::pythagorean(A440),
        ),
        (RegularTuning::equal(A440), KeyboardTuning::equal(A440)),
    ];
    for (regular, built_in) in cases {
        let keys = regular.keyboard(name("Eb")).expect("a keyboard");
        for class in PitchClassSet::CHROMATIC.iter() {
            let difference = keys.deviation(class) - built_in.deviation(class);
            assert!(difference.value().abs() < 1e-9);
        }
    }
    // Starting from Ab, the black key between G and A is Ab, not G#.
    let meantone = RegularTuning::quarter_comma_meantone(A440);
    let flat_side = meantone.keyboard(name("Ab")).expect("a keyboard");
    let key = flat_side.frequency(pitch("G#4").to_absolute());
    assert!((key.hertz() / meantone.frequency_of(pitch("Ab4")).hertz() - 1.0).abs() < 1e-12);
}

#[test]
fn any_tuning_can_be_asked_for_a_spelled_pitch() {
    let tunings: [&dyn SpelledTuning; 3] = [
        &TwelveToneEqualTemperament::A440,
        &KeyboardTuning::vallotti(A440),
        &RegularTuning::pythagorean(A440),
    ];
    for tuning in tunings {
        assert_eq!(tuning.frequency_of(pitch("A4")).hertz(), 440.0);
    }
    // A keyboard tuning does not hear the spelling.
    let vallotti = KeyboardTuning::vallotti(A440);
    assert_eq!(
        vallotti.frequency_of(pitch("G#4")),
        vallotti.frequency_of(pitch("Ab4"))
    );
}
