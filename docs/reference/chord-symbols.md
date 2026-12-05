---
title: Supported Chord Symbols
description: The chord symbols the library reads and writes, with their grammar, canonical forms and the intervals each denotes.
status: current
category: reference
tags:
  - reference
  - chords
  - notation
---

# Supported chord symbols

The chord symbols read by `Chord::from_str` and written by its
`Display`. The format is part of the
[compatibility contract](../integration/api-compatibility.md).

## Structure of a symbol

```text
chord     = root quality ["/" bass]
root      = note-name                 ; upper-case letter, then accidentals
bass      = note-name                 ; upper-case letter, then accidentals
quality   = "5"
          | [triad] [extension] modifier*
triad     = "m" | "min" | "-"         ; minor
          | "dim" | "°"               ; diminished
          | "aug" | "+"               ; augmented
          | "ø"                       ; half-diminished seventh
          | "maj" | "Maj" | "M"       ; major (marks the seventh as major)
          | "Δ" | "△"                 ; major seventh
extension = "6" | "6/9" | "69" | "7" | "9" | "11" | "13"
modifier  = "sus2" | "sus4" | "sus"
          | accidental+ ("5" | "9" | "11" | "13")   ; alteration
          | "add" accidental* number
          | ("no" | "omit") ("3" | "5")
```

Modifiers may be grouped with parentheses and commas, which carry no
meaning: `C7(b9,#11)` is `C7b9#11`. Whitespace is not accepted.

## How a symbol is read

| Part | Effect |
|---|---|
| Nothing after the root | A major triad |
| `m` | The third is minor |
| `dim` | Minor third and diminished fifth; a following `7` is a diminished seventh |
| `aug` | Augmented fifth |
| `6` | Adds a major sixth |
| `6/9` | Adds a major sixth and a major ninth |
| `7` | Adds a minor seventh; a major seventh after `maj` |
| `9`, `11`, `13` | Add the seventh and **every** third above it up to that number |
| `sus2`, `sus4` | Replace the third with a major second or a perfect fourth |
| `b5`, `#5`, `b9`, `#9`, `#11`, `b13` | Replace the natural tone of that number, if present, with the altered one |
| `add` | Adds one tone and replaces nothing |
| `no3`, `no5` | Remove the third or the fifth |
| `/X` | Puts X in the bass |

Three points are choices, where practice varies:

- **Extensions are complete.** `C13` has seven tones, eleventh included.
  Players often leave the eleventh out against a major third; that is a
  [voicing](../modules/voicings.md) decision, and a chord without it is
  written `C9add13`.
- **Alterations are literal.** `C7#11` adds the raised eleventh to a
  seventh chord and nothing else; for the ninth as well, write `C9#11`.
- **Accidentals belong to the root first.** `Bb5` is a B♭ power chord.
  B major with a lowered fifth is written `B(b5)`, and that is also how
  it is written back.

## Canonical forms

One form is written for each chord; the others are read.

| Chord | Written | Also read |
|---|---|---|
| Major triad | `C` | `CM`, `Cmaj` |
| Minor triad | `Cm` | `Cmin`, `C-` |
| Diminished triad | `Cdim` | `C°` |
| Augmented triad | `Caug` | `C+` |
| Suspended | `Csus2`, `Csus4` | `Csus` for sus4 |
| Power chord | `C5` | |
| Sixth | `C6`, `Cm6`, `C6/9` | `C69` |
| Dominant seventh | `C7` | |
| Major seventh | `Cmaj7` | `CM7`, `CΔ7`, `CΔ` |
| Minor seventh | `Cm7` | `Cmin7`, `C-7` |
| Minor-major seventh | `Cm(maj7)` | `CmM7`, `Cmmaj7`, `C-Δ7` |
| Half-diminished | `Cm7b5` | `Cø`, `Cø7` |
| Diminished seventh | `Cdim7` | `C°7` |
| Augmented seventh | `C7#5` | `Caug7`, `C+7` |
| Augmented major seventh | `Cmaj7#5` | `C+maj7` |
| Ninths | `C9`, `Cmaj9`, `Cm9` | |
| Elevenths | `C11`, `Cmaj11`, `Cm11` | |
| Thirteenths | `C13`, `Cmaj13`, `Cm13` | |
| Altered dominants | `C7b9`, `C7#9`, `C7#11`, `C7b13` | `C7(b9)` |
| Suspended seventh | `C7sus4`, `C9sus4` | |
| Added tone | `Cadd9`, `Cmadd9` | `C(add9)` |
| Omitted tone | `C7no3`, `C7no5` | `C7omit5` |
| Slash chord | `C/E`, `Dm7/G` | |

```rust
use music_theory_core::chord::Chord;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    for (canonical, variants) in [
        ("C", &["CM", "Cmaj"][..]),
        ("Cm", &["Cmin", "C-"]),
        ("Cdim", &["C°"]),
        ("Caug", &["C+"]),
        ("Csus4", &["Csus"]),
        ("C6/9", &["C69"]),
        ("Cmaj7", &["CM7", "CΔ7", "CΔ"]),
        ("Cm7", &["Cmin7", "C-7"]),
        ("Cm(maj7)", &["CmM7", "Cmmaj7", "C-Δ7"]),
        ("Cm7b5", &["Cø", "Cø7"]),
        ("Cdim7", &["C°7"]),
        ("C7#5", &["Caug7", "C+7"]),
        ("Cmaj7#5", &["C+maj7"]),
        ("C7b9", &["C7(b9)"]),
        ("Cadd9", &["C(add9)"]),
        ("C7no5", &["C7omit5"]),
    ] {
        let chord: Chord = canonical.parse()?;
        assert_eq!(chord.to_string(), canonical);
        for variant in variants {
            assert_eq!(variant.parse::<Chord>()?, chord, "{variant}");
        }
    }
    Ok(())
}
```

## The intervals of each symbol

| Symbol | Intervals above the root | Constant |
|---|---|---|
| `C` | P1 M3 P5 | `MAJOR` |
| `Cm` | P1 m3 P5 | `MINOR` |
| `Cdim` | P1 m3 d5 | `DIMINISHED` |
| `Caug` | P1 M3 A5 | `AUGMENTED` |
| `Csus2` | P1 M2 P5 | `SUSPENDED_SECOND` |
| `Csus4` | P1 P4 P5 | `SUSPENDED_FOURTH` |
| `C5` | P1 P5 | `POWER` |
| `C6` | P1 M3 P5 M6 | `MAJOR_SIXTH` |
| `Cm6` | P1 m3 P5 M6 | `MINOR_SIXTH` |
| `C6/9` | P1 M3 P5 M6 M9 | `SIX_NINE` |
| `C7` | P1 M3 P5 m7 | `DOMINANT_SEVENTH` |
| `Cmaj7` | P1 M3 P5 M7 | `MAJOR_SEVENTH` |
| `Cm7` | P1 m3 P5 m7 | `MINOR_SEVENTH` |
| `Cm(maj7)` | P1 m3 P5 M7 | `MINOR_MAJOR_SEVENTH` |
| `Cm7b5` | P1 m3 d5 m7 | `HALF_DIMINISHED` |
| `Cdim7` | P1 m3 d5 d7 | `DIMINISHED_SEVENTH` |
| `C7#5` | P1 M3 A5 m7 | `AUGMENTED_SEVENTH` |
| `Cmaj7#5` | P1 M3 A5 M7 | `AUGMENTED_MAJOR_SEVENTH` |
| `C7sus4` | P1 P4 P5 m7 | `DOMINANT_SEVENTH_SUSPENDED_FOURTH` |
| `Cadd9` | P1 M3 P5 M9 | `ADDED_NINTH` |
| `Cmadd9` | P1 m3 P5 M9 | `MINOR_ADDED_NINTH` |
| `C9` | P1 M3 P5 m7 M9 | `DOMINANT_NINTH` |
| `Cmaj9` | P1 M3 P5 M7 M9 | `MAJOR_NINTH` |
| `Cm9` | P1 m3 P5 m7 M9 | `MINOR_NINTH` |
| `C7b9` | P1 M3 P5 m7 m9 | `DOMINANT_SEVENTH_FLAT_NINE` |
| `C7#9` | P1 M3 P5 m7 A9 | `DOMINANT_SEVENTH_SHARP_NINE` |
| `C7#11` | P1 M3 P5 m7 A11 | `DOMINANT_SEVENTH_SHARP_ELEVEN` |
| `C7b13` | P1 M3 P5 m7 m13 | `DOMINANT_SEVENTH_FLAT_THIRTEEN` |
| `C11` | P1 M3 P5 m7 M9 P11 | `DOMINANT_ELEVENTH` |
| `Cm11` | P1 m3 P5 m7 M9 P11 | `MINOR_ELEVENTH` |
| `C13` | P1 M3 P5 m7 M9 P11 M13 | `DOMINANT_THIRTEENTH` |
| `Cmaj13` | P1 M3 P5 M7 M9 P11 M13 | `MAJOR_THIRTEENTH` |
| `Cm13` | P1 m3 P5 m7 M9 P11 M13 | `MINOR_THIRTEENTH` |

These are the qualities with a constant, the ones
[identification](../modules/chords.md#identification) searches. The
table is checked against the library:

```rust
use music_theory_core::chord::{Chord, ChordQuality};
use music_theory_core::{Error, Interval};

fn main() -> Result<(), Error> {
    let table = [
        ("C", "P1 M3 P5"),
        ("Cm", "P1 m3 P5"),
        ("Cdim", "P1 m3 d5"),
        ("Caug", "P1 M3 A5"),
        ("Csus2", "P1 M2 P5"),
        ("Csus4", "P1 P4 P5"),
        ("C5", "P1 P5"),
        ("C6", "P1 M3 P5 M6"),
        ("Cm6", "P1 m3 P5 M6"),
        ("C6/9", "P1 M3 P5 M6 M9"),
        ("C7", "P1 M3 P5 m7"),
        ("Cmaj7", "P1 M3 P5 M7"),
        ("Cm7", "P1 m3 P5 m7"),
        ("Cm(maj7)", "P1 m3 P5 M7"),
        ("Cm7b5", "P1 m3 d5 m7"),
        ("Cdim7", "P1 m3 d5 d7"),
        ("C7#5", "P1 M3 A5 m7"),
        ("Cmaj7#5", "P1 M3 A5 M7"),
        ("C7sus4", "P1 P4 P5 m7"),
        ("Cadd9", "P1 M3 P5 M9"),
        ("Cmadd9", "P1 m3 P5 M9"),
        ("C9", "P1 M3 P5 m7 M9"),
        ("Cmaj9", "P1 M3 P5 M7 M9"),
        ("Cm9", "P1 m3 P5 m7 M9"),
        ("C7b9", "P1 M3 P5 m7 m9"),
        ("C7#9", "P1 M3 P5 m7 A9"),
        ("C7#11", "P1 M3 P5 m7 A11"),
        ("C7b13", "P1 M3 P5 m7 m13"),
        ("C11", "P1 M3 P5 m7 M9 P11"),
        ("Cm11", "P1 m3 P5 m7 M9 P11"),
        ("C13", "P1 M3 P5 m7 M9 P11 M13"),
        ("Cmaj13", "P1 M3 P5 M7 M9 P11 M13"),
        ("Cm13", "P1 m3 P5 m7 M9 P11 M13"),
    ];
    // One row for each built-in quality.
    assert_eq!(table.len(), ChordQuality::NAMED.len());
    for (symbol, intervals) in table {
        let chord: Chord = symbol.parse()?;
        let expected: Vec<Interval> =
            intervals.split(' ').map(str::parse).collect::<Result<_, _>>()?;
        assert_eq!(chord.quality().intervals(), expected, "{symbol}");
        assert!(chord.quality().name().is_some(), "{symbol}");
        assert_eq!(chord.to_string(), symbol);
    }
    Ok(())
}
```

## Symbols for unusual chords

Every valid quality has a symbol, built from the same parts. The writer
names as much as it can conventionally and spells the rest with `add`
and `no`:

```rust
use music_theory_core::chord::ChordQuality;
use music_theory_core::{Error, Interval};

fn main() -> Result<(), Error> {
    use Interval as I;
    for (intervals, symbol) in [
        // A seventh chord with a thirteenth but no ninth or eleventh.
        (&[I::PERFECT_UNISON, I::MAJOR_THIRD, I::PERFECT_FIFTH, I::MINOR_SEVENTH, I::MAJOR_THIRTEENTH][..], "7add13"),
        // No third at all.
        (&[I::PERFECT_UNISON, I::PERFECT_FIFTH, I::MINOR_SEVENTH], "7no3"),
        // Major and minor third together.
        (&[I::PERFECT_UNISON, I::MINOR_THIRD, I::MAJOR_THIRD, I::PERFECT_FIFTH], "addb3"),
        // A lowered fifth on a major triad needs parentheses after a root.
        (&[I::PERFECT_UNISON, I::MAJOR_THIRD, I::DIMINISHED_FIFTH], "(b5)"),
    ] {
        let quality = ChordQuality::new(intervals)?;
        assert_eq!(quality.to_string(), symbol);
        assert_eq!(symbol.parse(), Ok(quality));
    }
    Ok(())
}
```

## Not read

| Input | Why |
|---|---|
| `C7alt` | "Altered" leaves the choice of alterations to the player; it does not name one set of tones |
| `Cm7#9` | The raised ninth sounds the same pitch class as the minor third |
| `Cm/maj7` | Ambiguous with a slash chord; write `Cm(maj7)` |
| `c`, `C/e` | Root and bass letters are upper-case |
| `Cdim9`, `Cdim11` | No agreed meaning |
| `C7+9`, `C7-9` | Use `#9` and `b9` |
| Polychords (`D/C` meaning two triads) | A slash always introduces a bass note |
| Roman numerals | A separate notation: [Roman numerals](roman-numerals.md) |
| Nashville numbers | Not read |
