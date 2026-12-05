---
title: Chord Structures
description: How chords are built from intervals above a root, and why the chord model stores spelled intervals, a root and a bass.
status: current
category: concept
tags:
  - chords
  - concepts
---

# Chord structures

This page explains the theory behind the
[chord module](../modules/chords.md). Its examples build chords from
bare intervals, to show that nothing more is involved; in practice use
`Chord` and `ChordQuality`
([Building chords](../guides/building-chords.md)).

## A chord is a set of intervals above a root

A chord's identity is its **structure**: the intervals from its root to
each of its tones. The root then places the structure on a pitch.

| Chord | Intervals above the root | On C |
|---|---|---|
| Major triad | P1, M3, P5 | C E G |
| Minor triad | P1, m3, P5 | C E♭ G |
| Diminished triad | P1, m3, d5 | C E♭ G♭ |
| Augmented triad | P1, M3, A5 | C E G♯ |
| Suspended fourth | P1, P4, P5 | C F G |
| Suspended second | P1, M2, P5 | C D G |
| Dominant seventh | P1, M3, P5, m7 | C E G B♭ |
| Major seventh | P1, M3, P5, M7 | C E G B |
| Minor seventh | P1, m3, P5, m7 | C E♭ G B♭ |
| Half-diminished seventh | P1, m3, d5, m7 | C E♭ G♭ B♭ |
| Diminished seventh | P1, m3, d5, d7 | C E♭ G♭ B𝄫 |

Because the structure is made of *spelled* intervals, the chord tones
come out correctly spelled on any root, with no table per key:

```rust
use music_theory_core::{Error, Interval, NoteName};

fn chord(root: NoteName, structure: &[Interval]) -> Result<Vec<String>, Error> {
    structure
        .iter()
        .map(|&interval| root.transpose(interval).map(|tone| tone.to_string()))
        .collect()
}

fn main() -> Result<(), Error> {
    const MAJOR: [Interval; 3] =
        [Interval::PERFECT_UNISON, Interval::MAJOR_THIRD, Interval::PERFECT_FIFTH];
    const DIMINISHED_SEVENTH: [Interval; 4] = [
        Interval::PERFECT_UNISON,
        Interval::MINOR_THIRD,
        Interval::DIMINISHED_FIFTH,
        Interval::DIMINISHED_SEVENTH,
    ];

    assert_eq!(chord(NoteName::C, &MAJOR)?, ["C", "E", "G"]);
    assert_eq!(chord(NoteName::C_SHARP, &MAJOR)?, ["C#", "E#", "G#"]);
    assert_eq!(chord(NoteName::D_FLAT, &MAJOR)?, ["Db", "F", "Ab"]);
    // The diminished seventh above C is B double flat, not A.
    assert_eq!(chord(NoteName::C, &DIMINISHED_SEVENTH)?, ["C", "Eb", "Gb", "Bbb"]);
    Ok(())
}
```

This is why a `ChordQuality` stores intervals, not pitch classes:
a structure of pitch classes could not tell B𝄫 from A, nor a major sixth
chord from an inverted minor seventh.

## Stacked thirds, and what departs from them

Most chords are thirds stacked on a root: third, fifth, seventh, then
the **extensions** ninth, eleventh and thirteenth, which are the second,
fourth and sixth an octave up.

Other structures change that stack:

- **Suspended** chords replace the third with a fourth or a second.
- **Added-tone** chords add a note without the ones between: an "add9"
  has a ninth and no seventh.
- **Altered** chords raise or lower the fifth, ninth, eleventh or
  thirteenth: ♭5, ♯5, ♭9, ♯9, ♯11, ♭13. Each is a specific interval; ♯9
  is an augmented ninth, not a minor tenth, although they sound alike.
- **Power chords** have a root and a fifth and no third at all.

## Inversion and bass

The same chord can be played with any of its tones lowest. The lowest
note is the **bass**, which is a separate thing from the root:

| Bass | Name | C major |
|---|---|---|
| Root | Root position | C E G |
| Third | First inversion | E G C |
| Fifth | Second inversion | G C E |
| Seventh | Third inversion (seventh chords) | B♭ C E G |

A **slash chord** names its bass explicitly: C/E is C major over E. The
bass need not be a chord tone: C/D is C major over a D.

`Chord` keeps three things apart: the quality, the root, and the bass.
An inversion changes only the bass.

## Identification is ambiguous

Going from notes back to a chord name has more than one answer, and
which is right depends on context:

- C E G A is C major sixth, and also A minor seventh in first inversion.
- C E G♯ is augmented on C, on E and on G♯ equally: the structure is
  symmetric.
- A diminished seventh chord has four possible roots for the same
  reason.
- C E G B♭ with no context is a dominant seventh; with a D♭ in the bass
  it is something else.

A function that returns one name is hiding this. `chord::identify`
returns every reading, ranked by fixed rules, and leaves the choice to
the caller, who knows the context
([Analyzing chords](../guides/analyzing-chords.md)).
