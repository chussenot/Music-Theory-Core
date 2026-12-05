//! Laws that hold for every pitch-class set, scale and chord, checked on
//! generated values.

use music_theory_core::chord::{self, Chord, ChordQuality};
use music_theory_core::scale::{self, Scale, ScalePattern};
use music_theory_core::{Accidental, Interval, NoteLetter, NoteName, PitchClass, PitchClassSet};
use proptest::prelude::*;

/// The major or perfect interval spanning `steps`, raised by
/// `alteration` semitones.
fn spelled(steps: i32, alteration: i32) -> Interval {
    let index = usize::try_from(steps.rem_euclid(7)).expect("not negative");
    let natural = 12 * steps.div_euclid(7) + [0, 2, 4, 5, 7, 9, 11][index];
    Interval::from_steps_and_semitones(steps, natural + alteration).expect("small")
}

fn set() -> impl Strategy<Value = PitchClassSet> {
    (0u16..4096).prop_map(|bits| PitchClassSet::from_bits(bits).expect("twelve bits"))
}

/// Names with up to two accidentals.
fn name() -> impl Strategy<Value = NoteName> {
    (prop::sample::select(NoteLetter::ALL.to_vec()), -2i8..=2)
        .prop_map(|(letter, accidental)| NoteName::new(letter, Accidental::new(accidental)))
}

/// An ascending interval from a second to a fourteenth, at most doubly
/// altered: everything a chord quality may hold above its root.
fn chord_interval() -> impl Strategy<Value = Interval> {
    (1i32..=13, -2i32..=2).prop_map(|(steps, alteration)| spelled(steps, alteration))
}

/// Any valid chord quality, most of them far from any named chord.
fn quality() -> impl Strategy<Value = ChordQuality> {
    prop::collection::vec(chord_interval(), 1..ChordQuality::MAX_TONES).prop_filter_map(
        "not a chord quality",
        |mut intervals| {
            intervals.push(Interval::PERFECT_UNISON);
            ChordQuality::new(&intervals).ok()
        },
    )
}

/// Any valid scale pattern: a subset of the twelve semitones, each
/// spelled on some letter.
fn pattern() -> impl Strategy<Value = ScalePattern> {
    prop::collection::vec((1i32..12, 0i32..7), 0..11).prop_filter_map(
        "not a scale pattern",
        |mut notes| {
            notes.sort_unstable();
            notes.dedup_by_key(|note| note.0);
            let mut intervals = vec![Interval::PERFECT_UNISON];
            for (semitones, steps) in notes {
                intervals.push(Interval::from_steps_and_semitones(steps, semitones).ok()?);
            }
            ScalePattern::new(&intervals).ok()
        },
    )
}

fn built_in_pattern() -> impl Strategy<Value = ScalePattern> {
    prop::sample::select(ScalePattern::NAMED.to_vec()).prop_map(|(_, pattern)| pattern)
}

fn built_in_quality() -> impl Strategy<Value = ChordQuality> {
    prop::sample::select(ChordQuality::NAMED.to_vec()).prop_map(|(_, quality)| quality)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    // Pitch-class sets.

    #[test]
    fn a_set_holds_what_was_put_in(classes in prop::collection::vec(0i32..12, 0..20)) {
        let set: PitchClassSet = classes.iter().map(|&c| PitchClass::from_semitones(c)).collect();
        for class in PitchClass::ALL {
            prop_assert_eq!(set.contains(class), classes.contains(&i32::from(class.number())));
        }
        prop_assert_eq!(set.iter().count(), set.len());
        prop_assert!(set.iter().zip(set.iter().skip(1)).all(|(a, b)| a < b));
    }

    #[test]
    fn transposing_a_set_moves_every_member(set in set(), semitones in -30i32..=30) {
        let moved = set.transpose(semitones);
        prop_assert_eq!(moved.len(), set.len());
        for class in set {
            prop_assert!(moved.contains(class.transpose(semitones)));
        }
        prop_assert_eq!(moved.transpose(-semitones), set);
        prop_assert_eq!(moved.interval_vector(), set.interval_vector());
    }

    #[test]
    fn set_operations_are_those_of_sets(a in set(), b in set()) {
        prop_assert_eq!((a | b).len() + (a & b).len(), a.len() + b.len());
        prop_assert_eq!((a - b) | (a & b), a);
        prop_assert_eq!(!!a, a);
        prop_assert_eq!(a.is_subset_of(b), a & b == a);
        prop_assert_eq!(!(a | b), !a & !b);
    }

    #[test]
    fn an_interval_vector_counts_every_pair_once(set in set()) {
        let pairs = set.len() * set.len().saturating_sub(1) / 2;
        let counted: usize = set.interval_vector().iter().map(|&count| usize::from(count)).sum();
        prop_assert_eq!(counted, pairs);
    }

    // Scales.

    #[test]
    fn a_scale_starts_on_its_tonic_and_rises(tonic in name(), pattern in pattern()) {
        let scale = Scale::new(tonic, pattern).expect("few accidentals");
        prop_assert_eq!(scale.note(1), Some(tonic));
        prop_assert_eq!(scale.notes().len(), pattern.len());
        prop_assert_eq!(scale.pitch_class_set().len(), pattern.len());
        for (index, note) in scale.notes().enumerate() {
            prop_assert_eq!(scale.degree_of(note), Some(index + 1));
            prop_assert_eq!(tonic.interval_to(note), pattern.intervals()[index]);
        }
    }

    #[test]
    fn the_modes_of_a_pattern_cycle_back_to_it(pattern in pattern(), degree in 1usize..=12) {
        let Some(mode) = pattern.mode(degree) else {
            prop_assert!(degree > pattern.len());
            return Ok(());
        };
        // Still a valid pattern, through the same pitch classes.
        prop_assert_eq!(ScalePattern::new(mode.intervals()), Ok(mode));
        let shift = pattern.intervals()[degree - 1].semitones();
        prop_assert_eq!(mode.pitch_class_set().transpose(shift), pattern.pitch_class_set());
        // Rotating the rest of the way round comes home.
        let back = pattern.len() - degree + 2;
        let home = if degree == 1 { mode.mode(1) } else { mode.mode(back) };
        prop_assert_eq!(home, Some(pattern));
        prop_assert!(mode.mode_of(pattern).is_some());
    }

    #[test]
    fn a_mode_of_a_scale_has_the_same_notes(
        tonic in name(), pattern in built_in_pattern(), degree in 1usize..=12,
    ) {
        let scale = Scale::new(tonic, pattern).expect("few accidentals");
        if let Some(mode) = scale.mode(degree) {
            prop_assert_eq!(mode.pitch_class_set(), scale.pitch_class_set());
            let mut expected: Vec<NoteName> = scale.notes().collect();
            expected.rotate_left(degree - 1);
            // A scale with one letter used twice may respell a note in a
            // mode; the others keep every spelling.
            if pattern.len() == 7 {
                prop_assert_eq!(mode.notes().collect::<Vec<_>>(), expected);
            }
        }
    }

    #[test]
    fn walking_a_scale_by_its_length_climbs_an_octave(
        tonic in name(), pattern in pattern(), octave in 0i8..=8, offset in -40i32..=40,
    ) {
        let scale = Scale::new(tonic, pattern).expect("few accidentals");
        let length = i32::try_from(scale.len()).expect("at most twelve");
        let here = scale.pitch_at(octave, offset).expect("in range");
        let above = scale.pitch_at(octave, offset + length).expect("in range");
        prop_assert_eq!(here.interval_to(above), Interval::PERFECT_OCTAVE);
        prop_assert!(scale.contains(here.name()));
        if length > 1 {
            let next = scale.pitch_at(octave, offset + 1).expect("in range");
            prop_assert!(next.to_absolute() > here.to_absolute());
        }
        prop_assert_eq!(scale.pitch_at(octave, 0), Ok(tonic.in_octave(octave)));
    }

    #[test]
    fn every_scale_is_identified_from_its_own_notes(
        tonic in 0i32..12, pattern in built_in_pattern(),
    ) {
        let tonic = PitchClass::from_semitones(tonic);
        let notes = pattern.pitch_class_set().transpose(i32::from(tonic.number()));
        let candidates = scale::identify(notes);
        prop_assert!(candidates.iter().any(|c| c.tonic == tonic && c.pattern == pattern && c.unused == 0));
        // Ranked by completeness, and every candidate holds the notes.
        prop_assert!(candidates.windows(2).all(|pair| pair[0].unused <= pair[1].unused));
        for candidate in candidates {
            let members = candidate.pattern.pitch_class_set().transpose(i32::from(candidate.tonic.number()));
            prop_assert!(notes.is_subset_of(members));
            prop_assert_eq!(members.len() - notes.len(), candidate.unused);
        }
    }

    // Chords.

    #[test]
    fn every_quality_survives_its_symbol(quality in quality()) {
        let symbol = quality.to_string();
        prop_assert_eq!(symbol.parse(), Ok(quality), "symbol {:?}", symbol);
        let unicode = format!("{quality:#}");
        prop_assert_eq!(unicode.parse(), Ok(quality), "symbol {:?}", unicode);
    }

    #[test]
    fn every_chord_survives_its_symbol(
        root in name(), quality in quality(), bass in prop::option::of(name()),
    ) {
        let chord = Chord::new(root, quality).expect("few accidentals");
        let chord = bass.map_or(chord, |bass| chord.with_bass(bass));
        let symbol = chord.to_string();
        prop_assert_eq!(symbol.parse(), Ok(chord), "symbol {:?}", symbol);
        let unicode = format!("{chord:#}");
        prop_assert_eq!(unicode.parse(), Ok(chord), "symbol {:?}", unicode);
    }

    #[test]
    fn parsing_a_chord_never_panics(input in "[A-G][#b]?[a-zA-Z0-9#b/()+°øΔ-]{0,12}") {
        if let Ok(chord) = input.parse::<Chord>() {
            // Whatever is read is written back as something that reads
            // the same.
            prop_assert_eq!(chord.to_string().parse(), Ok(chord));
        }
    }

    #[test]
    fn the_tones_of_a_chord_are_its_intervals_above_the_root(root in name(), quality in quality()) {
        let chord = Chord::new(root, quality).expect("few accidentals");
        prop_assert_eq!(chord.tones().len(), quality.len());
        for (tone, &interval) in chord.tones().zip(quality.intervals()) {
            prop_assert_eq!(root.transpose(interval), Ok(tone));
        }
        prop_assert_eq!(chord.pitch_class_set().len(), quality.len());
    }

    #[test]
    fn inverting_a_chord_changes_only_the_bass(root in name(), quality in quality(), number in 0usize..8) {
        let chord = Chord::new(root, quality).expect("few accidentals");
        let Some(inverted) = chord.inversion(number) else {
            prop_assert!(number >= chord.len());
            return Ok(());
        };
        prop_assert_eq!(inverted.root(), root);
        prop_assert_eq!(inverted.quality(), quality);
        prop_assert_eq!(inverted.pitch_class_set(), chord.pitch_class_set());
        prop_assert_eq!(inverted.inversion_number(), Some(number));
        prop_assert_eq!(inverted.is_root_position(), number == 0);
        prop_assert_eq!(inverted.inversion(0), Some(chord));
    }

    #[test]
    fn transposing_a_chord_transposes_its_tones(
        root in name(), quality in quality(), steps in -7i32..=7, alteration in -1i32..=1,
    ) {
        let interval = spelled(steps, alteration);
        let chord = Chord::new(root, quality).expect("few accidentals").inversion(1).expect("two tones");
        let moved = chord.transpose(interval).expect("few accidentals");
        prop_assert_eq!(moved.quality(), quality);
        for (before, after) in chord.tones().zip(moved.tones()) {
            prop_assert_eq!(before.transpose(interval), Ok(after));
        }
        prop_assert_eq!(chord.bass().transpose(interval), Ok(moved.bass()));
        prop_assert_eq!(moved.transpose(-interval), Ok(chord));
    }

    #[test]
    fn every_chord_is_identified_from_its_own_notes(
        root in 0i32..12, quality in built_in_quality(), inversion in 0usize..7,
    ) {
        let root = PitchClass::from_semitones(root);
        let notes = quality.pitch_class_set().transpose(i32::from(root.number()));
        let bass = quality
            .intervals()
            .get(inversion)
            .map(|interval| root.transpose(interval.semitones()));
        let candidates = chord::identify(notes, bass);
        prop_assert!(candidates.iter().any(|c| c.root == root && c.quality == quality));
        // Root-position readings first, and every candidate is the notes.
        prop_assert!(candidates.windows(2).all(|pair| pair[0].bass.is_none() || pair[1].bass.is_some()));
        for candidate in candidates {
            let sounding = candidate.quality.pitch_class_set().transpose(i32::from(candidate.root.number()));
            prop_assert_eq!(sounding, notes);
            prop_assert_eq!(candidate.bass, bass.filter(|&bass| bass != candidate.root));
        }
    }
}

/// Keys, degrees, Roman numerals and progressions.
mod harmony {
    use super::{name, quality};
    use music_theory_core::harmony::{analyze, diatonic_chord, RomanNumeral};
    use music_theory_core::key::{Degree, Key, KeySignature, Mode};
    use music_theory_core::progression::Progression;
    use music_theory_core::{Accidental, NoteLetter, PitchClass};
    use proptest::prelude::*;

    fn mode() -> impl Strategy<Value = Mode> {
        prop::sample::select(vec![Mode::Major, Mode::Minor])
    }

    /// Any key on a tonic with up to two accidentals: the thirty common
    /// ones and many that are only theoretical.
    fn key() -> impl Strategy<Value = Key> {
        (name(), mode()).prop_map(|(tonic, mode)| Key::new(tonic, mode).expect("in range"))
    }

    fn degree() -> impl Strategy<Value = Degree> {
        (1u8..=7, -2i8..=2).prop_map(|(number, alteration)| {
            Degree::new(number, Accidental::new(alteration)).expect("one to seven")
        })
    }

    fn numeral() -> impl Strategy<Value = RomanNumeral> {
        (degree(), quality(), prop::option::of((degree(), mode()))).prop_map(
            |(degree, quality, target)| {
                let numeral = RomanNumeral::new(degree, quality);
                match target {
                    Some((target, mode)) => numeral.applied_to(target, mode),
                    None => numeral,
                }
            },
        )
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(2000))]

        #[test]
        fn a_key_and_its_relative_share_a_signature(key in key()) {
            let relative = key.relative().expect("in range");
            prop_assert_eq!(relative.signature(), key.signature());
            prop_assert_eq!(relative.relative(), Ok(key));
            prop_assert_eq!(relative.pitch_class_set(), key.pitch_class_set());
            prop_assert_eq!(key.parallel().expect("in range").parallel(), Ok(key));
            prop_assert_eq!(key.circle_distance(relative), 0);
        }

        #[test]
        fn a_signature_names_the_notes_of_its_keys(key in key()) {
            let signature = key.signature();
            for note in key.scale().notes() {
                prop_assert_eq!(signature.note(note.letter()), note);
            }
            let altered: i32 = NoteLetter::ALL
                .iter()
                .map(|&letter| i32::from(signature.accidental_of(letter).semitones()))
                .sum();
            prop_assert_eq!(altered, signature.fifths());
            let own = match key.mode() {
                Mode::Major => signature.major_key(),
                Mode::Minor => signature.minor_key(),
            };
            prop_assert_eq!(own, Ok(key));
        }

        #[test]
        fn signatures_alter_whole_letters(fifths in -889i32..=889) {
            let signature = KeySignature::new(fifths).expect("in range");
            let total: i32 = NoteLetter::ALL
                .iter()
                .map(|&letter| i32::from(signature.accidental_of(letter).semitones()))
                .sum();
            prop_assert_eq!(total, fifths);
            prop_assert_eq!(i32::from(signature.sharps()) - i32::from(signature.flats()), fifths);
        }

        #[test]
        fn the_dominant_key_has_one_more_sharp(key in key()) {
            let dominant = key.dominant().expect("in range");
            prop_assert_eq!(key.fifths_to(dominant), 1);
            prop_assert_eq!(dominant.subdominant(), Ok(key));
            prop_assert_eq!(key.circle_distance(dominant), 1);
        }

        #[test]
        fn the_simplest_enharmonic_key_sounds_the_same(key in key()) {
            let simplest = key.simplest_enharmonic().expect("in range");
            prop_assert!(simplest.is_enharmonic_with(key));
            prop_assert!(simplest.signature().fifths().abs() <= 6);
            prop_assert_eq!(simplest.simplest_enharmonic(), Ok(simplest));
            if key.signature().fifths().abs() <= 6 {
                prop_assert_eq!(simplest, key);
            }
        }

        #[test]
        fn a_degree_and_its_note_determine_each_other(key in key(), degree in degree()) {
            let note = key.note_at(degree).expect("in range");
            prop_assert_eq!(key.degree_of(note), Ok(degree));
            prop_assert_eq!(degree.to_string().parse(), Ok(degree));
            prop_assert_eq!(format!("{degree:#}").parse(), Ok(degree));
        }

        #[test]
        fn a_key_names_each_pitch_class_once_and_truly(key in key(), semitones in 0i32..12) {
            let class = PitchClass::from_semitones(semitones);
            let note = key.spell(class).expect("in range");
            prop_assert_eq!(note.pitch_class(), class);
            // A note of the key keeps the name the key gives it.
            if let Some(position) = key.scale().degree_of_pitch_class(class) {
                prop_assert_eq!(key.scale().note(position), Some(note));
            }
        }

        #[test]
        fn every_numeral_survives_its_text(numeral in numeral()) {
            let text = numeral.to_string();
            prop_assert_eq!(text.parse(), Ok(numeral), "{}", text);
            let unicode = format!("{numeral:#}");
            prop_assert_eq!(unicode.parse(), Ok(numeral), "{}", unicode);
        }

        #[test]
        fn parsing_a_numeral_never_panics(input in "[b#]{0,2}[IViv]{0,4}[a-zA-Z0-9#b/()+°øΔ-]{0,10}") {
            if let Ok(numeral) = input.parse::<RomanNumeral>() {
                prop_assert_eq!(numeral.to_string().parse(), Ok(numeral));
            }
        }

        #[test]
        fn a_numeral_and_its_chord_determine_each_other(
            key in key(),
            degree in degree(),
            quality in quality(),
        ) {
            let numeral = RomanNumeral::new(degree, quality);
            let chord = numeral.chord_in(key).expect("in range");
            prop_assert_eq!(key.degree_of(chord.root()), Ok(degree));
            prop_assert_eq!(RomanNumeral::from_chord(chord, key), Ok(numeral));
        }

        #[test]
        fn an_applied_numeral_is_read_in_the_key_of_its_target(
            key in key(),
            numeral in numeral(),
        ) {
            let chord = numeral.chord_in(key).expect("in range");
            if let Some((target, mode)) = numeral.target() {
                let local = Key::new(key.note_at(target).expect("in range"), mode);
                let local = local.expect("in range");
                let plain = RomanNumeral::new(numeral.degree(), numeral.quality());
                prop_assert_eq!(plain.chord_in(local), Ok(chord));
            }
        }

        #[test]
        fn every_reading_of_a_chord_is_that_chord(
            key in key(),
            degree in degree(),
            quality in quality(),
        ) {
            let chord = RomanNumeral::new(degree, quality).chord_in(key).expect("in range");
            let readings = analyze(chord, key).expect("in range");
            prop_assert!(!readings.is_empty());
            prop_assert!(readings.windows(2).all(|pair| pair[0].source <= pair[1].source));
            for reading in readings {
                prop_assert_eq!(reading.numeral.chord_in(key), Ok(chord));
            }
        }

        #[test]
        fn diatonic_chords_use_the_notes_of_their_scale(
            key in key(),
            degree in 1usize..=7,
            tones in 2usize..=7,
        ) {
            let scale = key.scale();
            let chord = diatonic_chord(scale, degree, tones).expect("a chord");
            prop_assert_eq!(chord.len(), tones);
            prop_assert_eq!(Some(chord.root()), scale.note(degree));
            prop_assert!(chord.tones().all(|tone| scale.contains(tone)));
        }

        #[test]
        fn a_progression_survives_its_text_and_any_key(
            numerals in prop::collection::vec(numeral(), 0..8),
            key in key(),
        ) {
            let progression = Progression::new(numerals);
            prop_assert_eq!(progression.to_string().parse(), Ok(progression.clone()));
            let chords = progression.chords_in(key).expect("in range");
            prop_assert_eq!(chords.len(), progression.len());
            let plain: Progression = progression
                .numerals()
                .iter()
                .filter(|numeral| !numeral.is_applied())
                .copied()
                .collect();
            let chords = plain.chords_in(key).expect("in range");
            prop_assert_eq!(Progression::from_chords(&chords, key), Ok(plain));
        }
    }
}
