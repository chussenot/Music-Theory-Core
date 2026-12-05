---
title: Building Chords
description: Building chord tones, inversions and playable notes from a root and intervals, ahead of the planned chord module.
status: current
category: guide
tags:
  - guide
  - chords
  - intervals
---

# Building chords

!!! warning "No chord type yet"
    The [chord module](../modules/chords.md) is planned. This guide
    shows what the implemented API already does for chords: a chord
    structure is a list of intervals, and intervals are implemented.
    The helper functions below are yours to copy; none of them is part
    of the library.

## Chord tones from a root

Write the structure as intervals above the root, then transpose the
root by each.

```rust
use music_theory_core::{Error, Interval, SpelledPitch};

const MINOR_SEVENTH_CHORD: [Interval; 4] = [
    Interval::PERFECT_UNISON,
    Interval::MINOR_THIRD,
    Interval::PERFECT_FIFTH,
    Interval::MINOR_SEVENTH,
];

fn chord<const N: usize>(
    root: SpelledPitch,
    structure: [Interval; N],
) -> Result<[SpelledPitch; N], Error> {
    let mut tones = [root; N];
    for (tone, interval) in tones.iter_mut().zip(structure) {
        *tone = root.transpose(interval)?;
    }
    Ok(tones)
}

fn main() -> Result<(), Error> {
    let d_minor_7 = chord("D4".parse()?, MINOR_SEVENTH_CHORD)?;
    assert_eq!(d_minor_7.map(|p| p.to_string()), ["D4", "F4", "A4", "C5"]);

    // The same structure on any root is spelled correctly.
    let e_flat_minor_7 = chord("Eb3".parse()?, MINOR_SEVENTH_CHORD)?;
    assert_eq!(e_flat_minor_7.map(|p| p.to_string()), ["Eb3", "Gb3", "Bb3", "Db4"]);
    Ok(())
}
```

The function returns a fixed-size array and allocates nothing.

## Common structures

Copy the ones you need. Each is intervals above the root.

| Chord | Structure |
|---|---|
| Major | P1 M3 P5 |
| Minor | P1 m3 P5 |
| Diminished | P1 m3 d5 |
| Augmented | P1 M3 A5 |
| Suspended second | P1 M2 P5 |
| Suspended fourth | P1 P4 P5 |
| Power chord | P1 P5 |
| Dominant seventh | P1 M3 P5 m7 |
| Major seventh | P1 M3 P5 M7 |
| Minor seventh | P1 m3 P5 m7 |
| Minor-major seventh | P1 m3 P5 M7 |
| Half-diminished | P1 m3 d5 m7 |
| Diminished seventh | P1 m3 d5 d7 |
| Augmented seventh | P1 M3 A5 m7 |
| Dominant ninth | P1 M3 P5 m7 M9 |
| Major ninth | P1 M3 P5 M7 M9 |
| Minor ninth | P1 m3 P5 m7 M9 |
| Add nine | P1 M3 P5 M9 |
| Dominant seventh, flat nine | P1 M3 P5 m7 m9 |
| Dominant seventh, sharp nine | P1 M3 P5 m7 A9 |
| Dominant seventh, sharp eleven | P1 M3 P5 m7 A11 |
| Dominant thirteenth | P1 M3 P5 m7 M9 M13 |

A structure can be written as text and parsed, which is convenient for
tables like this one:

```rust
use music_theory_core::{Error, Interval, NoteName};

fn structure(text: &str) -> Result<Vec<Interval>, Error> {
    text.split_whitespace().map(str::parse).collect()
}

fn main() -> Result<(), Error> {
    let sharp_nine = structure("P1 M3 P5 m7 A9")?;
    let tones: Vec<String> = sharp_nine
        .iter()
        .map(|&interval| NoteName::E.transpose(interval).map(|n| n.to_string()))
        .collect::<Result<_, _>>()?;
    // E7#9: the sharp nine is F double sharp, not G.
    assert_eq!(tones, ["E", "G#", "B", "D", "F##"]);
    Ok(())
}
```

Parsing allocates and belongs at start-up, not on an audio thread.

## Stacking thirds

A chord can also be built upwards, each tone from the one below:

```rust
use music_theory_core::{Error, Interval, SpelledPitch};

fn main() -> Result<(), Error> {
    let root: SpelledPitch = "G3".parse()?;
    let thirds = [Interval::MAJOR_THIRD, Interval::MINOR_THIRD, Interval::MINOR_THIRD];

    let mut tones = vec![root];
    for third in thirds {
        let top = *tones.last().expect("starts with the root");
        tones.push(top.transpose(third)?);
    }
    let names: Vec<String> = tones.iter().map(ToString::to_string).collect();
    assert_eq!(names, ["G3", "B3", "D4", "F4"]); // G7

    // The stack adds up to the outer interval.
    assert_eq!(thirds[0] + thirds[1] + thirds[2], Interval::MINOR_SEVENTH);
    Ok(())
}
```

## Inversions

To invert a chord, move its lowest note up an octave. The notes keep
their names; only the octave of one changes.

```rust
use music_theory_core::{Error, Interval, SpelledPitch};

/// The next inversion of a chord given lowest note first.
fn invert(tones: &mut [SpelledPitch]) -> Result<(), Error> {
    if let Some(lowest) = tones.first_mut() {
        *lowest = lowest.transpose(Interval::PERFECT_OCTAVE)?;
        tones.rotate_left(1);
    }
    Ok(())
}

fn main() -> Result<(), Error> {
    let mut chord: Vec<SpelledPitch> = ["C4", "E4", "G4"]
        .into_iter()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let names = |chord: &[SpelledPitch]| {
        chord.iter().map(ToString::to_string).collect::<Vec<_>>().join(" ")
    };

    invert(&mut chord)?;
    assert_eq!(names(&chord), "E4 G4 C5"); // first inversion
    invert(&mut chord)?;
    assert_eq!(names(&chord), "G4 C5 E5"); // second inversion
    invert(&mut chord)?;
    assert_eq!(names(&chord), "C5 E5 G5"); // root position, an octave up
    Ok(())
}
```

## From chord to playable notes

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::{Error, Interval, SpelledPitch};

fn main() -> Result<(), Error> {
    let root: SpelledPitch = "A2".parse()?;
    let structure = [Interval::PERFECT_UNISON, Interval::MINOR_THIRD, Interval::PERFECT_FIFTH];

    let mut notes = [MidiNote::MIN; 3];
    for (note, interval) in notes.iter_mut().zip(structure) {
        *note = MidiNote::from_pitch(root.transpose(interval)?, OctaveConvention::MIDDLE_C4)?;
    }
    assert_eq!(notes.map(MidiNote::number), [45, 48, 52]);
    Ok(())
}
```

A chord whose tones leave the MIDI range gives an error on the note
that does not fit, which is the place to decide whether to drop it or
move the chord down an octave.

## What the chord module will add

Named qualities, chord symbols (`Cm7b5`), a chord value that carries
root, structure and bass together, and identification from notes. See
[Chords](../modules/chords.md).
