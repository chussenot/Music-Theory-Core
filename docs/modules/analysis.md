---
title: Analysis
description: Where the library's analysis operations live, the contract they share, and the analyses that are planned.
status: current
category: module
tags:
  - analysis
  - module
---

# Analysis

Analysis is the read-only side of the library: given notes, say what
they could be. There is no `analysis` module. Each analysis lives beside
the thing it recognizes, and this page is the map.

## Scope

| Capability | Where | Status |
|---|---|---|
| Interval between two notes or pitches | `interval_to`, `Interval::between` | Implemented |
| Pitch-class set of a collection | [`PitchClassSet`](pitch.md#pitch-class-sets) | Implemented |
| Interval content of a collection | `PitchClassSet::interval_vector` | Implemented |
| Chord identification | [`chord::identify`](chords.md#identification) | Implemented for complete chords |
| Scale identification | [`scale::identify`](scales.md#identification) | Implemented |
| Chords with omitted or added tones | | Planned |
| Identification that uses context (key, previous chord) | | Planned, phase 3 |
| Tonal centre and key estimation | | Planned, phase 5 |
| Harmonic analysis of a progression | | Planned, phase 3 |
| Chord-scale relationships | | Planned, phase 5 |
| Voice-leading analysis | | Planned, phase 4 |
| Melodic contour | | Planned, phase 5 |
| Set-theory forms (normal form, prime form, inversion) | | Deferred |

Task-oriented introduction:
[Analyzing chords](../guides/analyzing-chords.md).

## The contract

Every identification follows the same rules.

- **Candidates, not an answer.** A result is a list of readings. An
  empty list means nothing fits; one entry means the input was
  unambiguous under the rules applied.
- **A documented, fixed order.** The ranking rules are stated on each
  function, and ties are broken by a stated rule, never by hash order or
  insertion accident. The same input gives the same list.
- **Input is what the caller has.** Identification takes pitch classes,
  because live input has no spelling. Each candidate offers a spelled
  form on request, given a `SpellingPreference`.
- **Control thread only.** Identification searches and returns a `Vec`
  ([realtime considerations](../architecture/realtime.md)).

```rust
use music_theory_core::chord;
use music_theory_core::scale;
use music_theory_core::{Error, NoteName, PitchClassSet, SpellingPreference};

fn main() -> Result<(), Error> {
    let notes: PitchClassSet = [NoteName::G, NoteName::B, NoteName::D, NoteName::F]
        .iter()
        .map(|name| name.pitch_class())
        .collect();

    // As a chord: one reading.
    let chords = chord::identify(notes, None);
    assert_eq!(chords.len(), 1);
    assert_eq!(chords[0].chord(SpellingPreference::Flats)?.to_string(), "G7");

    // As part of a scale: several, the most complete first.
    let scales = scale::identify(notes);
    assert!(scales.len() > 1);
    assert!(scales.windows(2).all(|pair| pair[0].unused <= pair[1].unused));
    Ok(())
}
```

## What candidates do not carry yet

Candidates state what they are (root, quality, bass; tonic, pattern,
unused notes). They do not carry a numeric score, and they do not
explain a partial match, because partial matches are not produced.
Both come with identification of incomplete chords.

## Why there is no analysis module

An earlier design put all identification in one module at the top of
the dependency graph. In practice chord identification needs only the
chord table and scale identification only the scale table, so each sits
in its own module and depends on nothing else. A separate module is
reserved for analyses that genuinely span several: key estimation, and
harmonic analysis of a progression.

## Open questions

| Question | Options |
|---|---|
| Context | How a known key or previous chord is passed in to narrow or reorder the candidates |
| Incomplete chords | Which omissions are recognized (the fifth, the root), and how they are ranked against complete readings |
| Incremental use | Whether a live analyzer needs a stateful form that updates as notes arrive, or whether re-running on each change is fast enough |
