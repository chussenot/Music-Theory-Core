---
title: Scales
description: The scale module, with scale patterns, scales on a tonic, degrees, modes and identification from notes.
status: current
category: module
tags:
  - scales
  - modes
  - module
---

# Scales

`music_theory_core::scale` keeps two ideas apart: a **pattern**
("Dorian") and a **scale** ("D Dorian"), a pattern on a tonic.

Background: [Scale structures](../concepts/scale-structures.md). Tasks:
[Working with scales](../guides/working-with-scales.md). The list of
built-in patterns: [Supported scales](../reference/scales.md).

## Scope

| Capability | Status |
|---|---|
| Scale pattern as spelled intervals above a tonic | Implemented |
| Major, natural, harmonic and melodic minor; the seven diatonic modes | Implemented |
| Pentatonic, blues, whole tone, diminished, chromatic | Implemented |
| Harmonic major, double harmonic, Hungarian minor, Phrygian dominant, Lydian dominant, altered | Implemented |
| Custom patterns | Implemented |
| Notes, degrees, membership, pitch classes | Implemented |
| Pitches across octaves by scale step | Implemented |
| Modes and parent scales, by rotation | Implemented |
| Transposition | Implemented |
| Identification from notes, with ranked candidates | Implemented |
| A separate descending form (melodic minor) | Deferred |
| Scales outside twelve tones | Deferred |

## Types

| Type | Is | Size |
|---|---|---|
| `ScalePattern` | Up to 12 intervals above the tonic | 50 bytes |
| `Scale` | A pattern and a tonic | 52 bytes |
| `ScaleNotes` | An iterator over a scale's notes | |
| `ScaleMatch` | One reading of a set of notes as a scale | |

`ScalePattern` and `Scale` are `Copy`, hold no pointer, and never
allocate.

## Pattern and scale

```rust
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::{Error, Interval, NoteName};

fn main() -> Result<(), Error> {
    let pattern = ScalePattern::LYDIAN;
    assert_eq!(pattern.intervals()[3], Interval::AUGMENTED_FOURTH);
    assert_eq!(pattern.name(), Some("lydian"));

    let scale = Scale::new(NoteName::E_FLAT, pattern)?;
    let notes: Vec<String> = scale.notes().map(|note| note.to_string()).collect();
    assert_eq!(notes, ["Eb", "F", "G", "A", "Bb", "C", "D"]);
    assert_eq!(scale.to_string(), "Eb lydian");
    Ok(())
}
```

The notes are computed by transposing the tonic by each interval. There
is no table of scales by key, and a scale of seven notes uses each
letter once on every tonic.

## Degrees

Degrees count from 1. A note is looked up with its spelling; a pitch
class without.

```rust
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::{Error, NoteName};

fn main() -> Result<(), Error> {
    let scale = Scale::new(NoteName::A, ScalePattern::HARMONIC_MINOR)?;
    assert_eq!(scale.note(7), Some("G#".parse()?));
    assert_eq!(scale.degree_of("G#".parse()?), Some(7));

    // A flat is the same key as G sharp, but it is not in A harmonic minor.
    let a_flat: NoteName = "Ab".parse()?;
    assert!(!scale.contains(a_flat));
    assert_eq!(scale.degree_of_pitch_class(a_flat.pitch_class()), Some(7));
    Ok(())
}
```

## Pitches by scale step

`pitch_at` continues the scale across octaves: offset 0 is the tonic in
the given octave, each step up is the next scale note, and negative
offsets go below. It is the lookup behind a scale-locked keyboard, a pad
grid or a step sequencer.

```rust
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::{Error, NoteName};

fn main() -> Result<(), Error> {
    let scale = Scale::new(NoteName::D, ScalePattern::MAJOR_PENTATONIC)?;
    let pitches: Vec<String> = (-2..=6)
        .map(|offset| scale.pitch_at(4, offset).map(|pitch| pitch.to_string()))
        .collect::<Result<_, _>>()?;
    assert_eq!(pitches, ["A3", "B3", "D4", "E4", "F#4", "A4", "B4", "D5", "E5"]);
    Ok(())
}
```

## Modes

A mode is the same notes from another starting point, so it is computed
by rotating the pattern rather than looked up.

```rust
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::{Error, NoteName};

fn main() -> Result<(), Error> {
    assert_eq!(ScalePattern::MAJOR.mode(6), Some(ScalePattern::NATURAL_MINOR));
    assert_eq!(ScalePattern::MELODIC_MINOR.mode(7), Some(ScalePattern::ALTERED));
    assert_eq!(ScalePattern::MIXOLYDIAN.mode_of(ScalePattern::MAJOR), Some(5));

    let g_major = Scale::new(NoteName::G, ScalePattern::MAJOR)?;
    let relative_minor = g_major.mode(6).expect("seven modes");
    assert_eq!(relative_minor.to_string(), "E natural minor");
    assert_eq!(relative_minor.pitch_class_set(), g_major.pitch_class_set());
    Ok(())
}
```

The rotation applies to any pattern, built-in or not: the modes of the
harmonic minor exist without being listed.

## Custom patterns

```rust
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::{Error, Interval, NoteName};

fn main() -> Result<(), Error> {
    // The In scale of Japanese music.
    let pattern = ScalePattern::new(&[
        Interval::PERFECT_UNISON,
        Interval::MINOR_SECOND,
        Interval::PERFECT_FOURTH,
        Interval::PERFECT_FIFTH,
        Interval::MINOR_SIXTH,
    ])?;
    let scale = Scale::new(NoteName::E, pattern)?;
    let notes: Vec<String> = scale.notes().map(|note| note.to_string()).collect();
    assert_eq!(notes, ["E", "F", "A", "B", "C"]);
    // An unnamed pattern prints as its intervals.
    assert_eq!(scale.to_string(), "E P1 m2 P4 P5 m6");
    Ok(())
}
```

`ScalePattern::new` checks that the intervals start on the tonic, rise,
and stay within the octave.

## Identification

`scale::identify` takes pitch classes and returns every built-in scale
that contains them all, ranked:

1. fewest scale notes left unused;
2. scales whose tonic is among the notes;
3. the more common pattern, in the order of `ScalePattern::NAMED`;
4. the tonic, from C upward.

```rust
use music_theory_core::scale::identify;
use music_theory_core::{Error, NoteName, PitchClassSet, SpellingPreference};

fn main() -> Result<(), Error> {
    let notes: PitchClassSet = ["E", "F#", "G", "A", "B", "C", "D#"]
        .iter()
        .map(|name| name.parse::<NoteName>().map(|name| name.pitch_class()))
        .collect::<Result<_, _>>()?;

    let best = identify(notes)[0];
    assert_eq!(best.unused, 0);
    assert_eq!(best.scale(SpellingPreference::Sharps)?.to_string(), "E harmonic minor");
    Ok(())
}
```

Notes alone do not single out a scale: the seven notes of C major are
equally D Dorian and A natural minor. All readings are returned; the
caller narrows them with what it knows, usually the tonic
(`ScaleMatch::tonic`).

## Cost

| Operation | Allocates | Notes |
|---|---|---|
| Construction, notes, degrees, `pitch_at`, modes, transposition | No | A few integer operations per note |
| Formatting | No | |
| Parsing a pattern name | Only on error | |
| `identify` | Yes | Returns a `Vec`; tries every built-in pattern on twelve tonics |

## Depends on

`pitch` and `interval`.
