---
title: Progressions
description: The progression module, with chord sequences in Roman numerals, their realization in any key, the way back from chords, and cadences.
status: current
category: module
tags:
  - progressions
  - harmony
  - module
---

# Progressions

`music_theory_core::progression` holds a sequence of chords as Roman
numerals, which belongs to no key until it is put in one.

Tasks: [Building progressions](../guides/building-progressions.md).

## Scope

| Capability | Status |
|---|---|
| A progression as a sequence of Roman numerals | Implemented |
| Realization as chords in a key | Implemented |
| Reading chords back as numerals in a key | Implemented |
| Transposition, as a change of key | Implemented |
| Parsing and formatting | Implemented |
| Cadence identification | Implemented, from pairs of chords |
| Duration and position of each chord | Deferred: [why](#no-time-yet) |
| Functional analysis of a whole progression, with modulations | Planned |
| Generation of diatonic progressions | Planned |
| Substitution suggestions and variations | Planned |

## Types

| Type | Is |
|---|---|
| `Progression` | An owned sequence of `RomanNumeral` |
| `Cadence` | A cadence found: its kind and where it arrives |
| `CadenceKind` | `Authentic`, `Plagal`, `Half` or `Deceptive` |

`Progression` is the one type of the crate without a fixed size. It owns
a `Vec`, so building one allocates.

## Two forms

A progression exists as numerals (`I vi ii7 V7`) and, in a key, as
chords (C Am Dm7 G7). The numerals are the form to store.

```rust
use music_theory_core::chord::Chord;
use music_theory_core::progression::Progression;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let progression: Progression = "I vi ii7 V7".parse()?;
    assert_eq!(progression.len(), 4);

    let chords = progression.chords_in("E major".parse()?)?;
    let symbols: Vec<String> = chords.iter().map(|chord| chord.to_string()).collect();
    assert_eq!(symbols, ["E", "C#m", "F#m7", "B7"]);

    // From chords to numerals, given the key.
    let played: Vec<Chord> = ["Bb", "Gm", "Cm7", "F7"]
        .iter()
        .map(|symbol| symbol.parse())
        .collect::<Result<_, _>>()?;
    assert_eq!(Progression::from_chords(&played, "Bb major".parse()?)?, progression);
    Ok(())
}
```

Transposing is putting the numerals in another key. Each chord is
spelled as that key requires, which transposing chord by chord with a
fixed interval does not guarantee for enharmonic keys.

`from_chords` reads each chord directly, by the degree of its root. A
chromatic chord comes back as a plain numeral (`VI7` for A7 in C
major). To have it explained as `V7/ii`, ask
[`harmony::analyze`](harmony.md#analysis) about that chord.

## Cadences

`cadences` reports the pairs of successive chords that form a cadence.

| Cadence | From | To |
|---|---|---|
| Authentic | `V` with a major third | `I` or `i` |
| Plagal | `IV` or `iv` | `I` or `i` |
| Deceptive | `V` with a major third | `vi` or `bVI` |
| Half | anything | `V` with a major third, as the last chord |

```rust
use music_theory_core::progression::{CadenceKind, Progression};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let progression: Progression = "i iv V7 bVI iv V7 i".parse()?;
    let cadences: Vec<(usize, CadenceKind)> = progression
        .cadences()
        .iter()
        .map(|cadence| (cadence.index, cadence.kind))
        .collect();
    // `index` is the position, from 0, of the chord arrived on.
    assert_eq!(cadences, [(3, CadenceKind::Deceptive), (6, CadenceKind::Authentic)]);
    Ok(())
}
```

**Limits.** A progression knows nothing of phrases, so every `V I` is
reported and the caller decides which close a phrase. Only the half
cadence is limited to the end, since it is defined by where the music
stops. The perfect and imperfect authentic cadences are not told apart:
that depends on the voicing. Applied chords take no part.

## No time yet

A progression is an ordered list. It has no durations, bars or metre.

An earlier design gave each chord a duration as an exact fraction. It
was left out because no operation in this module uses time: realization,
analysis and cadences depend on order alone. A duration type is a
commitment (its unit, its relation to a metre) that should be made when
something needs it, with [voicings](voicings.md) or a rhythm module, and
a consumer can meanwhile keep durations beside the numerals.

## Reading and writing

Numerals are separated by spaces or bar lines; the canonical form uses
single spaces.

| Read | Written |
|---|---|
| `I vi ii7 V7` | `I vi ii7 V7` |
| `I | IV | V7 | I` | `I IV V7 I` |
| `bVII viio7` with `{:#}` | `♭VII vii°7` |

## Cost

| Operation | Allocates |
|---|---|
| Parsing, `chords_in`, `from_chords`, `cadences` | Yes: each returns owned data |
| Reading `numerals()` | No |

`chords_in` on six chords takes about 180 ns. These are control-thread
operations ([realtime considerations](../architecture/realtime.md)).

## Depends on

[`harmony`](harmony.md) and [`key`](keys.md).
