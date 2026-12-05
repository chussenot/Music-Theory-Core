//! Roman numerals, diatonic chords, substitutions and analysis.

use std::mem::size_of;

use music_theory_core::chord::{Chord, ChordQuality};
use music_theory_core::harmony::{
    analyze, borrowed_chords, diatonic_chord, dominant_of, identify, tritone_substitute, Function,
    RomanNumeral, Source,
};
use music_theory_core::key::{Degree, Key, Mode};
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::{Accidental, Error, Notation, NoteName, PitchClassSet, Quantity};

fn key(text: &str) -> Key {
    text.parse().expect("a key")
}

fn chord(text: &str) -> Chord {
    text.parse().expect("a chord")
}

fn numeral(text: &str) -> RomanNumeral {
    text.parse().expect("a Roman numeral")
}

fn chords_of(scale: Scale, tones: usize) -> String {
    let chords: Vec<String> = (1..=scale.len())
        .map(|degree| {
            diatonic_chord(scale, degree, tones)
                .expect("a chord")
                .to_string()
        })
        .collect();
    chords.join(" ")
}

fn readings(symbol: &str, in_key: &str) -> Vec<(String, Source)> {
    analyze(chord(symbol), key(in_key))
        .expect("readings")
        .iter()
        .map(|reading| (reading.numeral.to_string(), reading.source))
        .collect()
}

fn best(symbol: &str, in_key: &str) -> (String, Source) {
    readings(symbol, in_key).remove(0)
}

#[test]
fn a_numeral_stays_small() {
    assert_eq!(size_of::<RomanNumeral>(), 40);
}

#[test]
fn the_diatonic_chords_of_the_major_and_minor_scales() {
    let c_major = key("C major").scale();
    assert_eq!(chords_of(c_major, 3), "C Dm Em F G Am Bdim");
    assert_eq!(chords_of(c_major, 4), "Cmaj7 Dm7 Em7 Fmaj7 G7 Am7 Bm7b5");
    assert_eq!(
        chords_of(c_major, 5),
        "Cmaj9 Dm9 Em7b9 Fmaj9 G9 Am9 Bm7b5b9"
    );

    let a_minor = key("A minor").scale();
    assert_eq!(chords_of(a_minor, 3), "Am Bdim C Dm Em F G");
    assert_eq!(chords_of(a_minor, 4), "Am7 Bm7b5 Cmaj7 Dm7 Em7 Fmaj7 G7");

    // The spelling is the scale's.
    let f_sharp = key("F# major").scale();
    assert_eq!(chords_of(f_sharp, 3), "F# G#m A#m B C# D#m E#dim");
    let tones: Vec<String> = diatonic_chord(f_sharp, 7, 4)
        .expect("a chord")
        .tones()
        .map(|tone| tone.to_string())
        .collect();
    assert_eq!(tones, ["E#", "G#", "B", "D#"]);
}

#[test]
fn diatonic_chords_of_other_scales() {
    let scale = |pattern| Scale::new(NoteName::C, pattern).expect("a scale");
    assert_eq!(
        chords_of(scale(ScalePattern::HARMONIC_MINOR), 3),
        "Cm Ddim Ebaug Fm G Ab Bdim"
    );
    assert_eq!(
        chords_of(scale(ScalePattern::MELODIC_MINOR), 4),
        "Cm(maj7) Dm7 Ebmaj7#5 F7 G7 Am7b5 Bm7b5"
    );
    assert_eq!(
        chords_of(scale(ScalePattern::DORIAN), 3),
        "Cm Dm Eb F Gm Adim Bb"
    );
    // The thirteenth chord on the first degree uses the whole scale.
    let thirteenth = diatonic_chord(scale(ScalePattern::MIXOLYDIAN), 1, 7).expect("a chord");
    assert_eq!(thirteenth.to_string(), "C13");
    assert_eq!(
        thirteenth.pitch_class_set(),
        scale(ScalePattern::MIXOLYDIAN).pitch_class_set()
    );
}

#[test]
fn diatonic_chords_that_do_not_exist_are_refused() {
    let scale = key("C major").scale();
    let no_degree = Err(Error::OutOfRange {
        quantity: Quantity::Degree,
    });
    assert_eq!(diatonic_chord(scale, 0, 3), no_degree);
    assert_eq!(diatonic_chord(scale, 8, 3), no_degree);
    assert_eq!(diatonic_chord(scale, 1, 1), Err(Error::InvalidChordQuality));
    assert_eq!(diatonic_chord(scale, 1, 0), Err(Error::InvalidChordQuality));
    assert_eq!(diatonic_chord(scale, 1, 8), Err(Error::InvalidChordQuality));
    // Every other note of a pentatonic scale: not thirds, but a chord.
    let pentatonic = Scale::new(NoteName::C, ScalePattern::MAJOR_PENTATONIC).expect("a scale");
    let chord = diatonic_chord(pentatonic, 1, 3).expect("a chord");
    let tones: Vec<String> = chord.tones().map(|tone| tone.to_string()).collect();
    assert_eq!(tones, ["C", "E", "A"]);
    assert_eq!(
        diatonic_chord(pentatonic, 1, 6),
        Err(Error::InvalidChordQuality)
    );
}

#[test]
fn numerals_become_chords_in_a_key() {
    let realize = |text: &str, in_key: &str| {
        numeral(text)
            .chord_in(key(in_key))
            .expect("a chord")
            .to_string()
    };
    assert_eq!(realize("I", "C major"), "C");
    assert_eq!(realize("ii7", "C major"), "Dm7");
    assert_eq!(realize("V7", "C major"), "G7");
    assert_eq!(realize("viio", "C major"), "Bdim");
    assert_eq!(realize("vii7b5", "C major"), "Bm7b5");
    assert_eq!(realize("IVmaj7", "Eb major"), "Abmaj7");
    assert_eq!(realize("bVII", "E major"), "D");
    assert_eq!(realize("bVI", "C major"), "Ab");
    assert_eq!(realize("bII7", "C major"), "Db7");
    assert_eq!(realize("#ivo7", "C major"), "F#dim7");
    // Degrees are measured against the major scale in a minor key too.
    assert_eq!(realize("i", "A minor"), "Am");
    assert_eq!(realize("bIII", "A minor"), "C");
    assert_eq!(realize("III", "A minor"), "C#");
    assert_eq!(realize("V7", "A minor"), "E7");
    assert_eq!(realize("viio7", "A minor"), "G#dim7");
    assert_eq!(realize("bVII", "A minor"), "G");
    // Applied chords.
    assert_eq!(realize("V7/V", "C major"), "D7");
    assert_eq!(realize("V7/ii", "C major"), "A7");
    assert_eq!(realize("V7/ii", "E major"), "C#7");
    assert_eq!(realize("viio7/V", "C major"), "F#dim7");
    assert_eq!(realize("bII7/V", "C major"), "Ab7");
    assert_eq!(realize("V7/bIII", "C minor"), "Bb7");
    assert_eq!(realize("ii7/IV", "C major"), "Gm7");

    let tones: Vec<String> = numeral("V7/ii")
        .chord_in(key("E major"))
        .expect("a chord")
        .tones()
        .map(|tone| tone.to_string())
        .collect();
    assert_eq!(tones, ["C#", "E#", "G#", "B"]);
}

#[test]
fn numerals_are_written_one_way_and_read_several() {
    for (written, canonical) in [
        ("I", "I"),
        ("i", "i"),
        ("IIm7", "ii7"),
        ("iim7", "ii7"),
        ("ii-7", "ii7"),
        ("iimin7", "ii7"),
        ("II-7", "ii7"),
        ("VIIdim", "viio"),
        ("vii°", "viio"),
        ("viidim7", "viio7"),
        ("VIIo7", "viio7"),
        ("viiø", "vii7b5"),
        ("viiø7", "vii7b5"),
        ("VIIm7b5", "vii7b5"),
        ("IM7", "Imaj7"),
        ("IΔ", "Imaj7"),
        ("i(maj7)", "i(maj7)"),
        ("imaj7", "i(maj7)"),
        ("Im(maj7)", "i(maj7)"),
        ("III+", "IIIaug"),
        ("♭VII", "bVII"),
        ("bvii", "bvii"),
        ("#IVo", "#ivo"),
        ("V7(b9,#11)", "V7b9#11"),
        ("V7/II", "V7/II"),
        ("V7/ii", "V7/ii"),
        ("V/♭VII", "V/bVII"),
        ("I6/9", "I6/9"),
        ("I69", "I6/9"),
        ("I6", "I6"),
        ("vi6", "vi6"),
        ("Vsus4", "Vsus4"),
        ("V7sus", "V7sus4"),
        ("I5", "I5"),
        ("Iadd9", "Iadd9"),
        ("iadd9", "iadd9"),
        ("V13", "V13"),
    ] {
        let read = numeral(written);
        assert_eq!(read.to_string(), canonical, "{written}");
        assert_eq!(numeral(canonical), read, "{canonical}");
    }
    assert_eq!(format!("{:#}", numeral("bVII7b9")), "♭VII7♭9");
    assert_eq!(format!("{:#}", numeral("viio7/bIII")), "vii°7/♭III");
    assert_eq!(format!("[{:>6}]", numeral("V7/ii")), "[ V7/ii]");
    assert_eq!(format!("[{:<5}]", numeral("ii7")), "[ii7  ]");
}

#[test]
fn the_parts_of_a_numeral() {
    let applied = numeral("V7/ii");
    assert_eq!(applied.degree(), Degree::V);
    assert_eq!(applied.quality(), ChordQuality::DOMINANT_SEVENTH);
    assert_eq!(applied.target(), Some((Degree::II, Mode::Minor)));
    assert!(applied.is_applied());

    let plain = numeral("bVImaj7");
    assert_eq!(plain.degree(), Degree::VI.with_alteration(Accidental::FLAT));
    assert_eq!(plain.quality(), ChordQuality::MAJOR_SEVENTH);
    assert_eq!(plain.target(), None);
    assert_eq!(
        RomanNumeral::new(Degree::V, ChordQuality::DOMINANT_SEVENTH)
            .applied_to(Degree::II, Mode::Minor),
        applied
    );
    // The mode of the target is how it is written, not which chord it is.
    assert_ne!(numeral("V7/II"), applied);
    assert_eq!(
        numeral("V7/II").chord_in(key("C major")),
        applied.chord_in(key("C major"))
    );
}

#[test]
fn what_is_not_a_numeral_is_refused() {
    for text in [
        "", "7", "VIII", "IIII", "C", "Cm7", "iv ", " iv", "I/", "I/C", "V7/", "V/V/V", "i5",
        "Vxyz", "bb", "IIV", "v/7",
    ] {
        assert_eq!(
            text.parse::<RomanNumeral>(),
            Err(Error::Parse {
                expected: Notation::RomanNumeral,
                input: text.to_owned()
            }),
            "{text:?}"
        );
    }
}

#[test]
fn a_chord_is_read_back_as_the_numeral_it_came_from() {
    let texts = [
        "I", "ii7", "iii", "IVmaj7", "V7", "vi", "viio", "bII", "bIII", "iv", "v", "bVI", "bVII",
        "#ivo7", "V9", "i(maj7)", "bVII7",
    ];
    for &in_key in Key::CONVENTIONAL {
        for text in texts {
            let original = numeral(text);
            let chord = original.chord_in(in_key).expect("a chord");
            assert_eq!(
                RomanNumeral::from_chord(chord, in_key),
                Ok(original),
                "{text} in {in_key}"
            );
            // The bass is not part of the numeral.
            let inverted = chord.inversion(1).expect("an inversion");
            assert_eq!(RomanNumeral::from_chord(inverted, in_key), Ok(original));
        }
    }
}

#[test]
fn functions_follow_the_degree_of_the_root() {
    let function = |text: &str| numeral(text).function();
    for text in ["I", "i", "iii", "vi", "bIII", "Imaj7", "vi7"] {
        assert_eq!(function(text), Some(Function::Tonic), "{text}");
    }
    for text in ["ii", "IV", "iv", "ii7b5", "bII", "bVI", "IVmaj7"] {
        assert_eq!(function(text), Some(Function::Predominant), "{text}");
    }
    for text in ["V", "V7", "v", "viio", "viio7", "V7/ii", "viio/V"] {
        assert_eq!(function(text), Some(Function::Dominant), "{text}");
    }
    for text in ["bVII", "#ivo", "bV", "#I"] {
        assert_eq!(function(text), None, "{text}");
    }
}

#[test]
fn chords_of_the_key_are_read_as_such() {
    for (symbol, text) in [
        ("C", "I"),
        ("Dm7", "ii7"),
        ("Em", "iii"),
        ("Fmaj7", "IVmaj7"),
        ("G7", "V7"),
        ("Am", "vi"),
        ("Bdim", "viio"),
        ("Bm7b5", "vii7b5"),
    ] {
        assert_eq!(best(symbol, "C major"), (text.to_owned(), Source::Diatonic));
    }
    for (symbol, text) in [
        ("Am", "i"),
        ("C", "bIII"),
        ("Dm7", "iv7"),
        ("Em", "v"),
        ("G", "bVII"),
    ] {
        assert_eq!(best(symbol, "A minor"), (text.to_owned(), Source::Diatonic));
    }
}

#[test]
fn a_minor_key_reads_its_raised_degrees() {
    assert_eq!(
        best("E", "A minor"),
        ("V".to_owned(), Source::HarmonicMinor)
    );
    assert_eq!(
        best("E7", "A minor"),
        ("V7".to_owned(), Source::HarmonicMinor)
    );
    assert_eq!(
        best("G#dim7", "A minor"),
        ("viio7".to_owned(), Source::HarmonicMinor)
    );
    assert_eq!(
        best("Caug", "A minor"),
        ("bIIIaug".to_owned(), Source::HarmonicMinor)
    );
    assert_eq!(
        best("D", "A minor"),
        ("IV".to_owned(), Source::MelodicMinor)
    );
    assert_eq!(
        best("D7", "A minor"),
        ("IV7".to_owned(), Source::MelodicMinor)
    );
    assert_eq!(
        best("F#m7b5", "A minor"),
        ("vi7b5".to_owned(), Source::MelodicMinor)
    );
}

#[test]
fn borrowed_chords_come_from_the_parallel_key() {
    for (symbol, text) in [
        ("Fm", "iv"),
        ("Ab", "bVI"),
        ("Bb", "bVII"),
        ("Eb", "bIII"),
        ("Gm", "v"),
    ] {
        assert_eq!(best(symbol, "C major"), (text.to_owned(), Source::Borrowed));
    }
    // The major tonic in a minor key: the Picardy third.
    assert_eq!(
        readings("A", "A minor"),
        [
            ("I".to_owned(), Source::Borrowed),
            ("V/iv".to_owned(), Source::SecondaryDominant)
        ]
    );

    let list = |in_key: &str, tones| -> String {
        let chords: Vec<String> = borrowed_chords(key(in_key), tones)
            .expect("chords")
            .iter()
            .map(|reading| {
                assert_eq!(reading.source, Source::Borrowed);
                format!("{}={}", reading.numeral, reading.chord)
            })
            .collect();
        chords.join(" ")
    };
    assert_eq!(
        list("C major", 4),
        "i7=Cm7 ii7b5=Dm7b5 bIIImaj7=Ebmaj7 iv7=Fm7 v7=Gm7 bVImaj7=Abmaj7 bVII7=Bb7"
    );
    assert_eq!(
        list("A minor", 3),
        "I=A ii=Bm iii=C#m IV=D V=E vi=F#m viio=G#dim"
    );
}

#[test]
fn secondary_dominants_and_leading_tone_chords() {
    for (symbol, text) in [
        ("A7", "V7/ii"),
        ("B7", "V7/iii"),
        ("C7", "V7/IV"),
        ("D7", "V7/V"),
        ("E7", "V7/vi"),
        ("D", "V/V"),
        ("E", "V/vi"),
        ("D9", "V9/V"),
        ("A7b9", "V7b9/ii"),
    ] {
        assert_eq!(
            best(symbol, "C major"),
            (text.to_owned(), Source::SecondaryDominant),
            "{symbol}"
        );
    }
    for (symbol, text) in [
        ("F#dim7", "viio7/V"),
        ("C#dim7", "viio7/ii"),
        ("G#dim", "viio/vi"),
        ("F#m7b5", "vii7b5/V"),
    ] {
        assert_eq!(
            best(symbol, "C major"),
            (text.to_owned(), Source::SecondaryLeadingTone),
            "{symbol}"
        );
    }
    // The leading-tone chord of the key itself is not secondary.
    assert_eq!(best("Bdim", "C major").1, Source::Diatonic);
    // Nothing is applied to a diminished triad: F#7 leads to B, which C
    // major does not tonicize.
    assert_eq!(
        readings("F#7", "C major"),
        [("#IV7".to_owned(), Source::Chromatic)]
    );
    // In a minor key the dominant is tonicized as a major chord.
    assert_eq!(
        best("B7", "A minor"),
        ("V7/V".to_owned(), Source::SecondaryDominant)
    );
    // A chord of the key is read as such first, and as a dominant after.
    assert_eq!(
        readings("G7", "A minor"),
        [
            ("bVII7".to_owned(), Source::Diatonic),
            ("V7/bIII".to_owned(), Source::SecondaryDominant)
        ]
    );
    // A chord of the key that is also a dominant keeps both readings.
    assert_eq!(
        readings("C", "C major"),
        [
            ("I".to_owned(), Source::Diatonic),
            ("V/IV".to_owned(), Source::SecondaryDominant)
        ]
    );
}

#[test]
fn tritone_substitutes() {
    assert_eq!(
        best("Db7", "C major"),
        ("bII7".to_owned(), Source::TritoneSubstitution)
    );
    assert_eq!(
        best("Ab7", "C major"),
        ("bII7/V".to_owned(), Source::TritoneSubstitution)
    );
    assert_eq!(
        best("Eb7", "C major"),
        ("bII7/ii".to_owned(), Source::TritoneSubstitution)
    );
    // Without its seventh the chord on the lowered second is not one.
    assert_eq!(best("Db", "C major"), ("bII".to_owned(), Source::Chromatic));
    // Roots are compared as spelled.
    assert_eq!(
        best("G#7", "C major"),
        ("#V7".to_owned(), Source::Chromatic)
    );

    let substitute = |symbol: &str| tritone_substitute(chord(symbol)).expect("in range");
    assert_eq!(substitute("G7"), Some(chord("Db7")));
    assert_eq!(substitute("Db7"), Some(chord("Abb7")));
    assert_eq!(substitute("C#7"), Some(chord("G7")));
    assert_eq!(substitute("G9"), Some(chord("Db9")));
    assert_eq!(substitute("G7b9"), Some(chord("Db7b9")));
    assert_eq!(substitute("G"), None);
    assert_eq!(substitute("Gm7"), None);
    assert_eq!(substitute("Gmaj7"), None);
    // The third and the seventh are exchanged.
    let g7 = chord("G7").pitch_class_set();
    let db7 = chord("Db7").pitch_class_set();
    assert_eq!(g7.intersection(db7).len(), 2);
}

#[test]
fn the_dominant_of_a_chord() {
    assert_eq!(dominant_of(chord("C")), Ok(chord("G7")));
    assert_eq!(dominant_of(chord("Dm7")), Ok(chord("A7")));
    assert_eq!(dominant_of(chord("Bbmaj7")), Ok(chord("F7")));
    assert_eq!(dominant_of(chord("B")), Ok(chord("F#7")));
    assert_eq!(dominant_of(chord("Fb")), Ok(chord("Cb7")));
    // A secondary dominant is analysed back as one.
    for &in_key in Key::CONVENTIONAL {
        for degree in [2, 4, 5, 6] {
            let target = diatonic_chord(in_key.scale(), degree, 3).expect("a chord");
            if target.quality() == ChordQuality::DIMINISHED {
                continue;
            }
            let dominant = dominant_of(target).expect("a chord");
            let reading = analyze(dominant, in_key).expect("readings")[0];
            assert_eq!(
                reading.source,
                Source::SecondaryDominant,
                "{dominant} in {in_key}"
            );
            assert_eq!(reading.numeral.chord_in(in_key), Ok(dominant));
        }
    }
}

#[test]
fn every_reading_is_the_chord_it_reads() {
    let symbols = [
        "C", "Cm", "C7", "Db7", "D7", "Ebmaj7", "E", "Fm6", "F#dim7", "F#m7b5", "G7", "Ab", "A7",
        "Bb7", "Bdim", "Bm7b5", "C#dim7", "G#7", "Caug", "Dsus4",
    ];
    for &in_key in Key::CONVENTIONAL {
        for symbol in symbols {
            let chord = chord(symbol);
            let readings = analyze(chord, in_key).expect("readings");
            assert!(!readings.is_empty());
            assert!(readings
                .windows(2)
                .all(|pair| pair[0].source <= pair[1].source));
            for reading in readings {
                assert_eq!(reading.chord, chord);
                assert_eq!(reading.key, in_key);
                assert_eq!(
                    reading.numeral.chord_in(in_key),
                    Ok(chord),
                    "{symbol} as {} in {in_key}",
                    reading.numeral
                );
            }
        }
    }
}

#[test]
fn notes_are_identified_in_a_key() {
    let set = |names: &str| -> PitchClassSet {
        names
            .split(' ')
            .map(|name| name.parse::<NoteName>().expect("a name").pitch_class())
            .collect()
    };
    let read = |names: &str, bass: Option<&str>, in_key: &str| -> Vec<String> {
        let bass = bass.map(|name| name.parse::<NoteName>().expect("a name").pitch_class());
        identify(set(names), bass, key(in_key))
            .expect("readings")
            .iter()
            .map(|reading| format!("{}={}", reading.chord, reading.numeral))
            .collect()
    };
    // The key names the chord.
    assert_eq!(read("G# B D F", Some("G#"), "A minor")[0], "G#dim7=viio7");
    assert_eq!(read("Ab B D F", Some("B"), "C minor")[0], "Bdim7=viio7");
    assert_eq!(read("Db F Ab", None, "Ab major"), ["Db=IV"]);
    assert_eq!(read("Db F Ab", None, "E major"), ["C#=V/ii"]);
    // The key ranks the readings: C E G A is a chord of C major either
    // way, but in D minor only one reading keeps to the key.
    assert_eq!(read("C E G A", None, "C major"), ["Am7=vi7", "C6=I6"]);
    assert_eq!(
        read("D F A B", None, "C major"),
        ["Bm7b5=vii7b5", "Dm6=ii6"]
    );
    assert_eq!(read("D F A B", None, "A minor"), ["Bm7b5=ii7b5", "Dm6=iv6"]);
    // An inversion keeps its bass, spelled as the chord spells it.
    assert_eq!(read("E G C", Some("E"), "C major"), ["C/E=I"]);
    assert_eq!(read("Eb G Bb", Some("G"), "C minor"), ["Eb/G=bIII"]);
    // Nothing is found where chord identification finds nothing.
    assert_eq!(read("C D", None, "C major"), Vec::<String>::new());
}
