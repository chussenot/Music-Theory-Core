---
title: MIDI Mapping
description: The mapping between MIDI note numbers, note names under each octave convention, and equal-tempered frequencies.
status: current
category: reference
tags:
  - reference
  - midi
  - tuning
---

# MIDI mapping

## The formulas

For a MIDI note number *n* (0 to 127):

| Quantity | Formula |
|---|---|
| Pitch class | *n* mod 12, where 0 is C |
| Octave, where middle C is C4 | ⌊*n* / 12⌋ − 1 |
| Octave, where middle C is C*k* | ⌊*n* / 12⌋ − 5 + *k* |
| Semitones above C0 (the library's `AbsolutePitch`) | *n* − 12 |
| Frequency in equal temperament | f(A4) × 2^((*n* − 69) / 12) |

And back, from a pitch with pitch class *p* and octave *o* under the
convention where middle C is C*k*:

```text
n = 12 × (o + 5 − k) + p
```

## Reference points

The note-name column is the library's own convention, `MIDDLE_C4`.
Frequencies are for A4 = 440 Hz.

| Note | `MIDDLE_C4` | `MIDDLE_C3` | `MIDDLE_C5` | Frequency (Hz) |
|---|---|---|---|---|
| 0 | C−1 | C−2 | C0 | 8.18 |
| 12 | C0 | C−1 | C1 | 16.35 |
| 21 | A0 | A−1 | A1 | 27.50 |
| 24 | C1 | C0 | C2 | 32.70 |
| 33 | A1 | A0 | A2 | 55.00 |
| 36 | C2 | C1 | C3 | 65.41 |
| 45 | A2 | A1 | A3 | 110.00 |
| 48 | C3 | C2 | C4 | 130.81 |
| 57 | A3 | A2 | A4 | 220.00 |
| 59 | B3 | B2 | B4 | 246.94 |
| 60 | C4 | C3 | C5 | 261.63 |
| 61 | C#4 / Db4 | C#3 | C#5 | 277.18 |
| 62 | D4 | D3 | D5 | 293.66 |
| 63 | D#4 / Eb4 | D#3 | D#5 | 311.13 |
| 64 | E4 | E3 | E5 | 329.63 |
| 65 | F4 | F3 | F5 | 349.23 |
| 66 | F#4 / Gb4 | F#3 | F#5 | 369.99 |
| 67 | G4 | G3 | G5 | 392.00 |
| 68 | G#4 / Ab4 | G#3 | G#5 | 415.30 |
| 69 | A4 | A3 | A5 | 440.00 |
| 70 | A#4 / Bb4 | A#3 | A#5 | 466.16 |
| 71 | B4 | B3 | B5 | 493.88 |
| 72 | C5 | C4 | C6 | 523.25 |
| 81 | A5 | A4 | A6 | 880.00 |
| 84 | C6 | C5 | C7 | 1046.50 |
| 96 | C7 | C6 | C8 | 2093.00 |
| 108 | C8 | C7 | C9 | 4186.01 |
| 120 | C9 | C8 | C10 | 8372.02 |
| 127 | G9 | G8 | G10 | 12543.85 |

Black keys are shown with both simple spellings in the first name
column; the library returns whichever the `SpellingPreference` asks
for.

Landmarks: note 21 is the lowest key of an 88-key piano and 108 its
highest; 60 is middle C; 69 is the tuning A.

## The table, checked

The rows above are verified against the library by this example:

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::tuning::{Tuning, TwelveToneEqualTemperament};
use music_theory_core::{Error, SpellingPreference};

fn main() -> Result<(), Error> {
    let rows = [
        (0, "C-1", "C-2", "C0", "8.18"),
        (21, "A0", "A-1", "A1", "27.50"),
        (60, "C4", "C3", "C5", "261.63"),
        (61, "C#4", "C#3", "C#5", "277.18"),
        (69, "A4", "A3", "A5", "440.00"),
        (108, "C8", "C7", "C9", "4186.01"),
        (127, "G9", "G8", "G10", "12543.85"),
    ];
    let tuning = TwelveToneEqualTemperament::A440;
    for (number, c4, c3, c5, hertz) in rows {
        let note = MidiNote::new(number)?;
        let name = |convention| -> Result<String, Error> {
            Ok(note.to_spelled(convention, SpellingPreference::Sharps)?.to_string())
        };
        assert_eq!(name(OctaveConvention::MIDDLE_C4)?, c4);
        assert_eq!(name(OctaveConvention::MIDDLE_C3)?, c3);
        assert_eq!(name(OctaveConvention::MIDDLE_C5)?, c5);

        let pitch = note.to_pitch(OctaveConvention::MIDDLE_C4)?;
        assert_eq!(pitch.semitones_from_c0(), i32::from(number) - 12);
        assert_eq!(format!("{:.2}", tuning.frequency(pitch).hertz()), hertz);
    }
    Ok(())
}
```

## The full range under each convention

| Convention | Note 0 | Note 127 |
|---|---|---|
| `MIDDLE_C3` | C−2 | G8 |
| `MIDDLE_C4` | C−1 | G9 |
| `MIDDLE_C5` | C0 | G10 |

Pitches outside the range have no note number: `MidiNote::from_pitch`
returns `Error::OutOfRange`.

## Pitch bend

| Position | Offset | Meaning |
|---|---|---|
| 0 | −8192 | Full range down |
| 4096 | −4096 | Half the range down |
| 8192 | 0 | No bend |
| 12288 | +4096 | Half the range up |
| 16383 | +8191 | One step short of the full range up |

```text
cents    = offset / 8192 × range in cents
position = 8192 + round(cents / range in cents × 8192), at most 16383
```

With the General MIDI range of two semitones, one position is
200 / 8192 ≈ 0.024 cents.

On the wire the position is two 7-bit data bytes, least significant
first:

```text
lsb = position mod 128
msb = position div 128
```

The centre, 8192, is `0x00 0x40`.

## Spelling

A note number has no spelling. `to_spelled` returns the simplest name
under the requested preference:

| Pitch class | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `Sharps` | C | C♯ | D | D♯ | E | F | F♯ | G | G♯ | A | A♯ | B |
| `Flats` | C | D♭ | D | E♭ | E | F | G♭ | G | A♭ | A | B♭ | B |

In the other direction, every spelling of a sound maps to the same
note: C♯4, D♭4 and B𝄪3 are all note 61.
