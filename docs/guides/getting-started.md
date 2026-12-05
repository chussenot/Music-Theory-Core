---
title: Getting Started
description: Adding Music Theory Core to a project and a first program with notes, intervals, MIDI and frequencies.
status: current
category: guide
tags:
  - guide
  - installation
---

# Getting started

## Install

The crate is not published on crates.io yet. Depend on the repository,
pinned to a commit so that builds are reproducible:

```toml
[dependencies.music-theory-core]
git = "https://github.com/chussenot/Music-Theory-Core"
rev = "<commit>"
```

To work on the library and an application together, point a `[patch]`
at a local checkout instead of changing the dependency:

```toml
[patch."https://github.com/chussenot/Music-Theory-Core"]
music-theory-core = { path = "../Music-Theory-Core" }
```

Requirements: Rust 1.82 or later. The crate has no dependency of its
own and no feature flags.

## A first program

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::tuning::{Tuning, TwelveToneEqualTemperament};
use music_theory_core::{Error, Interval, SpelledPitch};

fn main() -> Result<(), Error> {
    // 1. A note, as written.
    let root: SpelledPitch = "D4".parse()?;

    // 2. Notes derived from it by intervals: a D minor triad.
    let third = root.transpose(Interval::MINOR_THIRD)?;
    let fifth = root.transpose(Interval::PERFECT_FIFTH)?;
    assert_eq!([root, third, fifth].map(|p| p.to_string()), ["D4", "F4", "A4"]);

    // 3. The same notes as MIDI note numbers.
    let convention = OctaveConvention::MIDDLE_C4;
    let notes = [root, third, fifth].map(|p| MidiNote::from_pitch(p, convention));
    assert_eq!(notes, [MidiNote::new(62), MidiNote::new(65), MidiNote::new(69)]);

    // 4. And as frequencies.
    let tuning = TwelveToneEqualTemperament::A440;
    assert_eq!(tuning.frequency(fifth.to_absolute()).hertz(), 440.0);
    Ok(())
}
```

Three things in that program are worth noticing, because they are how
the whole library behaves:

- **Everything fallible returns `Result`.** Parsing can fail,
  transposition can leave the representable range, a pitch can be off
  the MIDI keyboard. `?` carries the one error type,
  `music_theory_core::Error`.
- **Conventions are arguments.** The MIDI conversion was told which
  octave convention to use; the tuning was named. Neither has a default.
- **Spelling is kept.** The third of D minor is F because a minor third
  above D is F; the library did not pick a name for a key.

## The imports you will use

The pitch and interval types are at the crate root. MIDI and tuning
types are in their modules.

```rust
use music_theory_core::{
    AbsolutePitch, Accidental, Error, Interval, IntervalQuality, NoteLetter, NoteName,
    PitchClass, SpelledPitch, SpellingPreference,
};
use music_theory_core::midi::{MidiNote, OctaveConvention, PitchBend, PitchBendRange};
use music_theory_core::tuning::{Cents, Frequency, Tuning, TwelveToneEqualTemperament};

fn main() {}
```

## Run the examples

The repository has three runnable examples:

```sh
cargo run --example notes               # constructing and transposing notes
cargo run --example intervals           # calculating intervals
cargo run --example midi_and_frequency  # converting to MIDI and to Hz
```

## Next

- [Working with notes](working-with-notes.md)
- [Tuning and frequency conversion](tuning-and-frequency.md)
- [MIDI interoperability](midi-interoperability.md)
- The API reference: `cargo doc --open`
