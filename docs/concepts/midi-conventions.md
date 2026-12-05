---
title: MIDI Conventions
description: What a MIDI note number means, why octave labels differ between systems, and how pitch bend carries pitch between the keys.
status: current
category: concept
tags:
  - midi
  - concepts
  - conventions
---

# MIDI conventions

MIDI describes a performance on a keyboard: which key, how hard, and how
the pitch wheel is turned. It is not notation, and three of its
conventions need care when converting to and from musical pitches.

## A note number is a key

A MIDI note number is an integer from 0 to 127. Note 60 is middle C and
each step is a semitone, so note 69 is the A above middle C.

A note number has **no spelling**. Note 61 is the black key between C
and D; whether it is a C♯ or a D♭ is not in the message. Converting a
note number to a name is therefore a decision, taken with a
`SpellingPreference`:

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::{Error, SpellingPreference};

fn main() -> Result<(), Error> {
    let note = MidiNote::new(61)?;
    let convention = OctaveConvention::MIDDLE_C4;
    assert_eq!(note.to_spelled(convention, SpellingPreference::Sharps)?.to_string(), "C#4");
    assert_eq!(note.to_spelled(convention, SpellingPreference::Flats)?.to_string(), "Db4");
    Ok(())
}
```

In the other direction the spelling is simply dropped: C♯4 and D♭4 are
both note 61.

## The octave number is a label

Everyone agrees that note 60 is middle C. Not everyone agrees what to
*call* it. The MIDI specification assigns no octave numbers, and three
labellings are in use:

| Convention | Middle C (60) | Note 0 | Note 127 | Note 69 |
|---|---|---|---|---|
| `MIDDLE_C3` | C3 | C−2 | G8 | A3 |
| `MIDDLE_C4` (scientific) | C4 | C−1 | G9 | A4 |
| `MIDDLE_C5` | C5 | C0 | G10 | A5 |

This is purely a matter of labels. The key and its sound are the same;
only the name on the screen differs. But a name with an octave, read
from one system and interpreted under another's convention, is off by a
whole octave, and nothing in the data reveals the mistake.

So the library takes an `OctaveConvention` on every conversion between a
MIDI note and an octave-bearing pitch. There is no default.

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::{Error, SpelledPitch};

fn main() -> Result<(), Error> {
    // A sequencer that calls middle C "C3" exports a part with a "C3" in it.
    let label: SpelledPitch = "C3".parse()?;
    let note = MidiNote::from_pitch(label, OctaveConvention::MIDDLE_C3)?;
    assert_eq!(note, MidiNote::MIDDLE_C);

    // Read under the wrong convention, the same label is an octave low.
    let wrong = MidiNote::from_pitch(label, OctaveConvention::MIDDLE_C4)?;
    assert_eq!(wrong.number(), 48);
    Ok(())
}
```

### Which one to use

Inside the library, octave numbers are always scientific: middle C is
C4, and the tuning module's A4 is the A above it. The practical rule:

- Use `MIDDLE_C4` for everything, so that pitches mean the same to MIDI
  conversion and to tuning.
- Use another convention **only at the point where note names are
  exchanged with a system that uses it**: when parsing names a user or a
  file wrote under that convention, or when displaying names to them.

A pitch obtained with `MIDDLE_C3` carries that system's octave label.
Passing it to a tuning, which reads octaves scientifically, would be an
octave off.

## Pitch bend

Between the keys, MIDI has the pitch bend message: a 14-bit position
from 0 to 16383, with 8192 at the centre meaning no bend.

The position is not an amount of pitch. What it means is configured on
the receiver, as the **pitch bend range**: how far full deflection
moves the note. The General MIDI default is two semitones each way, and
it can be changed through registered parameter 0. Sender and receiver
must agree, and nothing in the bend message says what range was assumed.

```rust
use music_theory_core::midi::{PitchBend, PitchBendRange};
use music_theory_core::tuning::Cents;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let quarter_tone = Cents::new(50.0);

    // With the default range of two semitones, a quarter tone is a
    // quarter of the way up.
    let default_range = PitchBendRange::GENERAL_MIDI;
    let bend = PitchBend::from_cents(quarter_tone, default_range)?;
    assert_eq!(bend.value(), 8192 + 2048);

    // The same position on a receiver set to an octave is 300 cents.
    let octave = PitchBendRange::new(12, 0)?;
    assert_eq!(bend.to_cents(octave), Cents::new(300.0));
    Ok(())
}
```

Two details of the scale:

- It is asymmetric by one step. Full deflection down is position 0,
  8192 below the centre; full deflection up is 16383, only 8191 above.
  The top of the range is approached, never reached.
- One step, with the default range, is about 0.024 cents: far finer than
  hearing.

### Microtonal pitch over MIDI

A pitch between the keys is sent as the nearest note plus a bend. The
tuning module provides the first half and this module the second:

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention, PitchBend, PitchBendRange};
use music_theory_core::tuning::{Frequency, TwelveToneEqualTemperament};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let tuning = TwelveToneEqualTemperament::A440;
    let (nearest, deviation) = tuning.nearest_pitch(Frequency::new(446.0)?)?;

    let note = MidiNote::from_pitch(nearest, OctaveConvention::MIDDLE_C4)?;
    let bend = PitchBend::from_cents(deviation, PitchBendRange::GENERAL_MIDI)?;
    assert_eq!((note.number(), bend.value()), (69, 9152));
    Ok(())
}
```

Pitch bend applies to a whole channel, so playing several differently
tuned notes at once needs one channel per note (the approach of MPE).
Allocating channels is an application concern and is outside the
library; see [MIDI integration boundaries](../integration/midi-boundaries.md).

## What is not modelled

Velocity, channels, controllers, timing and the messages themselves have
no types here. Velocity in particular is a performance parameter, not a
property of a pitch. See the [MIDI module](../modules/midi.md) for the
exact scope.
