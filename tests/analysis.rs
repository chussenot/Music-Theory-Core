//! Analyses added in phase 5: chords with omitted tones, key estimation
//! and the scales that go with a chord.

use music_theory_core::chord::{identify, identify_partial, Chord};
use music_theory_core::harmony::scales_for;
use music_theory_core::key::{estimate, Key};
use music_theory_core::scale::ScalePattern;
use music_theory_core::{NoteName, PitchClass, PitchClassSet, SpellingPreference};

fn set(names: &str) -> PitchClassSet {
    names
        .split_whitespace()
        .map(|name| name.parse::<NoteName>().expect("a note name").pitch_class())
        .collect()
}

fn class(name: &str) -> PitchClass {
    name.parse::<NoteName>().expect("a note name").pitch_class()
}

fn partial(names: &str, bass: &str) -> Vec<(String, usize)> {
    identify_partial(set(names), Some(class(bass)))
        .into_iter()
        .map(|found| {
            let chord = found
                .chord
                .chord(SpellingPreference::Flats)
                .expect("a chord");
            (chord.to_string(), found.omitted.len())
        })
        .collect()
}

#[test]
fn a_seventh_chord_is_found_without_its_fifth() {
    assert_eq!(partial("C E Bb", "C")[0], ("C7".to_owned(), 1));
    assert_eq!(partial("C Eb Bb", "C")[0], ("Cm7".to_owned(), 1));
    assert_eq!(partial("C E B", "C")[0], ("Cmaj7".to_owned(), 1));
    assert_eq!(partial("D F# C E", "D")[0], ("D9".to_owned(), 1));
    let found = identify_partial(set("C E Bb"), Some(class("C")));
    assert_eq!(found[0].omitted, set("G"));
}

#[test]
fn a_thirteenth_chord_is_found_without_its_eleventh() {
    let readings = partial("G B D F A E", "G");
    assert!(readings.contains(&("G13".to_owned(), 1)), "{readings:?}");
    let readings = partial("G B F A E", "G");
    assert!(readings.contains(&("G13".to_owned(), 2)), "{readings:?}");
}

#[test]
fn complete_chords_come_first_and_in_the_usual_order() {
    for (names, bass) in [
        ("C E G A", "C"),
        ("C E G A", "A"),
        ("G B D F", "G"),
        ("C E G", "E"),
    ] {
        let complete = identify(set(names), Some(class(bass)));
        let found = identify_partial(set(names), Some(class(bass)));
        let leading: Vec<_> = found.iter().take(complete.len()).map(|f| f.chord).collect();
        assert_eq!(leading, complete, "{names}");
        assert!(found[..complete.len()].iter().all(|f| f.omitted.is_empty()));
        assert!(found[complete.len()..]
            .iter()
            .all(|f| !f.omitted.is_empty()));
        for pair in found.windows(2) {
            assert!(pair[0].omitted.len() <= pair[1].omitted.len());
        }
    }
}

#[test]
fn only_the_stated_omissions_are_made() {
    // Two notes are not an incomplete chord; C and G are a power chord.
    assert_eq!(partial("C E", "C"), []);
    assert_eq!(partial("C G", "C"), [("C5".to_owned(), 0)]);
    // A triad does not lose its fifth, and no chord loses its root or third.
    for (names, bass) in [("C E Bb", "C"), ("E G Bb", "E"), ("C G Bb D", "C")] {
        for found in identify_partial(set(names), Some(class(bass))) {
            assert!(found.chord.quality.len() - found.omitted.len() >= 3);
            assert!(set(names).contains(found.chord.root));
            let chord = found
                .chord
                .chord(SpellingPreference::Flats)
                .expect("a chord");
            let fifth = chord
                .root()
                .transpose(music_theory_core::Interval::PERFECT_FIFTH)
                .ok();
            for omitted in found.omitted {
                let is_fifth = fifth.is_some_and(|fifth| fifth.pitch_class() == omitted);
                let has_thirteenth = chord.quality().intervals().iter().any(|i| i.number() == 13);
                assert!(is_fifth || has_thirteenth, "{chord} without {omitted:?}");
            }
        }
    }
    assert_eq!(identify_partial(PitchClassSet::EMPTY, None), []);
}

fn weights(notes: &str) -> [f64; 12] {
    let mut weights = [0.0; 12];
    for name in notes.split_whitespace() {
        weights[usize::from(class(name).number())] += 1.0;
    }
    weights
}

#[test]
fn the_notes_of_a_scale_point_to_its_key() {
    for key in Key::CONVENTIONAL {
        // The scale with its tonic triad dwelt on.
        let mut weights = [0.0; 12];
        let scale = key.scale();
        for note in scale.notes() {
            weights[usize::from(note.pitch_class().number())] += 1.0;
        }
        for degree in [1, 3, 5] {
            let note = scale.note(degree).expect("a degree");
            weights[usize::from(note.pitch_class().number())] += 2.0;
        }
        let estimates = estimate(&weights);
        assert_eq!(estimates.len(), 24);
        assert!(
            estimates[0].key.is_enharmonic_with(*key),
            "{key}: {}",
            estimates[0].key
        );
        assert!(estimates[0].key.is_conventional());
        assert!(estimates[0].correlation > 0.8);
        for pair in estimates.windows(2) {
            assert!(pair[0].correlation >= pair[1].correlation);
        }
        for found in &estimates {
            assert!((-1.0..=1.0).contains(&found.correlation));
        }
    }
}

#[test]
fn key_estimation_reads_proportions_only() {
    let melody = "C E G E C D E F G A B C G F E D C G C";
    let once = estimate(&weights(melody));
    assert_eq!(once[0].key.to_string(), "C major");
    let scaled = weights(melody).map(|weight| weight * 37.5);
    let again = estimate(&scaled);
    for (a, b) in once.iter().zip(&again) {
        assert_eq!(a.key, b.key);
        assert!((a.correlation - b.correlation).abs() < 1e-12);
    }
    // The estimate names each key the simple way.
    let names: Vec<String> = once.iter().map(|found| found.key.to_string()).collect();
    assert!(names.contains(&"Ab major".to_owned()) && !names.contains(&"G# major".to_owned()));
    assert!(names.contains(&"Bb minor".to_owned()) && !names.contains(&"A# minor".to_owned()));
}

#[test]
fn weights_without_information_give_no_estimate() {
    assert!(estimate(&[0.0; 12]).is_empty());
    assert!(estimate(&[3.0; 12]).is_empty());
    let mut bad = weights("C E G");
    bad[4] = f64::NAN;
    assert!(estimate(&bad).is_empty());
    bad[4] = -1.0;
    assert!(estimate(&bad).is_empty());
    bad[4] = f64::INFINITY;
    assert!(estimate(&bad).is_empty());
    // One note is information.
    assert_eq!(estimate(&weights("C")).len(), 24);
}

fn scale_names(symbol: &str) -> Vec<&'static str> {
    let chord: Chord = symbol.parse().expect("a chord");
    scales_for(chord)
        .iter()
        .filter_map(|found| found.scale.pattern().name())
        .collect()
}

#[test]
fn the_scales_of_a_chord_contain_its_tones() {
    for symbol in [
        "C", "Dm7", "G7", "Bm7b5", "Cmaj7#11", "F#dim7", "Eb7#9", "Asus4", "C+",
    ] {
        let chord: Chord = symbol.parse().expect("a chord");
        let scales = scales_for(chord);
        assert!(!scales.is_empty(), "{symbol}");
        for found in &scales {
            assert_eq!(found.scale.tonic(), chord.root());
            assert!(chord
                .pitch_class_set()
                .is_subset_of(found.scale.pitch_class_set()));
            assert!(found.avoid.is_subset_of(found.scale.pitch_class_set()));
            assert!(found.avoid.intersection(chord.pitch_class_set()).is_empty());
            for note in found.avoid {
                assert!(chord.pitch_class_set().contains(note.transpose(-1)));
            }
        }
        for pair in scales.windows(2) {
            assert!(pair[0].avoid.len() <= pair[1].avoid.len());
        }
    }
}

#[test]
fn the_textbook_chord_scales_are_found() {
    assert!(scale_names("Dm7").contains(&"dorian"));
    assert!(scale_names("G7").contains(&"mixolydian"));
    assert!(scale_names("Cmaj7").contains(&"major"));
    assert!(scale_names("Cmaj7").contains(&"lydian"));
    assert!(scale_names("Bm7b5").contains(&"locrian"));
    assert!(!scale_names("G7").contains(&"major"));
    assert!(!scale_names("Cmaj7").contains(&"mixolydian"));

    // Over Cmaj7 the major scale has one avoid note, F, and Lydian none.
    let chord: Chord = "Cmaj7".parse().expect("a chord");
    let scales = scales_for(chord);
    let avoid = |pattern: ScalePattern| {
        scales
            .iter()
            .find(|found| found.scale.pattern() == pattern)
            .map(|found| found.avoid)
    };
    assert_eq!(avoid(ScalePattern::MAJOR), Some(set("F")));
    assert_eq!(avoid(ScalePattern::LYDIAN), Some(PitchClassSet::EMPTY));
    // A slash bass changes nothing.
    let slash: Chord = "Cmaj7/E".parse().expect("a chord");
    assert_eq!(scales_for(slash), scales);
}
