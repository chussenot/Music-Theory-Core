---
title: API Conventions
description: The naming, construction, conversion and formatting conventions the public API follows.
status: current
category: reference
tags:
  - reference
  - api
---

# API conventions

The rules the public API follows. New code is reviewed against them.

## Naming

| Kind | Convention | Examples |
|---|---|---|
| Types | A musical noun, spelled out | `SpelledPitch`, `IntervalQuality` |
| Constants | The thing's name, upper case | `Interval::PERFECT_FIFTH`, `NoteName::B_FLAT` |
| Infallible constructors | `new`, or `from_<source>` | `Accidental::new`, `SpelledPitch::from_name` |
| Fallible constructors | The same names, returning `Result` | `MidiNote::new`, `Frequency::new` |
| Conversions that keep everything | `to_<target>` | `to_absolute`, `to_pitch` |
| Conversions that need a decision | A verb naming the decision | `spell`, `respell` |
| Accessors | The field's name, no `get_` | `letter()`, `semitones()` |
| Predicates | `is_<property>` | `is_enharmonic_with`, `is_compound` |
| Units in names | When the number alone is ambiguous | `semitones_from_c0`, `hertz`, `total_cents` |

Abbreviations are avoided in names: `PERFECT_FIFTH`, not `P5`. The short
forms exist as text, for parsing and printing.

## Construction

- A value that can exist is valid. Constructors check invariants; there
  is no way to build, say, a `MidiNote` of 200 or a `Frequency` of zero.
- Fields are private. Types are built through constructors and read
  through accessors, so invariants cannot be bypassed.
- Common values are associated constants: `AbsolutePitch::A4`,
  `PitchBend::CENTER`, `TwelveToneEqualTemperament::A440`.
- There is no `Default` where a default would encode a musical
  assumption. No pitch, interval, tuning or convention type implements
  it.

## Conversions

| Mechanism | Used when |
|---|---|
| `From` / `Into` | The conversion is total, lossless in the target's terms, and needs no parameter: `AbsolutePitch::from(SpelledPitch)`, `u8::from(MidiNote)` |
| `TryFrom` | Total except for range, no parameter: `MidiNote::try_from(u8)` |
| A named method with arguments | The conversion needs a convention: `MidiNote::from_pitch(pitch, convention)` |

A conversion that needs a convention is never a trait impl, because a
trait impl cannot take the convention as an argument and would have to
assume one.

## Fallibility

- An operation that can fail returns `Result<T, Error>`.
- An operation that is merely absent at the edges of a range and has no
  interesting error returns `Option<T>`: `PitchClass::new`,
  `AbsolutePitch::transpose`, `Interval::checked_add`.
- Operators (`+`, `-`) on `Interval` panic on overflow, like integer
  arithmetic, and have `checked_` forms.
- Nothing else panics on any input.

See [Error handling](error-handling.md).

## Receivers and ownership

All value types are `Copy` and methods take `self` by value. There are
no lifetimes in the public API and no borrowed views.

## `const`

Constructors and accessors are `const fn` wherever the language allows,
so musical constants can be built at compile time:

```rust
use music_theory_core::{Accidental, Interval, NoteLetter, NoteName, SpelledPitch};

const TUNING_NOTE: SpelledPitch = SpelledPitch::new(NoteLetter::A, Accidental::NATURAL, 4);
const KEY: NoteName = NoteName::E_FLAT;
const TRIAD: [Interval; 3] =
    [Interval::PERFECT_UNISON, Interval::MAJOR_THIRD, Interval::PERFECT_FIFTH];

fn main() {
    assert_eq!(TUNING_NOTE.to_string(), "A4");
    assert_eq!(KEY.to_string(), "Eb");
    assert_eq!(TRIAD.len(), 3);
}
```

Operations that return `Result` with a conversion inside (`transpose`,
`Interval::new`) are not `const` today.

## Text

- `Display` writes the canonical ASCII form. The alternate flag `{:#}`
  writes Unicode accidentals where there are any.
- `FromStr` reads everything `Display` writes, in both forms, plus the
  documented variants (`x` for a double sharp).
- Width, fill and alignment are honoured: `{:>5}` pads a pitch as it
  would a string.
- `Display` does not allocate.
- `Debug` is derived and is for debugging: its output is not stable.

The grammar is in [Musical notation conventions](notation.md).

## Traits implemented

| Trait | Pitch and interval types | `MidiNote`, `PitchBend` | `Frequency`, `Cents` |
|---|---|---|---|
| `Copy`, `Clone`, `Debug` | Yes | Yes | Yes |
| `PartialEq` | Yes | Yes | Yes |
| `Eq`, `Hash` | Yes | Yes | No (floating-point) |
| `Ord` | Where an order exists ([data model](../architecture/data-model.md#ordering-and-equality)) | Yes | `PartialOrd` only |
| `Display` | Spelled types, `PitchClass`, `Interval` | `MidiNote` | Yes |
| `FromStr` | Spelled types, `Accidental`, `NoteLetter`, `Interval` | No | No |
| `Send`, `Sync` | Yes | Yes | Yes |

## Generics

Used once: `MidiNote::from_pitch` accepts `impl Into<AbsolutePitch>`, so
it takes a spelled or an unspelled pitch. Generic parameters are added
only where two concrete types share a behaviour in that way.

## Documentation

Every public item has documentation; fallible functions have an
`# Errors` section, and panicking ones a `# Panics` section. Examples in
documentation are compiled and run.
