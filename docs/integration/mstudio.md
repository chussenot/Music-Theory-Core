---
title: M Studio Integration
description: How M Studio, the primary consumer, can use Music Theory Core today and as the planned modules arrive.
status: draft
category: integration
tags:
  - integration
  - mstudio
---

# M Studio integration

M Studio is the library's primary consumer. It owns the composition
workflow, MIDI and hardware; the library supplies the musical model
underneath.

!!! note "Status"
    M Studio does not depend on Music Theory Core yet. This page is the
    integration plan. It was written against M Studio as it stood when
    version 0.1 of the library was cut; nothing in M Studio was changed.

## Responsibilities

| M Studio owns | Music Theory Core owns |
|---|---|
| MIDI ports, device profiles, message framing | The meaning of a note number |
| Control surface mappings and feedback | Scales, chords, keys as values |
| The live studio loop and its timing | Transposition and spelling |
| What the pads and keys trigger | Which pitch a scale step is |
| Display of note names to the player | The names themselves |
| Calling Sonomorph | Nothing about audio |

## What can be adopted today

M Studio's live studio already contains a small, private music theory:
a table of scales as semitone offsets, a table of twelve note names, and
a function from a scale step to a pitch. Version 0.1 covers that ground.

### Scale steps to pitches

The studio maps a pad's step number to a pitch by indexing a table of
semitone offsets and adding octaves. The same mapping with intervals
keeps the note's name, so the display can show `Eb` in a flat key
instead of always `D#`:

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::{Error, Interval, NoteName, SpelledPitch};

/// The pitch a pad plays: `step` scale steps above the root, in the
/// octave of the lowest pad.
fn pad_pitch(root: NoteName, scale: &[Interval], step: usize) -> Result<SpelledPitch, Error> {
    const LOWEST_OCTAVE: i8 = 3;
    let mut interval = scale[step % scale.len()];
    for _ in 0..step / scale.len() {
        interval = interval + Interval::PERFECT_OCTAVE;
    }
    root.in_octave(LOWEST_OCTAVE).transpose(interval)
}

fn main() -> Result<(), Error> {
    let dorian: Vec<Interval> = "P1 M2 m3 P4 P5 M6 m7"
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()?;

    // Root C: the first pad is C3, MIDI note 48.
    let first = pad_pitch(NoteName::C, &dorian, 0)?;
    assert_eq!(MidiNote::from_pitch(first, OctaveConvention::MIDDLE_C4)?.number(), 48);

    // Root F: the third pad is A-flat, and is named so.
    let third = pad_pitch(NoteName::F, &dorian, 2)?;
    assert_eq!(third.to_string(), "Ab3");
    assert_eq!(MidiNote::from_pitch(third, OctaveConvention::MIDDLE_C4)?.number(), 56);

    // The ninth pad is an octave and a step above the first.
    assert_eq!(pad_pitch(NoteName::C, &dorian, 8)?.to_string(), "D4");
    Ok(())
}
```

The scale patterns are parsed once at start-up; `pad_pitch` itself does
not allocate.

### Note names for display

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::{Error, SpellingPreference};

fn main() -> Result<(), Error> {
    let note = MidiNote::new(58)?;
    let convention = OctaveConvention::MIDDLE_C4;
    let sharp = note.to_spelled(convention, SpellingPreference::Sharps)?;
    let flat = note.to_spelled(convention, SpellingPreference::Flats)?;
    assert_eq!(format!("{sharp:#} / {flat:#}"), "A♯3 / B♭3");
    Ok(())
}
```

### Handing pitches to Sonomorph

The live engine takes a pitch as a fractional MIDI note number. The
conversion is one line, shown on the
[Sonomorph integration](sonomorph.md#the-adapter) page.

### Summary of what 0.1 offers M Studio

| M Studio need | Library support today |
|---|---|
| Validate and interpret incoming note numbers | `MidiNote`, `pitch_class`, `to_pitch`, `to_spelled` |
| Scale-step lookup for pads and keys | Interval patterns ([guide](../guides/working-with-scales.md#scale-degrees-over-several-octaves)) |
| Correct note names on screen | `SpelledPitch`, `Display`, `SpellingPreference` |
| Transpose by key or interval | `transpose`, `interval_to` |
| Interpret the pitch wheel | `PitchBend`, `PitchBendRange`, `to_cents` |
| Pitches for the engine | `MidiNote::number`, `Tuning::frequency`, `semitones_from_c0` |

## What the planned modules will serve

| M Studio feature | Needs | Module | Phase |
|---|---|---|---|
| **Harmony workbench**: explore scales, modes and chord structures | Named scales and chords | [Scales](../modules/scales.md), [Chords](../modules/chords.md) | 2 |
| Generate diatonic chords; Roman numerals; substitutions | Keys and functions | [Keys](../modules/keys.md), [Harmony](../modules/harmony.md) | 3 |
| **MIDI harmony analyzer**: detect chords and inversions while playing | Identification with candidates | [Analysis](../modules/analysis.md) | 2 |
| Identify possible scales; show harmonic context | Scale and key identification | [Analysis](../modules/analysis.md) | 2–3 |
| **Progression composer**: build, vary, transpose progressions | Progressions with durations | [Progressions](../modules/progressions.md) | 3 |
| **Arrangement assistant**: voicings, bass lines, arpeggios within instrument ranges | Voicing generation under constraints | [Voicings](../modules/voicings.md) | 4 |

## Integration shape

```mermaid
flowchart LR
    device["Control surface"] -->|bytes| control["mstudio-control: framing, profiles, mappings"]
    control -->|"note number, bend value"| studio["mstudio: live studio"]
    studio <-->|"MidiNote, SpelledPitch, Interval"| core["Music Theory Core"]
    studio -->|"LiveEvent with pitch as f32"| engine["Sonomorph"]
```

- **`mstudio-control` stays theory-free.** It deals in device events and
  has no audio and no device I/O of its own; it should not need the
  library either. Raw note numbers cross it unchanged.
- **`mstudio` converts at its edges**: note numbers become `MidiNote`
  on the way in, and pitches become the engine's `f32` on the way out.
- **Analysis runs off the audio path.** The harmony analyzer will be fed
  from the MIDI thread through a queue and run on its own thread; see
  [realtime considerations](../architecture/realtime.md).

## Recommended first step

Replace the studio's private scale table and step function with interval
patterns, behind the existing behaviour: the same pads play the same
MIDI notes, and the display gains correct names. It is a small,
testable change that exercises the dependency, the pinning and the
conventions before the larger features depend on them.

Pin the library by commit, as M Studio already does for Sonomorph, and
assert in a test that the notes produced are unchanged.

## Conventions to agree on

| Convention | Recommendation |
|---|---|
| Octave numbering | `OctaveConvention::MIDDLE_C4`. The studio's lowest pad is already documented as C3 for note 48, which is this convention. |
| Spelling of live input | A session-wide `SpellingPreference` until keys exist; then the key decides. |
| Pitch bend range | Whatever the studio's mapping defines for the wheel, held as a `PitchBendRange` rather than a bare number. |
| Reference frequency | Sonomorph's concern; M Studio passes note numbers, not hertz. |
