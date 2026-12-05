//! Proves what the documentation promises: operations on the value types
//! do not allocate, so they are safe to call from an audio callback.
//!
//! A counting allocator records every allocation made by the current
//! thread. This is the one place in the repository with `unsafe` code:
//! implementing `GlobalAlloc` requires it.
#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::fmt::Write;
use std::hint::black_box;

use music_theory_core::chord::{Chord, ChordQuality};
use music_theory_core::harmony::{diatonic_chord, dominant_of, tritone_substitute, RomanNumeral};
use music_theory_core::key::{Degree, Key};
use music_theory_core::midi::{MidiNote, OctaveConvention, PitchBend, PitchBendRange};
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::tuning::{
    Cents, Frequency, KeyboardTuning, RegularTuning, SpelledTuning, Tuning,
    TwelveToneEqualTemperament,
};
use music_theory_core::voicing::{RootlessForm, Voicing};
use music_theory_core::{
    AbsolutePitch, Interval, NoteName, PitchClassSet, SpelledPitch, SpellingPreference,
};

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

// SAFETY: every method forwards to the system allocator unchanged; the
// counter is a thread-local `Cell` with a constant initializer, which
// neither allocates nor runs a destructor.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        // SAFETY: the caller upholds `GlobalAlloc::alloc`'s contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: `pointer` came from `System.alloc` with this layout.
        unsafe { System.dealloc(pointer, layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        // SAFETY: the caller upholds `GlobalAlloc::realloc`'s contract.
        unsafe { System.realloc(pointer, layout, size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// How many allocations `work` makes on this thread.
fn allocations(work: impl FnOnce()) -> usize {
    let before = ALLOCATIONS.with(Cell::get);
    work();
    ALLOCATIONS.with(Cell::get) - before
}

/// A fixed buffer to format into, as realtime code would.
struct Buffer {
    bytes: [u8; 256],
    len: usize,
}

impl Write for Buffer {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let end = self.len + s.len();
        self.bytes
            .get_mut(self.len..end)
            .ok_or(std::fmt::Error)?
            .copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

fn formatted(value: impl std::fmt::Display) -> usize {
    let mut buffer = Buffer {
        bytes: [0; 256],
        len: 0,
    };
    write!(buffer, "{value} {value:#} {value:>12}").expect("the text fits");
    buffer.len
}

#[test]
fn the_counter_sees_allocations() {
    assert!(allocations(|| drop(black_box(vec![1u8; 32]))) > 0);
    assert!(
        allocations(|| drop(black_box("x".parse::<SpelledPitch>()))) > 0,
        "a parse error owns its input"
    );
}

#[test]
fn pitch_and_interval_operations_do_not_allocate() {
    // Parsing valid text does not allocate either; do it inside.
    let count = allocations(|| {
        let pitch: SpelledPitch = black_box("F#4").parse().expect("a pitch");
        let interval: Interval = black_box("m7").parse().expect("an interval");
        let moved = pitch.transpose(interval).expect("in range");
        black_box(pitch.interval_to(moved).invert().simple() + Interval::MAJOR_SECOND);
        black_box(moved.respell(SpellingPreference::Flats).expect("in range"));
        black_box(
            moved
                .to_absolute()
                .spell(SpellingPreference::Sharps)
                .expect("in range"),
        );
        black_box(
            NoteName::from_fifths(black_box(6))
                .expect("in range")
                .pitch_class(),
        );
        black_box(formatted(moved) + formatted(interval) + formatted(pitch.name()));
    });
    assert_eq!(count, 0);
}

#[test]
fn midi_and_tuning_operations_do_not_allocate() {
    let count = allocations(|| {
        let note = MidiNote::new(black_box(61)).expect("in range");
        let pitch = note
            .to_pitch(OctaveConvention::MIDDLE_C3)
            .expect("in range");
        black_box(MidiNote::from_pitch(pitch, OctaveConvention::MIDDLE_C3).expect("in range"));
        black_box(
            note.to_spelled(OctaveConvention::MIDDLE_C4, SpellingPreference::Flats)
                .expect("in range"),
        );

        let tuning =
            TwelveToneEqualTemperament::new(Frequency::new(black_box(442.0)).expect("valid"));
        let frequency =
            tuning.frequency(AbsolutePitch::A4.transpose(black_box(3)).expect("in range"));
        let (nearest, deviation) = tuning
            .nearest_pitch(frequency.shifted_by(Cents::new(30.0)).expect("valid"))
            .expect("in range");
        black_box(nearest);
        let bend =
            PitchBend::from_cents(deviation, PitchBendRange::GENERAL_MIDI).expect("in range");
        black_box(bend.to_data_bytes());
        black_box(formatted(frequency) + formatted(deviation) + formatted(note));
    });
    assert_eq!(count, 0);
}

#[test]
fn scale_operations_do_not_allocate() {
    let count = allocations(|| {
        let pattern: ScalePattern = black_box("dorian").parse().expect("a pattern");
        let scale = Scale::new(black_box(NoteName::E_FLAT), pattern).expect("in range");
        let mut classes = PitchClassSet::EMPTY;
        for note in scale.notes() {
            classes = classes.with(note.pitch_class());
        }
        black_box(classes.transpose(5).interval_vector());
        black_box(scale.pitch_class_set() == classes);
        for offset in -20..20 {
            black_box(scale.pitch_at(4, offset).expect("in range"));
        }
        black_box(scale.degree_of(NoteName::B_FLAT));
        let mode = scale.mode(black_box(4)).expect("seven modes");
        black_box(mode.pattern().mode_of(ScalePattern::MAJOR));
        black_box(mode.transpose(Interval::MAJOR_THIRD).expect("in range"));
        let custom = ScalePattern::new(&[
            Interval::PERFECT_UNISON,
            Interval::MINOR_THIRD,
            Interval::PERFECT_FIFTH,
        ]);
        black_box(custom.expect("valid").name());
        black_box(formatted(scale) + formatted(mode.pattern()) + formatted(classes));
    });
    assert_eq!(count, 0);
}

#[test]
fn chord_operations_do_not_allocate() {
    let count = allocations(|| {
        let chord: Chord = black_box("Bb13#11/D").parse().expect("a chord");
        let mut classes = PitchClassSet::EMPTY;
        for tone in chord.tones() {
            classes = classes.with(tone.pitch_class());
        }
        black_box(classes == chord.pitch_class_set());
        let moved = chord
            .transpose(black_box(Interval::MINOR_THIRD))
            .expect("in range");
        black_box(moved.inversion(2).and_then(Chord::inversion_number));
        black_box(moved.is_enharmonic_with(chord));
        let built = Chord::new(NoteName::F_SHARP, ChordQuality::HALF_DIMINISHED).expect("in range");
        black_box(built.contains(NoteName::C));
        let quality = ChordQuality::new(&[
            Interval::PERFECT_UNISON,
            Interval::PERFECT_FOURTH,
            Interval::MINOR_SEVENTH,
        ]);
        black_box(quality.expect("valid").name());
        black_box(formatted(chord) + formatted(moved) + formatted(built.quality()));
    });
    assert_eq!(count, 0);
}

#[test]
fn key_operations_do_not_allocate() {
    let count = allocations(|| {
        let key: Key = black_box("Eb minor").parse().expect("a key");
        let signature = key.signature();
        black_box(signature.altered().count());
        black_box(signature.major_key().expect("in range"));
        let related = [
            key.relative(),
            key.parallel(),
            key.dominant(),
            key.subdominant(),
            key.simplest_enharmonic(),
            key.transpose(Interval::MAJOR_THIRD),
        ];
        for other in related {
            let other = other.expect("in range");
            black_box(key.circle_distance(other) + u8::from(key.is_enharmonic_with(other)));
        }
        // The path a MIDI note takes to a name in a key.
        for number in 0..=127 {
            let pitch = MidiNote::new(number)
                .and_then(|note| note.to_pitch(OctaveConvention::MIDDLE_C4))
                .expect("in range");
            black_box(key.spell_pitch(pitch).expect("in range"));
        }
        let degree: Degree = black_box("b6").parse().expect("a degree");
        let note = key.note_at(degree).expect("in range");
        black_box(key.degree_of(note).expect("in range") == degree);
        black_box(formatted(key) + formatted(signature) + formatted(degree));
    });
    assert_eq!(count, 0);
}

#[test]
fn numeral_operations_do_not_allocate() {
    let count = allocations(|| {
        let key: Key = black_box("F# major").parse().expect("a key");
        let numeral: RomanNumeral = black_box("viio7/ii").parse().expect("a numeral");
        let chord = numeral.chord_in(key).expect("in range");
        black_box(RomanNumeral::from_chord(chord, key).expect("in range"));
        black_box(numeral.function());
        for degree in 1..=7 {
            black_box(diatonic_chord(key.scale(), degree, 4).expect("a chord"));
        }
        let dominant = dominant_of(chord).expect("in range");
        black_box(tritone_substitute(dominant).expect("in range"));
        black_box(formatted(numeral) + formatted(chord));
    });
    assert_eq!(count, 0);
}

#[test]
fn voicing_operations_do_not_allocate() {
    let count = allocations(|| {
        let chord: Chord = black_box("Dm9/F").parse().expect("a chord");
        let close = Voicing::close(chord, 3).expect("in range");
        let stacked = Voicing::stacked(chord, 3).expect("in range");
        let open = Voicing::open(chord, 3).expect("in range");
        let rootless = Voicing::rootless(chord, RootlessForm::A, 3)
            .expect("in range")
            .expect("a third and a seventh");
        let parsed: Voicing = black_box("C3 G3 E4 Bb4").parse().expect("a voicing");
        for voicing in [close, stacked, open, rootless, parsed] {
            black_box(voicing.drop2());
            black_box(voicing.drop3());
            black_box(voicing.drop2_and_4());
            black_box(voicing.rotate_up());
            black_box(voicing.rotate_down());
            black_box(voicing.transpose(Interval::MINOR_THIRD).expect("in range"));
            black_box(voicing.span().semitones() + i32::from(voicing.is_close()));
            black_box(voicing.pitch_class_set());
            // Equal and unequal numbers of voices.
            let leading = voicing.leading_to(&parsed);
            black_box(leading.distance() + leading.largest());
            black_box(leading.common_tones());
            black_box(formatted(voicing));
        }
    });
    assert_eq!(count, 0);
}

#[test]
fn temperaments_do_not_allocate() {
    let count = allocations(|| {
        let a4 = black_box(Frequency::A440);
        let pitch: SpelledPitch = black_box("G#3").parse().expect("a pitch");
        let keyboards = [
            KeyboardTuning::equal(a4),
            KeyboardTuning::pythagorean(a4),
            KeyboardTuning::quarter_comma_meantone(a4),
            KeyboardTuning::werckmeister_iii(a4),
            KeyboardTuning::kirnberger_iii(a4),
            KeyboardTuning::vallotti(a4),
            KeyboardTuning::just(a4).transposed_to(pitch.pitch_class()),
        ];
        for tuning in keyboards {
            let frequency = tuning.frequency(pitch.to_absolute());
            black_box(tuning.nearest_pitch(frequency).expect("in range"));
            black_box(tuning.deviation(pitch.pitch_class()));
            black_box(tuning.frequency_of(pitch));
        }
        let regular = RegularTuning::meantone(black_box(1.0 / 6.0), a4).expect("in range");
        black_box(regular.frequency_of(pitch));
        black_box(regular.keyboard(NoteName::E_FLAT).expect("a keyboard"));
        black_box(TwelveToneEqualTemperament::A440.frequency_of(pitch));
        black_box(Cents::from_ratio(3, 2));
    });
    assert_eq!(count, 0);
}
