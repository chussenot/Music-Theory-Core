---
title: Musical Notation Conventions
description: The exact text formats the library reads and writes for accidentals, note names, pitches and intervals.
status: current
category: reference
tags:
  - reference
  - notation
  - parsing
---

# Musical notation conventions

The text formats are part of the library's
[compatibility contract](../integration/api-compatibility.md): strings
written by one version are read by later ones.

## Grammar

```text
letter      = "A".."G" | "a".."g"
sharp       = "#" | "♯"            ; one semitone up
double-sharp= "x" | "𝄪"            ; two semitones up
flat        = "b" | "♭"            ; one semitone down
double-flat = "𝄫"                  ; two semitones down
natural     = "♮"
accidental  = natural | (sharp | double-sharp)* | (flat | double-flat)*
note-name   = letter accidental
octave      = ["-"] digit+         ; -128..127
pitch       = note-name octave

quality     = "P" | "M" | "m" | "A"+ | "d"+
number      = digit+               ; 1 or more
interval    = ["-"] quality number
```

No whitespace is accepted anywhere, and nothing is trimmed.

## Accidentals

| Meaning | Reads | Writes (`{}`) | Writes (`{:#}`) |
|---|---|---|---|
| Natural | *nothing*, `♮` | *nothing* | *nothing* |
| Sharp | `#`, `♯` | `#` | `♯` |
| Double sharp | `##`, `x`, `𝄪`, mixtures | `##` | `𝄪` |
| Triple sharp | `###`, `x#`, `#x` | `###` | `♯𝄪` |
| Flat | `b`, `♭` | `b` | `♭` |
| Double flat | `bb`, `♭♭`, `𝄫` | `bb` | `𝄫` |
| Triple flat | `bbb`, `♭𝄫` | `bbb` | `♭𝄫` |

Rules:

- Sharps and flats do not mix: `C#b` is an error, not a C natural.
- A natural sign stands alone: `C♮` is C; `C♮#` is an error.
- Any number of signs is read, up to 127 sharps or 128 flats.
- The letter `n` is not a natural sign.

## Note names

A letter, then an accidental. Letters are read in either case and
written in upper case.

```rust
use music_theory_core::{Error, NoteName};

fn main() -> Result<(), Error> {
    // All of these are B-flat.
    for text in ["Bb", "bb", "B♭", "b♭"] {
        assert_eq!(text.parse::<NoteName>()?, NoteName::B_FLAT);
    }
    // The first character is always the letter, so "bb" is unambiguous:
    // the letter B, then a flat.
    assert_eq!(format!("{}", NoteName::B_FLAT), "Bb");
    assert_eq!(format!("{:#}", NoteName::B_FLAT), "B♭");
    Ok(())
}
```

Not read: solfège names (do, re, mi), German names (H for B natural, B
for B♭, the -is/-es suffixes), and spelled-out accidentals ("sharp").

## Pitches

A note name followed immediately by an octave number in scientific pitch
notation. The octave is required and may be negative.

| Text | Meaning |
|---|---|
| `C4` | Middle C |
| `A4` | The A above middle C |
| `F#3`, `F♯3` | F sharp in octave 3 |
| `Bb-1` | B flat in octave −1 |
| `Cb4` | C flat, written in octave 4, sounding as B3 |

Not read: a pitch without an octave (`C`), an explicit plus sign
(`C+4`), Helmholtz notation (`c'`), and octave numbers under another
convention. A system that calls middle C "C3" must be handled with an
`OctaveConvention` at the MIDI boundary, not in the parser
([MIDI conventions](../concepts/midi-conventions.md)).

## Intervals

An optional minus sign for a descending interval, a quality, and a
number.

| Quality | Letter | Applies to |
|---|---|---|
| Perfect | `P` | 1, 4, 5, 8 and their compounds |
| Major | `M` | 2, 3, 6, 7 and their compounds |
| Minor | `m` | 2, 3, 6, 7 and their compounds |
| Augmented | `A`, repeated for doubly and beyond | All |
| Diminished | `d`, repeated for doubly and beyond | All but the unison |

The quality letters are case-sensitive, because `M` and `m` differ.

| Text | Meaning |
|---|---|
| `P5` | Perfect fifth |
| `m3` | Minor third |
| `M9` | Major ninth |
| `A4` | Augmented fourth |
| `dd7` | Doubly diminished seventh |
| `-M2` | Descending major second |

```rust
use music_theory_core::{Error, Interval};

fn main() -> Result<(), Error> {
    assert_eq!("A4".parse::<Interval>()?, Interval::AUGMENTED_FOURTH);
    assert_eq!((-Interval::MAJOR_SECOND).to_string(), "-M2");
    // Refused: a quality the number does not take, and lower-case "p".
    assert!("P3".parse::<Interval>().is_err());
    assert!("p5".parse::<Interval>().is_err());
    Ok(())
}
```

Not read: spelled-out names ("minor third"), `aug`/`dim`, a plus sign,
semitone counts, and `TT` for the tritone.

!!! warning "`A4` is two things"
    `A4` is an augmented fourth when parsed as an `Interval` and the
    note A in octave 4 when parsed as a `SpelledPitch`. The target type
    decides; the text alone does not.

## Formatting options

| Format | Effect |
|---|---|
| `{}` | ASCII |
| `{:#}` | Unicode accidentals; no effect on intervals |
| `{:>6}`, `{:<6}`, `{:^6}` | Width and alignment, as for a string; left by default |
| `{:*>6}` | A fill character |

`Frequency` and `Cents` are numbers with a unit: the format applies to
the number (`{:.2}` → `440.00 Hz`, `{:+.1}` → `+13.7 cents`), and a
width pads the number rather than the whole.

## Round trips

For every type with both `Display` and `FromStr`, parsing what was
written gives the original value, in both the ASCII and the Unicode
form. The test suite checks this over every representable
`SpelledPitch`.

## Chords and scales

Chord symbols (`Cm7b5/Eb`) are read and written; their grammar has its
own page, [Supported chord symbols](chord-symbols.md). A scale pattern
is read by name (`"harmonic minor"`) and written the same way; the names
are listed under [Supported scales](scales.md).

Keys are written `Eb major` and `F# minor`, degrees `b3` and `#4`
([Keys](../modules/keys.md#reading-and-writing)). Roman numerals and
progressions have their own page: [Roman numerals](roman-numerals.md).
A voicing is its pitches separated by spaces, in any order: `C3 G3 E4`
([Voicings](../modules/voicings.md#a-voicing)).
