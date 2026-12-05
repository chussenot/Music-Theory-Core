---
title: Roman Numerals
description: The notation for Roman numerals that the library reads and writes, its conventions, and what it leaves out.
status: current
category: reference
tags:
  - roman-numerals
  - harmony
  - notation
  - reference
---

# Roman numerals

The notation read and written by `harmony::RomanNumeral` and
`progression::Progression`. Roman numeral practice varies between
traditions; this page states which choices the library makes.

## Shape

```text
numeral  =  accidentals  roman  quality  [ "/" accidentals roman ]
```

| Part | Written | Meaning |
|---|---|---|
| Accidentals | `b`, `#`, `♭`, `♯`, repeated | The root is lowered or raised against the major scale |
| Roman | `I` to `VII`, or `i` to `vii` | The degree of the root; lower case for a chord with a minor third |
| Quality | As in a [chord symbol](chord-symbols.md) | The chord built on that root |
| Target | `/` and another numeral | The chord is applied: read in the key of that degree |

## The three conventions

### Degrees are measured against the major scale

In both modes. A numeral with no accidental has its root on a note of
the *major* scale of the tonic.

| Chord in A minor | Numeral |
|---|---|
| A minor | `i` |
| B diminished | `iio` |
| C major | `bIII` |
| D minor | `iv` |
| E minor, E major | `v`, `V` |
| F major | `bVI` |
| G major | `bVII` |
| G♯ diminished | `viio` |

This is the usage of jazz and popular harmony. The classical usage
writes the same chords `III`, `VI` and `VII` and relies on the key
being minor; `VII` then means G in one context and G♯ in another. The
convention here gives each numeral one meaning, lets a numeral be read
without knowing the mode, and matches chord symbols, where `b9` is
also measured against the major scale.

### The case says the third, the suffix says the rest

Lower case means a minor third above the root. The suffix is the chord
symbol's, without the `m` that the case already gives.

| Chord on the root | Numeral on `II` | On `V` |
|---|---|---|
| Major triad | `II` | `V` |
| Minor triad | `ii` | `v` |
| Diminished triad | `iio` | `vo` |
| Augmented triad | `IIaug` | `Vaug` |
| Dominant seventh | `II7` | `V7` |
| Major seventh | `IImaj7` | `Vmaj7` |
| Minor seventh | `ii7` | `v7` |
| Half-diminished seventh | `ii7b5` | `v7b5` |
| Diminished seventh | `iio7` | `vo7` |
| Minor with major seventh | `ii(maj7)` | `v(maj7)` |
| Sixth, minor sixth | `II6`, `ii6` | `V6`, `v6` |
| Suspended fourth | `IIsus4` | `Vsus4` |
| Ninth with altered tones | `II7b9` | `V7b9#11` |

Any quality a chord can have can be written, and reads back as itself.

### An applied numeral is read in another key

`V7/ii` is the dominant seventh of the key of the second degree. The
target is written in lower case when that key is minor.

| Numeral | In C major | Why |
|---|---|---|
| `V7/V` | D7 | The dominant seventh of G |
| `V7/ii` | A7 | The dominant seventh of D minor |
| `viio7/V` | F♯dim7 | The leading-tone seventh chord of G |
| `bII7/V` | A♭7 | The tritone substitute of D7 |

Because degrees are measured against the major scale, the case of the
target changes how the numeral is written and not which chord it is.
One level of application is read: `V/V/V` is refused.

## Canonical form

`Display` writes one form per numeral, in ASCII. The alternate form
`{:#}` writes `♭`, `♯` and `°`.

```rust
use music_theory_core::harmony::RomanNumeral;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    for (written, canonical) in [
        ("IIm7", "ii7"),
        ("ii-7", "ii7"),
        ("vii°7", "viio7"),
        ("VIIdim7", "viio7"),
        ("viiø7", "vii7b5"),
        ("IM7", "Imaj7"),
        ("III+", "IIIaug"),
        ("♭VII", "bVII"),
    ] {
        assert_eq!(written.parse::<RomanNumeral>()?.to_string(), canonical);
    }
    let numeral: RomanNumeral = "viio7/bIII".parse()?;
    assert_eq!(format!("{numeral:#}"), "vii°7/♭III");
    Ok(())
}
```

## Variants read

| Written | Read as | Note |
|---|---|---|
| `IIm7`, `II-7`, `IImin7` | `ii7` | The all-upper-case style of jazz charts |
| `iim7` | `ii7` | The `m` repeated |
| `vii°`, `viidim`, `VIIo` | `viio` | |
| `viiø`, `viiø7` | `vii7b5` | |
| `IM7`, `IΔ` | `Imaj7` | |
| `imaj7`, `Im(maj7)` | `i(maj7)` | Lower case keeps the third minor |
| `III+` | `IIIaug` | |
| `V7(b9,#11)` | `V7b9#11` | Parentheses and commas group and mean nothing |
| `I69` | `I6/9` | |

## What is not read

| Not read | Why |
|---|---|
| Figured bass: `I6` as a first inversion, `V65`, `V43`, `I64` | `I6` already means an added sixth, as `C6` does, and the figures name a seventh chord whose quality depends on the key. A numeral has no inversion: the chord it becomes takes a bass with `Chord::with_bass` or `Chord::inversion`. |
| Classical minor: `III`, `VI`, `VII` for the chords of the natural minor | They are read, as the chords on the *major* third, sixth and seventh. Write `bIII`, `bVI`, `bVII`. |
| Named chords: `N6`, `It6`, `Fr6`, `Ger6` | Write the Neapolitan as `bII`. The augmented sixth chords are not modelled. |
| Nested application: `V/V/V` | One level only. |
| A bass after a slash: `I/3`, `V/B` | A slash applies the chord. |
| Lower case with a power chord: `i5` | A power chord has no third. |
| Spaces inside a numeral | Spaces separate the numerals of a progression. |

## Progressions

A progression is numerals separated by spaces or bar lines.

```rust
use music_theory_core::progression::Progression;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let progression: Progression = "I | vi | ii7 V7 | I".parse()?;
    assert_eq!(progression.to_string(), "I vi ii7 V7 I");
    assert_eq!(progression.len(), 5);
    Ok(())
}
```

Bar lines are read and dropped: a progression does not record bars
([why](../modules/progressions.md#no-time-yet)).
