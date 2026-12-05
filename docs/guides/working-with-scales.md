---
title: Working with Scales
description: Building scales and modes from interval patterns and mapping scale degrees to notes, ahead of the planned scale module.
status: current
category: guide
tags:
  - guide
  - scales
  - modes
---

# Working with scales

!!! warning "No scale type yet"
    The [scale module](../modules/scales.md) is planned. This guide
    shows what the implemented API already does: a scale is a list of
    intervals above a tonic. The helper functions are yours to copy;
    none is part of the library.

## A scale from a tonic

```rust
use music_theory_core::{Error, Interval, NoteName};

const NATURAL_MINOR: [Interval; 7] = [
    Interval::PERFECT_UNISON,
    Interval::MAJOR_SECOND,
    Interval::MINOR_THIRD,
    Interval::PERFECT_FOURTH,
    Interval::PERFECT_FIFTH,
    Interval::MINOR_SIXTH,
    Interval::MINOR_SEVENTH,
];

fn scale<const N: usize>(tonic: NoteName, pattern: [Interval; N]) -> Result<[NoteName; N], Error> {
    let mut notes = [tonic; N];
    for (note, interval) in notes.iter_mut().zip(pattern) {
        *note = tonic.transpose(interval)?;
    }
    Ok(notes)
}

fn main() -> Result<(), Error> {
    let c_minor = scale(NoteName::C, NATURAL_MINOR)?;
    assert_eq!(c_minor.map(|n| n.to_string()), ["C", "D", "Eb", "F", "G", "Ab", "Bb"]);

    let g_sharp_minor = scale(NoteName::G_SHARP, NATURAL_MINOR)?;
    assert_eq!(
        g_sharp_minor.map(|n| n.to_string()),
        ["G#", "A#", "B", "C#", "D#", "E", "F#"]
    );
    Ok(())
}
```

## Common patterns

| Scale | Pattern above the tonic |
|---|---|
| Major (Ionian) | P1 M2 M3 P4 P5 M6 M7 |
| Natural minor (Aeolian) | P1 M2 m3 P4 P5 m6 m7 |
| Harmonic minor | P1 M2 m3 P4 P5 m6 M7 |
| Melodic minor, ascending | P1 M2 m3 P4 P5 M6 M7 |
| Dorian | P1 M2 m3 P4 P5 M6 m7 |
| Phrygian | P1 m2 m3 P4 P5 m6 m7 |
| Lydian | P1 M2 M3 A4 P5 M6 M7 |
| Mixolydian | P1 M2 M3 P4 P5 M6 m7 |
| Locrian | P1 m2 m3 P4 d5 m6 m7 |
| Major pentatonic | P1 M2 M3 P5 M6 |
| Minor pentatonic | P1 m3 P4 P5 m7 |
| Blues | P1 m3 P4 d5 P5 m7 |
| Whole tone | P1 M2 M3 A4 A5 m7 |

The whole-tone and blues rows show one of several accepted spellings;
see [why](../concepts/scale-structures.md#scales-that-do-not-fit-seven-letters).

Patterns can be written as text:

```rust
use music_theory_core::{Error, Interval, NoteName};

fn main() -> Result<(), Error> {
    let harmonic_minor: Vec<Interval> = "P1 M2 m3 P4 P5 m6 M7"
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let notes: Vec<String> = harmonic_minor
        .iter()
        .map(|&interval| NoteName::A.transpose(interval).map(|n| n.to_string()))
        .collect::<Result<_, _>>()?;
    assert_eq!(notes, ["A", "B", "C", "D", "E", "F", "G#"]);
    Ok(())
}
```

## From steps instead of intervals

Scales are often described by the steps between neighbours: the major
scale is whole, whole, half, whole, whole, whole, half. As intervals,
a whole step is a major second and a diatonic half step is a minor
second; walking them gives the same scale.

```rust
use music_theory_core::{Error, Interval, NoteName};

fn main() -> Result<(), Error> {
    const W: Interval = Interval::MAJOR_SECOND;
    const H: Interval = Interval::MINOR_SECOND;

    let mut note = NoteName::B_FLAT;
    let mut notes = vec![note.to_string()];
    for step in [W, W, H, W, W, W] {
        note = note.transpose(step)?;
        notes.push(note.to_string());
    }
    assert_eq!(notes, ["Bb", "C", "D", "Eb", "F", "G", "A"]);
    Ok(())
}
```

## Scale degrees over several octaves

A pad grid or a step sequencer addresses a scale by step number: step 0
is the tonic, step 7 the tonic an octave up, and so on. With a pattern
and octave arithmetic on intervals:

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::{Error, Interval, SpelledPitch};

/// The pitch `step` scale steps above `tonic`, continuing into higher
/// octaves.
fn degree(tonic: SpelledPitch, pattern: &[Interval], step: usize) -> Result<SpelledPitch, Error> {
    let mut interval = pattern[step % pattern.len()];
    for _ in 0..step / pattern.len() {
        interval = interval + Interval::PERFECT_OCTAVE;
    }
    tonic.transpose(interval)
}

fn main() -> Result<(), Error> {
    let minor_pentatonic: [Interval; 5] = [
        Interval::PERFECT_UNISON,
        Interval::MINOR_THIRD,
        Interval::PERFECT_FOURTH,
        Interval::PERFECT_FIFTH,
        Interval::MINOR_SEVENTH,
    ];
    let tonic: SpelledPitch = "A2".parse()?;

    // Eight pads in a row.
    let pads: Vec<String> = (0..8)
        .map(|step| degree(tonic, &minor_pentatonic, step).map(|p| p.to_string()))
        .collect::<Result<_, _>>()?;
    assert_eq!(pads, ["A2", "C3", "D3", "E3", "G3", "A3", "C4", "D4"]);

    // And the note numbers to play.
    let numbers: Vec<u8> = (0..8)
        .map(|step| {
            let pitch = degree(tonic, &minor_pentatonic, step)?;
            Ok(MidiNote::from_pitch(pitch, OctaveConvention::MIDDLE_C4)?.number())
        })
        .collect::<Result<_, Error>>()?;
    assert_eq!(numbers, [45, 48, 50, 52, 55, 57, 60, 62]);
    Ok(())
}
```

Changing the root transposes every pad; changing the pattern changes
the scale. The pads keep proper note names for display, which an array
of semitone offsets cannot give.

## Is a note in the scale?

Compare pitch classes to ignore spelling and octave, or names to
respect spelling:

```rust
use music_theory_core::{Error, Interval, NoteName, SpelledPitch};

fn main() -> Result<(), Error> {
    let pattern: Vec<Interval> = "P1 M2 M3 P4 P5 M6 M7"
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let d_major: Vec<NoteName> = pattern
        .iter()
        .map(|&interval| NoteName::D.transpose(interval))
        .collect::<Result<_, _>>()?;

    let played: SpelledPitch = "Db5".parse()?;
    // By sound: Db is the same key as the scale's C#.
    assert!(d_major.iter().any(|note| note.pitch_class() == played.pitch_class()));
    // By spelling: D major has no Db.
    assert!(!d_major.contains(&played.name()));
    Ok(())
}
```

## Modes

A mode is a rotation of its parent scale; the arithmetic is on the
[scale structures](../concepts/scale-structures.md#modes-are-rotations)
page.

## What the scale module will add

Named definitions, degree lookup in both directions, ascending and
descending forms, mode and parent relations, and identification of a
scale from notes. See [Scales](../modules/scales.md).
