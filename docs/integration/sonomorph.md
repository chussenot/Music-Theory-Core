---
title: Sonomorph Integration
description: How Sonomorph, the audio engine, relates to Music Theory Core, why it should not depend on it yet, and what the adapter looks like.
status: draft
category: integration
tags:
  - integration
  - sonomorph
---

# Sonomorph integration

!!! note "Where this stands"
    Sonomorph does not depend on the library yet. What it computes today,
    and how the library answers it, is in the
    [API review](api-review.md#what-the-consumers-do-today).

Sonomorph is the audio engine: it renders scores to audio and plays
instruments live. It owns synthesis, playback and rendering.

!!! note "Status"
    Sonomorph does not depend on Music Theory Core, and this page
    recommends that it should not until a concrete use case has been
    validated. Nothing in Sonomorph was changed.

## The position

Sonomorph's core is a C engine behind a Rust API with opt-in features,
built so that a consumer pulls in only the half it needs. Its interface
to pitch is already minimal and sufficient: a note is started with a
pitch given as a **MIDI note number that may be fractional**.

That interface needs no music theory. An engine should be told *what
frequency to produce*, not *why*. So the default arrangement is:

```mermaid
flowchart LR
    app["Application (M Studio, tools)"] --> core["Music Theory Core"]
    app -->|"pitch as a fractional note number"| sonomorph["Sonomorph"]
```

The application depends on both and converts between them. Sonomorph and
the library do not know about each other.

## The adapter

The whole coupling is one function, living in the application:

```rust
use music_theory_core::tuning::{Frequency, TwelveToneEqualTemperament};
use music_theory_core::{AbsolutePitch, Error, Interval, SpelledPitch};

/// The pitch Sonomorph's live engine takes: a MIDI note number, which
/// may be fractional. Middle C is 60.
fn engine_pitch(pitch: AbsolutePitch) -> f32 {
    // C4 is 48 semitones above C0 and MIDI note 60.
    (pitch.semitones_from_c0() + 12) as f32
}

/// The same for a pitch between the keys, from its frequency at A440.
fn engine_pitch_of_frequency(frequency: Frequency) -> f32 {
    (TwelveToneEqualTemperament::A440.semitones_from_c0(frequency) + 12.0) as f32
}

fn main() -> Result<(), Error> {
    let a1: SpelledPitch = "A1".parse()?;
    assert_eq!(engine_pitch(a1.to_absolute()), 33.0);

    // A chord, ready to be sent as three note-ons.
    let root: SpelledPitch = "D3".parse()?;
    let chord = [Interval::PERFECT_UNISON, Interval::MINOR_THIRD, Interval::PERFECT_FIFTH];
    let mut pitches = [0.0; 3];
    for (pitch, interval) in pitches.iter_mut().zip(chord) {
        *pitch = engine_pitch(root.transpose(interval)?.to_absolute());
    }
    assert_eq!(pitches, [50.0, 53.0, 57.0]);

    // A quarter tone above A4.
    let quarter_tone = Frequency::new(452.893)?;
    assert!((engine_pitch_of_frequency(quarter_tone) - 69.5).abs() < 1e-4);
    Ok(())
}
```

The engine accepts 0 to 127; a pitch outside that range is the
application's to handle, and `MidiNote::from_pitch` reports it as an
error if an integer note is enough.

Because the engine's pitch is a note number rather than hertz, the
reference frequency is the engine's own. A different concert pitch can
still be reached from outside by offsetting the fractional note number:
A = 432 Hz is about 31.8 cents flat, so subtract 0.318 from every pitch.

```rust
use music_theory_core::tuning::Frequency;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let offset = Frequency::A440.cents_to(Frequency::new(432.0)?).value() / 100.0;
    assert!((offset + 0.3177).abs() < 0.0001);
    Ok(())
}
```

## Where Sonomorph could use the library

These are candidates, none of them validated. Each would be an *optional*
dependency behind a feature, in keeping with how Sonomorph already
separates its halves.

| Use case | What the library provides | Assessment |
|---|---|---|
| Transposing score material | Interval-aware transposition | The score language transposes by semitones, which is enough for playback. Useful only if scores gain note *names*. |
| Generating score notes from chords and scales | Chord and scale tones | Available; better done by a tool that *writes* scores than inside the engine. |
| Interpreting chord symbols in scores | Chord parsing | Available since phase 2. A real feature, and the most plausible reason for a dependency. |
| Alternative tunings | Frequency per pitch, or cents per key: `KeyboardTuning::frequency`, `deviation` | Available since phase 5. Needs an engine entry point that takes frequencies or a tuning table. |
| Examples and tooling | Readable note names in examples | No engine dependency needed: a dev-dependency or a separate tool. |

The pattern in that table: most of the value is in **tooling around
Sonomorph**, such as score generators and converters, which are separate
programs. Those can depend on both crates freely without the engine
doing so.

## Rules if a dependency is introduced

1. **Optional.** Behind a feature flag, off by default, like Sonomorph's
   other capabilities.
2. **One direction.** Sonomorph may depend on Music Theory Core, never
   the reverse, and never on M Studio.
3. **Not on the audio thread's critical path.** The engine holds numbers
   it was given. Anything that parses or analyses runs when a score is
   loaded, not while it plays.
4. **No library types in the C interface.** The engine's C boundary
   stays numeric.
5. **Validated first.** A concrete feature, with a consumer asking for
   it, before the dependency is added.

## What the library guarantees an engine

- Every pitch and interval type is `Copy`, pointer-free, `Send` and
  `Sync`.
- Conversion to a note number or a frequency does not allocate.
- No global state: two engines in one process cannot interfere through
  the library.

See [realtime considerations](../architecture/realtime.md).
