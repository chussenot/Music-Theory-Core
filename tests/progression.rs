//! Progressions in Roman numerals: realization in every key, the way
//! back, and cadences.

use music_theory_core::chord::Chord;
use music_theory_core::harmony::{analyze, RomanNumeral, Source};
use music_theory_core::key::{Key, Mode};
use music_theory_core::progression::{Cadence, CadenceKind, Progression};
use music_theory_core::{Error, Notation};

fn key(text: &str) -> Key {
    text.parse().expect("a key")
}

fn progression(text: &str) -> Progression {
    text.parse().expect("a progression")
}

fn symbols(text: &str, in_key: &str) -> String {
    let chords: Vec<String> = progression(text)
        .chords_in(key(in_key))
        .expect("chords")
        .iter()
        .map(|chord| chord.to_string())
        .collect();
    chords.join(" ")
}

fn cadences(text: &str) -> Vec<(usize, CadenceKind)> {
    progression(text)
        .cadences()
        .iter()
        .map(|&Cadence { kind, index }| (index, kind))
        .collect()
}

#[test]
fn a_progression_is_realized_with_the_spelling_of_each_key() {
    let text = "I vi ii7 V7";
    assert_eq!(symbols(text, "C major"), "C Am Dm7 G7");
    assert_eq!(symbols(text, "F# major"), "F# D#m G#m7 C#7");
    assert_eq!(symbols(text, "Gb major"), "Gb Ebm Abm7 Db7");
    assert_eq!(symbols(text, "Cb major"), "Cb Abm Dbm7 Gb7");
    assert_eq!(symbols(text, "C# major"), "C# A#m D#m7 G#7");

    let text = "i iv7 V7 i";
    assert_eq!(symbols(text, "A minor"), "Am Dm7 E7 Am");
    assert_eq!(symbols(text, "Eb minor"), "Ebm Abm7 Bb7 Ebm");
    assert_eq!(symbols(text, "A# minor"), "A#m D#m7 E#7 A#m");
    assert_eq!(symbols(text, "Ab minor"), "Abm Dbm7 Eb7 Abm");

    assert_eq!(symbols("i bVII bVI V7", "D minor"), "Dm C Bb A7");
    assert_eq!(
        symbols("I V7/ii ii7 V7/V V7", "Bb major"),
        "Bb G7 Cm7 C7 F7"
    );
    assert_eq!(symbols("ii7 bII7 Imaj7", "C major"), "Dm7 Db7 Cmaj7");
    assert_eq!(symbols("I bVII IV iv", "E major"), "E D A Am");

    // The leading tone of a sharp minor key is a double sharp.
    let chords = progression("V7")
        .chords_in(key("G# minor"))
        .expect("chords");
    let tones: Vec<String> = chords[0].tones().map(|tone| tone.to_string()).collect();
    assert_eq!(tones, ["D#", "F##", "A#", "C#"]);
}

/// The exit criterion of the phase: a progression written in Roman
/// numerals is realized in each of the thirty keys with the spelling of
/// that key, and analysed back to the same numerals.
#[test]
fn every_progression_survives_every_key() {
    let direct = [
        "I IV V I",
        "I vi IV V",
        "ii7 V7 Imaj7",
        "I V vi iii IV I IV V",
        "i iv v i",
        "i bVII bVI V7",
        "i ii7b5 V7 i",
        "Imaj7 vi7 ii7 V7",
        "I bVII IV I",
        "i bIII bVII iv",
        "I iii vi ii V7 I",
        "I #io7 ii7 #iio7 iii7",
        "i(maj7) iv6 V7b9 i",
    ];
    for text in direct {
        let original = progression(text);
        for &in_key in Key::CONVENTIONAL {
            let chords = original.chords_in(in_key).expect("chords");
            for (numeral, chord) in original.numerals().iter().zip(&chords) {
                // Each root is the note the key has on that degree.
                assert_eq!(in_key.degree_of(chord.root()), Ok(numeral.degree()));
            }
            assert_eq!(
                Progression::from_chords(&chords, in_key),
                Ok(original.clone()),
                "{text} in {in_key}"
            );
        }
    }

    // Applied chords are not read back directly: the analysis offers
    // them among its readings, ahead of everything but a reading as a
    // chord of the key itself.
    let applied = [
        (Mode::Major, "I V7/ii ii7 V7/V V7 I"),
        (Mode::Major, "I V7/IV IV V7/vi vi"),
        (Mode::Major, "I viio7/ii ii viio7/V V"),
        (Mode::Major, "I bII7/V V7 bII7 I"),
        (Mode::Minor, "i V7/bIII bIII V7/iv iv V7/V V7 i"),
        (Mode::Minor, "i viio7/V V7 bII7/V V7 i"),
    ];
    for (mode, text) in applied {
        let original = progression(text);
        for &in_key in Key::CONVENTIONAL.iter().filter(|key| key.mode() == mode) {
            let chords = original.chords_in(in_key).expect("chords");
            for (&numeral, &chord) in original.numerals().iter().zip(&chords) {
                let readings = analyze(chord, in_key).expect("readings");
                let explained: Vec<RomanNumeral> = readings
                    .iter()
                    .filter(|reading| reading.source != Source::Diatonic)
                    .map(|reading| reading.numeral)
                    .collect();
                if numeral.is_applied() {
                    assert_eq!(explained.first(), Some(&numeral), "{numeral} in {in_key}");
                } else {
                    assert_eq!(readings[0].numeral, numeral, "{numeral} in {in_key}");
                }
            }
        }
    }
}

#[test]
fn diatonic_chords_stay_within_the_key_in_all_thirty() {
    for &in_key in Key::CONVENTIONAL {
        let chords = progression("I ii iii IV V vi viio")
            .chords_in(in_key)
            .expect("chords");
        let minor = progression("i iio bIII iv v bVI bVII")
            .chords_in(in_key)
            .expect("chords");
        let own = match in_key.mode() {
            Mode::Major => chords,
            Mode::Minor => minor,
        };
        for chord in own {
            assert!(
                chord.tones().all(|tone| in_key.contains(tone)),
                "{chord} in {in_key}"
            );
        }
    }
}

#[test]
fn transposing_is_changing_the_key() {
    let chords: Vec<Chord> = ["D", "Bm", "G", "A7"]
        .iter()
        .map(|symbol| symbol.parse().expect("a chord"))
        .collect();
    let numerals = Progression::from_chords(&chords, key("D major")).expect("a progression");
    assert_eq!(numerals.to_string(), "I vi IV V7");
    let moved: Vec<String> = numerals
        .chords_in(key("Ab major"))
        .expect("chords")
        .iter()
        .map(|chord| chord.to_string())
        .collect();
    assert_eq!(moved, ["Ab", "Fm", "Db", "Eb7"]);
}

#[test]
fn progressions_are_read_and_written() {
    let read = progression("I | vi  ii7\tV7 |");
    assert_eq!(read.to_string(), "I vi ii7 V7");
    assert_eq!(read.len(), 4);
    assert!(!read.is_empty());
    assert_eq!(
        read.numerals()[2],
        "ii7".parse::<RomanNumeral>().expect("a numeral")
    );
    assert_eq!(format!("{:#}", progression("bVII viio7")), "♭VII vii°7");
    assert_eq!(format!("[{:>8}]", progression("I V")), "[     I V]");

    let empty = progression("  ");
    assert!(empty.is_empty());
    assert_eq!(empty, Progression::default());
    assert_eq!(empty.to_string(), "");
    assert_eq!(empty.cadences(), []);

    let collected: Progression = read.numerals().iter().copied().collect();
    assert_eq!(collected, read);
    assert_eq!(Progression::from(read.numerals().to_vec()), read);

    for text in ["I X V", "I - V", "C G"] {
        assert_eq!(
            text.parse::<Progression>(),
            Err(Error::Parse {
                expected: Notation::Progression,
                input: text.to_owned()
            })
        );
    }
}

#[test]
fn cadences_are_found_by_the_degrees_of_the_roots() {
    use CadenceKind::{Authentic, Deceptive, Half, Plagal};
    assert_eq!(cadences("ii7 V7 I"), [(2, Authentic)]);
    assert_eq!(cadences("iv V i"), [(2, Authentic)]);
    assert_eq!(cadences("I IV I"), [(2, Plagal)]);
    assert_eq!(cadences("i iv i"), [(2, Plagal)]);
    assert_eq!(cadences("I V7 vi"), [(2, Deceptive)]);
    assert_eq!(cadences("i V7 bVI"), [(2, Deceptive)]);
    assert_eq!(cadences("I ii V"), [(2, Half)]);
    assert_eq!(cadences("i iv V7"), [(2, Half)]);
    assert_eq!(
        cadences("I IV I V I V7 vi IV V"),
        [(2, Plagal), (4, Authentic), (6, Deceptive), (8, Half)]
    );
    // A minor dominant has no leading tone: no cadence.
    assert_eq!(cadences("i v i"), []);
    assert_eq!(cadences("i iv v"), []);
    // A stop on the dominant in the middle is not a half cadence.
    assert_eq!(cadences("I V IV"), []);
    // Applied chords take no part.
    assert_eq!(cadences("V7/V V"), [(1, Half)]);
    assert_eq!(cadences("I V7/ii"), []);
    assert_eq!(cadences("V"), []);
}
