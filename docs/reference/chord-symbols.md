---
title: Supported Chord Symbols
description: Which chord symbols the library reads today (none) and the grammar planned for the chord module.
status: planned
category: reference
tags:
  - reference
  - chords
  - notation
---

# Supported chord symbols

**No chord symbol is supported today.** The library has no chord type
and parses no chord notation. This page records the grammar planned for
the [chord module](../modules/chords.md), so that it can be reviewed
before it is implemented. Everything below is a proposal.

## Planned structure of a symbol

```text
chord = root quality? extension? alteration* addition* omission* ("/" bass)?
```

| Part | Examples | Meaning |
|---|---|---|
| Root | `C`, `F#`, `Bb` | A note name, as in [notation](notation.md) |
| Quality | *nothing*, `m`, `dim`, `aug`, `sus2`, `sus4`, `5` | The triad |
| Extension | `6`, `7`, `maj7`, `9`, `maj9`, `11`, `13` | The highest stacked third |
| Alteration | `b5`, `#5`, `b9`, `#9`, `#11`, `b13` | A changed chord tone |
| Addition | `add9`, `add11` | A tone added without the ones between |
| Omission | `no3`, `no5` | A tone left out |
| Bass | `/E`, `/Bb` | The lowest note, if not the root |

## Planned canonical forms

One spelling is written for each chord; several are read.

| Chord | Written | Also read |
|---|---|---|
| Major triad | `C` | `Cmaj`, `CM` |
| Minor triad | `Cm` | `Cmin`, `C-` |
| Diminished triad | `Cdim` | `C°` |
| Augmented triad | `Caug` | `C+` |
| Suspended | `Csus2`, `Csus4` | `Csus` for sus4 |
| Power chord | `C5` | |
| Dominant seventh | `C7` | |
| Major seventh | `Cmaj7` | `CM7`, `CΔ7`, `CΔ` |
| Minor seventh | `Cm7` | `Cmin7`, `C-7` |
| Minor-major seventh | `Cm(maj7)` | `CmM7`, `Cm/maj7` is not read (ambiguous with a slash chord) |
| Half-diminished | `Cm7b5` | `Cø`, `Cø7` |
| Diminished seventh | `Cdim7` | `C°7` |
| Augmented seventh | `C7#5` | `Caug7`, `C+7` |
| Ninths | `C9`, `Cmaj9`, `Cm9` | |
| Elevenths | `C11`, `Cmaj11`, `Cm11` | |
| Thirteenths | `C13`, `Cmaj13`, `Cm13` | |
| Altered dominants | `C7b9`, `C7#9`, `C7#11`, `C7b13` | Parenthesized: `C7(b9)` |
| Added tone | `Cadd9`, `Cmadd9` | `C(add9)` |
| Sixth | `C6`, `Cm6`, `C6/9` | |
| Slash chord | `C/E`, `Dm7/G` | |

## Each symbol is a structure

Whatever the grammar, a symbol denotes intervals above the root, which
the library can already express. The structures the symbols will map to:

| Symbol | Intervals above the root |
|---|---|
| `C` | P1 M3 P5 |
| `Cm` | P1 m3 P5 |
| `Cdim` | P1 m3 d5 |
| `Caug` | P1 M3 A5 |
| `Csus2` | P1 M2 P5 |
| `Csus4` | P1 P4 P5 |
| `C5` | P1 P5 |
| `C6` | P1 M3 P5 M6 |
| `C7` | P1 M3 P5 m7 |
| `Cmaj7` | P1 M3 P5 M7 |
| `Cm7` | P1 m3 P5 m7 |
| `Cm(maj7)` | P1 m3 P5 M7 |
| `Cm7b5` | P1 m3 d5 m7 |
| `Cdim7` | P1 m3 d5 d7 |
| `C7#5` | P1 M3 A5 m7 |
| `C9` | P1 M3 P5 m7 M9 |
| `Cmaj9` | P1 M3 P5 M7 M9 |
| `Cm9` | P1 m3 P5 m7 M9 |
| `C11` | P1 M3 P5 m7 M9 P11 |
| `C13` | P1 M3 P5 m7 M9 P11 M13 |
| `C7b9` | P1 M3 P5 m7 m9 |
| `C7#9` | P1 M3 P5 m7 A9 |
| `C7#11` | P1 M3 P5 m7 M9 A11 |
| `C7b13` | P1 M3 P5 m7 M9 m13 |
| `Cadd9` | P1 M3 P5 M9 |

That table is usable today: each row parses as a list of `Interval`
values and builds correctly spelled chord tones on any root
([Building chords](../guides/building-chords.md)).

```rust
use music_theory_core::{Error, Interval, NoteName};

fn main() -> Result<(), Error> {
    // "Bb7#11", by hand.
    let structure: Vec<Interval> = "P1 M3 P5 m7 M9 A11"
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let tones: Vec<String> = structure
        .iter()
        .map(|&interval| NoteName::B_FLAT.transpose(interval).map(|n| n.to_string()))
        .collect::<Result<_, _>>()?;
    assert_eq!(tones, ["Bb", "D", "F", "Ab", "C", "E"]);
    Ok(())
}
```

## Open points

- Whether the eleventh is included in a written `C11` and `C13`. Players
  usually omit it against a major third; the *symbol's* meaning and a
  *voicing's* choice are different questions, and the table above gives
  the full stack.
- The canonical form of the minor-major seventh.
- Whether output style (`maj7` or `Δ`) is configurable.
- How polychords and "alt" are treated, if at all.
