---
title: Musical Pitch
description: The four meanings of "pitch" the library distinguishes, and why one type cannot serve them all.
status: current
category: concept
tags:
  - pitch
  - concepts
---

# Musical pitch

"Pitch" means several things, and most bugs in music software come from
treating them as one. The library separates four.

## Four things called a pitch

| Meaning | Example | Type |
|---|---|---|
| A written note: a letter, an accidental, an octave | C♯4 | `SpelledPitch` |
| One of the twelve tones in a given octave | the 49th semitone above C0 | `AbsolutePitch` |
| A key on a controller | MIDI note 61 | `midi::MidiNote` |
| A vibration | 277.18 Hz | `tuning::Frequency` |

Each one loses something the one before it had:

- From **written note** to **tone**, the spelling is lost. C♯4 and D♭4
  become the same thing.
- From **tone** to **key**, the unbounded range is lost: MIDI has 128
  notes. And a labelling convention enters, because MIDI does not say
  which octave number middle C has.
- From **tone** to **frequency**, a tuning enters. The tone does not
  have a frequency; a tuning gives it one.

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::tuning::{Frequency, Tuning, TwelveToneEqualTemperament};
use music_theory_core::{Error, SpelledPitch};

fn main() -> Result<(), Error> {
    let c_sharp: SpelledPitch = "C#4".parse()?;
    let d_flat: SpelledPitch = "Db4".parse()?;

    // Written notes: different.
    assert_ne!(c_sharp, d_flat);

    // Tones: the same.
    assert_eq!(c_sharp.to_absolute(), d_flat.to_absolute());

    // Keys: the same, once a convention is named.
    let convention = OctaveConvention::MIDDLE_C4;
    assert_eq!(
        MidiNote::from_pitch(c_sharp, convention)?,
        MidiNote::from_pitch(d_flat, convention)?
    );

    // Frequencies: depend on the tuning, not on the note alone.
    let modern = TwelveToneEqualTemperament::A440;
    let baroque = TwelveToneEqualTemperament::new(Frequency::new(415.0)?);
    let tone = c_sharp.to_absolute();
    assert!(modern.frequency(tone) > baroque.frequency(tone));
    Ok(())
}
```

## Why the spelling matters

If two notes sound the same, why keep them apart? Because the spelling
carries the music's meaning:

- **Function.** In D major the seventh degree is C♯, a leading tone that
  resolves up to D. In A♭ major the fourth degree is D♭, which tends
  down to C. The same key on the keyboard, opposite tendencies.
- **Readability.** A scale uses each letter once. E major written E F♯
  G♯ A B C♯ D♯ is readable; written E G♭ A♭ A B D♭ E♭ it is not.
- **Correct transposition.** A major third above C♯ is E♯. A library
  that answers F has produced a diminished fourth, and every chord and
  scale built on that answer is misspelled.
- **Tuning.** Outside equal temperament, C♯ and D♭ are different
  frequencies. A model that merged them cannot represent meantone or
  just intonation at all.

So the library's rule is that spelling is never discarded implicitly.
It is dropped only when you ask for an unspelled type, and restored only
when you say how ([Notes and enharmonic spelling](spelling.md)).

## Octaves

Octave numbers follow scientific pitch notation:

- Middle C is C4. The A above it, the usual tuning reference, is A4.
- The octave number changes between B and C: B3 is a semitone below C4.
- The octave belongs to the *letter*. B♯3 is written in octave 3 and
  sounds as C4; C♭4 is written in octave 4 and sounds as B3.

```rust
use music_theory_core::{Error, SpelledPitch};

fn main() -> Result<(), Error> {
    let b_sharp: SpelledPitch = "B#3".parse()?;
    assert_eq!(b_sharp.octave(), 3);                 // as written
    assert_eq!(b_sharp.to_absolute().octave(), 4);   // as sounding
    Ok(())
}
```

This is the only octave numbering inside the library. Other numberings
exist at the MIDI boundary and are handled there
([MIDI conventions](midi-conventions.md)).

## Pitch without octave

Dropping the octave gives the two octave-less types: a `NoteName` (C♯)
is a spelled pitch without its octave, and a `PitchClass` (1) is a tone
without its octave. Chords, scales and keys are made of these.
[Pitch classes](pitch-classes.md) covers the unspelled one.
