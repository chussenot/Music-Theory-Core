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
use music_theory_core::midi::{MidiNote, OctaveConvention, PitchBend, PitchBendRange};
use music_theory_core::scale::{self, Scale, ScalePattern};
use music_theory_core::tuning::{Cents, Frequency, Tuning, TwelveToneEqualTemperament};
use music_theory_core::{Interval, NoteName, PitchClassSet, SpelledPitch, SpellingPreference};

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

criterion_group!(
    benches,
    pitch_conversion,
    interval_calculation,
    parsing,
    scales,
    chords
);
criterion_main!(benches);
