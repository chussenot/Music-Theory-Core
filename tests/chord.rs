//! Chords: qualities, symbols, tones, inversions and identification,
//! against values from harmony textbooks and lead-sheet practice.

use music_theory_core::chord::{identify, Chord, ChordQuality};
use music_theory_core::{
    Error, Interval, Notation, NoteName, PitchClass, PitchClassSet, SpellingPreference,
};

fn chord(symbol: &str) -> Chord {
    symbol
        .parse()
        .unwrap_or_else(|error| panic!("{symbol}: {error}"))
}

fn tones(symbol: &str) -> String {
    let tones: Vec<String> = chord(symbol).tones().map(|tone| tone.to_string()).collect();
    tones.join(" ")
}

fn set(names: &str) -> PitchClassSet {
    names
        .split_whitespace()
        .map(|name| name.parse::<NoteName>().expect("a note name").pitch_class())
        .collect()
}

fn class(name: &str) -> PitchClass {
    name.parse::<NoteName>().expect("a note name").pitch_class()
}

fn readings(names: &str, bass: Option<&str>, preference: SpellingPreference) -> Vec<String> {
    identify(set(names), bass.map(class))
        .into_iter()
        .map(|candidate| {
            candidate
                .chord(preference)
                .expect("a simple root")
                .to_string()
        })
        .collect()
}

#[test]
fn every_built_in_quality_is_valid_and_distinct() {
    for (index, &(name, quality)) in ChordQuality::NAMED.iter().enumerate() {
        assert_eq!(
            ChordQuality::new(quality.intervals()),
            Ok(quality),
            "{name}"
        );
        assert_eq!(quality.name(), Some(name));
        for &(other_name, other) in &ChordQuality::NAMED[..index] {
            assert_ne!(quality, other, "{name} and {other_name}");
            assert_ne!(name, other_name);
        }
    }
}

#[test]
fn every_built_in_quality_has_its_conventional_symbol() {
    let expected = [
        (ChordQuality::MAJOR, "C"),
        (ChordQuality::MINOR, "Cm"),
        (ChordQuality::DIMINISHED, "Cdim"),
        (ChordQuality::AUGMENTED, "Caug"),
        (ChordQuality::SUSPENDED_SECOND, "Csus2"),
        (ChordQuality::SUSPENDED_FOURTH, "Csus4"),
        (ChordQuality::POWER, "C5"),
        (ChordQuality::MAJOR_SIXTH, "C6"),
        (ChordQuality::MINOR_SIXTH, "Cm6"),
        (ChordQuality::SIX_NINE, "C6/9"),
        (ChordQuality::DOMINANT_SEVENTH, "C7"),
        (ChordQuality::MAJOR_SEVENTH, "Cmaj7"),
        (ChordQuality::MINOR_SEVENTH, "Cm7"),
        (ChordQuality::MINOR_MAJOR_SEVENTH, "Cm(maj7)"),
        (ChordQuality::HALF_DIMINISHED, "Cm7b5"),
        (ChordQuality::DIMINISHED_SEVENTH, "Cdim7"),
        (ChordQuality::AUGMENTED_SEVENTH, "C7#5"),
        (ChordQuality::AUGMENTED_MAJOR_SEVENTH, "Cmaj7#5"),
        (ChordQuality::DOMINANT_SEVENTH_SUSPENDED_FOURTH, "C7sus4"),
        (ChordQuality::ADDED_NINTH, "Cadd9"),
        (ChordQuality::MINOR_ADDED_NINTH, "Cmadd9"),
        (ChordQuality::DOMINANT_NINTH, "C9"),
        (ChordQuality::MAJOR_NINTH, "Cmaj9"),
        (ChordQuality::MINOR_NINTH, "Cm9"),
        (ChordQuality::DOMINANT_SEVENTH_FLAT_NINE, "C7b9"),
        (ChordQuality::DOMINANT_SEVENTH_SHARP_NINE, "C7#9"),
        (ChordQuality::DOMINANT_SEVENTH_SHARP_ELEVEN, "C7#11"),
        (ChordQuality::DOMINANT_SEVENTH_FLAT_THIRTEEN, "C7b13"),
        (ChordQuality::DOMINANT_ELEVENTH, "C11"),
        (ChordQuality::MINOR_ELEVENTH, "Cm11"),
        (ChordQuality::DOMINANT_THIRTEENTH, "C13"),
        (ChordQuality::MAJOR_THIRTEENTH, "Cmaj13"),
        (ChordQuality::MINOR_THIRTEENTH, "Cm13"),
    ];
    assert_eq!(
        expected.len(),
        ChordQuality::NAMED.len(),
        "every built-in quality is listed"
    );
    for (quality, symbol) in expected {
        let built = Chord::new(NoteName::C, quality).expect("on C");
        assert_eq!(built.to_string(), symbol);
        assert_eq!(chord(symbol), built);
    }
}

#[test]
fn chord_tones_are_spelled_by_their_intervals() {
    for (symbol, expected) in [
        ("C", "C E G"),
        ("E", "E G# B"),
        ("Ab", "Ab C Eb"),
        ("F#m", "F# A C#"),
        ("Bdim", "B D F"),
        ("Caug", "C E G#"),
        ("Dsus4", "D G A"),
        ("G7", "G B D F"),
        ("Bbmaj7", "Bb D F A"),
        ("C#m7", "C# E G# B"),
        ("Bm7b5", "B D F A"),
        // The diminished seventh above C is B double flat, not A.
        ("Cdim7", "C Eb Gb Bbb"),
        ("F#dim7", "F# A C Eb"),
        ("Ebm(maj7)", "Eb Gb Bb D"),
        ("D9", "D F# A C E"),
        ("A7b9", "A C# E G Bb"),
        ("E7#9", "E G# B D F##"),
        ("G13", "G B D F A C E"),
        ("Db6/9", "Db F Ab Bb Eb"),
        ("Gb7#11", "Gb Bb Db Fb C"),
    ] {
        assert_eq!(tones(symbol), expected, "{symbol}");
    }
}

#[test]
fn many_spellings_of_a_symbol_read_as_one_chord() {
    for (canonical, variants) in [
        ("C", &["CM", "Cmaj", "CMaj"][..]),
        ("Cm", &["Cmin", "C-"]),
        ("Cdim", &["C°"]),
        ("Caug", &["C+"]),
        ("Csus4", &["Csus"]),
        ("Cmaj7", &["CM7", "CMaj7", "CΔ7", "CΔ", "C△7"]),
        ("Cm7", &["Cmin7", "C-7"]),
        ("Cm(maj7)", &["CmM7", "Cmmaj7", "Cminmaj7", "C-Δ7", "CmΔ"]),
        ("Cm7b5", &["Cø", "Cø7", "Cm7(b5)", "Cmin7b5", "Cm7♭5"]),
        ("Cdim7", &["C°7"]),
        ("C7#5", &["Caug7", "C+7", "C7(#5)", "C7♯5"]),
        ("Cmaj7#5", &["C+maj7", "CaugM7"]),
        ("C6/9", &["C69", "C6add9"]),
        ("C7b9", &["C7(b9)"]),
        ("C7b9#11", &["C7(b9,#11)", "C7#11b9"]),
        ("Cadd9", &["C(add9)"]),
        ("C7no5", &["C7omit5", "C7(no5)"]),
        ("C13#11", &["C13(#11)"]),
    ] {
        for variant in variants {
            assert_eq!(chord(variant), chord(canonical), "{variant}");
            assert_eq!(chord(variant).to_string(), canonical, "{variant}");
        }
    }
}

#[test]
fn accidentals_belong_to_the_root_before_the_quality() {
    // "Bb5" is a B-flat power chord...
    assert_eq!(chord("Bb5").root(), NoteName::B_FLAT);
    assert_eq!(chord("Bb5").quality(), ChordQuality::POWER);
    // ...and B major with a lowered fifth needs parentheses, which is
    // also how it is written back.
    let altered = chord("B(b5)");
    assert_eq!(altered.root(), NoteName::B);
    assert_eq!(tones("B(b5)"), "B D# F");
    assert_eq!(altered.to_string(), "B(b5)");

    assert_eq!(chord("C#9").root(), NoteName::C_SHARP);
    assert_eq!(chord("Cb9").root(), "Cb".parse().expect("C flat"));
    assert_eq!(tones("Ebb"), "Ebb Gb Bbb");
}

#[test]
fn an_alteration_replaces_the_natural_tone() {
    // In a thirteenth chord the sharp eleven takes the eleventh's place.
    assert_eq!(tones("C13#11"), "C E G Bb D F# A");
    // "add" does not replace anything.
    assert_eq!(tones("C9addb9"), "C E G Bb Db D");
    assert_ne!(chord("C9addb9"), chord("C7b9"));
    // An altered ninth on a plain seventh adds only itself.
    assert_eq!(tones("C7#11"), "C E G Bb F#");
    assert_eq!(tones("C9#11"), "C E G Bb D F#");
}

#[test]
fn slash_chords_set_the_bass_and_nothing_else() {
    let inverted = chord("C/E");
    assert_eq!(inverted.root(), NoteName::C);
    assert_eq!(inverted.bass(), NoteName::E);
    assert_eq!(inverted.quality(), ChordQuality::MAJOR);
    assert_eq!(inverted.inversion_number(), Some(1));
    assert!(!inverted.is_root_position());

    // A bass that is not a chord tone: no inversion number, but it
    // sounds.
    let over_d = chord("C/D");
    assert_eq!(over_d.inversion_number(), None);
    assert_eq!(over_d.len(), 3);
    assert_eq!(over_d.pitch_class_set(), set("C D E G"));

    // A bass equal to the root is root position.
    assert_eq!(chord("C/C"), chord("C"));
    assert_eq!(chord("C6/9/E").quality(), ChordQuality::SIX_NINE);
    assert_eq!(chord("C6/9/E").bass(), NoteName::E);
    assert_eq!(chord("F#m7b5/A").to_string(), "F#m7b5/A");
}

#[test]
fn inversions_walk_up_the_chord_tones() {
    let seventh = chord("G7");
    let basses: Vec<String> = (0..4)
        .map(|number| {
            seventh
                .inversion(number)
                .expect("four tones")
                .bass()
                .to_string()
        })
        .collect();
    assert_eq!(basses, ["G", "B", "D", "F"]);
    assert_eq!(seventh.inversion(4), None);
    assert_eq!(seventh.inversion(2).expect("a fifth").to_string(), "G7/D");
    // Enharmonic bass: the chord spells its third B, not C flat.
    let c_flat: NoteName = "Cb".parse().expect("C flat");
    assert_eq!(seventh.with_bass(c_flat).inversion_number(), None);
}

#[test]
fn transposition_keeps_quality_and_respells_every_tone() {
    let chord_in_c = chord("Cm7b5/Gb");
    let up = chord_in_c
        .transpose(Interval::MAJOR_THIRD)
        .expect("in range");
    assert_eq!(up.to_string(), "Em7b5/Bb");
    let down = chord_in_c
        .transpose(-Interval::MINOR_SECOND)
        .expect("in range");
    assert_eq!(down.to_string(), "Bm7b5/F");
    // An augmented unison changes the accidental, not the letter.
    let sharp = chord("F7")
        .transpose(Interval::AUGMENTED_UNISON)
        .expect("in range");
    assert_eq!(sharp.to_string(), "F#7");
}

#[test]
fn chords_that_sound_alike_are_enharmonic_not_equal() {
    assert_ne!(chord("C6"), chord("Am7/C"));
    assert!(chord("C6").is_enharmonic_with(chord("Am7/C")));
    // Same notes, another bass.
    assert!(!chord("C6").is_enharmonic_with(chord("Am7")));
    assert!(chord("C#").is_enharmonic_with(chord("Db")));
    assert!(chord("Cdim7").is_enharmonic_with(chord("Ebdim7/C")));
    assert!(!chord("C").is_enharmonic_with(chord("Cm")));
    assert_eq!(
        ChordQuality::MINOR_SIXTH.pitch_class_set(),
        ChordQuality::HALF_DIMINISHED.pitch_class_set().transpose(9)
    );
}

#[test]
fn formatting_honours_unicode_and_width() {
    let symbol = chord("F#m7b5/A");
    assert_eq!(format!("{symbol:#}"), "F♯m7♭5/A");
    assert_eq!(format!("{:#}", chord("Bb7#9")), "B♭7♯9");
    assert_eq!(format!("[{symbol:<10}]"), "[F#m7b5/A  ]");
    assert_eq!(format!("[{symbol:>10}]"), "[  F#m7b5/A]");
    assert_eq!(format!("[{:^6}]", ChordQuality::MINOR_SEVENTH), "[  m7  ]");
    assert_eq!(ChordQuality::MAJOR.to_string(), "");
    assert_eq!(
        format!("{:?}", ChordQuality::MINOR),
        "ChordQuality(P1 m3 P5)"
    );
}

#[test]
fn qualities_parse_on_their_own() {
    assert_eq!("".parse(), Ok(ChordQuality::MAJOR));
    assert_eq!("m7".parse(), Ok(ChordQuality::MINOR_SEVENTH));
    assert_eq!("7b9".parse(), Ok(ChordQuality::DOMINANT_SEVENTH_FLAT_NINE));
    assert_eq!(
        "m7x".parse::<ChordQuality>(),
        Err(Error::Parse {
            expected: Notation::ChordQuality,
            input: "m7x".to_owned()
        })
    );
}

#[test]
fn what_is_not_a_chord_symbol_is_refused() {
    for input in [
        "",
        "c",
        "H7",
        "Cx7q",
        "C7alt",
        "Cm7#9",
        "Cdim9",
        "C7b5#11",
        "Cadd",
        "Cadd0",
        "Cno7",
        "C/",
        "C/e",
        "C/E7",
        "C#b",
        "Cb#5",
        " C",
        "C ",
        "C7 b9",
        "C7b",
        "C7b6",
        "Cmaj7maj7",
        "C77",
    ] {
        assert_eq!(
            input.parse::<Chord>(),
            Err(Error::Parse {
                expected: Notation::Chord,
                input: input.to_owned()
            }),
            "{input:?}"
        );
    }
}

#[test]
fn invalid_qualities_are_refused() {
    use Interval as I;
    let invalid: [&[Interval]; 8] = [
        &[],
        &[I::PERFECT_UNISON],
        // No root.
        &[I::MAJOR_THIRD, I::PERFECT_FIFTH],
        // The same tone twice.
        &[I::PERFECT_UNISON, I::MAJOR_THIRD, I::MAJOR_THIRD],
        // Two tones that sound alike.
        &[I::PERFECT_UNISON, I::MINOR_THIRD, I::AUGMENTED_NINTH],
        &[I::PERFECT_UNISON, I::PERFECT_OCTAVE],
        // Too wide.
        &[I::PERFECT_UNISON, I::PERFECT_FIFTEENTH],
        // Descending.
        &[
            I::PERFECT_UNISON,
            I::PERFECT_FIFTH.invert().abs(),
            I::MAJOR_THIRD,
            I::MAJOR_THIRD,
        ],
    ];
    for intervals in invalid {
        assert_eq!(
            ChordQuality::new(intervals),
            Err(Error::InvalidChordQuality),
            "{intervals:?}"
        );
    }
    let descending = [I::PERFECT_UNISON, -I::MAJOR_THIRD];
    assert_eq!(
        ChordQuality::new(&descending),
        Err(Error::InvalidChordQuality)
    );
    let nine = [
        I::PERFECT_UNISON,
        I::MAJOR_SECOND,
        I::MAJOR_THIRD,
        I::PERFECT_FOURTH,
        I::PERFECT_FIFTH,
        I::MAJOR_SIXTH,
        I::MINOR_SEVENTH,
        I::MAJOR_SEVENTH,
        I::MINOR_NINTH,
    ];
    assert_eq!(ChordQuality::new(&nine), Err(Error::InvalidChordQuality));
    // Any order is accepted and stored ascending.
    let shuffled = [
        I::PERFECT_FIFTH,
        I::PERFECT_UNISON,
        I::MINOR_SEVENTH,
        I::MAJOR_THIRD,
    ];
    assert_eq!(
        ChordQuality::new(&shuffled),
        Ok(ChordQuality::DOMINANT_SEVENTH)
    );
}

#[test]
fn a_root_with_too_many_accidentals_is_out_of_range() {
    use music_theory_core::{Accidental, NoteLetter, Quantity};
    let extreme = NoteName::new(NoteLetter::B, Accidental::new(i8::MAX));
    assert_eq!(
        Chord::new(extreme, ChordQuality::MAJOR),
        Err(Error::OutOfRange {
            quantity: Quantity::Accidental
        })
    );
}

#[test]
fn the_same_notes_read_differently_over_different_basses() {
    use SpellingPreference::{Flats, Sharps};
    assert_eq!(readings("C E G A", Some("C"), Flats), ["C6", "Am7/C"]);
    assert_eq!(readings("C E G A", Some("A"), Flats), ["Am7", "C6/A"]);
    // Without a bass, the more common quality comes first.
    assert_eq!(readings("C E G A", None, Flats), ["Am7", "C6"]);
    // A bass that is neither root comes after nothing: both are inverted.
    assert_eq!(readings("C E G A", Some("E"), Flats), ["Am7/E", "C6/E"]);

    assert_eq!(readings("C Eb G A", Some("C"), Flats), ["Cm6", "Am7b5/C"]);
    assert_eq!(readings("D F# A", None, Sharps), ["D"]);
    assert_eq!(readings("Gb Bb Db", None, Flats), ["Gb"]);
    assert_eq!(readings("Gb Bb Db", None, Sharps), ["F#"]);
    assert_eq!(readings("B D F A", Some("D"), Sharps), ["Dm6", "Bm7b5/D"]);
}

#[test]
fn symmetric_chords_have_a_reading_on_every_tone() {
    use SpellingPreference::{Flats, Sharps};
    assert_eq!(readings("C E G#", None, Sharps), ["Caug", "Eaug", "G#aug"]);
    assert_eq!(
        readings("C E G#", Some("E"), Sharps),
        ["Eaug", "Caug/E", "G#aug/D##"]
    );
    assert_eq!(
        readings("C Eb Gb A", Some("A"), Flats),
        ["Adim7", "Cdim7/Bbb", "Ebdim7/Bbb", "Gbdim7/Bbb"]
    );
    // Suspended chords are each other's inversions.
    assert_eq!(readings("C F G", Some("C"), Flats), ["Csus4", "Fsus2/C"]);
}

#[test]
fn the_bass_counts_as_a_note_and_incomplete_chords_are_not_guessed() {
    use SpellingPreference::Flats;
    // The bass completes the chord.
    assert_eq!(readings("E G", Some("C"), Flats), ["C"]);
    // A seventh chord without its fifth is not a built-in quality.
    assert_eq!(readings("C E Bb", None, Flats), Vec::<String>::new());
    assert_eq!(identify(PitchClassSet::EMPTY, None), []);
    assert_eq!(readings("C", None, Flats), Vec::<String>::new());
    assert_eq!(readings("C G", None, Flats), ["C5"]);
    // A slash chord with a foreign bass is read as what sounds.
    assert_eq!(readings("C E G D", Some("D"), Flats), ["Cadd9/D"]);
}

#[test]
fn an_identified_bass_takes_the_chords_own_spelling() {
    let notes = set("C# E# G#");
    let candidates = identify(notes, Some(class("F")));
    assert_eq!(candidates.len(), 1);
    // In sharps: C# major over its third, which is E sharp, not F.
    let sharp = candidates[0]
        .chord(SpellingPreference::Sharps)
        .expect("a simple root");
    assert_eq!(sharp.to_string(), "C#/E#");
    assert_eq!(sharp.inversion_number(), Some(1));
    let flat = candidates[0]
        .chord(SpellingPreference::Flats)
        .expect("a simple root");
    assert_eq!(flat.to_string(), "Db/F");
}
