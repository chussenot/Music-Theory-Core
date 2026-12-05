---
title: Scale Structures
description: How scales are defined as interval patterns from a tonic, how modes are rotations, and why some scales have no single correct spelling.
status: current
category: concept
tags:
  - scales
  - modes
  - concepts
---

# Scale structures

This page explains the theory behind the
[scale module](../modules/scales.md). Its examples build scales from
bare intervals, to show that nothing more is involved; in practice use
`Scale` and `ScalePattern`
([Working with scales](../guides/working-with-scales.md)).

## A scale is an interval pattern above a tonic

Like a chord, a scale has a **structure**, the intervals from its tonic
to each degree, and a **tonic** that places it.

| Scale | Intervals above the tonic |
|---|---|
| Major | P1 M2 M3 P4 P5 M6 M7 |
| Natural minor | P1 M2 m3 P4 P5 m6 m7 |
| Harmonic minor | P1 M2 m3 P4 P5 m6 M7 |
| Melodic minor (ascending) | P1 M2 m3 P4 P5 M6 M7 |
| Major pentatonic | P1 M2 M3 P5 M6 |
| Minor pentatonic | P1 m3 P4 P5 m7 |

A structure of spelled intervals gives a correctly spelled scale on any
tonic. Seven-note scales use each letter exactly once, automatically:

```rust
use music_theory_core::{Error, Interval, NoteName};

const MAJOR: [Interval; 7] = [
    Interval::PERFECT_UNISON,
    Interval::MAJOR_SECOND,
    Interval::MAJOR_THIRD,
    Interval::PERFECT_FOURTH,
    Interval::PERFECT_FIFTH,
    Interval::MAJOR_SIXTH,
    Interval::MAJOR_SEVENTH,
];

fn scale(tonic: NoteName, structure: &[Interval]) -> Result<Vec<String>, Error> {
    structure
        .iter()
        .map(|&interval| tonic.transpose(interval).map(|degree| degree.to_string()))
        .collect()
}

fn main() -> Result<(), Error> {
    assert_eq!(scale(NoteName::C, &MAJOR)?, ["C", "D", "E", "F", "G", "A", "B"]);
    // F# major has an E#, not an F: one of each letter.
    assert_eq!(scale(NoteName::F_SHARP, &MAJOR)?, ["F#", "G#", "A#", "B", "C#", "D#", "E#"]);
    assert_eq!(scale(NoteName::G_FLAT, &MAJOR)?, ["Gb", "Ab", "Bb", "Cb", "Db", "Eb", "F"]);
    Ok(())
}
```

This is the design of the [scale module](../modules/scales.md): one
structure per scale, no table per tonic.

## Modes are rotations

Start a scale from another of its degrees and keep the same notes: the
result is a **mode**. The seven modes of the major scale:

| Mode | Starts on degree | On the white keys | Structure |
|---|---|---|---|
| Ionian (major) | 1 | C | P1 M2 M3 P4 P5 M6 M7 |
| Dorian | 2 | D | P1 M2 m3 P4 P5 M6 m7 |
| Phrygian | 3 | E | P1 m2 m3 P4 P5 m6 m7 |
| Lydian | 4 | F | P1 M2 M3 A4 P5 M6 M7 |
| Mixolydian | 5 | G | P1 M2 M3 P4 P5 M6 m7 |
| Aeolian (natural minor) | 6 | A | P1 M2 m3 P4 P5 m6 m7 |
| Locrian | 7 | B | P1 m2 m3 P4 d5 m6 m7 |

A mode's structure can be computed from its parent's: measure every
degree from the new starting point.

```rust
use music_theory_core::Interval;

const MAJOR: [Interval; 7] = [
    Interval::PERFECT_UNISON,
    Interval::MAJOR_SECOND,
    Interval::MAJOR_THIRD,
    Interval::PERFECT_FOURTH,
    Interval::PERFECT_FIFTH,
    Interval::MAJOR_SIXTH,
    Interval::MAJOR_SEVENTH,
];

/// The mode starting on `degree` (0 for the first) of a seven-note scale.
fn mode(parent: [Interval; 7], degree: usize) -> [Interval; 7] {
    core::array::from_fn(|index| {
        let position = degree + index;
        let wrapped = if position >= 7 {
            Interval::PERFECT_OCTAVE
        } else {
            Interval::PERFECT_UNISON
        };
        parent[position % 7] + wrapped - parent[degree]
    })
}

fn main() {
    let names = |scale: [Interval; 7]| scale.map(|interval| interval.to_string()).join(" ");
    assert_eq!(names(mode(MAJOR, 1)), "P1 M2 m3 P4 P5 M6 m7"); // Dorian
    assert_eq!(names(mode(MAJOR, 3)), "P1 M2 M3 A4 P5 M6 M7"); // Lydian
    assert_eq!(names(mode(MAJOR, 6)), "P1 m2 m3 P4 d5 m6 m7"); // Locrian
}
```

The rotation is interval arithmetic and nothing else: add an octave when
the degree wraps, subtract the new tonic. Lydian's raised fourth comes
out as an augmented fourth, correctly spelled.

## Scales that do not fit seven letters

Not every scale has one note per letter, and for those the spelling is a
convention rather than a consequence:

| Scale | Notes | Why spelling is a choice |
|---|---|---|
| Pentatonic | 5 | Skips two letters; unambiguous |
| Blues | 6 | The "blue note" is written ♯4 or ♭5 |
| Whole tone | 6 | One letter must be skipped; which one is arbitrary |
| Diminished (octatonic) | 8 | One letter must be used twice |
| Chromatic | 12 | Sharps going up, flats going down, by custom |

The library stores a spelled pattern for each of these and documents
the convention chosen
([Supported scales](../reference/scales.md#spelling-of-scales-that-do-not-have-seven-notes)),
rather than deriving spellings that do not exist.

## Two directions

The melodic minor scale is traditionally different going up (raised
sixth and seventh) and coming down (natural minor). The library does
not model direction: `MELODIC_MINOR` is the ascending form, and the
descending form is `NATURAL_MINOR`.

## Degrees

Each note of a scale has a **degree** number, and in tonal music a name:
tonic, supertonic, mediant, subdominant, dominant, submediant, and
leading tone (or subtonic when it is a whole tone below the tonic).
Degrees are what chords are built on and what Roman numerals count,
which is where the [keys](../modules/keys.md) and
[harmony](../modules/harmony.md) modules take over.
