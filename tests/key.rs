//! Keys, signatures, degrees and spelling by key, against the tables
//! every theory book prints.

use std::mem::size_of;

use music_theory_core::key::{Degree, Key, KeySignature, Mode};
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::{
    Accidental, Error, Interval, Notation, NoteLetter, NoteName, PitchClass, Quantity,
};

fn key(text: &str) -> Key {
    text.parse().expect("a key")
}

fn name(text: &str) -> NoteName {
    text.parse().expect("a note name")
}

fn altered(key: Key) -> String {
    let notes: Vec<String> = key.signature().altered().map(|n| n.to_string()).collect();
    notes.join(" ")
}

#[test]
fn value_types_stay_small() {
    assert_eq!(size_of::<Key>(), 3);
    assert_eq!(size_of::<Degree>(), 2);
    assert_eq!(size_of::<KeySignature>(), 2);
}

#[test]
fn the_fifteen_major_signatures() {
    let expected = [
        ("Cb", -7, "Bb Eb Ab Db Gb Cb Fb"),
        ("Gb", -6, "Bb Eb Ab Db Gb Cb"),
        ("Db", -5, "Bb Eb Ab Db Gb"),
        ("Ab", -4, "Bb Eb Ab Db"),
        ("Eb", -3, "Bb Eb Ab"),
        ("Bb", -2, "Bb Eb"),
        ("F", -1, "Bb"),
        ("C", 0, ""),
        ("G", 1, "F#"),
        ("D", 2, "F# C#"),
        ("A", 3, "F# C# G#"),
        ("E", 4, "F# C# G# D#"),
        ("B", 5, "F# C# G# D# A#"),
        ("F#", 6, "F# C# G# D# A# E#"),
        ("C#", 7, "F# C# G# D# A# E# B#"),
    ];
    for (tonic, fifths, notes) in expected {
        let key = Key::major(name(tonic)).expect("a key");
        assert_eq!(key.signature().fifths(), fifths, "{key}");
        assert_eq!(altered(key), notes, "{key}");
        assert!(key.is_conventional());
    }
}

#[test]
fn the_fifteen_minor_signatures() {
    let expected = [
        ("Ab", -7),
        ("Eb", -6),
        ("Bb", -5),
        ("F", -4),
        ("C", -3),
        ("G", -2),
        ("D", -1),
        ("A", 0),
        ("E", 1),
        ("B", 2),
        ("F#", 3),
        ("C#", 4),
        ("G#", 5),
        ("D#", 6),
        ("A#", 7),
    ];
    for (tonic, fifths) in expected {
        let key = Key::minor(name(tonic)).expect("a key");
        assert_eq!(key.signature().fifths(), fifths, "{key}");
        // A minor key is written with the signature of its relative major.
        assert_eq!(key.signature(), key.relative().expect("a key").signature());
    }
}

#[test]
fn the_conventional_keys_are_the_thirty_with_at_most_seven_accidentals() {
    assert_eq!(Key::CONVENTIONAL.len(), 30);
    for (index, &key) in Key::CONVENTIONAL.iter().enumerate() {
        assert!(key.is_conventional(), "{key}");
        assert_eq!(Key::new(key.tonic(), key.mode()), Ok(key));
        let expected = i32::try_from(index % 15).expect("small") - 7;
        assert_eq!(key.signature().fifths(), expected, "{key}");
        let mode = if index < 15 { Mode::Major } else { Mode::Minor };
        assert_eq!(key.mode(), mode);
        assert!(!Key::CONVENTIONAL[..index].contains(&key));
    }
}

#[test]
fn a_signature_counts_and_names_its_accidentals() {
    let two_sharps = KeySignature::new(2).expect("in range");
    assert_eq!((two_sharps.sharps(), two_sharps.flats()), (2, 0));
    assert_eq!(two_sharps.accidental_of(NoteLetter::F), Accidental::SHARP);
    assert_eq!(two_sharps.accidental_of(NoteLetter::G), Accidental::NATURAL);
    assert_eq!(two_sharps.note(NoteLetter::C), NoteName::C_SHARP);
    assert_eq!(two_sharps.to_string(), "2 sharps");

    let three_flats = KeySignature::new(-3).expect("in range");
    assert_eq!((three_flats.sharps(), three_flats.flats()), (0, 3));
    assert_eq!(three_flats.note(NoteLetter::A), NoteName::A_FLAT);
    assert_eq!(three_flats.note(NoteLetter::D), NoteName::D);
    assert_eq!(three_flats.to_string(), "3 flats");

    assert_eq!(
        KeySignature::new(0).expect("in range").to_string(),
        "no sharps or flats"
    );
    assert_eq!(
        KeySignature::new(1).expect("in range").to_string(),
        "1 sharp"
    );
    assert_eq!(
        KeySignature::new(-1).expect("in range").to_string(),
        "1 flat"
    );
    assert_eq!(
        format!("[{:>9}]", KeySignature::new(-1).expect("in range")),
        "[   1 flat]"
    );
}

#[test]
fn theoretical_keys_exist_with_double_accidentals() {
    let g_sharp = key("G# major");
    assert!(!g_sharp.is_conventional());
    assert_eq!(g_sharp.signature().fifths(), 8);
    assert_eq!(g_sharp.signature().sharps(), 8);
    assert_eq!(
        g_sharp.signature().accidental_of(NoteLetter::F),
        Accidental::DOUBLE_SHARP
    );
    assert_eq!(altered(g_sharp), "F## C# G# D# A# E# B#");
    let notes: Vec<String> = g_sharp.scale().notes().map(|n| n.to_string()).collect();
    assert_eq!(notes, ["G#", "A#", "B#", "C#", "D#", "E#", "F##"]);

    assert_eq!(g_sharp.simplest_enharmonic(), Ok(key("Ab major")));
    assert_eq!(key("Fb major").simplest_enharmonic(), Ok(key("E major")));
    assert_eq!(key("D# major").simplest_enharmonic(), Ok(key("Eb major")));
    assert_eq!(key("Ab minor").simplest_enharmonic(), Ok(key("G# minor")));
    assert_eq!(key("C# major").simplest_enharmonic(), Ok(key("Db major")));
    // Six sharps and six flats are equally simple: neither moves.
    assert_eq!(key("F# major").simplest_enharmonic(), Ok(key("F# major")));
    assert_eq!(key("Gb major").simplest_enharmonic(), Ok(key("Gb major")));
    assert_eq!(key("D minor").simplest_enharmonic(), Ok(key("D minor")));
}

#[test]
fn signatures_have_limits_and_keys_too() {
    assert!(KeySignature::new(889).is_ok());
    assert_eq!(
        KeySignature::new(890),
        Err(Error::OutOfRange {
            quantity: Quantity::KeySignature
        })
    );
    assert!(KeySignature::new(-890).is_err());
    let extreme = KeySignature::new(889).expect("in range");
    assert_eq!(extreme.accidental_of(NoteLetter::F), Accidental::new(127));
    assert_eq!(extreme.accidental_of(NoteLetter::B), Accidental::new(127));
    let extreme = KeySignature::new(-889).expect("in range");
    assert_eq!(extreme.accidental_of(NoteLetter::F), Accidental::new(-127));

    // A tonic with 127 sharps has a scale that cannot be named.
    let tonic = NoteName::new(NoteLetter::B, Accidental::new(127));
    assert_eq!(
        Key::major(tonic),
        Err(Error::OutOfRange {
            quantity: Quantity::Accidental
        })
    );
}

#[test]
fn related_keys() {
    assert_eq!(key("C major").relative(), Ok(key("A minor")));
    assert_eq!(key("A minor").relative(), Ok(key("C major")));
    assert_eq!(key("Gb major").relative(), Ok(key("Eb minor")));
    assert_eq!(key("C# minor").relative(), Ok(key("E major")));

    assert_eq!(key("C major").parallel(), Ok(key("C minor")));
    assert_eq!(key("F# minor").parallel(), Ok(key("F# major")));

    assert_eq!(key("C major").dominant(), Ok(key("G major")));
    assert_eq!(key("C major").subdominant(), Ok(key("F major")));
    assert_eq!(key("B minor").dominant(), Ok(key("F# minor")));
    assert_eq!(key("F minor").subdominant(), Ok(key("Bb minor")));

    assert_eq!(
        key("D major").transpose(Interval::MINOR_THIRD),
        Ok(key("F major"))
    );
    assert_eq!(
        key("D minor").transpose(-Interval::MAJOR_SECOND),
        Ok(key("C minor"))
    );
}

#[test]
fn distances_along_the_line_and_round_the_circle() {
    let c = key("C major");
    assert_eq!(c.fifths_to(key("A major")), 3);
    assert_eq!(c.fifths_to(key("Eb major")), -3);
    assert_eq!(c.fifths_to(key("C minor")), -3);
    assert_eq!(key("F# major").fifths_to(key("Gb major")), -12);

    assert_eq!(c.circle_distance(c), 0);
    assert_eq!(c.circle_distance(key("E minor")), 1);
    assert_eq!(c.circle_distance(key("F major")), 1);
    assert_eq!(c.circle_distance(key("C minor")), 3);
    assert_eq!(c.circle_distance(key("B major")), 5);
    assert_eq!(c.circle_distance(key("Cb major")), 5);
    assert_eq!(key("F# major").circle_distance(key("Gb major")), 0);
    for &a in Key::CONVENTIONAL {
        for &b in Key::CONVENTIONAL {
            assert_eq!(a.circle_distance(b), b.circle_distance(a));
            assert!(a.circle_distance(b) <= 6);
        }
    }
}

#[test]
fn enharmonic_keys_are_distinct_keys() {
    let f_sharp = key("F# major");
    let g_flat = key("Gb major");
    assert_ne!(f_sharp, g_flat);
    assert!(f_sharp.is_enharmonic_with(g_flat));
    assert!(!f_sharp.is_enharmonic_with(key("F# minor")));
    assert_eq!(f_sharp.pitch_class_set(), g_flat.pitch_class_set());
    assert!(f_sharp.contains(name("E#")));
    assert!(!f_sharp.contains(name("F")));
    assert!(g_flat.contains(name("F")));
}

#[test]
fn degrees_are_measured_against_the_major_scale() {
    let c_minor = key("C minor");
    let degrees: Vec<String> = c_minor
        .scale()
        .notes()
        .map(|note| c_minor.degree_of(note).expect("a degree").to_string())
        .collect();
    assert_eq!(degrees, ["1", "2", "b3", "4", "5", "b6", "b7"]);

    let e_major = key("E major");
    assert_eq!(e_major.note_at(Degree::III), Ok(name("G#")));
    assert_eq!(
        e_major.note_at("b3".parse().expect("a degree")),
        Ok(name("G"))
    );
    assert_eq!(
        e_major.note_at("#4".parse().expect("a degree")),
        Ok(name("A#"))
    );
    assert_eq!(
        e_major.note_at("b7".parse().expect("a degree")),
        Ok(name("D"))
    );
    assert_eq!(
        e_major.note_at("bb7".parse().expect("a degree")),
        Ok(name("Db"))
    );
    assert_eq!(
        e_major.degree_of(name("Fx")).expect("a degree").to_string(),
        "#2"
    );
    assert_eq!(
        key("C major")
            .degree_of(name("Cb"))
            .expect("a degree")
            .to_string(),
        "b1"
    );
    assert_eq!(
        key("C major")
            .degree_of(name("B#"))
            .expect("a degree")
            .to_string(),
        "#7"
    );

    assert_eq!(Degree::V.interval(), Ok(Interval::PERFECT_FIFTH));
    assert_eq!(
        Degree::IV.with_alteration(Accidental::SHARP).interval(),
        Ok(Interval::AUGMENTED_FOURTH)
    );
    assert!(Degree::I.is_natural());
    assert_eq!(Degree::VII.number(), 7);
}

#[test]
fn degrees_are_read_and_written() {
    for text in ["1", "b3", "#4", "bb7", "7"] {
        let degree: Degree = text.parse().expect("a degree");
        assert_eq!(degree.to_string(), text);
    }
    let flat_six: Degree = "♭6".parse().expect("a degree");
    assert_eq!(flat_six.to_string(), "b6");
    assert_eq!(format!("{flat_six:#}"), "♭6");
    assert_eq!(format!("[{flat_six:>4}]"), "[  b6]");
    for text in ["", "0", "8", "b", "3b", "12", "x", " 3"] {
        assert_eq!(
            text.parse::<Degree>(),
            Err(Error::Parse {
                expected: Notation::Degree,
                input: text.to_owned()
            }),
            "{text:?}"
        );
    }
    assert_eq!(
        Degree::new(0, Accidental::NATURAL),
        Err(Error::OutOfRange {
            quantity: Quantity::Degree
        })
    );
    assert!(Degree::new(8, Accidental::NATURAL).is_err());
}

#[test]
fn a_key_spells_its_own_notes_as_its_scale_does() {
    for &key in Key::CONVENTIONAL {
        for note in key.scale().notes() {
            assert_eq!(key.spell(note.pitch_class()), Ok(note), "{key}");
        }
    }
}

#[test]
fn a_key_spells_chromatic_notes_as_alterations() {
    let spell = |key: Key| -> String {
        let names: Vec<String> = PitchClass::ALL
            .iter()
            .map(|&class| key.spell(class).expect("a name").to_string())
            .collect();
        names.join(" ")
    };
    assert_eq!(spell(key("C major")), "C Db D Eb E F F# G Ab A Bb B");
    assert_eq!(spell(key("C minor")), "C Db D Eb E F F# G Ab A Bb B");
    assert_eq!(spell(key("A minor")), "C C# D D# E F F# G G# A Bb B");
    assert_eq!(spell(key("D major")), "C C# D Eb E F F# G G# A Bb B");
    assert_eq!(spell(key("Bb major")), "C Db D Eb E F Gb G Ab A Bb Cb");
    assert_eq!(spell(key("F# major")), "B# C# D D# E E# F# G G# A A# B");
    assert_eq!(
        spell(key("Gb major")),
        "C Db Ebb Eb Fb F Gb Abb Ab Bbb Bb Cb"
    );

    // The names are those of the degrees 1 b2 2 b3 3 4 #4 5 b6 6 b7 7.
    for &key in Key::CONVENTIONAL {
        let degrees: Vec<String> = (0..12)
            .map(|semitones| {
                let class = key.tonic().pitch_class().transpose(semitones);
                let note = key.spell(class).expect("a name");
                key.degree_of(note).expect("a degree").to_string()
            })
            .collect();
        assert_eq!(degrees.join(" "), "1 b2 2 b3 3 4 #4 5 b6 6 b7 7", "{key}");
    }
}

#[test]
fn a_key_spells_pitches_in_the_octave_they_sound_in() {
    let pitch = |number: u8| {
        MidiNote::new(number)
            .expect("a note")
            .to_pitch(OctaveConvention::MIDDLE_C4)
            .expect("a pitch")
    };
    let spelled = |key: Key, number: u8| key.spell_pitch(pitch(number)).expect("a pitch");
    assert_eq!(spelled(key("C major"), 60).to_string(), "C4");
    assert_eq!(spelled(key("Eb major"), 68).to_string(), "Ab4");
    assert_eq!(spelled(key("E major"), 68).to_string(), "G#4");
    // B sharp and C flat are written in the octave next to the one they
    // sound in.
    assert_eq!(spelled(key("C# major"), 60).to_string(), "B#3");
    assert_eq!(spelled(key("Gb major"), 59).to_string(), "Cb4");
    for &key in Key::CONVENTIONAL {
        for number in 0..=127 {
            assert_eq!(spelled(key, number).to_absolute(), pitch(number), "{key}");
        }
    }
}

#[test]
fn keys_are_read_and_written() {
    assert_eq!(key("Eb major").to_string(), "Eb major");
    assert_eq!(format!("{:#}", key("Eb major")), "E♭ major");
    assert_eq!(format!("[{:<10}]", key("F# minor")), "[F# minor  ]");
    assert_eq!(Mode::Minor.to_string(), "minor");
    assert_eq!(format!("[{:>7}]", Mode::Major), "[  major]");
    assert_eq!(Mode::Major.other(), Mode::Minor);

    for (text, expected) in [
        ("C", "C major"),
        ("Bb", "Bb major"),
        ("C major", "C major"),
        ("C Major", "C major"),
        ("C maj", "C major"),
        ("Cmaj", "C major"),
        ("CM", "C major"),
        ("C minor", "C minor"),
        ("C min", "C minor"),
        ("Cmin", "C minor"),
        ("Cm", "C minor"),
        ("F#m", "F# minor"),
        ("B♭ minor", "Bb minor"),
    ] {
        assert_eq!(key(text).to_string(), expected, "{text:?}");
    }
    for text in [
        "", "H major", "C  major", "C dorian", "C major ", "C ", "major",
    ] {
        assert_eq!(
            text.parse::<Key>(),
            Err(Error::Parse {
                expected: Notation::Key,
                input: text.to_owned()
            }),
            "{text:?}"
        );
    }
}
