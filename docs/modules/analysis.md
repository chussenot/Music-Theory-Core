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
| Chord identification in a key | [`harmony::identify`](harmony.md#from-notes) | Implemented for complete chords |
| A chord's reading in a key: numeral, source, function | [`harmony::analyze`](harmony.md#analysis) | Implemented |
| Cadences in a progression | [`Progression::cadences`](progressions.md#cadences) | Implemented, from pairs of chords |
| Scale identification | [`scale::identify`](scales.md#identification) | Implemented |
| Chords with the fifth, or the eleventh of a thirteenth chord, left out | [`chord::identify_partial`](chords.md#with-tones-left-out) | Implemented |
| Chords with other omissions, or with added tones | | Planned |
| Readings that use the neighbouring chords | | Planned |
| Key estimation from a distribution of notes | [`key::estimate`](keys.md#finding-the-key) | Implemented |
| Key estimation that follows a passage | | Planned |
| Harmonic analysis of a progression, following changes of key | | Planned |
| The scales that go with a chord, with avoid notes | [`harmony::scales_for`](harmony.md#scales-for-a-chord) | Implemented |
| Voice-leading distance and motion checks | [`voicing`](voicings.md#voice-leading) | Implemented for a pair of voicings |
| Melodic contour, motifs, sequences | | Planned |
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
unused notes; numeral and source). They do not carry a numeric score, and they do not
explain a partial match, because partial matches are not produced.
Both come with identification of incomplete chords.

## Why there is no analysis module

An earlier design put all identification in one module at the top of
the dependency graph. In practice chord identification needs only the
chord table and scale identification only the scale table, so each sits
in its own module. Reading a chord in a key needs chords, scales and
keys, and sits in `harmony`, which is where those three meet. A
separate module is reserved for what none of them can hold: key
estimation, and analysis that follows a passage through several keys.

## Open questions

| Question | Options |
|---|---|
| Context beyond the key | How the neighbouring chords are passed in to reorder the readings of each |
| Incomplete chords | Which omissions are recognized (the fifth, the root), and how they are ranked against complete readings |
| Incremental use | Whether a live analyzer needs a stateful form that updates as notes arrive, or whether re-running on each change is fast enough |
