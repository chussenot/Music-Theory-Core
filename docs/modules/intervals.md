---
title: Intervals
description: The interval module: spelled intervals, their qualities, arithmetic, inversion and use in transposition.
status: current
category: module
tags:
  - intervals
  - module
---

# Intervals

**Status: implemented.** Module `music_theory_core::interval`; its types
are also exported at the crate root.

Background: [Intervals](../concepts/intervals.md).

## Types

| Type | What it is |
|---|---|
| `Interval` | Signed diatonic steps and signed semitones |
| `IntervalQuality` | `Perfect`, `Major`, `Minor`, `Augmented(degree)`, `Diminished(degree)` |
| `Direction` | `Ascending`, `Descending`, `Level` |
| `Consonance` | `Perfect`, `Imperfect`, `Dissonant` |

## Capabilities

| Capability | Where |
|---|---|
| Simple and compound intervals | Constants from `PERFECT_UNISON` to `PERFECT_FIFTEENTH`; `Interval::new` for any number |
| Ascending and descending | The sign; `-interval`, `abs`, `direction`, `is_descending` |
| All qualities, to any degree | `IntervalQuality`; `quality`, `number` |
| Construction between two pitches | `Interval::between`, `SpelledPitch::interval_to`, `NoteName::interval_to` |
| Semitone and diatonic distance | `semitones`, `steps` |
| Inversion | `invert` |
| Reduction of compound intervals | `simple`, `is_compound` |
| Classification | `interval_class`, `consonance`, `is_tritone`, `is_enharmonic_with` |
| Arithmetic | `+`, `-`, unary `-`, `checked_add`, `checked_sub` |
| Parsing and formatting | `FromStr`, `Display`: `m3`, `P5`, `-M2`, `AA4` |
| Transposition | `SpelledPitch::transpose`, `NoteName::transpose` |

## Constructing

```rust
use music_theory_core::{Error, Interval, IntervalQuality, SpelledPitch};

fn main() -> Result<(), Error> {
    // A named constant.
    let fifth = Interval::PERFECT_FIFTH;
    // A quality and a number.
    assert_eq!(Interval::new(IntervalQuality::Perfect, 5)?, fifth);
    // The short name.
    assert_eq!("P5".parse::<Interval>()?, fifth);
    // The native form: steps and semitones.
    assert_eq!(Interval::from_steps_and_semitones(4, 7)?, fifth);
    // Measured between two pitches.
    let (c4, g4): (SpelledPitch, SpelledPitch) = ("C4".parse()?, "G4".parse()?);
    assert_eq!(Interval::between(c4, g4), fifth);
    assert_eq!(Interval::between(g4, c4), -fifth);
    Ok(())
}
```

## Named constants

| Constant | Name | Steps | Semitones |
|---|---|---|---|
| `PERFECT_UNISON` | P1 | 0 | 0 |
| `AUGMENTED_UNISON` | A1 | 0 | 1 |
| `MINOR_SECOND` | m2 | 1 | 1 |
| `MAJOR_SECOND` | M2 | 1 | 2 |
| `AUGMENTED_SECOND` | A2 | 1 | 3 |
| `MINOR_THIRD` | m3 | 2 | 3 |
| `MAJOR_THIRD` | M3 | 2 | 4 |
| `DIMINISHED_FOURTH` | d4 | 3 | 4 |
| `PERFECT_FOURTH` | P4 | 3 | 5 |
| `AUGMENTED_FOURTH` | A4 | 3 | 6 |
| `DIMINISHED_FIFTH` | d5 | 4 | 6 |
| `PERFECT_FIFTH` | P5 | 4 | 7 |
| `AUGMENTED_FIFTH` | A5 | 4 | 8 |
| `MINOR_SIXTH` | m6 | 5 | 8 |
| `MAJOR_SIXTH` | M6 | 5 | 9 |
| `DIMINISHED_SEVENTH` | d7 | 6 | 9 |
| `MINOR_SEVENTH` | m7 | 6 | 10 |
| `MAJOR_SEVENTH` | M7 | 6 | 11 |
| `PERFECT_OCTAVE` | P8 | 7 | 12 |
| `MINOR_NINTH` | m9 | 8 | 13 |
| `MAJOR_NINTH` | M9 | 8 | 14 |
| `AUGMENTED_NINTH` | A9 | 8 | 15 |
| `MINOR_TENTH` | m10 | 9 | 15 |
| `MAJOR_TENTH` | M10 | 9 | 16 |
| `PERFECT_ELEVENTH` | P11 | 10 | 17 |
| `AUGMENTED_ELEVENTH` | A11 | 10 | 18 |
| `PERFECT_TWELFTH` | P12 | 11 | 19 |
| `MINOR_THIRTEENTH` | m13 | 12 | 20 |
| `MAJOR_THIRTEENTH` | M13 | 12 | 21 |
| `PERFECT_FIFTEENTH` | P15 | 14 | 24 |

There is no `TRITONE` constant, because a tritone is a sound with two
spellings. Use `AUGMENTED_FOURTH` or `DIMINISHED_FIFTH`, and
`is_tritone` to test for the sound.

## Inspecting

```rust
use music_theory_core::{Consonance, Direction, Interval, IntervalQuality};

fn main() {
    let interval = -Interval::MAJOR_NINTH;
    assert_eq!(interval.number(), 9);
    assert_eq!(interval.quality(), IntervalQuality::Major);
    assert_eq!(interval.direction(), Direction::Descending);
    assert_eq!((interval.steps(), interval.semitones()), (-8, -14));
    assert!(interval.is_compound());
    assert_eq!(interval.simple(), -Interval::MAJOR_SECOND);
    assert_eq!(interval.invert(), -Interval::MINOR_SEVENTH);
    assert_eq!(interval.interval_class(), 2);
    assert_eq!(interval.consonance(), Consonance::Dissonant);
}
```

## Defined behaviour at the edges

| Case | Behaviour |
|---|---|
| `simple` of an octave | The octave: an octave is simple. A fifteenth reduces to an octave. |
| `invert` of a compound interval | Inverts its simple form: M9 → m7. |
| `invert` of a perfect unison | A perfect octave, and the reverse. |
| A unison that lowers the note (C♯ to C) | A descending augmented unison, `-A1`. There is no diminished unison. |
| `invert` of an augmented octave | An augmented unison in the opposite direction, for the same reason. |
| `Interval::new` with a diminished unison, a perfect third, a major fifth, number 0, degree 0 | `Error::InvalidInterval`. |
| `consonance` of a perfect fourth | `Perfect`; see [the concept page](../concepts/intervals.md#classifying-intervals). |

## Range

An interval spans at most 1024 octaves (`Interval::MAX_STEPS`) and is at
most 1024 times augmented or diminished (`Interval::MAX_DEGREE`). Every
method of `Interval` stays inside that range. `+` and `-` panic if a sum
leaves it; `checked_add` and `checked_sub` return `None`.

## Not in this module

- Spelling an interval from a bare number of semitones. Three semitones
  may be a minor third or an augmented second; choosing needs a context.
  A [chord](chords.md) or [scale](scales.md) is such a context; a key
  will be another.
- Chord and scale structures made of intervals: [Chords](chords.md),
  [Scales](scales.md).
- Interval sizes in cents in other tunings: [Tuning](tuning.md).
