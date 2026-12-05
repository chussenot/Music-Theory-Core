//! Benchmarks of the primitives a consumer calls often, and of parsing,
//! which it should not call often.
//!
//! Run with `cargo bench`. The numbers are for comparing one revision
//! with the next on the same machine, not for quoting.

// `criterion_group!` generates a public function with no documentation.
#![allow(missing_docs)]

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion};
use music_theory_core::chord::{self, Chord, ChordQuality};
use music_theory_core::harmony::{analyze, diatonic_chord, RomanNumeral};
use music_theory_core::key::Key;
use music_theory_core::midi::{MidiNote, OctaveConvention, PitchBend, PitchBendRange};
use music_theory_core::progression::Progression;
use music_theory_core::scale::{self, Scale, ScalePattern};
use music_theory_core::tuning::{
    Cents, Frequency, KeyboardTuning, RegularTuning, SpelledTuning, Tuning,
    TwelveToneEqualTemperament,
};
use music_theory_core::voicing::{check, Search, Voicing};
use music_theory_core::{
    AbsolutePitch, Interval, NoteName, PitchClassSet, SpelledPitch, SpellingPreference,
};

fn pitch_conversion(c: &mut Criterion) {
    let pitch: SpelledPitch = "F#3".parse().expect("valid pitch");
    let note = MidiNote::new(66).expect("valid note");
    let tuning = TwelveToneEqualTemperament::A440;
    let frequency = Frequency::new(185.0).expect("valid frequency");

    let mut group = c.benchmark_group("pitch conversion");
    group.bench_function("spelled pitch to MIDI note", |b| {
        b.iter(|| MidiNote::from_pitch(black_box(pitch), OctaveConvention::MIDDLE_C4));
    });
    group.bench_function("MIDI note to spelled pitch", |b| {
        b.iter(|| {
            black_box(note).to_spelled(OctaveConvention::MIDDLE_C4, SpellingPreference::Sharps)
        });
    });
    group.bench_function("pitch to frequency", |b| {
        b.iter(|| tuning.frequency(black_box(pitch).to_absolute()));
    });
    group.bench_function("frequency to nearest pitch", |b| {
        b.iter(|| tuning.nearest_pitch(black_box(frequency)));
    });
    group.bench_function("cents to pitch bend", |b| {
        b.iter(|| PitchBend::from_cents(black_box(Cents::new(37.0)), PitchBendRange::GENERAL_MIDI));
    });
    group.finish();
}

fn interval_calculation(c: &mut Criterion) {
    let low: SpelledPitch = "Bb2".parse().expect("valid pitch");
    let high: SpelledPitch = "F#4".parse().expect("valid pitch");
    let interval = Interval::between(low, high);

    let mut group = c.benchmark_group("interval calculation");
    group.bench_function("interval between two pitches", |b| {
        b.iter(|| Interval::between(black_box(low), black_box(high)));
    });
    group.bench_function("transpose a pitch", |b| {
        b.iter(|| black_box(low).transpose(black_box(interval)));
    });
    group.bench_function("quality and number", |b| {
        b.iter(|| {
            let interval = black_box(interval);
            (interval.quality(), interval.number())
        });
    });
    group.bench_function("invert", |b| {
        b.iter(|| black_box(interval).invert());
    });
    group.finish();
}

fn parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("parsing");
    group.bench_function("parse a spelled pitch", |b| {
        b.iter(|| black_box("Eb5").parse::<SpelledPitch>());
    });
    group.bench_function("parse an interval", |b| {
        b.iter(|| black_box("m7").parse::<Interval>());
    });
    group.bench_function("format a spelled pitch", |b| {
        let pitch: SpelledPitch = "Eb5".parse().expect("valid pitch");
        b.iter(|| black_box(pitch).to_string());
    });
    group.finish();
}

fn scales(c: &mut Criterion) {
    let scale = Scale::new(NoteName::E_FLAT, ScalePattern::DORIAN).expect("valid scale");
    let notes = scale.pitch_class_set();

    let mut group = c.benchmark_group("scales");
    group.bench_function("build a scale and sum its notes", |b| {
        b.iter(|| {
            Scale::new(black_box(NoteName::E_FLAT), ScalePattern::DORIAN).map(|scale| {
                scale
                    .notes()
                    .fold(0, |sum, note| sum + note.pitch_class().number())
            })
        });
    });
    group.bench_function("pitch at a scale offset", |b| {
        b.iter(|| black_box(scale).pitch_at(3, black_box(17)));
    });
    group.bench_function("mode of a pattern", |b| {
        b.iter(|| black_box(ScalePattern::MELODIC_MINOR).mode(black_box(7)));
    });
    group.bench_function("identify a scale (allocates)", |b| {
        b.iter(|| scale::identify(black_box(notes)));
    });
    group.finish();
}

fn chords(c: &mut Criterion) {
    let chord: Chord = "Bb13#11/D".parse().expect("valid chord");
    let notes: PitchClassSet = chord.pitch_class_set();

    let mut group = c.benchmark_group("chords");
    group.bench_function("build a chord and sum its tones", |b| {
        b.iter(|| {
            Chord::new(
                black_box(NoteName::F_SHARP),
                ChordQuality::DOMINANT_THIRTEENTH,
            )
            .map(|chord| {
                chord
                    .tones()
                    .fold(0, |sum, tone| sum + tone.pitch_class().number())
            })
        });
    });
    group.bench_function("transpose a chord", |b| {
        b.iter(|| black_box(chord).transpose(black_box(Interval::MINOR_THIRD)));
    });
    group.bench_function("parse a chord symbol", |b| {
        b.iter(|| black_box("Bb13#11/D").parse::<Chord>());
    });
    group.bench_function("format a chord symbol", |b| {
        let mut buffer = String::with_capacity(32);
        b.iter(|| {
            use std::fmt::Write;
            buffer.clear();
            write!(buffer, "{}", black_box(chord))
        });
    });
    group.bench_function("identify a chord (allocates)", |b| {
        b.iter(|| chord::identify(black_box(notes), None));
    });
    group.finish();
}

fn keys_and_harmony(c: &mut Criterion) {
    let key: Key = "Eb major".parse().expect("a key");
    let numeral: RomanNumeral = "V7/ii".parse().expect("a numeral");
    let progression: Progression = "I vi ii7 V7/V V7 I".parse().expect("a progression");
    let chord: Chord = "C7".parse().expect("a chord");
    let pitch = AbsolutePitch::from_semitones_from_c0(56).expect("in range");

    let mut group = c.benchmark_group("keys and harmony");
    group.bench_function("spell a pitch in a key", |b| {
        b.iter(|| black_box(key).spell_pitch(black_box(pitch)));
    });
    group.bench_function("signature of a key", |b| {
        b.iter(|| black_box(key).signature());
    });
    group.bench_function("numeral to chord", |b| {
        b.iter(|| black_box(numeral).chord_in(black_box(key)));
    });
    group.bench_function("diatonic seventh chord", |b| {
        b.iter(|| diatonic_chord(black_box(key).scale(), black_box(5), 4));
    });
    group.bench_function("parse a numeral", |b| {
        b.iter(|| black_box("V7/ii").parse::<RomanNumeral>());
    });
    group.bench_function("analyze a chord in a key (allocates)", |b| {
        b.iter(|| analyze(black_box(chord), black_box(key)));
    });
    group.bench_function("realize a progression (allocates)", |b| {
        b.iter(|| black_box(&progression).chords_in(black_box(key)));
    });
    group.finish();
}

fn voicings(c: &mut Criterion) {
    let chord: Chord = "Dm9".parse().expect("a chord");
    let close: Voicing = "D3 F3 A3 C4".parse().expect("a voicing");
    let next: Voicing = "D3 F3 G3 B3".parse().expect("a voicing");
    let triad: Voicing = "C4 E4 G4".parse().expect("a voicing");
    let g7: Chord = "G7".parse().expect("a chord");
    let low: SpelledPitch = "C2".parse().expect("a pitch");
    let narrow = Search::new(g7, 4, low, "C5".parse().expect("a pitch"))
        .expect("a search")
        .any_bass();
    let c13: Chord = "C13".parse().expect("a chord");
    let wide = Search::new(c13, 8, low, "C7".parse().expect("a pitch")).expect("a search");

    let mut group = c.benchmark_group("voicings");
    group.bench_function("close voicing of a chord", |b| {
        b.iter(|| Voicing::close(black_box(chord), black_box(3)));
    });
    group.bench_function("drop 2", |b| {
        b.iter(|| black_box(close).drop2());
    });
    group.bench_function("voice leading, equal voices", |b| {
        b.iter(|| black_box(close).leading_to(black_box(&next)).distance());
    });
    group.bench_function("voice leading, four voices to three", |b| {
        b.iter(|| black_box(close).leading_to(black_box(&triad)).distance());
    });
    group.bench_function("check two voicings", |b| {
        b.iter(|| check(black_box(&close), black_box(&next)));
    });
    group.bench_function("search: G7, 4 voices, 3 octaves (allocates)", |b| {
        b.iter(|| black_box(narrow).limit(usize::MAX).voicings().items.len());
    });
    group.bench_function(
        "closest voicing: G7, 4 voices, 3 octaves (allocates)",
        |b| {
            b.iter(|| black_box(narrow).limit(1).leading_from(black_box(&close)));
        },
    );
    group.bench_function(
        "search: C13, 8 voices, 5 octaves, budget spent (allocates)",
        |b| {
            b.iter(|| black_box(wide).limit(usize::MAX).voicings().items.len());
        },
    );
    group.finish();
}

fn tunings_and_analysis(c: &mut Criterion) {
    let keyboard = KeyboardTuning::werckmeister_iii(Frequency::A440);
    let regular = RegularTuning::quarter_comma_meantone(Frequency::A440);
    let spelled: SpelledPitch = "G#4".parse().expect("a pitch");
    let frequency = Frequency::new(417.3).expect("a frequency");
    let partial: PitchClassSet = [NoteName::C, NoteName::E, NoteName::B_FLAT]
        .iter()
        .map(|name| name.pitch_class())
        .collect();
    let weights = [5.0, 0.0, 3.0, 0.0, 4.0, 2.0, 0.0, 4.0, 0.0, 2.0, 0.0, 1.0];
    let chord: Chord = "G7".parse().expect("a chord");

    let mut group = c.benchmark_group("tunings and analysis");
    group.bench_function("keyboard tuning: pitch to frequency", |b| {
        b.iter(|| black_box(keyboard).frequency(black_box(spelled.to_absolute())));
    });
    group.bench_function("regular tuning: spelled pitch to frequency", |b| {
        b.iter(|| black_box(regular).frequency_of(black_box(spelled)));
    });
    group.bench_function("keyboard tuning: nearest pitch", |b| {
        b.iter(|| black_box(keyboard).nearest_pitch(black_box(frequency)));
    });
    group.bench_function("build a temperament", |b| {
        b.iter(|| KeyboardTuning::vallotti(black_box(Frequency::A440)));
    });
    group.bench_function("identify a chord with omissions (allocates)", |b| {
        b.iter(|| chord::identify_partial(black_box(partial), None));
    });
    group.bench_function("estimate a key (allocates)", |b| {
        b.iter(|| music_theory_core::key::estimate(black_box(&weights)));
    });
    group.bench_function("scales for a chord (allocates)", |b| {
        b.iter(|| music_theory_core::harmony::scales_for(black_box(chord)));
    });
    group.finish();
}

criterion_group!(
    benches,
    pitch_conversion,
    interval_calculation,
    parsing,
    scales,
    chords,
    keys_and_harmony,
    voicings,
    tunings_and_analysis
);
criterion_main!(benches);
