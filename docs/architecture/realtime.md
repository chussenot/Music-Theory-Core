---
title: Realtime Considerations
description: Which operations are safe on an audio thread, which are not, and how the library keeps the two apart.
status: current
category: architecture
tags:
  - architecture
  - realtime
  - performance
---

# Realtime considerations

Music Theory Core is not a realtime engine, and it is built to be used
by one. An audio callback must not allocate, lock, or take an unbounded
time. This page says which parts of the library meet that, measured
rather than assumed.

## Safe on an audio thread

These do integer or floating-point arithmetic on `Copy` values. They do
not allocate, lock, or loop over input, and their success path touches
no heap.

| Operation | Cost on the reference machine |
|---|---|
| `MidiNote::from_pitch` | about 2 ns |
| `Interval::between` | about 2 ns |
| `Interval::quality`, `number`, `invert`, `simple` | 3 to 5 ns |
| `MidiNote::to_spelled` | about 6 ns |
| `SpelledPitch::transpose` | about 8 ns |
| `TwelveToneEqualTemperament::nearest_pitch` | about 12 ns |
| `PitchBend::from_cents` | about 13 ns |
| `Tuning::frequency` (equal temperament) | about 16 ns |
| `KeyboardTuning::frequency` | about 6 ns |
| `RegularTuning::frequency_of` | about 16 ns |
| `KeyboardTuning::nearest_pitch` | about 230 ns |
| Building a `KeyboardTuning` | about 55 ns |
| `Scale::pitch_at` | about 11 ns |
| `ScalePattern::mode` | about 13 ns |
| `Chord::transpose` | about 40 ns |
| Building a seven-note scale or a chord and reading its notes | about 80 ns |
| `Key::signature` | about 1 ns |
| `Key::spell_pitch` | about 9 ns |
| `RomanNumeral::chord_in` | about 25 ns |
| `harmony::diatonic_chord` | about 70 ns |
| `Voicing::close` | about 70 ns |
| `Voicing::drop2` | about 16 ns |
| `Voicing::leading_to` | about 12 ns for equal voices, 40 ns when they split |

The figures come from `cargo bench` on one development machine. They
show the order of magnitude and are there to be compared across
revisions, not quoted.

Fallible operations in this list return `Result<_, Error>`. The error
variants they can produce (`OutOfRange`, `InvalidInterval`,
`InvalidFrequency`, `InvalidScalePattern`, `InvalidChordQuality`) hold
no heap data, so an error on this path does not
allocate either.

## Not for an audio thread

| Operation | Why |
|---|---|
| `str::parse` into any type | Reads text; on failure the error owns a copy of the input. |
| `to_string`, `format!` | Allocates a `String`. |
| Constructing `Error::Parse` | Allocates. |
| `chord::identify`, `scale::identify` | Search the built-in tables and return a `Vec`: about 250 ns and 650 ns. |
| `harmony::analyze`, `identify`, `borrowed_chords` | Return a `Vec`: `analyze` takes about 500 ns. |
| Anything on `Progression` | It owns a `Vec`: building, parsing and `chords_in` allocate. |
| `chord::identify_partial`, `key::estimate`, `harmony::scales_for` | Return a `Vec`: about 0.5 µs, 1.2 µs and 0.8 µs. |
| `voicing::Search`, `voicing::check` | Return a `Vec`. A search takes from microseconds to about a millisecond, bounded by its [budget](../modules/voicings.md#cost-and-bounds). |

Writing a value with `write!` into a preallocated buffer does not
allocate: the `Display` implementations write piece by piece. That is
still text formatting, and rarely belongs in a callback.


## The intended split

```mermaid
flowchart LR
    subgraph control["Control thread"]
        parse["Parse, analyse, generate"]
    end
    subgraph audio["Audio thread"]
        use["Hold pitches, transpose, convert to Hz"]
    end
    parse -->|"Copy values over a queue"| use
```

Do the thinking where time is elastic, and send the result, which is a
few bytes of `Copy` data, to where it is not. A 3-byte `SpelledPitch` or
a 1-byte `MidiNote` fits in any lock-free queue's slot.

For a tuning, compute once: an engine that needs frequencies for 128
MIDI notes builds a 128-entry table on the control thread when the
reference changes, and indexes it on the audio thread. `frequency` calls
`exp2`, which is fast but is not free.

## What guarantees this

- The value types contain no pointer: their sizes are asserted in the
  tests of each module (a `Chord` is 38 bytes, a `Scale` 52, a `Key` 3,
  a `RomanNumeral` 40, a `Voicing` 37). `Progression` is the exception: it owns a `Vec`.
- `unsafe` is forbidden in the crate, and there is no global or
  thread-local state.
- `tests/allocation.rs` runs the operations of the first table, and
  formatting into a fixed buffer, under an allocator that counts, and
  asserts that the count stays at zero.
- The benchmarks in `benches/primitives.rs` cover each row of the first
  table.
