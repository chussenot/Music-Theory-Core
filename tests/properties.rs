//! Laws that hold for every pitch and interval, checked on generated
//! values.
//!
//! Where a law compares against an expected value, the expectation comes
//! from a model the implementation does not use: the line of fifths for
//! spelling, plain semitone arithmetic for sound.

use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::tuning::{Frequency, Tuning, TwelveToneEqualTemperament};
use music_theory_core::{
    AbsolutePitch, Accidental, Interval, IntervalQuality, NoteLetter, NoteName, SpelledPitch,
    SpellingPreference,
};
use proptest::prelude::*;

fn letter() -> impl Strategy<Value = NoteLetter> {
    prop::sample::select(NoteLetter::ALL.to_vec())
}

/// Names with up to three accidentals: everything written in practice,
/// and a margin.
fn name() -> impl Strategy<Value = NoteName> {
    (letter(), -3i8..=3)
        .prop_map(|(letter, accidental)| NoteName::new(letter, Accidental::new(accidental)))
}

fn pitch() -> impl Strategy<Value = SpelledPitch> {
    (name(), -2i8..=10).prop_map(|(name, octave)| name.in_octave(octave))
}

/// Any name and octave the types can hold.
fn any_pitch() -> impl Strategy<Value = SpelledPitch> {
    (letter(), any::<i8>(), any::<i8>()).prop_map(|(letter, accidental, octave)| {
        SpelledPitch::new(letter, Accidental::new(accidental), octave)
    })
}

/// Intervals up to three octaves either way, up to triply augmented or
/// diminished.
fn interval() -> impl Strategy<Value = Interval> {
    (-21i32..=21, -3i32..=3).prop_map(|(steps, alteration)| {
        let natural =
            12 * steps.div_euclid(7) + [0, 2, 4, 5, 7, 9, 11][steps.rem_euclid(7) as usize];
        Interval::from_steps_and_semitones(steps, natural + alteration).expect("small")
    })
}

/// Any interval the type can hold: up to 1024 octaves either way, up to
/// 1024 times augmented or diminished.
fn any_interval() -> impl Strategy<Value = Interval> {
    (-Interval::MAX_STEPS..=Interval::MAX_STEPS, -1025i32..=1024).prop_filter_map(
        "outside the interval range",
        |(steps, alteration)| {
            let natural =
                12 * steps.div_euclid(7) + [0, 2, 4, 5, 7, 9, 11][steps.rem_euclid(7) as usize];
            Interval::from_steps_and_semitones(steps, natural + alteration).ok()
        },
    )
}

/// The position of an interval on the line of fifths: a fifth is 1, a
/// major second 2, and an octave 0.
fn fifths(interval: Interval) -> i32 {
    7 * interval.semitones() - 12 * interval.steps()
}

proptest! {
    #[test]
    fn a_note_name_survives_formatting_and_parsing(name in name()) {
        prop_assert_eq!(name.to_string().parse(), Ok(name));
        prop_assert_eq!(format!("{name:#}").parse(), Ok(name));
    }

    #[test]
    fn any_spelled_pitch_survives_formatting_and_parsing(pitch in any_pitch()) {
        prop_assert_eq!(pitch.to_string().parse(), Ok(pitch));
        prop_assert_eq!(format!("{pitch:#}").parse(), Ok(pitch));
    }

    #[test]
    fn an_interval_survives_formatting_and_parsing(interval in interval()) {
        prop_assert_eq!(interval.to_string().parse(), Ok(interval));
    }

    #[test]
    fn parsing_never_panics(input in "\\PC{0,12}") {
        let _ = input.parse::<NoteName>();
        let _ = input.parse::<SpelledPitch>();
        let _ = input.parse::<Interval>();
        let _ = input.parse::<Accidental>();
    }

    #[test]
    fn transposing_moves_the_sound_by_the_semitones(pitch in pitch(), interval in interval()) {
        let moved = pitch.transpose(interval).expect("small values");
        prop_assert_eq!(
            moved.semitones_from_c0(),
            pitch.semitones_from_c0() + interval.semitones()
        );
        prop_assert_eq!(
            moved.diatonic_position(),
            pitch.diatonic_position() + interval.steps()
        );
    }

    #[test]
    fn transposing_moves_the_name_along_the_line_of_fifths(
        name in name(),
        interval in interval(),
    ) {
        let moved = name.transpose(interval).expect("small values");
        prop_assert_eq!(moved.fifths(), name.fifths() + fifths(interval));
    }

    #[test]
    fn a_pitch_and_its_name_transpose_alike(pitch in pitch(), interval in interval()) {
        prop_assert_eq!(
            pitch.transpose(interval).map(SpelledPitch::name),
            pitch.name().transpose(interval)
        );
    }

    #[test]
    fn transposing_up_then_down_comes_home(pitch in any_pitch(), interval in interval()) {
        if let Ok(moved) = pitch.transpose(interval) {
            prop_assert_eq!(moved.transpose(-interval), Ok(pitch));
        }
    }

    #[test]
    fn transposing_twice_is_transposing_by_the_sum(
        pitch in pitch(),
        first in interval(),
        second in interval(),
    ) {
        let stepwise = pitch.transpose(first).and_then(|p| p.transpose(second));
        prop_assert_eq!(stepwise, pitch.transpose(first + second));
    }

    #[test]
    fn the_interval_between_two_pitches_carries_one_to_the_other(
        from in any_pitch(),
        to in any_pitch(),
    ) {
        let interval = Interval::between(from, to);
        prop_assert_eq!(from.transpose(interval), Ok(to));
        prop_assert_eq!(Interval::between(to, from), -interval);
    }

    #[test]
    fn the_interval_between_two_names_carries_one_to_the_other(from in name(), to in name()) {
        let interval = from.interval_to(to);
        prop_assert_eq!(from.transpose(interval), Ok(to));
        prop_assert!((0..7).contains(&interval.steps()));
    }

    #[test]
    fn a_name_survives_the_line_of_fifths(name in name()) {
        prop_assert_eq!(NoteName::from_fifths(name.fifths()), Ok(name));
    }

    #[test]
    fn a_fifth_up_is_one_place_along_the_line(name in name()) {
        let fifth_up = name.transpose(Interval::PERFECT_FIFTH).expect("small values");
        prop_assert_eq!(fifth_up.fifths(), name.fifths() + 1);
    }

    #[test]
    fn order_agrees_with_sound_and_with_equality(a in any_pitch(), b in any_pitch()) {
        if a.semitones_from_c0() < b.semitones_from_c0() {
            prop_assert!(a < b);
        }
        prop_assert_eq!(a == b, a.cmp(&b).is_eq());
        prop_assert_eq!(a.cmp(&b), b.cmp(&a).reverse());
    }

    #[test]
    fn respelling_keeps_the_sound_and_at_most_one_accidental(pitch in pitch()) {
        for preference in [SpellingPreference::Sharps, SpellingPreference::Flats] {
            let simple = pitch.respell(preference).expect("small values");
            prop_assert!(simple.is_enharmonic_with(pitch));
            prop_assert!(simple.accidental().semitones().abs() <= 1);
            prop_assert_eq!(simple.respell(preference), Ok(simple));
        }
    }

    #[test]
    fn spelling_an_absolute_pitch_keeps_it(semitones in -1500i32..=1500) {
        let pitch = AbsolutePitch::from_semitones_from_c0(semitones).expect("in range");
        for preference in [SpellingPreference::Sharps, SpellingPreference::Flats] {
            let spelled = pitch.spell(preference).expect("octave in range");
            prop_assert_eq!(spelled.to_absolute(), pitch);
            prop_assert_eq!(i32::from(spelled.octave()), pitch.octave());
        }
    }

    #[test]
    fn any_interval_rebuilds_from_its_quality_and_number(interval in any_interval()) {
        let rebuilt = Interval::new(interval.quality(), interval.number()).expect("valid");
        prop_assert_eq!(rebuilt, interval.abs());
        prop_assert_eq!((-interval).quality(), interval.quality());
        prop_assert_eq!((-interval).number(), interval.number());
        prop_assert_eq!(-(-interval), interval);
    }

    #[test]
    fn a_simple_interval_and_its_inversion_fill_the_octave(interval in interval()) {
        let simple = interval.simple().abs();
        prop_assert!(!simple.is_compound());
        prop_assert_eq!(simple + simple.invert(), Interval::PERFECT_OCTAVE);
        prop_assert_eq!(simple.interval_class(), simple.invert().interval_class());
        // Inversion mirrors the quality.
        let mirrored = match simple.quality() {
            IntervalQuality::Perfect => IntervalQuality::Perfect,
            IntervalQuality::Major => IntervalQuality::Minor,
            IntervalQuality::Minor => IntervalQuality::Major,
            IntervalQuality::Augmented(degree) => IntervalQuality::Diminished(degree),
            IntervalQuality::Diminished(degree) => IntervalQuality::Augmented(degree),
        };
        // The inversion of an augmented octave has no ascending name.
        if simple.invert().abs() == simple.invert() {
            prop_assert_eq!(simple.invert().quality(), mirrored);
        }
    }

    #[test]
    fn reducing_an_interval_removes_whole_octaves_only(interval in any_interval()) {
        let simple = interval.simple();
        prop_assert_eq!(simple.quality(), interval.quality());
        prop_assert_eq!(interval.invert(), simple.invert());
        let removed = interval - simple;
        prop_assert_eq!(removed.steps() % 7, 0);
        prop_assert_eq!(removed.semitones() * 7, removed.steps() * 12);
        prop_assert!(simple.steps().abs() <= 7);
        prop_assert_eq!(simple.is_descending(), interval.is_descending());
    }

    #[test]
    fn interval_addition_is_an_abelian_group(
        a in interval(),
        b in interval(),
        c in interval(),
    ) {
        prop_assert_eq!(a + b, b + a);
        prop_assert_eq!((a + b) + c, a + (b + c));
        prop_assert_eq!(a + Interval::PERFECT_UNISON, a);
        prop_assert_eq!(a - a, Interval::PERFECT_UNISON);
        prop_assert_eq!(a - b, a + (-b));
    }

    #[test]
    fn a_midi_note_names_the_same_key_as_its_pitch(pitch in pitch(), middle_c in 3i8..=5) {
        let convention = OctaveConvention::new(middle_c);
        if let Ok(note) = MidiNote::from_pitch(pitch, convention) {
            prop_assert_eq!(note.pitch_class(), pitch.pitch_class());
            prop_assert_eq!(note.to_pitch(convention), Ok(pitch.to_absolute()));
            // A convention one octave higher labels the same key one lower.
            let higher = OctaveConvention::new(middle_c + 1);
            prop_assert_eq!(
                MidiNote::from_pitch(pitch.transpose(Interval::PERFECT_OCTAVE).expect("small"), higher),
                Ok(note)
            );
        }
    }

    #[test]
    fn an_octave_doubles_the_frequency(semitones in -500i32..=500, reference in 300.0f64..600.0) {
        let tuning = TwelveToneEqualTemperament::new(Frequency::new(reference).expect("valid"));
        let pitch = AbsolutePitch::from_semitones_from_c0(semitones).expect("in range");
        let octave_up = pitch.transpose(12).expect("in range");
        let ratio = tuning.frequency(octave_up).hertz() / tuning.frequency(pitch).hertz();
        prop_assert!((ratio - 2.0).abs() < 1e-12, "{}", ratio);
    }

    #[test]
    fn a_pitch_is_the_nearest_pitch_to_its_own_frequency(
        semitones in -500i32..=500,
        reference in 300.0f64..600.0,
    ) {
        let tuning = TwelveToneEqualTemperament::new(Frequency::new(reference).expect("valid"));
        let pitch = AbsolutePitch::from_semitones_from_c0(semitones).expect("in range");
        let (nearest, deviation) = tuning.nearest_pitch(tuning.frequency(pitch)).expect("in range");
        prop_assert_eq!(nearest, pitch);
        prop_assert!(deviation.value().abs() < 1e-6, "{}", deviation);
    }

    #[test]
    fn frequency_rises_with_pitch(a in -500i32..=500, b in -500i32..=500) {
        let tuning = TwelveToneEqualTemperament::A440;
        let low = AbsolutePitch::from_semitones_from_c0(a.min(b)).expect("in range");
        let high = AbsolutePitch::from_semitones_from_c0(a.max(b)).expect("in range");
        prop_assert!(tuning.frequency(low) <= tuning.frequency(high));
    }
}
