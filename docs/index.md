---
title: Music Theory Core
description: A Rust library of musical knowledge and musical transformations, with no audio and no device I/O.
status: current
category: overview
tags:
  - overview
---

# Music Theory Core

Music Theory Core is a Rust library that represents musical concepts and
the operations on them: note names, pitches, intervals, and their
conversion to MIDI note numbers and to frequencies.

It is the shared musical foundation of two projects, and depends on
neither:

- **[M Studio](integration/mstudio.md)** owns the composition workflow,
  MIDI and hardware.
- **[Sonomorph](integration/sonomorph.md)** owns audio: synthesis,
  playback and rendering.
- **Music Theory Core** owns musical knowledge and musical
  transformations.

## What it does today

Version 0.1 has the pitch and interval foundation, and chords and
scales built on it.

| Module | What it gives you | Status |
|---|---|---|
| [Pitch](modules/pitch.md) | Letters, accidentals, note names, spelled pitches, pitch classes, absolute pitches | Implemented |
| [Intervals](modules/intervals.md) | Spelled intervals, qualities, inversion, transposition | Implemented |
| [MIDI](modules/midi.md) | Note numbers under an explicit octave convention, pitch bend | Implemented |
| [Tuning](modules/tuning.md) | Frequencies, cents, equal temperament, historical temperaments, just scales, regular tunings | Implemented |
| [Chords](modules/chords.md) | Chord qualities, chord symbols, inversions, identification from notes | Implemented |
| [Scales](modules/scales.md) | Scale patterns, degrees, modes, identification from notes | Implemented |
| [Keys](modules/keys.md) | Major and minor keys, signatures, related keys, degrees, spelling by key | Implemented |
| [Harmony](modules/harmony.md) | Roman numerals, diatonic and borrowed chords, function, analysis of a chord in a key | Implemented |
| [Progressions](modules/progressions.md) | Chord sequences in Roman numerals, realized in any key; cadences | Implemented |
| [Voicings](modules/voicings.md) | Chord tones in octaves, standard positions, a bounded search under constraints, voice-leading distance | Implemented |

The [feature status](roadmap/feature-status.md) page is the detailed
list, and the [roadmap](roadmap/roadmap.md) says what comes next.

## A first look

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::tuning::{Tuning, TwelveToneEqualTemperament};
use music_theory_core::{Error, Interval, SpelledPitch};

fn main() -> Result<(), Error> {
    // Notation: a major third above C#4 is E#4, not F4.
    let c_sharp: SpelledPitch = "C#4".parse()?;
    let e_sharp = c_sharp.transpose(Interval::MAJOR_THIRD)?;
    assert_eq!(e_sharp.to_string(), "E#4");

    // The keyboard: E#4 is the same key as F4.
    let note = MidiNote::from_pitch(e_sharp, OctaveConvention::MIDDLE_C4)?;
    assert_eq!(note.number(), 65);

    // Sound: what that key is tuned to.
    let tuning = TwelveToneEqualTemperament::A440;
    let frequency = tuning.frequency(e_sharp.to_absolute());
    assert_eq!(format!("{frequency:.2}"), "349.23 Hz");
    Ok(())
}
```

Those three steps are the library's central idea: a note on a page, a
key on a keyboard and a vibration in the air are three different things,
with three sets of types, and every conversion between them says what it
needs.

## Where to go

- **New here?** [Getting started](guides/getting-started.md), then
  [Working with notes](guides/working-with-notes.md).
- **Want the ideas?** Start with [Musical pitch](concepts/pitch.md) and
  [Notes and enharmonic spelling](concepts/spelling.md).
- **Integrating it?** [Integration architecture](architecture/integration.md),
  then the page for [M Studio](integration/mstudio.md) or
  [Sonomorph](integration/sonomorph.md).
- **Changing it?** [Development](development.md) and the
  [design principles](architecture/principles.md).

## How these pages are kept honest

Every Rust example on this site is compiled and run by `cargo test`, as
a documentation test of the crate. A page that falls behind the API
fails the build. Each page also declares a `status` in its front matter:

| Status | Meaning |
|---|---|
| `current` | Describes the code as it is. |
| `draft` | A design or a contract that may still change. |
| `planned` | Describes work that is not implemented. |
