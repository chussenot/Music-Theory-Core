//! Intervals: construction, naming, inversion and transposition.

use music_theory_core::{
    Consonance, Direction, Error, Interval, IntervalQuality, Notation, NoteName, Quantity,
    SpelledPitch,
};

fn pitch(s: &str) -> SpelledPitch {
    s.parse().unwrap_or_else(|error| panic!("{s}: {error}"))
}

fn name(s: &str) -> NoteName {
    s.parse().unwrap_or_else(|error| panic!("{s}: {error}"))
}

fn interval(s: &str) -> Interval {
    s.parse().unwrap_or_else(|error| panic!("{s}: {error}"))
}

/// The intervals of the reference table: name, steps, semitones.
const TABLE: [(&str, i32, i32); 30] = [
    ("P1", 0, 0),
    ("A1", 0, 1),
    ("m2", 1, 1),
    ("M2", 1, 2),
    ("A2", 1, 3),
    ("m3", 2, 3),
    ("M3", 2, 4),
    ("d4", 3, 4),
    ("P4", 3, 5),
    ("A4", 3, 6),
    ("d5", 4, 6),
    ("P5", 4, 7),
    ("A5", 4, 8),
    ("m6", 5, 8),
    ("M6", 5, 9),
    ("d7", 6, 9),
    ("m7", 6, 10),
    ("M7", 6, 11),
    ("P8", 7, 12),
    ("m9", 8, 13),
    ("M9", 8, 14),
    ("A9", 8, 15),
    ("m10", 9, 15),
    ("M10", 9, 16),
    ("P11", 10, 17),
    ("A11", 10, 18),
    ("P12", 11, 19),
    ("m13", 12, 20),
    ("M13", 12, 21),
    ("P15", 14, 24),
];

#[test]
fn the_named_constants_match_the_textbook_table() {
    let constants = [
        Interval::PERFECT_UNISON,
        Interval::AUGMENTED_UNISON,
        Interval::MINOR_SECOND,
        Interval::MAJOR_SECOND,
        Interval::AUGMENTED_SECOND,
        Interval::MINOR_THIRD,
        Interval::MAJOR_THIRD,
        Interval::DIMINISHED_FOURTH,
        Interval::PERFECT_FOURTH,
        Interval::AUGMENTED_FOURTH,
        Interval::DIMINISHED_FIFTH,
        Interval::PERFECT_FIFTH,
        Interval::AUGMENTED_FIFTH,
        Interval::MINOR_SIXTH,
        Interval::MAJOR_SIXTH,
        Interval::DIMINISHED_SEVENTH,
        Interval::MINOR_SEVENTH,
        Interval::MAJOR_SEVENTH,
        Interval::PERFECT_OCTAVE,
        Interval::MINOR_NINTH,
        Interval::MAJOR_NINTH,
        Interval::AUGMENTED_NINTH,
        Interval::MINOR_TENTH,
        Interval::MAJOR_TENTH,
        Interval::PERFECT_ELEVENTH,
        Interval::AUGMENTED_ELEVENTH,
        Interval::PERFECT_TWELFTH,
        Interval::MINOR_THIRTEENTH,
        Interval::MAJOR_THIRTEENTH,
        Interval::PERFECT_FIFTEENTH,
    ];
    for (constant, (text, steps, semitones)) in constants.into_iter().zip(TABLE) {
        assert_eq!(constant.to_string(), text);
        assert_eq!(interval(text), constant, "{text}");
        assert_eq!(
            (constant.steps(), constant.semitones()),
            (steps, semitones),
            "{text}"
        );
    }
}

#[test]
fn an_interval_is_small_and_copy() {
    fn assert_copy<T: Copy + Send + Sync + 'static>() {}
    assert_copy::<Interval>();
    assert_eq!(size_of::<Interval>(), 4);
}

#[test]
fn intervals_between_written_pitches_follow_the_spelling() {
    for (from, to, expected) in [
        ("C4", "E4", "M3"),
        ("C4", "Eb4", "m3"),
        ("C4", "D#4", "A2"),
        ("C4", "F#4", "A4"),
        ("C4", "Gb4", "d5"),
        ("C4", "C#4", "A1"),
        ("C4", "Db4", "m2"),
        ("B3", "C4", "m2"),
        ("E4", "C5", "m6"),
        ("C4", "D5", "M9"),
        ("C4", "F5", "P11"),
        ("B3", "Ab4", "d7"),
        ("F4", "B4", "A4"),
        ("B3", "F4", "d5"),
        ("C4", "C4", "P1"),
        ("B#3", "C4", "d2"),
        ("C4", "Fx4", "AA4"),
        ("C#4", "Bbb4", "dd7"),
        ("E4", "C4", "-M3"),
        ("C4", "B3", "-m2"),
        ("C#4", "C4", "-A1"),
        ("C5", "C4", "-P8"),
    ] {
        let (from, to) = (pitch(from), pitch(to));
        assert_eq!(
            Interval::between(from, to).to_string(),
            expected,
            "{from} to {to}"
        );
        assert_eq!(from.interval_to(to), Interval::between(from, to));
    }
}

#[test]
fn transposition_follows_the_spelling_of_the_interval() {
    for (from, by, expected) in [
        ("C4", "M3", "E4"),
        ("C#4", "M3", "E#4"),
        ("Db4", "M3", "F4"),
        ("C4", "A4", "F#4"),
        ("C4", "d5", "Gb4"),
        ("B3", "m2", "C4"),
        ("B3", "A1", "B#3"),
        ("A4", "m3", "C5"),
        ("C4", "-m3", "A3"),
        ("C4", "-P8", "C3"),
        ("F#4", "M7", "E#5"),
        ("Bb2", "P5", "F3"),
        ("E#4", "M3", "G##4"),
        ("Fb4", "-M3", "Dbb4"),
        ("C4", "M9", "D5"),
        ("C4", "d2", "Dbb4"),
        ("G-1", "-P5", "C-1"),
    ] {
        assert_eq!(
            pitch(from).transpose(interval(by)).map(|p| p.to_string()),
            Ok(expected.to_owned()),
            "{from} by {by}"
        );
    }
}

#[test]
fn note_names_transpose_without_octaves() {
    for (from, by, expected) in [
        ("C", "P5", "G"),
        ("B", "P5", "F#"),
        ("F", "-P5", "Bb"),
        ("G#", "M3", "B#"),
        ("Ab", "m7", "Gb"),
        ("A", "M9", "B"),
        ("C", "-m2", "B"),
        ("Cb", "-P4", "Gb"),
    ] {
        assert_eq!(
            name(from).transpose(interval(by)).map(|n| n.to_string()),
            Ok(expected.to_owned()),
            "{from} by {by}"
        );
    }
}

#[test]
fn the_interval_between_note_names_goes_up() {
    for (from, to, expected) in [
        ("C", "G", "P5"),
        ("G", "C", "P4"),
        ("B", "C", "m2"),
        ("C", "B", "M7"),
        ("F", "B", "A4"),
        ("B", "F", "d5"),
        ("C", "C", "P1"),
        ("C", "C#", "A1"),
        ("E", "Fb", "d2"),
        // The one case that cannot ascend: the same letter, lowered.
        ("C#", "C", "-A1"),
    ] {
        assert_eq!(
            name(from).interval_to(name(to)).to_string(),
            expected,
            "{from} to {to}"
        );
    }
}

#[test]
fn transposition_that_overflows_reports_which_part() {
    let top = pitch("B127");
    assert_eq!(
        top.transpose(Interval::MAJOR_SECOND),
        Err(Error::OutOfRange {
            quantity: Quantity::Octave
        })
    );
    let bottom = pitch("C-128");
    assert_eq!(
        bottom.transpose(-Interval::MINOR_SECOND),
        Err(Error::OutOfRange {
            quantity: Quantity::Octave
        })
    );
    // 127 sharps is the limit; an augmented unison asks for one more.
    let sharpest = format!("C{}4", "#".repeat(127));
    assert_eq!(
        pitch(&sharpest).transpose(Interval::AUGMENTED_UNISON),
        Err(Error::OutOfRange {
            quantity: Quantity::Accidental
        })
    );
    assert_eq!(
        pitch(&sharpest)
            .name()
            .transpose(Interval::AUGMENTED_UNISON),
        Err(Error::OutOfRange {
            quantity: Quantity::Accidental
        })
    );
}

#[test]
fn only_the_qualities_a_number_takes_are_accepted() {
    use IntervalQuality::{Augmented, Diminished, Major, Minor, Perfect};
    for number in [1, 4, 5, 8, 11, 12, 15] {
        assert!(Interval::new(Perfect, number).is_ok(), "P{number}");
        for quality in [Major, Minor] {
            assert_eq!(
                Interval::new(quality, number),
                Err(Error::InvalidInterval { quality, number })
            );
        }
    }
    for number in [2, 3, 6, 7, 9, 10, 13, 14] {
        assert!(Interval::new(Major, number).is_ok(), "M{number}");
        assert!(Interval::new(Minor, number).is_ok(), "m{number}");
        assert!(Interval::new(Perfect, number).is_err(), "P{number}");
    }
    assert!(Interval::new(Perfect, 0).is_err());
    assert!(Interval::new(Augmented(0), 4).is_err());
    assert!(Interval::new(Diminished(0), 5).is_err());
    // A unison cannot be narrower than nothing.
    assert!(Interval::new(Diminished(1), 1).is_err());
    assert!(Interval::new(Diminished(1), 8).is_ok());
}

#[test]
fn diminished_and_augmented_measure_from_the_right_reference() {
    use IntervalQuality::{Augmented, Diminished};
    let semitones = |quality, number| Interval::new(quality, number).map(Interval::semitones);
    // Perfect intervals diminish from perfect, the others from minor.
    assert_eq!(semitones(Diminished(1), 5), Ok(6));
    assert_eq!(semitones(Diminished(1), 7), Ok(9));
    assert_eq!(semitones(Diminished(2), 7), Ok(8));
    assert_eq!(semitones(Diminished(1), 3), Ok(2));
    assert_eq!(semitones(Augmented(1), 5), Ok(8));
    assert_eq!(semitones(Augmented(2), 3), Ok(6));
    // A deeply diminished second runs backwards in semitones but still
    // climbs a letter, so it stays an ascending second.
    let odd = Interval::new(Diminished(3), 2).expect("valid");
    assert_eq!((odd.steps(), odd.semitones()), (1, -2));
    assert_eq!(odd.direction(), Direction::Ascending);
    assert_eq!(odd.to_string(), "ddd2");
}

#[test]
fn quality_and_number_ignore_direction() {
    let down = -Interval::MINOR_SIXTH;
    assert_eq!(down.quality(), IntervalQuality::Minor);
    assert_eq!(down.number(), 6);
    assert_eq!(down.direction(), Direction::Descending);
    assert!(down.is_descending());
    assert_eq!(down.abs(), Interval::MINOR_SIXTH);
    assert_eq!(Interval::MINOR_SIXTH.abs(), Interval::MINOR_SIXTH);
    assert_eq!(Interval::PERFECT_UNISON.direction(), Direction::Level);
    assert_eq!(-Interval::PERFECT_UNISON, Interval::PERFECT_UNISON);
    assert_eq!(Interval::AUGMENTED_UNISON.direction(), Direction::Ascending);
    assert_eq!(
        (-Interval::AUGMENTED_UNISON).direction(),
        Direction::Descending
    );
}

#[test]
fn inversion_swaps_what_the_textbook_says_it_swaps() {
    for (from, to) in [
        ("P1", "P8"),
        ("m2", "M7"),
        ("M2", "m7"),
        ("m3", "M6"),
        ("M3", "m6"),
        ("P4", "P5"),
        ("A4", "d5"),
        ("A1", "d8"),
        ("A2", "d7"),
        ("AA4", "dd5"),
    ] {
        assert_eq!(interval(from).invert(), interval(to), "{from}");
        assert_eq!(interval(to).invert(), interval(from), "{to}");
    }
    // The number of an interval and of its inversion add up to nine.
    for (text, _, _) in &TABLE[..19] {
        let simple = interval(text);
        assert_eq!(simple.number() + simple.invert().number(), 9, "{text}");
    }
    // Compound intervals reduce first; direction is kept.
    assert_eq!(interval("M9").invert(), interval("m7"));
    assert_eq!(interval("-M3").invert(), interval("-m6"));
}

#[test]
fn compound_intervals_reduce_to_their_simple_forms() {
    for (compound, simple) in [
        ("m9", "m2"),
        ("M10", "M3"),
        ("P11", "P4"),
        ("A11", "A4"),
        ("M13", "M6"),
        ("P15", "P8"),
        ("M16", "M2"),
        ("P22", "P8"),
        ("-M9", "-M2"),
    ] {
        let compound = interval(compound);
        assert!(compound.is_compound());
        assert_eq!(compound.simple(), interval(simple));
    }
    for (text, _, _) in &TABLE[..19] {
        let simple = interval(text);
        assert!(!simple.is_compound(), "{text}");
        assert_eq!(simple.simple(), simple);
    }
}

#[test]
fn interval_class_folds_octaves_inversions_and_spelling() {
    for (text, class) in [
        ("P1", 0),
        ("m2", 1),
        ("M7", 1),
        ("M2", 2),
        ("m7", 2),
        ("m3", 3),
        ("A2", 3),
        ("M6", 3),
        ("M3", 4),
        ("P4", 5),
        ("P5", 5),
        ("A4", 6),
        ("d5", 6),
        ("P8", 0),
        ("m9", 1),
        ("-m2", 1),
        ("-P5", 5),
    ] {
        assert_eq!(interval(text).interval_class(), class, "{text}");
    }
    assert!(Interval::AUGMENTED_FOURTH.is_tritone());
    assert!(Interval::DIMINISHED_FIFTH.is_tritone());
    assert!(Interval::AUGMENTED_ELEVENTH.is_tritone());
    assert!(!Interval::PERFECT_FIFTH.is_tritone());
}

#[test]
fn consonance_follows_the_spelling_not_the_sound() {
    for (text, class) in [
        ("P1", Consonance::Perfect),
        ("P5", Consonance::Perfect),
        ("P8", Consonance::Perfect),
        ("P4", Consonance::Perfect),
        ("P12", Consonance::Perfect),
        ("m3", Consonance::Imperfect),
        ("M3", Consonance::Imperfect),
        ("m6", Consonance::Imperfect),
        ("M6", Consonance::Imperfect),
        ("M10", Consonance::Imperfect),
        ("-m6", Consonance::Imperfect),
        ("M2", Consonance::Dissonant),
        ("m7", Consonance::Dissonant),
        ("A4", Consonance::Dissonant),
        // Sounds like a minor third, is written as a dissonance.
        ("A2", Consonance::Dissonant),
        ("d4", Consonance::Dissonant),
        ("A5", Consonance::Dissonant),
    ] {
        assert_eq!(interval(text).consonance(), class, "{text}");
    }
}

#[test]
fn intervals_add_and_subtract_as_stacked_spans() {
    assert_eq!(
        Interval::MAJOR_THIRD + Interval::MINOR_THIRD,
        Interval::PERFECT_FIFTH
    );
    assert_eq!(
        Interval::MAJOR_THIRD + Interval::MAJOR_THIRD,
        Interval::AUGMENTED_FIFTH
    );
    assert_eq!(
        Interval::MINOR_THIRD + Interval::MINOR_THIRD,
        Interval::DIMINISHED_FIFTH
    );
    assert_eq!(
        Interval::PERFECT_OCTAVE - Interval::PERFECT_FIFTH,
        Interval::PERFECT_FOURTH
    );
    assert_eq!(
        Interval::PERFECT_FIFTH + Interval::PERFECT_FIFTH,
        Interval::MAJOR_NINTH
    );
    assert_eq!(
        Interval::MAJOR_SECOND - Interval::MAJOR_THIRD,
        -Interval::MAJOR_SECOND
    );
}

#[test]
fn the_range_is_stated_on_the_name_of_the_interval() {
    use IntervalQuality::{Augmented, Diminished, Major, Perfect};
    let out_of_range = Err(Error::OutOfRange {
        quantity: Quantity::Interval,
    });
    // 1024 octaves is the widest span.
    let widest = Interval::new(Perfect, 7 * 1024 + 1).expect("at the limit");
    assert_eq!(widest.steps(), Interval::MAX_STEPS);
    assert_eq!(widest.semitones(), 12 * 1024);
    assert_eq!(Interval::new(Major, 7 * 1024 + 2), out_of_range);
    // 1024 times augmented or diminished is the furthest quality.
    assert!(Interval::new(Augmented(Interval::MAX_DEGREE), 4).is_ok());
    assert!(Interval::new(Diminished(Interval::MAX_DEGREE), 3).is_ok());
    assert_eq!(Interval::new(Augmented(1025), 4), out_of_range);
    assert_eq!(Interval::new(Diminished(1025), 3), out_of_range);
    assert_eq!(Interval::new(Augmented(u16::MAX), 4), out_of_range);
    // The native form is held to the same range.
    assert_eq!(
        Interval::from_steps_and_semitones(7169, 12289),
        out_of_range
    );
    assert_eq!(Interval::from_steps_and_semitones(0, 1025), out_of_range);
    assert_eq!(Interval::from_steps_and_semitones(0, -1025), out_of_range);
    assert_eq!(Interval::from_steps_and_semitones(2, 30000), out_of_range);
    for extreme in [i32::MIN, i32::MAX] {
        assert_eq!(Interval::from_steps_and_semitones(extreme, 0), out_of_range);
        assert_eq!(Interval::from_steps_and_semitones(0, extreme), out_of_range);
        assert_eq!(
            Interval::from_steps_and_semitones(extreme, extreme),
            out_of_range
        );
    }
}

#[test]
fn arithmetic_at_the_limit_is_checked() {
    let widest = Interval::new(IntervalQuality::Perfect, 7 * 1024 + 1).expect("at the limit");
    assert_eq!(widest.checked_add(Interval::MINOR_SECOND), None);
    assert_eq!((-widest).checked_sub(Interval::MINOR_SECOND), None);
    assert_eq!(widest.checked_sub(widest), Some(Interval::PERFECT_UNISON));
    assert_eq!(
        widest
            .checked_sub(Interval::PERFECT_OCTAVE)
            .map(Interval::number),
        Some(7 * 1023 + 1)
    );
    // The widest interval still reduces and inverts without leaving the range.
    assert_eq!(widest.simple(), Interval::PERFECT_OCTAVE);
    assert_eq!(widest.invert(), Interval::PERFECT_UNISON);
}

#[test]
#[should_panic(expected = "interval sum out of range")]
fn the_plus_operator_panics_past_the_limit_as_documented() {
    let widest = Interval::new(IntervalQuality::Perfect, 7 * 1024 + 1).expect("at the limit");
    let _ = widest + Interval::MAJOR_SECOND;
}

#[test]
fn the_native_form_names_any_interval() {
    let odd = Interval::from_steps_and_semitones(2, 6).expect("in range");
    assert_eq!(odd.quality(), IntervalQuality::Augmented(2));
    assert_eq!(odd.to_string(), "AA3");
    // A span of many letters and hardly any sound: a deeply diminished
    // interval, which still has a name and rebuilds from it.
    let wide = Interval::from_steps_and_semitones(600, 10).expect("in range");
    // 600 steps are 85 octaves and a sixth: a major one would be 1029
    // semitones, a minor one 1028, and this is 1018 short of that.
    assert_eq!(wide.quality(), IntervalQuality::Diminished(1018));
    assert_eq!(Interval::new(wide.quality(), wide.number()), Ok(wide));
}

#[test]
fn display_honours_width_fill_and_alignment() {
    assert_eq!(format!("[{:>5}]", interval("-m3")), "[  -m3]");
    assert_eq!(format!("[{:<5}]", interval("P5")), "[P5   ]");
    assert_eq!(format!("[{:^6}]", interval("AA4")), "[ AA4  ]");
    assert_eq!(format!("[{:*>4}]", interval("M13")), "[*M13]");
    assert_eq!(format!("[{:5}]", pitch("C#4")), "[C#4  ]");
    assert_eq!(format!("[{:>#6}]", pitch("Bbb-1")), "[  B𝄫-1]");
    assert_eq!(format!("[{:>4}]", name("F#")), "[  F#]");
    assert_eq!(format!("[{:1}]", pitch("C#4")), "[C#4]");
}

#[test]
fn malformed_intervals_are_refused_with_the_input() {
    for input in [
        "", "3", "M", "P3", "M5", "m1", "d1", "X3", "MM3", "mm3", "PP5", "Ad4", "M0", "M-3", "+M3",
        "--M3", "M3 ", " M3", "M3x", "p5", "a4", "D5", "M65536", "M+3", "M7170",
    ] {
        assert_eq!(
            input.parse::<Interval>(),
            Err(Error::Parse {
                expected: Notation::Interval,
                input: input.to_owned()
            }),
            "{input:?}"
        );
    }
}

#[test]
fn enharmonic_intervals_are_distinct_but_span_alike() {
    assert_ne!(Interval::AUGMENTED_SECOND, Interval::MINOR_THIRD);
    assert!(Interval::AUGMENTED_SECOND.is_enharmonic_with(Interval::MINOR_THIRD));
    assert!(!Interval::MAJOR_THIRD.is_enharmonic_with(Interval::MINOR_THIRD));
    // And they land on different names.
    let c = pitch("C4");
    assert_eq!(c.transpose(Interval::AUGMENTED_SECOND), Ok(pitch("D#4")));
    assert_eq!(c.transpose(Interval::MINOR_THIRD), Ok(pitch("Eb4")));
}
