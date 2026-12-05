---
title: Temperaments
description: How pitches become frequencies, what twelve-tone equal temperament is, how cents measure deviation, and what the other systems trade.
status: current
category: concept
tags:
  - tuning
  - temperament
  - concepts
---

# Temperaments

Notation does not determine sound. "A4" becomes a frequency only when a
**tuning** is chosen, and the choice is part of the music: a baroque
ensemble at A = 415 Hz and a modern orchestra at 442 Hz read the same
page.

## Twelve-tone equal temperament

The tuning implemented today divides the octave into twelve equal
semitones. An octave doubles the frequency, so each semitone multiplies
it by the twelfth root of two, about 1.0595.

The frequency of a pitch that is *n* semitones above A4:

```text
f = f(A4) × 2^(n / 12)
```

The one free parameter is the frequency of A4. The standard is 440 Hz
(ISO 16); the library makes you name it rather than assume it.

```rust
use music_theory_core::tuning::{Frequency, Tuning, TwelveToneEqualTemperament};
use music_theory_core::{AbsolutePitch, Error};

fn main() -> Result<(), Error> {
    let standard = TwelveToneEqualTemperament::A440;
    let middle_c = standard.frequency(AbsolutePitch::C4);
    assert_eq!(format!("{middle_c:.2}"), "261.63 Hz");

    // The same pitch at a baroque reference.
    let baroque = TwelveToneEqualTemperament::new(Frequency::new(415.0)?);
    assert_eq!(format!("{:.2}", baroque.frequency(AbsolutePitch::C4)), "246.76 Hz");
    Ok(())
}
```

In equal temperament, enharmonic notes have the same frequency. That is
a property of this tuning, not of music: it is exactly the compromise
equal temperament makes.

## Cents

A **cent** is a hundredth of an equal-tempered semitone, so an octave is
1200 cents. Cents measure the *ratio* between two frequencies on a scale
where equal steps sound equal:

```text
cents = 1200 × log2(f2 / f1)
```

They are how deviation from a tuning is expressed: how flat a singer is,
how far a just interval lies from its tempered version.

```rust
use music_theory_core::tuning::{Cents, Frequency, TwelveToneEqualTemperament};
use music_theory_core::{AbsolutePitch, Error};

fn main() -> Result<(), Error> {
    // A pure fifth is the ratio 3:2. The tempered fifth is 700 cents.
    let pure_fifth = Frequency::A440.cents_to(Frequency::new(660.0)?);
    assert!((pure_fifth.value() - 701.955).abs() < 0.001);

    // Which note is 446 Hz, and how far off?
    let tuning = TwelveToneEqualTemperament::A440;
    let (pitch, deviation) = tuning.nearest_pitch(Frequency::new(446.0)?)?;
    assert_eq!(pitch, AbsolutePitch::A4);
    assert_eq!(format!("{deviation:+.1}"), "+23.4 cents");

    // And back: a frequency shifted by cents.
    let quarter_tone_up = Frequency::A440.shifted_by(Cents::new(50.0))?;
    assert_eq!(format!("{quarter_tone_up:.2}"), "452.89 Hz");
    Ok(())
}
```

The deviation from the nearest pitch is always between −50 cents and
just under +50. A frequency exactly halfway between two pitches is
assigned to the higher one.

## Why other tunings exist

Equal temperament makes every key equally usable by making every
interval but the octave slightly impure. The pure intervals are simple
ratios, and the tempered ones miss them:

| Interval | Pure ratio | Pure, in cents | Tempered | Error |
|---|---|---|---|---|
| Perfect fifth | 3:2 | 702.0 | 700 | −2.0 |
| Perfect fourth | 4:3 | 498.0 | 500 | +2.0 |
| Major third | 5:4 | 386.3 | 400 | +13.7 |
| Minor third | 6:5 | 315.6 | 300 | −15.6 |

Other systems choose differently:

| System | Idea | In the library |
|---|---|---|
| Pythagorean | Pure fifths stacked along the line of fifths | `RegularTuning::pythagorean`; on twelve keys, `KeyboardTuning::pythagorean` |
| Meantone | Fifths narrowed so that major thirds are pure | `RegularTuning::meantone`; `KeyboardTuning::quarter_comma_meantone` |
| Well temperaments | Unequal fifths, every key usable, each with its colour | `KeyboardTuning::werckmeister_iii`, `kirnberger_iii`, `vallotti`, `from_circle_of_fifths` |
| Just intonation | Pure ratios relative to a tonic | A fixed scale: `KeyboardTuning::just`. Retuning with the harmony is not provided |
| Other equal divisions (19, 31, 53 tones) | More, smaller equal steps | Not implemented: needs a pitch type that is not twelve-tone |
| Arbitrary maps (Scala files) | A table of pitches | Twelve notes: `KeyboardTuning::from_cents`. Files are not read |

The price of a pure interval is paid elsewhere. Quarter-comma meantone
has eight pure major thirds and a fifth, G♯ to E♭, 36 cents wide, called
the wolf. The well temperaments spread that error unevenly so that no
key is unusable and each sounds a little different.

Two of those rows explain a design decision. Pythagorean tuning and
meantone give C♯ and D♭ different frequencies, which is only expressible
because the library never merged them in the first place.

## The seam

The `tuning::Tuning` trait is where another system plugs in:

```rust
use music_theory_core::tuning::{Frequency, Tuning, TwelveToneEqualTemperament};
use music_theory_core::AbsolutePitch;

/// Anything that needs frequencies takes a tuning, not a number.
fn concert_a(tuning: &dyn Tuning) -> Frequency {
    tuning.frequency(AbsolutePitch::A4)
}

fn main() {
    assert_eq!(concert_a(&TwelveToneEqualTemperament::A440).hertz(), 440.0);
}
```

The trait maps an `AbsolutePitch`, which is enough for any tuning of
twelve keys. Tunings that depend on the spelling have a second trait,
`SpelledTuning`, which takes a `SpelledPitch`. Every `Tuning` is also a
`SpelledTuning`, so code that has note names can accept either:

```rust
use music_theory_core::tuning::{
    Frequency, KeyboardTuning, RegularTuning, SpelledTuning, TwelveToneEqualTemperament,
};
use music_theory_core::{Error, SpelledPitch};

fn sharp_and_flat(tuning: &dyn SpelledTuning) -> Result<(f64, f64), Error> {
    let sharp: SpelledPitch = "C#4".parse()?;
    let flat: SpelledPitch = "Db4".parse()?;
    Ok((tuning.frequency_of(sharp).hertz(), tuning.frequency_of(flat).hertz()))
}

fn main() -> Result<(), Error> {
    let a4 = Frequency::A440;
    // One key, one frequency.
    let (sharp, flat) = sharp_and_flat(&TwelveToneEqualTemperament::A440)?;
    assert_eq!(sharp, flat);
    let (sharp, flat) = sharp_and_flat(&KeyboardTuning::vallotti(a4))?;
    assert_eq!(sharp, flat);
    // Two notes, two frequencies.
    let (sharp, flat) = sharp_and_flat(&RegularTuning::pythagorean(a4))?;
    assert!(sharp > flat);
    Ok(())
}
```

Reference: [Tuning](../modules/tuning.md).
