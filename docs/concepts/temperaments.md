---
title: Temperaments
description: How pitches become frequencies, what twelve-tone equal temperament is, how cents measure deviation, and which other systems are planned.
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

Other systems choose differently. They are **not implemented**; the
table says what each would need from the library.

| System | Idea | What it needs |
|---|---|---|
| Other equal divisions (19, 31, 53 tones) | More, smaller equal steps | A pitch type that is not twelve-tone |
| Pythagorean | Pure fifths stacked along the line of fifths | Frequencies from *spelled* pitches: C♯ ≠ D♭ |
| Meantone | Fifths narrowed so that major thirds are pure | The same |
| Just intonation | Pure ratios relative to a tonic | A tonal context: the key |
| Arbitrary maps (Scala files) | A table of pitches | A table-driven `Tuning` |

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

Today the trait maps an `AbsolutePitch`, which is enough for any tuning
of the twelve tones. Tunings that depend on the spelling will need a
second entry point taking a `SpelledPitch`. It is deliberately not there
yet: the trait will grow when a tuning that needs it is implemented and
tested, not before. See [Future research](../roadmap/research.md).
