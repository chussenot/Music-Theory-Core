//! Scales: patterns, notes, degrees, modes and identification, against
//! values from theory textbooks.

use music_theory_core::scale::{identify, Scale, ScalePattern};
use music_theory_core::{
    Error, Interval, Notation, NoteName, PitchClass, PitchClassSet, SpellingPreference,
};

fn name(text: &str) -> NoteName {
    text.parse()
        .unwrap_or_else(|error| panic!("{text}: {error}"))
}

fn scale(tonic: &str, pattern: ScalePattern) -> Scale {
    Scale::new(name(tonic), pattern).expect("a simple tonic")
}

fn notes(tonic: &str, pattern: ScalePattern) -> String {
    let notes: Vec<String> = scale(tonic, pattern)
        .notes()
        .map(|note| note.to_string())
        .collect();
    notes.join(" ")
}

fn set(names: &str) -> PitchClassSet {
    names
        .split_whitespace()
        .map(|text| name(text).pitch_class())
        .collect()
}

#[test]
fn every_built_in_pattern_is_valid_and_distinct() {
    for (index, &(label, pattern)) in ScalePattern::NAMED.iter().enumerate() {
        assert_eq!(
            ScalePattern::new(pattern.intervals()),
            Ok(pattern),
            "{label}"
        );
        assert_eq!(pattern.name(), Some(label));
        assert_eq!(ScalePattern::from_name(label), Some(pattern));
        assert_eq!(pattern.to_string(), label);
        assert_eq!(pattern.pitch_class_set().len(), pattern.len());
        for &(other_label, other) in &ScalePattern::NAMED[..index] {
            assert_ne!(pattern, other, "{label} and {other_label}");
        }
    }
}

#[test]
fn scales_are_spelled_with_one_letter_per_degree() {
    for (tonic, pattern, expected) in [
        ("C", ScalePattern::MAJOR, "C D E F G A B"),
        ("G", ScalePattern::MAJOR, "G A B C D E F#"),
        ("F", ScalePattern::MAJOR, "F G A Bb C D E"),
        ("F#", ScalePattern::MAJOR, "F# G# A# B C# D# E#"),
        ("Gb", ScalePattern::MAJOR, "Gb Ab Bb Cb Db Eb F"),
        ("C#", ScalePattern::MAJOR, "C# D# E# F# G# A# B#"),
        ("Cb", ScalePattern::MAJOR, "Cb Db Eb Fb Gb Ab Bb"),
        ("A", ScalePattern::NATURAL_MINOR, "A B C D E F G"),
        ("C", ScalePattern::NATURAL_MINOR, "C D Eb F G Ab Bb"),
        ("A", ScalePattern::HARMONIC_MINOR, "A B C D E F G#"),
        ("G#", ScalePattern::HARMONIC_MINOR, "G# A# B C# D# E F##"),
        ("A", ScalePattern::MELODIC_MINOR, "A B C D E F# G#"),
        ("D", ScalePattern::DORIAN, "D E F G A B C"),
        ("E", ScalePattern::PHRYGIAN, "E F G A B C D"),
        ("F", ScalePattern::LYDIAN, "F G A B C D E"),
        ("G", ScalePattern::MIXOLYDIAN, "G A B C D E F"),
        ("B", ScalePattern::LOCRIAN, "B C D E F G A"),
        ("C", ScalePattern::MAJOR_PENTATONIC, "C D E G A"),
        ("A", ScalePattern::MINOR_PENTATONIC, "A C D E G"),
        ("A", ScalePattern::MINOR_BLUES, "A C D Eb E G"),
        ("C", ScalePattern::MAJOR_BLUES, "C D Eb E G A"),
        ("C", ScalePattern::WHOLE_TONE, "C D E F# G# Bb"),
        (
            "C",
            ScalePattern::DIMINISHED_WHOLE_HALF,
            "C D Eb F Gb Ab A B",
        ),
        (
            "C",
            ScalePattern::DIMINISHED_HALF_WHOLE,
            "C Db Eb E F# G A Bb",
        ),
        ("C", ScalePattern::CHROMATIC, "C C# D D# E F F# G G# A A# B"),
        ("C", ScalePattern::HARMONIC_MAJOR, "C D E F G Ab B"),
        ("C", ScalePattern::DOUBLE_HARMONIC, "C Db E F G Ab B"),
        ("C", ScalePattern::HUNGARIAN_MINOR, "C D Eb F# G Ab B"),
        ("E", ScalePattern::PHRYGIAN_DOMINANT, "E F G# A B C D"),
        ("F", ScalePattern::LYDIAN_DOMINANT, "F G A B C D Eb"),
        ("G", ScalePattern::ALTERED, "G Ab Bb Cb Db Eb F"),
    ] {
        assert_eq!(notes(tonic, pattern), expected, "{tonic} {pattern}");
    }
}

#[test]
fn the_major_scale_has_the_seven_church_modes() {
    let modes = [
        ScalePattern::MAJOR,
        ScalePattern::DORIAN,
        ScalePattern::PHRYGIAN,
        ScalePattern::LYDIAN,
        ScalePattern::MIXOLYDIAN,
        ScalePattern::NATURAL_MINOR,
        ScalePattern::LOCRIAN,
    ];
    for (index, mode) in modes.into_iter().enumerate() {
        assert_eq!(ScalePattern::MAJOR.mode(index + 1), Some(mode));
        assert_eq!(mode.mode_of(ScalePattern::MAJOR), Some(index + 1));
    }
    assert_eq!(ScalePattern::MAJOR.mode(0), None);
    assert_eq!(ScalePattern::MAJOR.mode(8), None);
}

#[test]
fn named_scales_that_are_modes_of_others_are_found_by_rotation() {
    assert_eq!(
        ScalePattern::MELODIC_MINOR.mode(4),
        Some(ScalePattern::LYDIAN_DOMINANT)
    );
    assert_eq!(
        ScalePattern::MELODIC_MINOR.mode(7),
        Some(ScalePattern::ALTERED)
    );
    assert_eq!(
        ScalePattern::HARMONIC_MINOR.mode(5),
        Some(ScalePattern::PHRYGIAN_DOMINANT)
    );
    assert_eq!(
        ScalePattern::MAJOR_PENTATONIC.mode(5),
        Some(ScalePattern::MINOR_PENTATONIC)
    );
    assert_eq!(
        ScalePattern::DOUBLE_HARMONIC.mode(4),
        Some(ScalePattern::HUNGARIAN_MINOR)
    );
    assert_eq!(
        ScalePattern::DIMINISHED_WHOLE_HALF
            .mode(2)
            .map(|mode| mode.pitch_class_set()),
        Some(ScalePattern::DIMINISHED_HALF_WHOLE.pitch_class_set())
    );
    assert_eq!(
        ScalePattern::DORIAN.mode_of(ScalePattern::HARMONIC_MINOR),
        None
    );
    // An unnamed mode prints as its intervals.
    let second = ScalePattern::HARMONIC_MINOR.mode(2).expect("seven modes");
    assert_eq!(second.name(), None);
    assert_eq!(second.to_string(), "P1 m2 m3 P4 d5 M6 m7");
}

#[test]
fn a_mode_of_a_scale_starts_on_that_degree() {
    let c_major = scale("C", ScalePattern::MAJOR);
    let d_dorian = c_major.mode(2).expect("seven modes");
    assert_eq!(d_dorian, scale("D", ScalePattern::DORIAN));
    assert_eq!(d_dorian.to_string(), "D dorian");
    let relative_minor = scale("Eb", ScalePattern::MAJOR)
        .mode(6)
        .expect("seven modes");
    assert_eq!(relative_minor.to_string(), "C natural minor");
    assert_eq!(c_major.mode(8), None);
}

#[test]
fn degrees_are_counted_from_one() {
    let e_major = scale("E", ScalePattern::MAJOR);
    assert_eq!(e_major.note(0), None);
    assert_eq!(e_major.note(1), Some(NoteName::E));
    assert_eq!(e_major.note(3), Some(name("G#")));
    assert_eq!(e_major.note(7), Some(name("D#")));
    assert_eq!(e_major.note(8), None);
    assert_eq!(e_major.degree_of(name("C#")), Some(6));
    // Spelling matters for a note, not for a pitch class.
    assert_eq!(e_major.degree_of(name("Db")), None);
    assert!(!e_major.contains(name("Ab")));
    assert_eq!(
        e_major.degree_of_pitch_class(name("Ab").pitch_class()),
        Some(3)
    );
    assert_eq!(
        e_major.degree_of_pitch_class(NoteName::F.pitch_class()),
        None
    );
    assert_eq!(e_major.pitch_class_set(), set("E F# G# A B C# D#"));
    assert_eq!(e_major.len(), 7);
    assert_eq!(e_major.tonic(), NoteName::E);
    assert_eq!(e_major.pattern(), ScalePattern::MAJOR);
}

#[test]
fn pitches_walk_the_scale_across_octaves() {
    let d_major = scale("D", ScalePattern::MAJOR);
    let walk = |offsets: core::ops::RangeInclusive<i32>| -> Vec<String> {
        offsets
            .map(|offset| d_major.pitch_at(4, offset).expect("in range").to_string())
            .collect()
    };
    // The octave number changes at C, not at the tonic.
    assert_eq!(
        walk(0..=7),
        ["D4", "E4", "F#4", "G4", "A4", "B4", "C#5", "D5"]
    );
    assert_eq!(
        walk(-8..=-1),
        ["C#3", "D3", "E3", "F#3", "G3", "A3", "B3", "C#4"]
    );
    assert_eq!(d_major.pitch_at(4, 14).expect("in range").to_string(), "D6");

    // A tonic below C: B major starts in octave 3 and reaches C#4.
    let b_major = scale("B", ScalePattern::MAJOR);
    assert_eq!(b_major.pitch_at(3, 1).expect("in range").to_string(), "C#4");

    assert!(d_major.pitch_at(4, i32::MAX).is_err());
    assert!(d_major.pitch_at(4, i32::MIN).is_err());
    assert!(d_major.pitch_at(127, 7).is_err());
}

#[test]
fn transposing_a_scale_moves_its_tonic() {
    let moved = scale("C", ScalePattern::LYDIAN)
        .transpose(Interval::MINOR_THIRD)
        .expect("in range");
    assert_eq!(moved.to_string(), "Eb lydian");
    assert_eq!(format!("{moved:#}"), "E♭ lydian");
    assert_eq!(format!("[{moved:>12}]"), "[   Eb lydian]");
}

#[test]
fn pattern_names_are_read_leniently_and_unknown_ones_refused() {
    assert_eq!("Harmonic Minor".parse(), Ok(ScalePattern::HARMONIC_MINOR));
    assert_eq!("whole-tone".parse(), Ok(ScalePattern::WHOLE_TONE));
    assert_eq!(
        "diminished_half_whole".parse(),
        Ok(ScalePattern::DIMINISHED_HALF_WHOLE)
    );
    assert_eq!("IONIAN".parse(), Ok(ScalePattern::MAJOR));
    assert_eq!("minor".parse(), Ok(ScalePattern::NATURAL_MINOR));
    assert_eq!("blues".parse(), Ok(ScalePattern::MINOR_BLUES));
    for input in ["", "majr", "major ", "bebop"] {
        assert_eq!(
            input.parse::<ScalePattern>(),
            Err(Error::Parse {
                expected: Notation::ScalePattern,
                input: input.to_owned()
            })
        );
    }
}

#[test]
fn invalid_patterns_are_refused() {
    use Interval as I;
    let invalid: [&[Interval]; 7] = [
        &[],
        // Does not start on the tonic.
        &[I::MAJOR_SECOND, I::MAJOR_THIRD],
        // Not rising.
        &[I::PERFECT_UNISON, I::MAJOR_THIRD, I::MAJOR_SECOND],
        // The same sound twice.
        &[I::PERFECT_UNISON, I::AUGMENTED_FOURTH, I::DIMINISHED_FIFTH],
        // Rising in sound but falling in letter.
        &[
            I::PERFECT_UNISON,
            I::DIMINISHED_FIFTH,
            I::AUGMENTED_FOURTH
                .checked_add(I::AUGMENTED_UNISON)
                .expect("small"),
        ],
        // Reaches the octave.
        &[I::PERFECT_UNISON, I::PERFECT_FIFTH, I::PERFECT_OCTAVE],
        &[I::PERFECT_UNISON, I::MAJOR_NINTH],
    ];
    for intervals in invalid {
        assert_eq!(
            ScalePattern::new(intervals),
            Err(Error::InvalidScalePattern),
            "{intervals:?}"
        );
    }
    let thirteen = [I::PERFECT_UNISON; 13];
    assert_eq!(
        ScalePattern::new(&thirteen),
        Err(Error::InvalidScalePattern)
    );
    assert_eq!(
        ScalePattern::new(&[I::PERFECT_UNISON]).map(ScalePattern::len),
        Ok(1)
    );
}

#[test]
fn notes_that_fill_a_scale_identify_it_and_its_modes() {
    let candidates = identify(set("C D E F G A B"));
    let complete: Vec<String> = candidates
        .iter()
        .filter(|candidate| candidate.unused == 0)
        .map(|candidate| {
            candidate
                .scale(SpellingPreference::Sharps)
                .expect("simple")
                .to_string()
        })
        .collect();
    assert_eq!(
        complete,
        [
            "C major",
            "A natural minor",
            "D dorian",
            "E phrygian",
            "F lydian",
            "G mixolydian",
            "B locrian"
        ]
    );
    // Everything after is a larger scale: the chromatic, on every tonic.
    assert!(candidates[7..]
        .iter()
        .all(|candidate| candidate.pattern == ScalePattern::CHROMATIC));
    assert_eq!(candidates.len(), 7 + 12);
}

#[test]
fn fewer_notes_leave_more_scales_possible() {
    // A minor triad with a major seventh points at the minors with a
    // raised seventh first.
    let candidates = identify(set("A C E G#"));
    let best = candidates[0];
    assert_eq!(best.unused, 3);
    let top: Vec<(PitchClass, ScalePattern)> = candidates
        .iter()
        .take_while(|candidate| candidate.unused == 3)
        .map(|candidate| (candidate.tonic, candidate.pattern))
        .collect();
    let a = NoteName::A.pitch_class();
    assert!(top.contains(&(a, ScalePattern::HARMONIC_MINOR)));
    assert!(top.contains(&(a, ScalePattern::MELODIC_MINOR)));
    assert!(!top.contains(&(a, ScalePattern::NATURAL_MINOR)));

    // No notes: every scale on every tonic. All twelve: only the
    // chromatic.
    assert_eq!(
        identify(PitchClassSet::EMPTY).len(),
        ScalePattern::NAMED.len() * 12
    );
    let all = identify(PitchClassSet::CHROMATIC);
    assert_eq!(all.len(), 12);
    assert!(all
        .iter()
        .all(|candidate| candidate.pattern == ScalePattern::CHROMATIC));
}

#[test]
fn an_identified_scale_is_spelled_by_preference() {
    let candidates = identify(set("Gb Ab Bb Cb Db Eb F"));
    assert_eq!(candidates[0].pattern, ScalePattern::MAJOR);
    let flats = candidates[0]
        .scale(SpellingPreference::Flats)
        .expect("simple");
    assert_eq!(flats.to_string(), "Gb major");
    let sharps = candidates[0]
        .scale(SpellingPreference::Sharps)
        .expect("simple");
    assert_eq!(sharps.to_string(), "F# major");
    assert_eq!(flats.pitch_class_set(), sharps.pitch_class_set());
}
