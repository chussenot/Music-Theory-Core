---
title: Error Handling
description: The library's single error type, when each variant occurs, and how to handle errors in an application.
status: current
category: reference
tags:
  - reference
  - errors
---

# Error handling

The crate has one error type, `music_theory_core::Error`. Every fallible
operation returns it.

## Variants

| Variant | Meaning | Carries |
|---|---|---|
| `Parse { expected, input }` | A string is not valid notation | Which notation was expected; the input |
| `OutOfRange { quantity }` | A result does not fit the type that holds it | Which quantity |
| `InvalidInterval { quality, number }` | The number does not take the quality | Both |
| `InvalidFrequency` | Not a finite, positive number of hertz | Nothing |
| `InvalidScalePattern` | The intervals do not form a scale: no tonic, not rising, or beyond the octave | Nothing |
| `InvalidChordQuality` | The intervals do not form a chord: no root, too few or too many tones, or two tones on one pitch class | Nothing |
| `InvalidVoicing` | No pitch, more than twelve, or a search with no voices or an empty range | Nothing |
| `InvalidTuning` | Fifths that do not close the circle, notes that do not rise within the octave, or a fifth outside the range of a regular tuning | Nothing |

`Error` is `#[non_exhaustive]`: variants will be added as modules
arrive, so a `match` needs a wildcard arm. It implements
`std::error::Error`, `Display`, `Clone`, `PartialEq` and `Eq`.

### `Notation`: what failed to parse

`NoteLetter`, `Accidental`, `NoteName`, `SpelledPitch`, `Interval`,
`ChordQuality`, `Chord`, `ScalePattern`, `Key`, `Degree`,
`RomanNumeral`, `Progression`, `Voicing`.

### `Quantity`: what went out of range

| Quantity | Limit | Raised by |
|---|---|---|
| `Accidental` | An `i8` of semitones | `transpose` on spelled types |
| `Octave` | An `i8` | `transpose`, `spell`, `respell`, `to_spelled` |
| `AbsolutePitch` | −2048 to 2047 semitones from C0 | `AbsolutePitch` constructors, `nearest_pitch`, `to_pitch` |
| `Interval` | 1024 octaves; degree 1024 | `Interval::new`, `from_steps_and_semitones` |
| `LineOfFifths` | What `i8` accidentals reach | `NoteName::from_fifths` |
| `MidiNote` | 0 to 127 | `MidiNote::new`, `from_pitch` |
| `PitchBend` | 0 to 16383; within the bend range | `PitchBend` constructors, `from_cents` |
| `PitchBendRange` | Semitones ≤ 127, cents ≤ 99, not zero | `PitchBendRange::new` |
| `Degree` | 1 to 7; a degree the scale has | `Degree::new`, `harmony::diatonic_chord` |
| `KeySignature` | 889 sharps or flats | `KeySignature::new` |

Both enums are `#[non_exhaustive]`.

## Which errors can really happen

Most `OutOfRange` cases exist to make the API total, not because music
reaches them. In practice:

| Error | Likelihood in an application |
|---|---|
| `Parse` | Common: any text from a user or a file |
| `OutOfRange { MidiNote }` | Common: a chord transposed off the keyboard |
| `OutOfRange { PitchBend }` | Common: a deviation beyond the bend range |
| `OutOfRange { Degree }` | When degrees come from input |
| `InvalidInterval` | When intervals are built from user-chosen parts |
| `InvalidFrequency` | When frequencies come from measurement or input |
| `InvalidScalePattern`, `InvalidChordQuality` | When a user defines a scale or chord from intervals |
| `InvalidVoicing` | When pitches or a number of voices come from input |
| `InvalidTuning` | When a user defines a temperament |
| `OutOfRange` for `Accidental`, `Octave`, `AbsolutePitch`, `Interval`, `LineOfFifths`, `KeySignature` | Only from adversarial or runaway input (127 sharps, octave 127) |

## Handling

Propagate with `?`, and match on the variants that have a meaningful
recovery:

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::{Error, Interval, Quantity, SpelledPitch};

/// The note a fifth above `text`, an octave lower if it is off the top
/// of the keyboard.
fn fifth_above(text: &str) -> Result<MidiNote, Error> {
    let pitch: SpelledPitch = text.parse()?;
    let fifth = pitch.transpose(Interval::PERFECT_FIFTH)?;
    match MidiNote::from_pitch(fifth, OctaveConvention::MIDDLE_C4) {
        Err(Error::OutOfRange { quantity: Quantity::MidiNote }) => {
            let lower = fifth.transpose(-Interval::PERFECT_OCTAVE)?;
            MidiNote::from_pitch(lower, OctaveConvention::MIDDLE_C4)
        }
        other => other,
    }
}

fn main() {
    assert_eq!(fifth_above("C4").map(MidiNote::number), Ok(67));
    assert_eq!(fifth_above("E9").map(MidiNote::number), Ok(119)); // B9 folded to B8
    assert!(matches!(fifth_above("H4"), Err(Error::Parse { .. })));
}
```

Errors compare with `==`, which makes them easy to assert on in tests:

```rust
use music_theory_core::{Error, Interval, IntervalQuality, Notation, NoteName};

fn main() {
    assert_eq!(
        "C#b".parse::<NoteName>(),
        Err(Error::Parse { expected: Notation::NoteName, input: "C#b".to_owned() })
    );
    assert_eq!(
        Interval::new(IntervalQuality::Perfect, 3),
        Err(Error::InvalidInterval { quality: IntervalQuality::Perfect, number: 3 })
    );
}
```

## Messages

`Display` gives a short, lower-case message without a trailing full
stop, suitable for wrapping:

```rust
use music_theory_core::midi::MidiNote;
use music_theory_core::tuning::Frequency;
use music_theory_core::SpelledPitch;

fn main() {
    let message = |result: Result<(), music_theory_core::Error>| {
        result.expect_err("an error").to_string()
    };
    assert_eq!(message("H4".parse::<SpelledPitch>().map(drop)), "\"H4\" is not a spelled pitch");
    assert_eq!(message(MidiNote::new(200).map(drop)), "MIDI note number out of range");
    assert_eq!(
        message(Frequency::new(-1.0).map(drop)),
        "a frequency must be finite and greater than zero"
    );
}
```

The wording of messages is not part of the compatibility contract.
Match on variants, not on text.

## Panics

No function panics on invalid input, with one documented exception:
`Interval + Interval` and `Interval - Interval` panic if the result
leaves the interval range, as integer addition does. Use `checked_add`
and `checked_sub` where the operands are not known to be small.
Intervals found in music are thousands of times inside the range.

## Allocation

Only `Error::Parse` owns heap data, a copy of the input. The other
variants hold no pointer, so an error from arithmetic or conversion does
not allocate. This matters for code that may run on an audio thread;
parsing does not belong there
([realtime considerations](../architecture/realtime.md)).

## Design choices

- **One type rather than one per module.** Operations cross modules (a
  parse, a transposition and a MIDI conversion in one function), and one
  type keeps `?` working without conversions.
- **No `thiserror`.** The type is small; implementing `Display` and
  `Error` by hand costs thirty lines and keeps the dependency list
  empty.
- **Typed payloads.** `Notation` and `Quantity` are enums, not strings,
  so callers can branch on them.
