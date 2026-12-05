//! Note names, spelled pitches, pitch classes and absolute pitches.

use music_theory_core::{
    AbsolutePitch, Accidental, Error, Notation, NoteLetter, NoteName, PitchClass, Quantity,
    SpelledPitch, SpellingPreference,
};

fn pitch(s: &str) -> SpelledPitch {
    s.parse().unwrap_or_else(|error| panic!("{s}: {error}"))
}

fn name(s: &str) -> NoteName {
    s.parse().unwrap_or_else(|error| panic!("{s}: {error}"))
}

#[test]
fn the_types_stay_small_and_copy() {
    fn assert_copy<T: Copy + Send + Sync + 'static>() {}
    assert_copy::<NoteName>();
    assert_copy::<SpelledPitch>();
    assert_copy::<PitchClass>();
    assert_copy::<AbsolutePitch>();
    assert_eq!(size_of::<NoteName>(), 2);
    assert_eq!(size_of::<SpelledPitch>(), 3);
    assert_eq!(size_of::<PitchClass>(), 1);
    assert_eq!(size_of::<AbsolutePitch>(), 2);
}

#[test]
fn natural_letters_sit_on_the_white_keys() {
    let semitones: Vec<u8> = NoteLetter::ALL
        .iter()
        .map(|letter| letter.natural_semitones())
        .collect();
    assert_eq!(semitones, [0, 2, 4, 5, 7, 9, 11]);
}

#[test]
fn a_letter_round_trips_through_its_index_and_its_character() {
    for letter in NoteLetter::ALL {
        assert_eq!(NoteLetter::from_index(letter.index()), Some(letter));
        assert_eq!(NoteLetter::from_char(letter.to_char()), Some(letter));
        assert_eq!(
            NoteLetter::from_char(letter.to_char().to_ascii_lowercase()),
            Some(letter)
        );
    }
    assert_eq!(NoteLetter::from_index(7), None);
    assert_eq!(NoteLetter::from_char('H'), None);
}

#[test]
fn letters_wrap_around_the_octave_in_both_directions() {
    assert_eq!(NoteLetter::B.shifted(1), NoteLetter::C);
    assert_eq!(NoteLetter::C.shifted(-1), NoteLetter::B);
    assert_eq!(NoteLetter::D.shifted(7 * 1000), NoteLetter::D);
    assert_eq!(NoteLetter::D.shifted(i32::MIN), NoteLetter::B);
    assert_eq!(NoteLetter::D.shifted(i32::MAX), NoteLetter::E);
}

#[test]
fn enharmonic_names_are_distinct_but_sound_alike() {
    for (a, b) in [
        ("C#", "Db"),
        ("E#", "F"),
        ("B#", "C"),
        ("Cb", "B"),
        ("F##", "G"),
        ("Abb", "G"),
        ("Fx", "Abb"),
    ] {
        let (a, b) = (name(a), name(b));
        assert_ne!(a, b);
        assert!(a.is_enharmonic_with(b), "{a} and {b}");
        assert_eq!(a.pitch_class(), b.pitch_class());
    }
    assert!(!name("C#").is_enharmonic_with(name("D")));
}

#[test]
fn the_octave_belongs_to_the_letter() {
    // B#3 is written in octave 3 and sounds in octave 4.
    let b_sharp = pitch("B#3");
    assert_eq!(b_sharp.octave(), 3);
    assert_eq!(b_sharp.to_absolute().octave(), 4);
    assert!(b_sharp.is_enharmonic_with(pitch("C4")));

    let c_flat = pitch("Cb4");
    assert_eq!(c_flat.octave(), 4);
    assert_eq!(c_flat.to_absolute().octave(), 3);
    assert!(c_flat.is_enharmonic_with(pitch("B3")));
}

#[test]
fn middle_c_and_concert_a_are_where_scientific_notation_puts_them() {
    assert_eq!(pitch("C4").to_absolute(), AbsolutePitch::C4);
    assert_eq!(pitch("A4").to_absolute(), AbsolutePitch::A4);
    assert_eq!(pitch("C0").semitones_from_c0(), 0);
    assert_eq!(pitch("C-1").semitones_from_c0(), -12);
    assert_eq!(AbsolutePitch::A4.semitones_from_c0(), 57);
    assert_eq!(AbsolutePitch::C4.semitones_to(AbsolutePitch::A4), 9);
}

#[test]
fn pitches_order_by_sound_then_by_staff_position() {
    let mut pitches = [
        pitch("Db4"),
        pitch("C5"),
        pitch("C#4"),
        pitch("B#3"),
        pitch("C4"),
        pitch("Dbb4"),
        pitch("B3"),
    ];
    pitches.sort();
    let sorted: Vec<String> = pitches.iter().map(ToString::to_string).collect();
    assert_eq!(sorted, ["B3", "B#3", "C4", "Dbb4", "C#4", "Db4", "C5"]);
}

#[test]
fn note_names_parse_in_ascii_and_unicode() {
    assert_eq!(name("C"), NoteName::C);
    assert_eq!(name("c"), NoteName::C);
    assert_eq!(name("bb"), NoteName::B_FLAT);
    assert_eq!(name("Bb"), NoteName::B_FLAT);
    assert_eq!(name("B♭"), NoteName::B_FLAT);
    assert_eq!(name("F♯"), NoteName::F_SHARP);
    assert_eq!(name("F♮"), NoteName::F);
    let double_sharp = NoteName::new(NoteLetter::F, Accidental::DOUBLE_SHARP);
    assert_eq!(name("F##"), double_sharp);
    assert_eq!(name("Fx"), double_sharp);
    assert_eq!(name("F𝄪"), double_sharp);
    let double_flat = NoteName::new(NoteLetter::B, Accidental::DOUBLE_FLAT);
    assert_eq!(name("Bbb"), double_flat);
    assert_eq!(name("B𝄫"), double_flat);
    assert_eq!(
        name("G###"),
        NoteName::new(NoteLetter::G, Accidental::new(3))
    );
    assert_eq!(name("Gx#"), name("G#x"));
}

#[test]
fn malformed_note_names_are_refused_with_the_input() {
    for input in [
        "", "H", "C#b", "Cb#", "C4", " C", "C ", "C♮#", "#", "Cn", "CC",
    ] {
        assert_eq!(
            input.parse::<NoteName>(),
            Err(Error::Parse {
                expected: Notation::NoteName,
                input: input.to_owned()
            }),
            "{input:?}"
        );
    }
}

#[test]
fn an_accidental_too_large_for_the_type_does_not_parse() {
    let sharps = "#".repeat(127);
    assert_eq!(
        format!("C{sharps}")
            .parse::<NoteName>()
            .map(NoteName::accidental),
        Ok(Accidental::new(127))
    );
    assert!(format!("C{sharps}#").parse::<NoteName>().is_err());
    let flats = "b".repeat(128);
    assert_eq!(
        format!("C{flats}")
            .parse::<NoteName>()
            .map(NoteName::accidental),
        Ok(Accidental::new(-128))
    );
    assert!(format!("C{flats}b").parse::<NoteName>().is_err());
}

#[test]
fn spelled_pitches_need_an_octave_and_take_a_negative_one() {
    assert_eq!(
        pitch("C#-1"),
        SpelledPitch::new(NoteLetter::C, Accidental::SHARP, -1)
    );
    assert_eq!(pitch("bb3"), NoteName::B_FLAT.in_octave(3));
    assert_eq!(pitch("G10").octave(), 10);
    for input in [
        "C", "C#", "C+4", "C4 ", "C4.0", "C--1", "C128", "C-129", "4", "C♯",
    ] {
        assert_eq!(
            input.parse::<SpelledPitch>(),
            Err(Error::Parse {
                expected: Notation::SpelledPitch,
                input: input.to_owned()
            }),
            "{input:?}"
        );
    }
}

#[test]
fn display_writes_ascii_and_the_alternate_form_writes_unicode() {
    assert_eq!(pitch("C#4").to_string(), "C#4");
    assert_eq!(format!("{:#}", pitch("C#4")), "C♯4");
    assert_eq!(format!("{:#}", pitch("Bb-1")), "B♭-1");
    assert_eq!(name("Fx").to_string(), "F##");
    assert_eq!(format!("{:#}", name("Fx")), "F𝄪");
    assert_eq!(format!("{:#}", name("G###")), "G♯𝄪");
    assert_eq!(format!("{:#}", name("Abbb")), "A♭𝄫");
    assert_eq!(format!("{:#}", name("D")), "D");
}

#[test]
fn accidentals_parse_and_format_on_their_own() {
    assert_eq!("".parse(), Ok(Accidental::NATURAL));
    assert_eq!("♮".parse(), Ok(Accidental::NATURAL));
    assert_eq!("x".parse(), Ok(Accidental::DOUBLE_SHARP));
    assert_eq!("bb".parse(), Ok(Accidental::DOUBLE_FLAT));
    assert!("#b".parse::<Accidental>().is_err());
    assert!("sharp".parse::<Accidental>().is_err());
    assert_eq!(Accidental::NATURAL.to_string(), "");
    assert_eq!(Accidental::FLAT.semitones(), -1);
    assert!(Accidental::FLAT < Accidental::NATURAL);
}

#[test]
fn a_pitch_class_wraps_and_measures_upwards() {
    assert_eq!(PitchClass::from_semitones(12).number(), 0);
    assert_eq!(PitchClass::from_semitones(-1).number(), 11);
    assert_eq!(PitchClass::from_semitones(i32::MIN).number(), 4);
    assert_eq!(PitchClass::new(11).map(PitchClass::number), Some(11));
    assert_eq!(PitchClass::new(12), None);
    let b = NoteName::B.pitch_class();
    assert_eq!(b.transpose(1), NoteName::C.pitch_class());
    assert_eq!(b.transpose(-12), b);
    assert_eq!(b.transpose(i32::MAX).number(), (11 + 7) % 12);
    assert_eq!(b.semitones_up_to(NoteName::C.pitch_class()), 1);
    assert_eq!(NoteName::C.pitch_class().semitones_up_to(b), 11);
    assert_eq!(b.to_string(), "11");
}

#[test]
fn spelling_a_pitch_class_is_the_callers_choice() {
    let sharps: Vec<String> = PitchClass::ALL
        .iter()
        .map(|class| class.spell(SpellingPreference::Sharps).to_string())
        .collect();
    let flats: Vec<String> = PitchClass::ALL
        .iter()
        .map(|class| class.spell(SpellingPreference::Flats).to_string())
        .collect();
    assert_eq!(
        sharps,
        ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]
    );
    assert_eq!(
        flats,
        ["C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B"]
    );
}

#[test]
fn respelling_simplifies_without_changing_the_sound() {
    assert_eq!(
        pitch("B#3").respell(SpellingPreference::Sharps),
        Ok(pitch("C4"))
    );
    assert_eq!(
        pitch("Cb4").respell(SpellingPreference::Flats),
        Ok(pitch("B3"))
    );
    assert_eq!(
        pitch("Fx2").respell(SpellingPreference::Flats),
        Ok(pitch("G2"))
    );
    assert_eq!(
        pitch("C#4").respell(SpellingPreference::Flats),
        Ok(pitch("Db4"))
    );
    assert_eq!(name("Dbb").respell(SpellingPreference::Sharps), NoteName::C);
}

#[test]
fn respelling_at_the_edge_of_the_octave_range_fails_cleanly() {
    let top = SpelledPitch::new(NoteLetter::B, Accidental::SHARP, 127);
    assert_eq!(
        top.respell(SpellingPreference::Sharps),
        Err(Error::OutOfRange {
            quantity: Quantity::Octave
        })
    );
}

#[test]
fn the_line_of_fifths_orders_names_by_fifths() {
    let line: Vec<String> = (-8..=12)
        .map(|position| {
            NoteName::from_fifths(position)
                .expect("in range")
                .to_string()
        })
        .collect();
    assert_eq!(
        line,
        [
            "Fb", "Cb", "Gb", "Db", "Ab", "Eb", "Bb", "F", "C", "G", "D", "A", "E", "B", "F#",
            "C#", "G#", "D#", "A#", "E#", "B#"
        ]
    );
    // Unlike the circle, the line never closes.
    assert_eq!(NoteName::F_SHARP.fifths(), 6);
    assert_eq!(NoteName::G_FLAT.fifths(), -6);
    assert!(NoteName::from_fifths(i32::MAX).is_err());
    assert!(NoteName::from_fifths(i32::MIN).is_err());
}

#[test]
fn absolute_pitches_are_bounded_and_say_so() {
    let out_of_range = Err(Error::OutOfRange {
        quantity: Quantity::AbsolutePitch,
    });
    assert_eq!(AbsolutePitch::from_semitones_from_c0(2048), out_of_range);
    assert_eq!(AbsolutePitch::from_semitones_from_c0(-2049), out_of_range);
    assert_eq!(
        AbsolutePitch::from_semitones_from_c0(i32::MAX),
        out_of_range
    );
    assert_eq!(
        AbsolutePitch::from_semitones_from_c0(2047),
        Ok(AbsolutePitch::MAX)
    );
    assert_eq!(AbsolutePitch::MAX.transpose(1), None);
    assert_eq!(AbsolutePitch::MAX.transpose(i32::MAX), None);
    assert_eq!(AbsolutePitch::MIN.transpose(-1), None);
    assert_eq!(AbsolutePitch::C4.transpose(9), Some(AbsolutePitch::A4));
    assert_eq!(
        AbsolutePitch::new(NoteName::A.pitch_class(), 4),
        Ok(AbsolutePitch::A4)
    );
    assert_eq!(
        AbsolutePitch::new(NoteName::A.pitch_class(), i32::MAX),
        out_of_range
    );
    // A negative pitch still has its class and its octave.
    let low = AbsolutePitch::from_semitones_from_c0(-1).expect("in range");
    assert_eq!(low.pitch_class(), NoteName::B.pitch_class());
    assert_eq!(low.octave(), -1);
}

#[test]
fn the_extremes_of_spelled_pitch_convert_to_absolute_pitch() {
    let highest = SpelledPitch::new(NoteLetter::B, Accidental::new(i8::MAX), i8::MAX);
    let lowest = SpelledPitch::new(NoteLetter::C, Accidental::new(i8::MIN), i8::MIN);
    assert_eq!(
        highest.to_absolute().semitones_from_c0(),
        12 * 127 + 11 + 127
    );
    assert_eq!(lowest.to_absolute().semitones_from_c0(), -12 * 128 - 128);
    assert!(lowest < highest);
}
