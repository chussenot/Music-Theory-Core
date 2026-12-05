---
title: Tuning
description: The tuning module: frequencies, cents, the Tuning trait and twelve-tone equal temperament.
status: current
category: module
tags:
  - tuning
  - module
---

# Tuning

**Status: implemented** for twelve-tone equal temperament. Other
temperaments are planned. Module `music_theory_core::tuning`.

Background: [Temperaments](../concepts/temperaments.md).

## Types

| Type | What it is |
|---|---|
| `Frequency` | Hertz; finite and strictly positive |
| `Cents` | A signed pitch distance; 1200 to the octave |
| `Tuning` | Trait: the frequency of an `AbsolutePitch` |
| `TwelveToneEqualTemperament` | The implemented tuning, with a chosen A4 |

## Capabilities

| Capability | Where | Status |
|---|---|---|
| Twelve-tone equal temperament | `TwelveToneEqualTemperament` | Implemented |
| Configurable reference frequency | `TwelveToneEqualTemperament::new` | Implemented |
| A4 = 440 Hz | `TwelveToneEqualTemperament::A440`, named explicitly | Implemented |
| Pitch → frequency | `Tuning::frequency` | Implemented |
| Frequency → nearest pitch and deviation | `nearest_pitch` | Implemented |
| Frequency → fractional pitch | `semitones_from_c0` | Implemented |
| Cents between frequencies; shifting by cents | `Frequency::cents_to`, `shifted_by` | Implemented |
| Other equal divisions of the octave | | Planned |
| Just intonation, Pythagorean, meantone | | Planned |
| Arbitrary tuning maps | | Planned |

## Pitch to frequency

```rust
use music_theory_core::tuning::{Frequency, Tuning, TwelveToneEqualTemperament};
use music_theory_core::{Error, SpelledPitch};

fn main() -> Result<(), Error> {
    let tuning = TwelveToneEqualTemperament::A440;
    let pitch: SpelledPitch = "E2".parse()?; // a guitar's low E
    let frequency = tuning.frequency(pitch.to_absolute());
    assert_eq!(format!("{frequency:.2}"), "82.41 Hz");

    // Another reference.
    let tuning = TwelveToneEqualTemperament::new(Frequency::new(432.0)?);
    assert_eq!(format!("{:.2}", tuning.frequency(pitch.to_absolute())), "80.91 Hz");
    Ok(())
}
```

A tuning takes an `AbsolutePitch`, not a `SpelledPitch`: the conversion
is explicit, and it documents that equal temperament ignores spelling.

## Frequency to pitch

```rust
use music_theory_core::tuning::{Frequency, TwelveToneEqualTemperament};
use music_theory_core::{Error, SpellingPreference};

fn main() -> Result<(), Error> {
    let tuning = TwelveToneEqualTemperament::A440;
    let (pitch, deviation) = tuning.nearest_pitch(Frequency::new(196.9)?)?;
    assert_eq!(pitch.spell(SpellingPreference::Sharps)?.to_string(), "G3");
    assert_eq!(format!("{deviation:+.1}"), "+8.0 cents");

    // The continuous form: semitones above C0, with a fraction.
    let position = tuning.semitones_from_c0(Frequency::new(196.9)?);
    assert!((position - 43.080).abs() < 0.001);
    Ok(())
}
```

`nearest_pitch` rounds to the nearest semitone; a frequency exactly
halfway goes to the higher pitch, so the deviation lies in
−50 ≤ deviation < +50 cents.

`semitones_from_c0` is what an engine that takes a fractional note
number needs. Under `OctaveConvention::MIDDLE_C4`, a fractional MIDI
note number is that value plus 12.

## Frequencies and cents

```rust
use music_theory_core::tuning::{Cents, Frequency};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let a = Frequency::A440;
    assert!(Frequency::new(0.0).is_err());
    assert!(Frequency::new(f64::NAN).is_err());

    let octave_up = a.shifted_by(Cents::new(1200.0))?;
    assert!((octave_up.hertz() - 880.0).abs() < 1e-9);
    assert!((a.cents_to(octave_up).value() - 1200.0).abs() < 1e-9);

    // Cents add, subtract and negate.
    assert_eq!(Cents::new(30.0) - Cents::new(50.0), Cents::new(-20.0));
    Ok(())
}
```

Formatting writes the number as the format string says, then the unit:
`{:.2}` on a `Frequency` gives `440.00 Hz`, and `{:+.1}` on `Cents`
gives `+13.7 cents`.

## The `Tuning` trait

```rust
use music_theory_core::tuning::{Frequency, Tuning, TwelveToneEqualTemperament};
use music_theory_core::AbsolutePitch;

/// A frequency table for an engine: one entry per pitch in a range.
fn table(tuning: &dyn Tuning, lowest: AbsolutePitch, count: i32) -> Vec<Frequency> {
    (0..count)
        .filter_map(|offset| lowest.transpose(offset))
        .map(|pitch| tuning.frequency(pitch))
        .collect()
}

fn main() {
    let octave = table(&TwelveToneEqualTemperament::A440, AbsolutePitch::A4, 13);
    assert_eq!(octave.len(), 13);
    assert!((octave[12].hertz() - 880.0).abs() < 1e-9);
}
```

The trait has one method and is object-safe. It has one implementation,
because one tuning is implemented.

## Precision

Frequencies are `f64`. Equal temperament is computed with `exp2`; the
test suite checks it against published tables to 0.005 Hz, checks that
an octave is a ratio of 2 within 1e-12, and that every pitch round-trips
through its own frequency. Results may differ in the last bits between
platforms' math libraries: compare frequencies with a tolerance, never
with `==`, unless both sides came from the same computation.

## Not in this module

- Any temperament other than twelve-tone equal: not implemented. No
  type or variant exists for them.
- Tunings that distinguish C♯ from D♭: they need a spelled entry point,
  which will be added with the first such tuning.
- Per-note retuning tables, MIDI Tuning Standard: not planned yet; see
  [Future research](../roadmap/research.md).
