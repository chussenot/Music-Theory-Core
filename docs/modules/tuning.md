---
title: Tuning
description: The tuning module: frequencies, cents, equal temperament, historical temperaments and just scales on twelve keys, and regular tunings that hear the spelling.
status: current
category: module
tags:
  - tuning
  - module
---

# Tuning

**Status: implemented** for tunings of the twelve tones and for regular
tunings of spelled pitches. Module `music_theory_core::tuning`.

Background: [Temperaments](../concepts/temperaments.md).

## Types

| Type | What it is |
|---|---|
| `Frequency` | Hertz; finite and strictly positive |
| `Cents` | A signed pitch distance; 1200 to the octave |
| `Tuning` | Trait: the frequency of an `AbsolutePitch` |
| `SpelledTuning` | Trait: the frequency of a `SpelledPitch`; every `Tuning` is one |
| `TwelveToneEqualTemperament` | Equal temperament, with a chosen A4 |
| `KeyboardTuning` | Any twelve notes repeating at the octave: temperaments, just scales |
| `RegularTuning` | One size of fifth: Pythagorean, meantone; G♯ and A♭ differ |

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
| Pythagorean, quarter-comma meantone, Werckmeister III, Kirnberger III, Vallotti | `KeyboardTuning` constructors | Implemented |
| A just scale on any tonic | `KeyboardTuning::just`, `transposed_to` | Implemented |
| A temperament from its fifths, or from its notes | `from_circle_of_fifths`, `from_cents` | Implemented |
| Offset of each key from equal temperament | `KeyboardTuning::deviation` | Implemented |
| Tunings that keep G♯ and A♭ apart | `RegularTuning`, `SpelledTuning` | Implemented |
| Commas and pure intervals in cents; ratios to cents | `Cents` constants, `Cents::from_ratio` | Implemented |
| Just intonation that adapts to the harmony | | Not planned: see below |
| Other equal divisions of the octave | | Deferred: needs a pitch type that is not twelve-tone |
| Scala files, MIDI Tuning Standard messages | | Deferred |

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

The trait has one method and is object-safe. `TwelveToneEqualTemperament`
and `KeyboardTuning` implement it.

## Twelve keys: temperaments and just scales

A `KeyboardTuning` gives each of the twelve pitch classes an offset
from equal temperament and repeats at the octave. A4 sounds at the
reference frequency.

| Constructor | What it is |
|---|---|
| `equal` | Equal temperament: every offset zero |
| `pythagorean` | Eleven pure fifths, E♭ to G♯; the wolf between G♯ and E♭ |
| `quarter_comma_meantone` | Eleven fifths a quarter comma narrow; eight pure major thirds |
| `werckmeister_iii` | Four fifths narrow by a quarter of the Pythagorean comma |
| `kirnberger_iii` | Four fifths a quarter of the syntonic comma narrow; C–E pure |
| `vallotti` | Six fifths narrow by a sixth of the Pythagorean comma |
| `just` | A five-limit just scale on C; `transposed_to` moves it |
| `from_circle_of_fifths` | Any temperament, from the sizes of its twelve fifths |
| `from_cents` | Any twelve notes, from their distances above a tonic |

```rust
use music_theory_core::tuning::{Cents, Frequency, KeyboardTuning, Tuning};
use music_theory_core::{Error, NoteName, SpelledPitch};

fn main() -> Result<(), Error> {
    let a4 = Frequency::A440;
    let hertz = |tuning: &KeyboardTuning, text: &str| -> Result<f64, Error> {
        Ok(tuning.frequency(text.parse::<SpelledPitch>()?.to_absolute()).hertz())
    };

    // Meantone: a pure third from C to E, and A where it was asked.
    let meantone = KeyboardTuning::quarter_comma_meantone(a4);
    assert!((hertz(&meantone, "E4")? / hertz(&meantone, "C4")? - 1.25).abs() < 1e-9);
    assert_eq!(hertz(&meantone, "A4")?, 440.0);

    // What a synthesizer's tuning table takes: cents from equal temperament.
    let vallotti = KeyboardTuning::vallotti(a4);
    let offset = vallotti.deviation(NoteName::F.pitch_class());
    assert_eq!(format!("{offset:+.2}"), "+7.82 cents");

    // A just scale on D: its tonic triad is pure.
    let just = KeyboardTuning::just(a4).transposed_to(NoteName::D.pitch_class());
    assert!((hertz(&just, "F#4")? / hertz(&just, "D4")? - 1.25).abs() < 1e-9);
    assert!((hertz(&just, "A4")? / hertz(&just, "D4")? - 1.5).abs() < 1e-9);

    // Any temperament, from its fifths round the circle from C.
    let mut fifths = [Cents::PURE_FIFTH; 12];
    for index in [0, 1, 2, 5] {
        fifths[index] = Cents::PURE_FIFTH - Cents::new(Cents::PYTHAGOREAN_COMMA.value() / 4.0);
    }
    let built = KeyboardTuning::from_circle_of_fifths(&fifths, a4)?;
    assert_eq!(built, KeyboardTuning::werckmeister_iii(a4));
    Ok(())
}
```

A keyboard has one key for G♯ and A♭. The Pythagorean and meantone
constructors tune the black keys as C♯, E♭, F♯, G♯ and B♭. For another
choice, take the notes from a regular tuning (below).

`from_circle_of_fifths` refuses fifths that do not add up to seven
octaves, and `from_cents` notes that do not rise within the octave:
`Error::InvalidTuning`.

**The just scale is one choice.** Its ratios are 1, 16/15, 9/8, 6/5,
5/4, 4/3, 45/32, 3/2, 8/5, 5/3, 9/5, 15/8. The triads on the first,
fourth and fifth degrees are pure; the fifth from the second degree to
the sixth is a comma narrow. No twelve fixed notes make every triad
pure. Just intonation that retunes notes as the harmony moves is a
performance practice, not a table, and is not provided.

## Spelled pitches: regular tunings

A `RegularTuning` has one size of fifth and pure octaves. The frequency
of a note follows from how it is written, so G♯ and A♭ differ unless the
fifth is exactly 700 cents. It takes a `SpelledPitch`, through the
`SpelledTuning` trait.

```rust
use music_theory_core::tuning::{
    Cents, Frequency, RegularTuning, SpelledTuning, TwelveToneEqualTemperament,
};
use music_theory_core::{Error, SpelledPitch};

fn main() -> Result<(), Error> {
    let a4 = Frequency::A440;
    let apart = |tuning: &dyn SpelledTuning| -> Result<f64, Error> {
        let sharp = tuning.frequency_of("G#4".parse::<SpelledPitch>()?);
        let flat = tuning.frequency_of("Ab4".parse::<SpelledPitch>()?);
        Ok(sharp.cents_to(flat).value())
    };

    // Meantone: the flat is the higher note, by a diesis.
    assert!((apart(&RegularTuning::quarter_comma_meantone(a4))? - 41.06).abs() < 0.01);
    // Pythagorean: the sharp is higher, by a Pythagorean comma.
    assert!((apart(&RegularTuning::pythagorean(a4))? + 23.46).abs() < 0.01);
    // Every `Tuning` is a `SpelledTuning` that ignores the spelling.
    assert_eq!(apart(&TwelveToneEqualTemperament::A440)?, 0.0);

    // Other meantones, by the share of the comma; any fifth that keeps
    // the letters in order.
    let sixth_comma = RegularTuning::meantone(1.0 / 6.0, a4)?;
    assert!((sixth_comma.fifth().value() - 698.37).abs() < 0.01);
    assert!(RegularTuning::new(Cents::new(650.0), a4).is_err());

    // On twelve keys: say which twelve notes they are.
    let keys = RegularTuning::quarter_comma_meantone(a4).keyboard("Eb".parse()?)?;
    assert!(keys.deviation("Eb".parse::<music_theory_core::NoteName>()?.pitch_class()).value() > 0.0);
    Ok(())
}
```

| Have | Use |
|---|---|
| MIDI notes, or any pitch without a name | `Tuning`: `TwelveToneEqualTemperament`, `KeyboardTuning` |
| Notes with names, and a tuning that tells them apart | `SpelledTuning`: `RegularTuning` |
| Notes with names, any tuning | `SpelledTuning`, which every tuning implements |

## Precision

Frequencies are `f64`. Equal temperament is computed with `exp2`; the
test suite checks it against published tables to 0.005 Hz, checks that
an octave is a ratio of 2 within 1e-12, and that every pitch round-trips
through its own frequency. Results may differ in the last bits between
platforms' math libraries: compare frequencies with a tolerance, never
with `==`, unless both sides came from the same computation.

## Not in this module

- Tunings with more or fewer than twelve notes to the octave, and
  scales that do not repeat at the octave: `AbsolutePitch` counts
  semitones. See [Future research](../roadmap/research.md).
- Adaptive just intonation.
- Scala file import, MIDI Tuning Standard messages: not planned yet.
- `nearest_pitch` for a `RegularTuning`: the answer would need a
  spelling, which a frequency does not have.
