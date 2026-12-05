---
title: Supported Scales
description: Which scales the library defines today (none as named types) and the interval patterns planned for the scale module.
status: planned
category: reference
tags:
  - reference
  - scales
  - modes
---

# Supported scales

**No named scale is defined by the library today.** There is no scale
type and no built-in list. This page records the definitions planned
for the [scale module](../modules/scales.md).

The patterns themselves are usable now: each is a list of intervals
that parses and transposes with the implemented API
([Working with scales](../guides/working-with-scales.md)).

## Planned definitions

### Diatonic scale and its modes

| Scale | Intervals above the tonic |
|---|---|
| Major (Ionian) | P1 M2 M3 P4 P5 M6 M7 |
| Dorian | P1 M2 m3 P4 P5 M6 m7 |
| Phrygian | P1 m2 m3 P4 P5 m6 m7 |
| Lydian | P1 M2 M3 A4 P5 M6 M7 |
| Mixolydian | P1 M2 M3 P4 P5 M6 m7 |
| Natural minor (Aeolian) | P1 M2 m3 P4 P5 m6 m7 |
| Locrian | P1 m2 m3 P4 d5 m6 m7 |

### Minor scales

| Scale | Intervals above the tonic |
|---|---|
| Harmonic minor | P1 M2 m3 P4 P5 m6 M7 |
| Melodic minor, ascending | P1 M2 m3 P4 P5 M6 M7 |
| Melodic minor, descending | As natural minor |

### Pentatonic and blues

| Scale | Intervals above the tonic |
|---|---|
| Major pentatonic | P1 M2 M3 P5 M6 |
| Minor pentatonic | P1 m3 P4 P5 m7 |
| Minor blues | P1 m3 P4 d5 P5 m7 |
| Major blues | P1 M2 m3 M3 P5 M6 |

### Symmetric scales

| Scale | Intervals above the tonic | Spelling note |
|---|---|---|
| Whole tone | P1 M2 M3 A4 A5 m7 | Six notes over seven letters: one letter is skipped |
| Diminished, whole–half | P1 M2 m3 P4 d5 m6 M6 M7 | Eight notes: one letter is used twice |
| Diminished, half–whole | P1 m2 m3 M3 A4 P5 M6 m7 | The same |
| Chromatic | Twelve notes | Sharps ascending, flats descending, by convention |

For these the spelling is a convention, not a consequence
([why](../concepts/scale-structures.md#scales-that-do-not-fit-seven-letters)).
The spellings above are the proposal.

### Other scales under consideration

| Scale | Intervals above the tonic |
|---|---|
| Harmonic major | P1 M2 M3 P4 P5 m6 M7 |
| Double harmonic | P1 m2 M3 P4 P5 m6 M7 |
| Hungarian minor | P1 M2 m3 A4 P5 m6 M7 |
| Phrygian dominant | P1 m2 M3 P4 P5 m6 m7 |
| Lydian dominant | P1 M2 M3 A4 P5 M6 m7 |
| Altered | P1 m2 m3 d4 d5 m6 m7 |

## The patterns are checked

Every seven-note pattern in the tables above uses each interval number
from 1 to 7 exactly once, which is what gives one note per letter. That
property is asserted here, so the tables cannot drift into a typo:

```rust
use music_theory_core::{Error, Interval, NoteName};

fn main() -> Result<(), Error> {
    let heptatonic = [
        "P1 M2 M3 P4 P5 M6 M7", // major
        "P1 M2 m3 P4 P5 M6 m7", // dorian
        "P1 m2 m3 P4 P5 m6 m7", // phrygian
        "P1 M2 M3 A4 P5 M6 M7", // lydian
        "P1 M2 M3 P4 P5 M6 m7", // mixolydian
        "P1 M2 m3 P4 P5 m6 m7", // natural minor
        "P1 m2 m3 P4 d5 m6 m7", // locrian
        "P1 M2 m3 P4 P5 m6 M7", // harmonic minor
        "P1 M2 m3 P4 P5 M6 M7", // melodic minor
        "P1 M2 M3 P4 P5 m6 M7", // harmonic major
        "P1 m2 M3 P4 P5 m6 M7", // double harmonic
        "P1 M2 m3 A4 P5 m6 M7", // hungarian minor
        "P1 m2 M3 P4 P5 m6 m7", // phrygian dominant
        "P1 M2 M3 A4 P5 M6 m7", // lydian dominant
        "P1 m2 m3 d4 d5 m6 m7", // altered
    ];
    for pattern in heptatonic {
        let intervals: Vec<Interval> =
            pattern.split_whitespace().map(str::parse).collect::<Result<_, _>>()?;
        let numbers: Vec<u16> = intervals.iter().map(|interval| interval.number()).collect();
        assert_eq!(numbers, [1, 2, 3, 4, 5, 6, 7], "{pattern}");

        // So on any tonic, each letter appears once.
        let mut letters: Vec<_> = intervals
            .iter()
            .map(|&interval| NoteName::F_SHARP.transpose(interval).map(NoteName::letter))
            .collect::<Result<_, _>>()?;
        letters.sort();
        letters.dedup();
        assert_eq!(letters.len(), 7, "{pattern}");
    }
    Ok(())
}
```

## Modes of the planned scales

Modes are computed by rotation rather than listed
([concept](../concepts/scale-structures.md#modes-are-rotations)), so
the modes of melodic minor, harmonic minor and harmonic major come with
their parents and need no table.

## Not planned yet

Scales outside twelve-tone equal temperament (maqam, raga with their
intonation, Bohlen–Pierce) need pitch types the library does not have;
see [Future research](../roadmap/research.md).
