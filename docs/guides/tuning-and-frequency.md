---
title: Tuning and Frequency Conversion
description: Converting pitches to frequencies and back, working in cents, and building frequency tables for an audio engine.
status: current
category: guide
tags:
  - guide
  - tuning
  - frequency
---

# Tuning and frequency conversion

Background: [Temperaments](../concepts/temperaments.md). Reference:
[Tuning module](../modules/tuning.md).

## Choose a tuning

The usual tuning is twelve-tone equal temperament. Its reference
is the frequency of A4, and you name it.

```rust
use music_theory_core::tuning::{Frequency, TwelveToneEqualTemperament};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let standard = TwelveToneEqualTemperament::A440;
    let orchestral = TwelveToneEqualTemperament::new(Frequency::new(442.0)?);
    assert_eq!(standard.a4().hertz(), 440.0);
    assert_eq!(orchestral.a4().hertz(), 442.0);

    // A frequency must be finite and positive.
    assert!(Frequency::new(-440.0).is_err());
    Ok(())
}
```

Keep the tuning as a value in your application's settings and pass it
where frequencies are needed. There is no global one.

## The frequency of a note

```rust
use music_theory_core::tuning::{Tuning, TwelveToneEqualTemperament};
use music_theory_core::{Error, SpelledPitch};

fn main() -> Result<(), Error> {
    let tuning = TwelveToneEqualTemperament::A440;
    let strings = ["E2", "A2", "D3", "G3", "B3", "E4"]; // a guitar
    let frequencies: Vec<String> = strings
        .into_iter()
        .map(|name| {
            let pitch: SpelledPitch = name.parse()?;
            Ok(format!("{:.2}", tuning.frequency(pitch.to_absolute())))
        })
        .collect::<Result<_, Error>>()?;
    assert_eq!(
        frequencies,
        ["82.41 Hz", "110.00 Hz", "146.83 Hz", "196.00 Hz", "246.94 Hz", "329.63 Hz"]
    );
    Ok(())
}
```

`to_absolute()` is the explicit step from notation to the twelve tones.
For a number, `frequency(...).hertz()` gives the `f64`.

## A frequency table for an engine

`frequency` computes a power of two. On an audio thread, look the value
up instead: build the table when the tuning changes.

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::tuning::{Frequency, Tuning, TwelveToneEqualTemperament};
use music_theory_core::Error;

/// One frequency per MIDI note.
fn midi_table(tuning: &dyn Tuning) -> Result<[f32; 128], Error> {
    let mut table = [0.0; 128];
    for (number, slot) in (0u8..).zip(table.iter_mut()) {
        let pitch = MidiNote::new(number)?.to_pitch(OctaveConvention::MIDDLE_C4)?;
        *slot = tuning.frequency(pitch).hertz() as f32;
    }
    Ok(table)
}

fn main() -> Result<(), Error> {
    let table = midi_table(&TwelveToneEqualTemperament::A440)?;
    assert_eq!(table[69], 440.0);
    assert!((table[60] - 261.6256).abs() < 1e-3);

    // Retuning is rebuilding the table.
    let retuned = midi_table(&TwelveToneEqualTemperament::new(Frequency::new(432.0)?))?;
    assert_eq!(retuned[69], 432.0);
    Ok(())
}
```

The table uses `MIDDLE_C4` because the tuning reads octaves
scientifically; see
[which convention to use](../concepts/midi-conventions.md#which-one-to-use).

## From a frequency to a note

A tuner, or a pitch detector, has a frequency and wants a note and how
far off it is.

```rust
use music_theory_core::tuning::{Frequency, TwelveToneEqualTemperament};
use music_theory_core::{Error, SpellingPreference};

fn describe(hertz: f64) -> Result<String, Error> {
    let tuning = TwelveToneEqualTemperament::A440;
    let (pitch, deviation) = tuning.nearest_pitch(Frequency::new(hertz)?)?;
    let name = pitch.spell(SpellingPreference::Sharps)?;
    Ok(format!("{name} {deviation:+.0}"))
}

fn main() -> Result<(), Error> {
    assert_eq!(describe(440.0)?, "A4 +0 cents");
    assert_eq!(describe(435.0)?, "A4 -20 cents");
    assert_eq!(describe(470.0)?, "A#4 +14 cents");
    assert_eq!(describe(82.0)?, "E2 -9 cents");
    Ok(())
}
```

The pitch has no spelling of its own, so the last step asks for one.

## Cents

Cents are the unit for "how far apart", independent of register: 10
cents sounds like the same amount of mistuning at 100 Hz and at
4000 Hz.

```rust
use music_theory_core::tuning::{Cents, Frequency};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let a = Frequency::A440;

    // Between two frequencies.
    let sharp = Frequency::new(443.0)?;
    assert_eq!(format!("{:+.1}", a.cents_to(sharp)), "+11.8 cents");
    assert_eq!(format!("{:+.1}", sharp.cents_to(a)), "-11.8 cents");

    // Shifting a frequency.
    let detuned = a.shifted_by(Cents::new(-7.0))?;
    assert_eq!(format!("{detuned:.2}"), "438.22 Hz");

    // Detuning two oscillators symmetrically, for a chorus effect.
    let spread = Cents::new(6.0);
    let (low, high) = (a.shifted_by(-spread)?, a.shifted_by(spread)?);
    assert!((low.cents_to(high).value() - 12.0).abs() < 1e-9);
    Ok(())
}
```

## Fractional pitch

Some engines take pitch as a fractional note number rather than hertz.
`semitones_from_c0` gives the continuous position of a frequency; under
the scientific convention, the fractional MIDI note number is twelve
more.

```rust
use music_theory_core::tuning::{Cents, Frequency, TwelveToneEqualTemperament};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let tuning = TwelveToneEqualTemperament::A440;
    let quarter_tone_above_a = Frequency::A440.shifted_by(Cents::new(50.0))?;

    let position = tuning.semitones_from_c0(quarter_tone_above_a);
    let fractional_midi_note = position + 12.0;
    assert!((fractional_midi_note - 69.5).abs() < 1e-9);
    Ok(())
}
```

## Comparing frequencies

Frequencies are floating-point. Compare them with a tolerance, and
prefer a tolerance in cents, which means the same thing in every
register:

```rust
use music_theory_core::tuning::{Frequency, Tuning, TwelveToneEqualTemperament};
use music_theory_core::{AbsolutePitch, Error};

fn main() -> Result<(), Error> {
    let tuning = TwelveToneEqualTemperament::A440;
    let computed = tuning.frequency(AbsolutePitch::C4);
    let published = Frequency::new(261.63)?;
    assert!(computed.cents_to(published).value().abs() < 0.1);
    Ok(())
}
```

## Use another temperament

Anything written against `Tuning` takes a historical temperament or a
just scale in place of equal temperament:

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::tuning::{Frequency, KeyboardTuning, Tuning};
use music_theory_core::{Error, NoteName};

/// One frequency per MIDI note.
fn midi_table(tuning: &dyn Tuning) -> Result<Vec<Frequency>, Error> {
    (0..=127)
        .map(|number| {
            let pitch = MidiNote::new(number)?.to_pitch(OctaveConvention::MIDDLE_C4)?;
            Ok(tuning.frequency(pitch))
        })
        .collect()
}

fn main() -> Result<(), Error> {
    let werckmeister = KeyboardTuning::werckmeister_iii(Frequency::new(415.0)?);
    let table = midi_table(&werckmeister)?;
    assert_eq!(table[69].hertz(), 415.0);

    // For an engine that retunes by offset: cents per key.
    let offsets: Vec<f64> = music_theory_core::PitchClassSet::CHROMATIC
        .iter()
        .map(|class| werckmeister.deviation(class).value())
        .collect();
    assert_eq!(offsets.len(), 12);
    assert_eq!(offsets[usize::from(NoteName::A.pitch_class().number())], 0.0);
    Ok(())
}
```

When the notes have names and the tuning should tell G♯ from A♭, use a
[regular tuning](../modules/tuning.md#spelled-pitches-regular-tunings).

## Not available

Divisions of the octave other than twelve, tunings read from files, and
just intonation that retunes with the harmony are not implemented. The
[temperaments](../concepts/temperaments.md#why-other-tunings-exist) page
says what each system trades.
