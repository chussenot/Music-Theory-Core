//! Voicings: construction, the standard transformations, the search and
//! the movement between two voicings.

use music_theory_core::chord::Chord;
use music_theory_core::voicing::{check, FindingKind, RootlessForm, Search, VoiceLeading, Voicing};
use music_theory_core::{Error, Interval, Notation, SpelledPitch};

fn voicing(text: &str) -> Voicing {
    text.parse().expect("a voicing")
}

fn chord(symbol: &str) -> Chord {
    symbol.parse().expect("a chord symbol")
}

fn pitch(text: &str) -> SpelledPitch {
    text.parse().expect("a pitch")
}

fn texts(voicings: &[Voicing]) -> Vec<String> {
    voicings.iter().map(ToString::to_string).collect()
}

#[test]
fn a_voicing_is_small_and_copy() {
    fn is_copy<T: Copy>() {}
    is_copy::<Voicing>();
    is_copy::<VoiceLeading>();
    is_copy::<Search>();
    assert_eq!(size_of::<Voicing>(), 37);
}

#[test]
fn pitches_are_kept_lowest_first() {
    let given = [pitch("E4"), pitch("C3"), pitch("G3")];
    let built = Voicing::new(&given).expect("three pitches");
    assert_eq!(built.pitches(), [pitch("C3"), pitch("G3"), pitch("E4")]);
    assert_eq!(built, voicing("G3 E4 C3"));
    assert_eq!(built.bass(), pitch("C3"));
    assert_eq!(built.top(), pitch("E4"));
    assert_eq!(built.len(), 3);
}

#[test]
fn enharmonic_pitches_are_ordered_by_letter() {
    assert_eq!(voicing("Db4 C#4").to_string(), "C#4 Db4");
    // B#3 sounds as C4 and is written lower.
    assert_eq!(voicing("C4 B#3 B3").to_string(), "B3 B#3 C4");
}

#[test]
fn a_voicing_has_one_to_twelve_voices() {
    assert_eq!(Voicing::new(&[]), Err(Error::InvalidVoicing));
    let thirteen = [pitch("C4"); 13];
    assert_eq!(Voicing::new(&thirteen), Err(Error::InvalidVoicing));
    assert_eq!(Voicing::new(&thirteen[..12]).map(|v| v.len()), Ok(12));
    assert_eq!(voicing("C4").span(), Interval::PERFECT_UNISON);
}

#[test]
fn text_round_trips() {
    for text in ["C4", "C3 G3 E4", "Bb-1 F#0 Cb9", "C4 C4 E4"] {
        assert_eq!(voicing(text).to_string(), text);
    }
    assert_eq!(format!("{:#}", voicing("Bb2 F#3")), "B♭2 F♯3");
    assert_eq!(format!("[{:>10}]", voicing("C3 G3")), "[     C3 G3]");
    assert_eq!(format!("{:?}", voicing("C3 G3")), "Voicing(C3 G3)");
    for bad in ["", "   ", "C4 H4", "C4,E4", "C E G"] {
        assert_eq!(
            bad.parse::<Voicing>(),
            Err(Error::Parse {
                expected: Notation::Voicing,
                input: bad.to_owned()
            })
        );
    }
}

#[test]
fn close_position_follows_the_bass_of_the_chord() {
    let close = |symbol: &str| {
        Voicing::close(chord(symbol), 3)
            .expect("in range")
            .to_string()
    };
    assert_eq!(close("C"), "C3 E3 G3");
    assert_eq!(close("C/E"), "E3 G3 C4");
    assert_eq!(close("C/G"), "G3 C4 E4");
    assert_eq!(close("Cmaj7/B"), "B3 C4 E4 G4");
    assert_eq!(close("C/D"), "D3 E3 G3 C4");
    assert_eq!(close("F#m7b5"), "F#3 A3 C4 E4");
    assert_eq!(close("Cb"), "Cb3 Eb3 Gb3");
    for symbol in ["C", "Dm7/F", "G13", "Ebmaj9/G", "C/D"] {
        let built = Voicing::close(chord(symbol), 2).expect("in range");
        assert!(built.is_close(), "{symbol}");
        assert_eq!(built.bass().name(), chord(symbol).bass(), "{symbol}");
    }
}

#[test]
fn inversions_of_a_chord_are_rotations_of_its_voicing() {
    let root = chord("Dm7");
    let mut rotated = Voicing::close(root, 3).expect("in range");
    for number in 1..root.len() {
        rotated = rotated.rotate_up().expect("in range");
        let inversion = root.inversion(number).expect("an inversion");
        assert_eq!(
            rotated,
            Voicing::close(inversion, rotated.bass().octave()).expect("in range")
        );
    }
    let home = Voicing::close(root, 3).expect("in range");
    assert_eq!(
        rotated.rotate_up(),
        home.transpose(Interval::PERFECT_OCTAVE).ok()
    );
    assert_eq!(home.rotate_up().and_then(|up| up.rotate_down()), Some(home));
    assert_eq!(voicing("C3 G3 E4").rotate_up(), Some(voicing("G3 E4 C5")));
    assert_eq!(voicing("C3 G3 E4").rotate_down(), Some(voicing("E2 C3 G3")));
}

#[test]
fn stacked_and_open_positions() {
    let stacked = |symbol: &str| {
        Voicing::stacked(chord(symbol), 2)
            .expect("in range")
            .to_string()
    };
    assert_eq!(stacked("Cmaj9"), "C2 E2 G2 B2 D3");
    assert_eq!(stacked("Cmaj9/E"), "E2 G2 B2 D3 C4");
    assert_eq!(stacked("C/D"), "D2 C3 E3 G3");
    let open = |symbol: &str| {
        Voicing::open(chord(symbol), 2)
            .expect("in range")
            .to_string()
    };
    assert_eq!(open("Am"), "A2 E3 C4");
    assert_eq!(open("C/E"), "E2 C3 G3");
    assert_eq!(open("G7"), "G2 D3 B3 F4");
}

#[test]
fn the_drops_lower_voices_counted_from_the_top() {
    let close = voicing("C4 E4 G4 B4");
    assert_eq!(close.drop2(), Some(voicing("G3 C4 E4 B4")));
    assert_eq!(close.drop3(), Some(voicing("E3 C4 G4 B4")));
    assert_eq!(close.drop2_and_4(), Some(voicing("C3 G3 E4 B4")));
    assert_eq!(close.drop(1), Some(voicing("B3 C4 E4 G4")));
    assert_eq!(close.drop(0), None);
    assert_eq!(close.drop(5), None);
    assert_eq!(voicing("C4 E4 G4").drop2_and_4(), None);
    assert_eq!(voicing("C-128 E-128").drop2(), None);
}

#[test]
fn rootless_voicings_start_on_the_third_or_the_seventh() {
    let rootless = |symbol: &str, form| {
        Voicing::rootless(chord(symbol), form, 3)
            .expect("in range")
            .map(|voicing| voicing.to_string())
    };
    assert_eq!(
        rootless("Dm9", RootlessForm::A).as_deref(),
        Some("F3 A3 C4 E4")
    );
    assert_eq!(
        rootless("Dm9", RootlessForm::B).as_deref(),
        Some("C3 E3 F3 A3")
    );
    assert_eq!(
        rootless("Cmaj7", RootlessForm::B).as_deref(),
        Some("B3 E4 G4")
    );
    assert_eq!(rootless("C", RootlessForm::A), None);
    assert_eq!(rootless("Csus4", RootlessForm::A), None);
    assert_eq!(rootless("C6", RootlessForm::B), None);
}

#[test]
fn transposition_keeps_the_spelling() {
    let moved = voicing("C3 G3 E4")
        .transpose(Interval::MINOR_THIRD)
        .expect("in range");
    assert_eq!(moved.to_string(), "Eb3 Bb3 G4");
    assert!(voicing("C127").transpose(Interval::PERFECT_OCTAVE).is_err());
}

#[test]
fn the_search_lists_every_voicing_that_fits() {
    let search = Search::new(chord("C"), 3, pitch("C3"), pitch("C5")).expect("a search");
    let found = search.voicings();
    assert!(found.exhaustive);
    assert_eq!(
        texts(&found.items),
        ["C3 E3 G3", "C3 E3 G4", "C3 G3 E4", "C3 E4 G4", "C4 E4 G4",]
    );
    for item in &found.items {
        assert_eq!(item.pitch_class_set(), chord("C").pitch_class_set());
    }
}

#[test]
fn the_search_respects_bass_gaps_and_span() {
    let base = Search::new(chord("C/E"), 4, pitch("E2"), pitch("G4")).expect("a search");
    for item in base.voicings().items {
        assert_eq!(item.bass().name().to_string(), "E");
    }
    let tight = base.max_gap(5).max_bass_gap(12).max_span(19).voicings();
    assert!(!tight.items.is_empty());
    for item in &tight.items {
        let sounding: Vec<i32> = item
            .pitches()
            .iter()
            .map(|p| p.semitones_from_c0())
            .collect();
        assert!(sounding[1] - sounding[0] <= 12, "{item}");
        assert!(
            sounding
                .windows(2)
                .skip(1)
                .all(|pair| pair[1] - pair[0] <= 5),
            "{item}"
        );
        assert!(sounding[3] - sounding[0] <= 19, "{item}");
    }
    // A bass that is not a chord tone sounds at the bottom and nowhere else.
    let slash = Search::new(chord("C/D"), 4, pitch("D2"), pitch("C5")).expect("a search");
    for item in slash.voicings().items {
        let names: Vec<String> = item
            .pitches()
            .iter()
            .map(|p| p.name().to_string())
            .collect();
        assert_eq!(names[0], "D");
        assert!(!names[1..].contains(&"D".to_owned()), "{item}");
    }
}

#[test]
fn tones_can_be_optional_or_left_out() {
    let ninth = chord("C9");
    let range = (pitch("C3"), pitch("E4"));
    let all = Search::new(ninth, 4, range.0, range.1).expect("a search");
    assert!(
        all.voicings().items.is_empty(),
        "five tones do not fit four voices"
    );

    let no_fifth = all.optional(Interval::PERFECT_FIFTH).voicings();
    assert_eq!(
        texts(&no_fifth.items),
        [
            "C3 D3 E3 Bb3",
            "C3 D3 Bb3 E4",
            "C3 E3 Bb3 D4",
            "C3 Bb3 D4 E4"
        ]
    );

    let rootless = Search::new(ninth, 4, range.0, range.1)
        .expect("a search")
        .any_bass()
        .without(Interval::PERFECT_UNISON)
        .voicings();
    assert_eq!(
        texts(&rootless.items),
        [
            "D3 E3 G3 Bb3",
            "D3 G3 Bb3 E4",
            "E3 G3 Bb3 D4",
            "G3 Bb3 D4 E4"
        ]
    );
    // An interval the chord does not have changes nothing.
    assert_eq!(all.optional(Interval::MAJOR_SIXTH), all);
}

#[test]
fn a_search_is_bounded_and_says_so() {
    let wide = Search::new(chord("Cmaj13"), 8, pitch("A0"), pitch("C8")).expect("a search");
    let limited = wide.limit(10).voicings();
    assert_eq!(limited.items.len(), 10);
    assert!(!limited.exhaustive);

    let starved = wide.limit(usize::MAX).budget(500).voicings();
    assert!(!starved.exhaustive);
    assert!(starved.items.len() < 500);

    // Deterministic: the same search, the same answer.
    assert_eq!(wide.limit(10).voicings(), limited);
    assert_eq!(
        wide.budget(500).leading_from(&voicing("C3 E3 G3")),
        wide.budget(500).leading_from(&voicing("C3 E3 G3"))
    );

    // A limit that is exactly reached is still exhaustive.
    let exact = Search::new(chord("C"), 3, pitch("C3"), pitch("C5"))
        .expect("a search")
        .limit(5);
    assert!(exact.voicings().exhaustive);
    assert!(!exact.limit(4).voicings().exhaustive);
}

#[test]
fn a_search_needs_a_range_and_voices() {
    let c = chord("C");
    assert_eq!(
        Search::new(c, 0, pitch("C3"), pitch("C5")),
        Err(Error::InvalidVoicing)
    );
    assert_eq!(
        Search::new(c, 13, pitch("C3"), pitch("C5")),
        Err(Error::InvalidVoicing)
    );
    assert_eq!(
        Search::new(c, 3, pitch("C5"), pitch("C3")),
        Err(Error::InvalidVoicing)
    );
    let one_note = Search::new(c, 1, pitch("C3"), pitch("C3"))
        .expect("a search")
        .optional(Interval::MAJOR_THIRD)
        .optional(Interval::PERFECT_FIFTH);
    assert_eq!(texts(&one_note.voicings().items), ["C3"]);
}

#[test]
fn voice_leading_between_equal_voicings_is_voice_to_voice() {
    let leading = voicing("D3 F3 A3 C4").leading_to(&voicing("D3 F3 G3 B3"));
    let steps: Vec<i32> = leading.movements().iter().map(|m| m.semitones()).collect();
    assert_eq!(steps, [0, 0, -2, -1]);
    assert_eq!(leading.distance(), 3);
    assert_eq!(leading.largest(), 2);
    assert_eq!(leading.common_tones(), 2);
    for (index, movement) in leading.movements().iter().enumerate() {
        assert_eq!((movement.from(), movement.to()), (index, index));
    }
    // Enharmonic pitches are no distance apart.
    assert_eq!(
        voicing("C#4 E#4").leading_to(&voicing("Db4 F4")).distance(),
        0
    );
}

#[test]
fn voices_split_and_merge_between_unequal_voicings() {
    let pairs = |from: &str, to: &str| -> Vec<(usize, usize)> {
        voicing(from)
            .leading_to(&voicing(to))
            .movements()
            .iter()
            .map(|movement| (movement.from(), movement.to()))
            .collect()
    };
    assert_eq!(pairs("C4 E4 G4", "C4 G4"), [(0, 0), (1, 1), (2, 1)]);
    assert_eq!(pairs("C4", "C4 E4 G4"), [(0, 0), (0, 1), (0, 2)]);
    assert_eq!(pairs("C4 E4 G4", "B3"), [(0, 0), (1, 0), (2, 0)]);
    let there = voicing("C3 G3 E4 Bb4").leading_to(&voicing("F3 A3 C4"));
    let back = voicing("F3 A3 C4").leading_to(&voicing("C3 G3 E4 Bb4"));
    assert_eq!(there.distance(), back.distance());
}

#[test]
fn the_closest_voicing_comes_first() {
    let from = voicing("D3 F3 A3 C4");
    let search = Search::new(chord("G7"), 4, pitch("C2"), pitch("C5"))
        .expect("a search")
        .any_bass();
    let led = search.leading_from(&from);
    assert!(led.exhaustive);
    assert_eq!(led.items[0].voicing, voicing("D3 F3 G3 B3"));
    assert_eq!(led.items.len(), search.voicings().items.len());
    for pair in led.items.windows(2) {
        assert!((pair[0].distance, pair[0].largest) <= (pair[1].distance, pair[1].largest));
    }
    for item in &led.items {
        assert_eq!(item.distance, from.leading_to(&item.voicing).distance());
    }
    assert_eq!(search.limit(3).leading_from(&from).items, led.items[..3]);
}

#[test]
fn parallels_and_overlaps_are_reported() {
    // `Finding` is non-exhaustive: compare its fields.
    let finding = |kind: FindingKind, lower: usize, upper: usize| (kind, lower, upper);
    let check = |from: &Voicing, to: &Voicing| {
        check(from, to).map(|findings| {
            findings
                .into_iter()
                .map(|found| (found.kind, found.lower, found.upper))
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(
        check(&voicing("C3 G3 E4 C5"), &voicing("D3 A3 F4 D5")),
        Some(vec![
            finding(FindingKind::ParallelFifths, 0, 1),
            finding(FindingKind::ParallelOctaves, 0, 3),
        ])
    );
    // A twelfth moving to a fifth in the same direction is still parallel.
    assert_eq!(
        check(&voicing("C3 G4"), &voicing("D3 A4")),
        Some(vec![finding(FindingKind::ParallelFifths, 0, 1)])
    );
    assert_eq!(
        check(&voicing("C4 C4"), &voicing("D4 D4")),
        Some(vec![
            finding(FindingKind::ParallelUnisons, 0, 1),
            finding(FindingKind::Overlap, 0, 1),
        ])
    );
    // Repeated, contrary and oblique motion are not parallel.
    assert_eq!(check(&voicing("C3 G3"), &voicing("C3 G3")), Some(vec![]));
    assert_eq!(check(&voicing("C3 G4"), &voicing("D3 A3")), Some(vec![]));
    assert_eq!(check(&voicing("C3 G3"), &voicing("C3 A3")), Some(vec![]));
    // A diminished sixth is not a fifth.
    assert_eq!(check(&voicing("C#3 Ab3"), &voicing("D3 A3")), Some(vec![]));
    // The lower voice lands above where the upper one was.
    assert_eq!(
        check(&voicing("C4 E4"), &voicing("F4 A4")),
        Some(vec![finding(FindingKind::Overlap, 0, 1)])
    );
    assert_eq!(check(&voicing("C4 E4"), &voicing("C4 E4 G4")), None);
}
