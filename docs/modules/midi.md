---
title: MIDI
description: The MIDI module: note numbers, octave conventions, pitch bend and pitch bend range, and what is deliberately left out.
status: current
category: module
tags:
  - midi
  - module
---

# MIDI

**Status: implemented** for note numbers and pitch bend. Velocity is
planned. Module `music_theory_core::midi`.

The module converts between musical pitches and the numbers MIDI
carries. It is not a MIDI implementation: it has no ports, no devices
and no messages. Background:
[MIDI conventions](../concepts/midi-conventions.md).

## Types

| Type | What it is | Range |
|---|---|---|
| `MidiNote` | A note number | 0 to 127 |
| `OctaveConvention` | Which octave number middle C is labelled with | Any; three named |
| `PitchBend` | A 14-bit bend position | 0 to 16383, centre 8192 |
| `PitchBendRange` | How far a full bend moves the pitch | Semitones ≤ 127, cents ≤ 99 |

## Capabilities

| Capability | Where | Status |
|---|---|---|
| Note number ↔ unspelled pitch | `MidiNote::from_pitch`, `to_pitch` | Implemented |
| Note number → spelled pitch | `MidiNote::to_spelled` | Implemented |
| Spelled pitch → note number | `MidiNote::from_pitch` | Implemented |
| Explicit octave convention | `OctaveConvention` on every conversion | Implemented |
| Pitch class of a key | `MidiNote::pitch_class` | Implemented |
| Pitch bend value, data bytes | `PitchBend`, `to_data_bytes`, `from_data_bytes` | Implemented |
| Pitch bend range | `PitchBendRange` | Implemented |
| Pitch bend ↔ cents | `PitchBend::from_cents`, `to_cents` | Implemented |
| Microtonal pitch as note + bend | With `tuning::TwelveToneEqualTemperament::nearest_pitch` | Implemented |
| Velocity as a separate type | | Planned |
| Channels, controllers, messages, timing | | Out of scope |

## Notes

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::{AbsolutePitch, Error, SpelledPitch, SpellingPreference};

fn main() -> Result<(), Error> {
    let convention = OctaveConvention::MIDDLE_C4;

    // From a spelled pitch, or from an unspelled one.
    let a4: SpelledPitch = "A4".parse()?;
    assert_eq!(MidiNote::from_pitch(a4, convention)?, MidiNote::A440);
    assert_eq!(MidiNote::from_pitch(AbsolutePitch::A4, convention)?, MidiNote::A440);

    // Back to a pitch: unspelled, or spelled by preference.
    let note = MidiNote::new(70)?;
    assert_eq!(note.to_pitch(convention)?.semitones_from_c0(), 58);
    assert_eq!(note.to_spelled(convention, SpellingPreference::Flats)?.to_string(), "Bb4");

    // Outside the keyboard is an error, not a clamp.
    let too_high: SpelledPitch = "A9".parse()?;
    assert!(MidiNote::from_pitch(too_high, convention).is_err());
    assert!(MidiNote::new(128).is_err());
    Ok(())
}
```

`MidiNote` converts to `u8` with `From` and from `u8` with `TryFrom`.

## Octave conventions

| Constant | Middle C is | Note 0 | Note 127 |
|---|---|---|---|
| `OctaveConvention::MIDDLE_C3` | C3 | C−2 | G8 |
| `OctaveConvention::MIDDLE_C4` | C4 | C−1 | G9 |
| `OctaveConvention::MIDDLE_C5` | C5 | C0 | G10 |

`OctaveConvention::new(octave)` builds any other. The library's own
octave numbers are those of `MIDDLE_C4`; use another only where names
cross into a system that labels differently
([which one to use](../concepts/midi-conventions.md#which-one-to-use)).

## Pitch bend

```rust
use music_theory_core::midi::{PitchBend, PitchBendRange};
use music_theory_core::tuning::Cents;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let range = PitchBendRange::GENERAL_MIDI; // two semitones each way

    let bend = PitchBend::from_cents(Cents::new(-100.0), range)?;
    assert_eq!(bend.value(), 4096);
    assert_eq!(bend.offset(), -4096);
    assert_eq!(bend.to_cents(range), Cents::new(-100.0));

    // The two data bytes of the message, least significant first.
    let (lsb, msb) = bend.to_data_bytes();
    assert_eq!((lsb, msb), (0x00, 0x20));
    assert_eq!(PitchBend::from_data_bytes(lsb, msb)?, bend);

    // Beyond the range is an error.
    assert!(PitchBend::from_cents(Cents::new(250.0), range).is_err());
    Ok(())
}
```

Rounding and limits:

- `from_cents` rounds to the nearest position.
- Exactly the full range upwards gives `PitchBend::MAX`, one position
  short, because the message cannot carry more.
- A value beyond the range, or not a number, is `Error::OutOfRange`.

`to_data_bytes` and `from_data_bytes` handle the two 7-bit data bytes
only. The status byte and channel are the application's.

## Not in this module

The line is drawn in
[MIDI integration boundaries](../integration/midi-boundaries.md). In
short: anything that involves a port, a device, a byte stream or a clock
belongs to the application.
