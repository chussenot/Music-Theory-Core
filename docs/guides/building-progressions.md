---
title: Building Progressions
description: Deriving chord roots from scale degrees, building diatonic chords and transposing a progression, ahead of the planned harmony modules.
status: current
category: guide
tags:
  - guide
  - progressions
  - harmony
---

# Building progressions

!!! warning "No progression type yet"
    The [harmony](../modules/harmony.md) and
    [progression](../modules/progressions.md) modules are planned. This
    guide shows what intervals already do for progressions. The helper
    functions are yours to copy; none is part of the library. Where a
    helper builds chord tones or scale notes from intervals,
    [`Chord`](../modules/chords.md) and [`Scale`](../modules/scales.md)
    now do the same.

## Degrees are intervals above the tonic

A Roman numeral names a scale degree, and a degree is an interval above
the tonic. In a major key:

| Numeral | I | ii | iii | IV | V | vi | vii° |
|---|---|---|---|---|---|---|---|
| Interval above the tonic | P1 | M2 | M3 | P4 | P5 | M6 | M7 |
| Triad quality | major | minor | minor | major | major | minor | diminished |

So a progression written in numerals is a list of intervals, and it
becomes chords when a tonic is chosen.

```rust
use music_theory_core::{Error, Interval, NoteName};

/// A step of a progression: the root's interval above the tonic, and the
/// triad's third and fifth above that root.
#[derive(Clone, Copy)]
struct Degree {
    root: Interval,
    third: Interval,
    fifth: Interval,
}

const fn major(root: Interval) -> Degree {
    Degree { root, third: Interval::MAJOR_THIRD, fifth: Interval::PERFECT_FIFTH }
}

const fn minor(root: Interval) -> Degree {
    Degree { root, third: Interval::MINOR_THIRD, fifth: Interval::PERFECT_FIFTH }
}

fn realize(tonic: NoteName, progression: &[Degree]) -> Result<Vec<String>, Error> {
    progression
        .iter()
        .map(|degree| {
            let root = tonic.transpose(degree.root)?;
            let third = root.transpose(degree.third)?;
            let fifth = root.transpose(degree.fifth)?;
            Ok(format!("{root} {third} {fifth}"))
        })
        .collect()
}

fn main() -> Result<(), Error> {
    // I – V – vi – IV
    let progression = [
        major(Interval::PERFECT_UNISON),
        major(Interval::PERFECT_FIFTH),
        minor(Interval::MAJOR_SIXTH),
        major(Interval::PERFECT_FOURTH),
    ];

    assert_eq!(realize(NoteName::C, &progression)?, ["C E G", "G B D", "A C E", "F A C"]);
    // The same progression in another key: only the tonic changes.
    assert_eq!(
        realize(NoteName::E_FLAT, &progression)?,
        ["Eb G Bb", "Bb D F", "C Eb G", "Ab C Eb"]
    );
    Ok(())
}
```

Storing the progression as degrees is what makes transposition free:
there is nothing to transpose, only a different tonic to realize it on.

## Diatonic chords from a scale

The table of triad qualities above need not be memorized. A diatonic
triad is every other note of the scale, so it can be read off the scale
itself:

```rust
use music_theory_core::{Error, Interval, NoteName};

fn main() -> Result<(), Error> {
    let pattern: Vec<Interval> = "P1 M2 M3 P4 P5 M6 M7"
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let scale: Vec<NoteName> = pattern
        .iter()
        .map(|&interval| NoteName::G.transpose(interval))
        .collect::<Result<_, _>>()?;

    let mut triads = Vec::new();
    for degree in 0..7 {
        let (root, third, fifth) = (scale[degree], scale[(degree + 2) % 7], scale[(degree + 4) % 7]);
        let quality = match (root.interval_to(third), root.interval_to(fifth)) {
            (Interval::MAJOR_THIRD, Interval::PERFECT_FIFTH) => "",
            (Interval::MINOR_THIRD, Interval::PERFECT_FIFTH) => "m",
            (Interval::MINOR_THIRD, Interval::DIMINISHED_FIFTH) => "dim",
            (Interval::MAJOR_THIRD, Interval::AUGMENTED_FIFTH) => "aug",
            _ => "?",
        };
        triads.push(format!("{root}{quality}"));
    }
    assert_eq!(triads, ["G", "Am", "Bm", "C", "D", "Em", "F#dim"]);
    Ok(())
}
```

The same loop over a minor scale's pattern gives the diatonic triads of
the minor key, and taking four notes instead of three gives the seventh
chords.

## Transposing a progression of concrete chords

If the progression is already concrete chords, move every root by the
same interval. The interval between the old and new tonics is the one
to use, and it keeps every chord correctly spelled.

```rust
use music_theory_core::{Error, NoteName};

fn main() -> Result<(), Error> {
    // ii – V – I in C major, as chord roots.
    let roots: Vec<NoteName> = ["D", "G", "C"]
        .into_iter()
        .map(str::parse)
        .collect::<Result<_, _>>()?;

    // Move it to A-flat major.
    let shift = NoteName::C.interval_to(NoteName::A_FLAT);
    let moved: Vec<String> = roots
        .iter()
        .map(|root| root.transpose(shift).map(|root| root.to_string()))
        .collect::<Result<_, _>>()?;
    assert_eq!(moved, ["Bb", "Eb", "Ab"]);
    Ok(())
}
```

Transposing by semitones instead would have had to guess between B♭ and
A♯ for each root.

## Root motion

How the roots move is much of a progression's character. The interval
between consecutive roots says it:

```rust
use music_theory_core::{Error, Interval, NoteName};

fn main() -> Result<(), Error> {
    let roots: Vec<NoteName> = ["D", "G", "C"]
        .into_iter()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let motion: Vec<Interval> = roots.windows(2).map(|pair| pair[0].interval_to(pair[1])).collect();

    // ii – V – I moves by ascending fourths (which are descending fifths).
    assert_eq!(motion, [Interval::PERFECT_FOURTH, Interval::PERFECT_FOURTH]);
    assert_eq!(Interval::PERFECT_FOURTH.invert(), Interval::PERFECT_FIFTH);
    Ok(())
}
```

## A tritone substitution, by hand

A substitution is a rule on intervals. The tritone substitution replaces
a dominant seventh chord with the one whose root is a tritone away; they
share their third and seventh, exchanged.

```rust
use music_theory_core::{Error, Interval, NoteName};

fn main() -> Result<(), Error> {
    let dominant = NoteName::G; // V of C
    // A diminished fifth, not an augmented fourth: the substitute is the
    // flattened second degree, D-flat.
    let substitute = dominant.transpose(Interval::DIMINISHED_FIFTH)?;
    assert_eq!(substitute, NoteName::D_FLAT);

    let guide_tones = |root: NoteName| -> Result<[NoteName; 2], Error> {
        Ok([root.transpose(Interval::MAJOR_THIRD)?, root.transpose(Interval::MINOR_SEVENTH)?])
    };
    let [g_third, g_seventh] = guide_tones(dominant)?;        // B and F
    let [d_third, d_seventh] = guide_tones(substitute)?;      // F and C-flat
    assert_eq!(g_seventh, d_third);
    assert!(g_third.is_enharmonic_with(d_seventh));
    assert_ne!(g_third, d_seventh); // B and C-flat: same key, different note
    Ok(())
}
```

The last line is the kind of fact only a spelled model can state: the
shared note changes its name, and with it its tendency.

## What the harmony modules will add

Roman numerals as values with parsing and formatting, harmonic
functions, diatonic chords from a key, named substitution rules that
return candidates, cadence detection, and durations. See
[Harmony](../modules/harmony.md) and
[Progressions](../modules/progressions.md).
