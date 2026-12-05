---
title: Working with Voicings
description: Placing chord tones in registers, checking ranges, measuring voice movement and detecting crossings, ahead of the planned voicing module.
status: current
category: guide
tags:
  - guide
  - voicings
  - voice-leading
---

# Working with voicings

!!! warning "No voicing type yet"
    The [voicing module](../modules/voicings.md) is planned. A voicing
    is a list of pitches, lowest first, and pitches are implemented;
    this guide shows what follows from that. The helper functions are
    yours to copy; none is part of the library. The tones to place come
    from a [`Chord`](../modules/chords.md).

## A voicing is pitches in order

```rust
use music_theory_core::{Error, SpelledPitch};

fn voicing(text: &str) -> Result<Vec<SpelledPitch>, Error> {
    text.split_whitespace().map(str::parse).collect()
}

fn main() -> Result<(), Error> {
    // C major, three ways.
    let closed = voicing("C4 E4 G4")?;
    let open = voicing("C3 G3 E4")?;
    let first_inversion = voicing("E3 C4 G4")?;

    // Lowest first is a property you can check.
    for chord in [&closed, &open, &first_inversion] {
        assert!(chord.is_sorted());
    }
    Ok(())
}
```

## Closed and open position

A voicing is in closed position when it fits inside an octave. The span
is the interval from the lowest to the highest pitch:

```rust
use music_theory_core::{Error, Interval, SpelledPitch};

fn span(voicing: &[SpelledPitch]) -> Option<Interval> {
    Some(voicing.first()?.interval_to(*voicing.last()?))
}

fn main() -> Result<(), Error> {
    let parse = |text: &str| -> Result<Vec<SpelledPitch>, Error> {
        text.split_whitespace().map(str::parse).collect()
    };
    let closed = parse("C4 E4 G4")?;
    let open = parse("C3 G3 E4")?;

    assert_eq!(span(&closed), Some(Interval::PERFECT_FIFTH));
    assert_eq!(span(&open), Some(Interval::MAJOR_TENTH));
    assert!(!span(&closed).expect("not empty").is_compound());
    assert!(span(&open).expect("not empty").is_compound());
    Ok(())
}
```

## Drop voicings

A "drop 2" voicing takes the second voice from the top of a closed
voicing and lowers it an octave.

```rust
use music_theory_core::{Error, Interval, SpelledPitch};

fn drop(voicing: &mut [SpelledPitch], from_top: usize) -> Result<(), Error> {
    let index = voicing.len() - from_top;
    voicing[index] = voicing[index].transpose(-Interval::PERFECT_OCTAVE)?;
    voicing.sort();
    Ok(())
}

fn main() -> Result<(), Error> {
    let mut chord: Vec<SpelledPitch> = ["C4", "E4", "G4", "B4"]
        .into_iter()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    drop(&mut chord, 2)?;
    let names: Vec<String> = chord.iter().map(ToString::to_string).collect();
    assert_eq!(names, ["G3", "C4", "E4", "B4"]); // Cmaj7, drop 2
    Ok(())
}
```

## Spacing between neighbours

A common constraint is that adjacent upper voices stay within an octave
of each other:

```rust
use music_theory_core::{Error, SpelledPitch};

fn widest_gap(voicing: &[SpelledPitch]) -> i32 {
    voicing
        .windows(2)
        .map(|pair| pair[0].interval_to(pair[1]).semitones())
        .max()
        .unwrap_or(0)
}

fn main() -> Result<(), Error> {
    let chord: Vec<SpelledPitch> = ["C2", "G3", "E4", "C5"]
        .into_iter()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    assert_eq!(widest_gap(&chord), 19);      // the bass is a twelfth below
    assert_eq!(widest_gap(&chord[1..]), 9);  // the upper voices are close
    Ok(())
}
```

## Ranges

A range is a lowest and a highest pitch. The ordering of `SpelledPitch`
goes by sound, so a range check is a comparison:

```rust
use core::ops::RangeInclusive;

use music_theory_core::{Error, SpelledPitch};

fn main() -> Result<(), Error> {
    // A conventional soprano range. Yours will come from the instrument.
    let soprano: RangeInclusive<SpelledPitch> = "C4".parse()?..="A5".parse()?;

    let inside: SpelledPitch = "F#5".parse()?;
    let above: SpelledPitch = "Bb5".parse()?;
    let edge: SpelledPitch = "B#3".parse()?; // sounds as C4

    assert!(soprano.contains(&inside));
    assert!(!soprano.contains(&above));
    // An enharmonic of the limit is ordered just below it by staff
    // position. Compare unspelled pitches when only the sound matters.
    assert!(!soprano.contains(&edge));
    let sounding = soprano.start().to_absolute()..=soprano.end().to_absolute();
    assert!(sounding.contains(&edge.to_absolute()));
    Ok(())
}
```

For a range check that should ignore spelling, which is the usual case
for an instrument, compare `AbsolutePitch` values as the last lines do.

## Voice-leading distance

How far do the voices move from one chord to the next? With voices
paired in order, it is the sum of the absolute semitone movements.

```rust
use music_theory_core::{Error, SpelledPitch};

fn movement(from: &[SpelledPitch], to: &[SpelledPitch]) -> i32 {
    from.iter()
        .zip(to)
        .map(|(a, b)| a.interval_to(*b).semitones().abs())
        .sum()
}

fn main() -> Result<(), Error> {
    let parse = |text: &str| -> Result<Vec<SpelledPitch>, Error> {
        text.split_whitespace().map(str::parse).collect()
    };
    let c_major = parse("C4 E4 G4")?;

    // To F major in root position: every voice leaps.
    let f_root = parse("F4 A4 C5")?;
    // To F major in second inversion: one voice stays, two step up.
    let f_second = parse("C4 F4 A4")?;

    assert_eq!(movement(&c_major, &f_root), 15);
    assert_eq!(movement(&c_major, &f_second), 3);
    Ok(())
}
```

Choosing the inversion with the smallest movement is the simplest form
of voice leading. With three inversions and a few octaves the candidates
can be enumerated and compared directly; the planned module generalizes
this to any number of voices and constraints.

## Common tones

Notes two chords share can be held rather than moved:

```rust
use music_theory_core::{Error, NoteName};

fn main() -> Result<(), Error> {
    let parse = |text: &str| -> Result<Vec<NoteName>, Error> {
        text.split_whitespace().map(str::parse).collect()
    };
    let (c_major, a_minor) = (parse("C E G")?, parse("A C E")?);
    let common: Vec<String> = c_major
        .iter()
        .filter(|note| a_minor.contains(note))
        .map(ToString::to_string)
        .collect();
    assert_eq!(common, ["C", "E"]);
    Ok(())
}
```

## Crossing and parallel motion

Voices cross when a lower voice ends up above a higher one. Parallel
fifths occur when two voices a perfect fifth apart both move and are
still a perfect fifth apart.

```rust
use music_theory_core::{Error, Interval, SpelledPitch};

fn crosses(voicing: &[SpelledPitch]) -> bool {
    voicing.windows(2).any(|pair| pair[0] > pair[1])
}

fn parallel_fifths(from: &[SpelledPitch], to: &[SpelledPitch]) -> bool {
    (0..from.len()).any(|low| {
        (low + 1..from.len()).any(|high| {
            let before = from[low].interval_to(from[high]).simple();
            let after = to[low].interval_to(to[high]).simple();
            let moved = from[low] != to[low] && from[high] != to[high];
            moved && before == Interval::PERFECT_FIFTH && after == Interval::PERFECT_FIFTH
        })
    })
}

fn main() -> Result<(), Error> {
    let parse = |text: &str| -> Result<Vec<SpelledPitch>, Error> {
        text.split_whitespace().map(str::parse).collect()
    };
    // Voices listed bass first; the tenor has gone above the alto.
    assert!(crosses(&parse("C3 A4 E4 C5")?));
    assert!(!crosses(&parse("C3 E4 A4 C5")?));

    // Root-position triads moving up a step in parallel.
    assert!(parallel_fifths(&parse("C4 E4 G4")?, &parse("D4 F4 A4")?));
    // The same chords with the second one inverted.
    assert!(!parallel_fifths(&parse("C4 E4 G4")?, &parse("A3 D4 F4")?));
    Ok(())
}
```

`simple()` makes a twelfth count as a fifth, as the rule intends.
Whether parallel fifths are a fault is a matter of style, which is why
the planned module reports them rather than forbidding them.

## What the voicing module will add

Generation of candidate voicings under caller-defined constraints, an
optimal assignment of voices rather than the in-order pairing used here,
ranges per voice, and a full set of motion checks. See
[Voicings](../modules/voicings.md).
