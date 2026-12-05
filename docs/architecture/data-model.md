---
title: Data Model
description: The library's types, their invariants and sizes, and the conversions between them.
status: current
category: architecture
tags:
  - architecture
  - data-model
---

# Data model

## The pitch square

Four types describe a pitch, along two independent axes: whether it is
spelled, and whether it has an octave.

| | Without octave | With octave |
|---|---|---|
| **Spelled** | `NoteName` (C♯) | `SpelledPitch` (C♯4) |
| **Unspelled** | `PitchClass` (1) | `AbsolutePitch` (49 semitones above C0) |

```mermaid
flowchart LR
    NoteName -->|in_octave| SpelledPitch
    SpelledPitch -->|name| NoteName
    NoteName -->|pitch_class| PitchClass
    SpelledPitch -->|to_absolute| AbsolutePitch
    AbsolutePitch -->|pitch_class| PitchClass
    PitchClass -.->|"spell(preference)"| NoteName
    AbsolutePitch -.->|"spell(preference)"| SpelledPitch
```

Moving down the square is a total function that drops the spelling.
Moving up takes a `SpellingPreference`.

## Types and invariants

| Type | Representation | Invariant | Size |
|---|---|---|---|
| `NoteLetter` | enum C to B | One of seven | 1 byte |
| `Accidental` | `i8` semitones | Any `i8`: 127 sharps to 128 flats | 1 byte |
| `NoteName` | letter + accidental | None beyond its parts | 2 bytes |
| `SpelledPitch` | name + `i8` octave | None beyond its parts | 3 bytes |
| `PitchClass` | `u8` | 0 to 11 | 1 byte |
| `AbsolutePitch` | `i16` semitones from C0 | −2048 to 2047 | 2 bytes |
| `Interval` | `i16` steps + `i16` semitones | At most 1024 octaves; at most 1024 times augmented or diminished | 4 bytes |
| `midi::MidiNote` | `u8` | 0 to 127 | 1 byte |
| `midi::OctaveConvention` | `i8` octave of middle C | None | 1 byte |
| `midi::PitchBend` | `u16` | 0 to 16383 | 2 bytes |
| `midi::PitchBendRange` | `u8` semitones + `u8` cents | Semitones ≤ 127, cents ≤ 99, not both 0 | 2 bytes |
| `tuning::Frequency` | `f64` hertz | Finite and > 0 | 8 bytes |
| `tuning::Cents` | `f64` | None: any `f64` | 8 bytes |
| `PitchClassSet` | `u16` bit mask | Only the low twelve bits | 2 bytes |
| `chord::ChordQuality` | 8 intervals + length | Root included, sorted, 2 to 8 tones, distinct pitch classes | 34 bytes |
| `chord::Chord` | root + quality + optional bass | Every tone can be named | 38 bytes |
| `scale::ScalePattern` | 12 intervals + length | Starts on the tonic, rises, within the octave | 50 bytes |
| `scale::Scale` | tonic + pattern | Every note can be named | 52 bytes |
| `key::Key` | tonic + mode | The scale can be named | 3 bytes |
| `key::Degree` | `u8` number + accidental | Number from 1 to 7 | 2 bytes |
| `key::KeySignature` | `i16` fifths | At most 889 sharps or flats | 2 bytes |
| `harmony::RomanNumeral` | degree + quality + optional target | Those of its parts | 40 bytes |
| `tuning::KeyboardTuning` | 12 offsets in cents + A4 | A's offset is zero | 104 bytes |
| `tuning::RegularTuning` | fifth in cents + A4 | The fifth keeps letters in order | 16 bytes |
| `voicing::Voicing` | 12 spelled pitches + length | One to twelve pitches, sorted | 37 bytes |
| `progression::Progression` | `Vec` of numerals | None | Heap |

All are `Copy`. The sizes of the pitch and interval types are asserted
by the test suite, so a change that grows one is deliberate.

### Why the ranges are what they are

The ranges are chosen so that conversions down the model cannot fail:

- `AbsolutePitch` holds every `SpelledPitch`. The most extreme spelled
  pitch is 1662 semitones from C0; the range is ±2048.
- Every `AbsolutePitch` has a finite frequency in equal temperament:
  2047 semitones is a ratio of 2^170, well inside `f64`.
- `Interval` holds the interval between any two `SpelledPitch` values,
  and its range is stated on the interval's *name* (number and degree of
  quality) rather than on raw semitones. Negating, reducing and
  inverting an interval keep or mirror its quality, so they can never
  leave the range.

That last point was found by property testing: with a range stated on
raw semitones, reducing a very wide, very diminished interval to its
simple form overflowed.

## Intervals are two numbers

An `Interval` stores diatonic steps and semitones, both signed:

| Interval | Steps | Semitones |
|---|---|---|
| Major third, C to E | 2 | 4 |
| Diminished fourth, C to F♭ | 3 | 4 |
| Augmented fourth, C to F♯ | 3 | 6 |
| Diminished fifth, C to G♭ | 4 | 6 |
| Descending minor third, C down to A | −2 | −3 |

Quality and number are derived. This representation makes intervals an
additive group: stacking is adding both numbers, turning around is
negating both, and transposing a pitch is adding the steps to its staff
position and the semitones to its sound. No table of special cases is
involved. See [Intervals](../concepts/intervals.md).

## Ordering and equality

| Type | Equality | Order |
|---|---|---|
| `NoteName` | Same spelling | None: names have no natural order without an octave |
| `SpelledPitch` | Same spelling and octave | By sound, then by staff position: C♯4 < D♭4 |
| `PitchClass`, `AbsolutePitch`, `MidiNote` | Same number | By number |
| `Interval` | Same steps and semitones | None: a diminished fifth is neither wider nor narrower than an augmented fourth |
| `Frequency`, `Cents` | `f64` equality | `PartialOrd` only |

## What is not in the model yet

Duration, position in time, dynamics and articulation have no types.
They arrive with the modules that need them
([roadmap](../roadmap/roadmap.md)); a note in this library is a pitch,
not an event.
