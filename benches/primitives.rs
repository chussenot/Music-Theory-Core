//! Benchmarks of the primitives a consumer calls often, and of parsing,
//! which it should not call often.
//!
//! Run with `cargo bench`. The numbers are for comparing one revision
//! with the next on the same machine, not for quoting.

// `criterion_group!` generates a public function with no documentation.
#![allow(missing_docs)]

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion};
use music_theory_core::midi::{MidiNote, OctaveConvention, PitchBend, PitchBendRange};
use music_theory_core::tuning::{Cents, Frequency, Tuning, TwelveToneEqualTemperament};
use music_theory_core::{Interval, SpelledPitch, SpellingPreference};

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

criterion_group!(benches, pitch_conversion, interval_calculation, parsing);
criterion_main!(benches);
