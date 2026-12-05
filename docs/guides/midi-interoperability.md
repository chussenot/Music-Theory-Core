---
title: MIDI Interoperability
description: Converting between MIDI note numbers and musical pitches, handling octave conventions, and sending pitch between the keys with pitch bend.
status: current
category: guide
tags:
  - guide
  - midi
---

# MIDI interoperability

Background: [MIDI conventions](../concepts/midi-conventions.md).
Reference: [MIDI module](../modules/midi.md),
[MIDI mapping](../reference/midi-mapping.md).

The library converts the *numbers* in MIDI messages. Opening ports and
reading messages is your application's job; the examples start from a
note number you already have.

## Incoming notes

A note-on gives you a `u8`. Validate it, then decide what you need from
it.

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::{Error, SpellingPreference};

fn main() -> Result<(), Error> {
    let data_byte: u8 = 63; // from a note-on message
    let note = MidiNote::new(data_byte)?;

    // The pitch class: enough to recognise chords and scales.
    assert_eq!(note.pitch_class().number(), 3);

    // The unspelled pitch: enough for tuning and for comparing registers.
    let pitch = note.to_pitch(OctaveConvention::MIDDLE_C4)?;
    assert_eq!(pitch.octave(), 4);

    // A name: needs a spelling decision.
    let name = note.to_spelled(OctaveConvention::MIDDLE_C4, SpellingPreference::Flats)?;
    assert_eq!(name.to_string(), "Eb4");

    // A byte with the high bit set is not a note number.
    assert!(MidiNote::new(200).is_err());
    Ok(())
}
```

When the key is known, let it choose the names instead of a fixed
preference: `key.spell_pitch(note.to_pitch(convention)?)`
([Working with keys](working-with-keys.md#name-midi-notes-in-a-key)).
Without a key, a `SpellingPreference` per session is the practical
choice.

## Outgoing notes

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::{Error, Interval, SpelledPitch};

fn main() -> Result<(), Error> {
    let root: SpelledPitch = "Eb3".parse()?;
    let chord = [Interval::PERFECT_UNISON, Interval::MAJOR_THIRD, Interval::PERFECT_FIFTH];

    let mut bytes = Vec::new();
    for interval in chord {
        let pitch = root.transpose(interval)?;
        let note = MidiNote::from_pitch(pitch, OctaveConvention::MIDDLE_C4)?;
        bytes.push(u8::from(note));
    }
    assert_eq!(bytes, [51, 55, 58]);
    Ok(())
}
```

### Notes off the keyboard

A pitch outside notes 0 to 127 is an error, never a clamp. Decide what
your application does with it:

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::{Error, Interval, SpelledPitch};

/// The note for `pitch`, moved down by octaves until it fits.
fn fold_down(mut pitch: SpelledPitch) -> Result<MidiNote, Error> {
    loop {
        match MidiNote::from_pitch(pitch, OctaveConvention::MIDDLE_C4) {
            Ok(note) => return Ok(note),
            Err(_) if pitch.octave() > 0 => {
                pitch = pitch.transpose(-Interval::PERFECT_OCTAVE)?;
            }
            Err(error) => return Err(error),
        }
    }
}

fn main() -> Result<(), Error> {
    let too_high: SpelledPitch = "A10".parse()?;
    assert_eq!(fold_down(too_high)?.number(), 117); // A8
    Ok(())
}
```

## Octave conventions in practice

Decide once where names cross your application's boundary, and apply the
convention there only.

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::{Error, SpelledPitch, SpellingPreference};

/// The convention of the system whose names we display and read.
const DISPLAY: OctaveConvention = OctaveConvention::MIDDLE_C3;
/// The library's own convention, for everything internal.
const INTERNAL: OctaveConvention = OctaveConvention::MIDDLE_C4;

fn main() -> Result<(), Error> {
    let note = MidiNote::MIDDLE_C;

    // Internally, middle C is C4, and tuning agrees.
    let internal = note.to_spelled(INTERNAL, SpellingPreference::Sharps)?;
    assert_eq!(internal.to_string(), "C4");

    // On screen, for a user of a "C3" system.
    let shown = note.to_spelled(DISPLAY, SpellingPreference::Sharps)?;
    assert_eq!(shown.to_string(), "C3");

    // Reading a name that user typed.
    let typed: SpelledPitch = "A3".parse()?;
    assert_eq!(MidiNote::from_pitch(typed, DISPLAY)?, MidiNote::A440);
    Ok(())
}
```

Do not store, transpose or tune pitches obtained under a non-scientific
convention. Convert the note number again under `MIDDLE_C4` for that.

## Transposing MIDI notes

For a plain shift in semitones, stay unspelled:

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::Error;

fn transpose(note: MidiNote, semitones: i32) -> Option<MidiNote> {
    let convention = OctaveConvention::MIDDLE_C4;
    let pitch = note.to_pitch(convention).ok()?.transpose(semitones)?;
    MidiNote::from_pitch(pitch, convention).ok()
}

fn main() -> Result<(), Error> {
    assert_eq!(transpose(MidiNote::MIDDLE_C, 7), Some(MidiNote::new(67)?));
    assert_eq!(transpose(MidiNote::MAX, 1), None); // off the top
    Ok(())
}
```

For a *musical* transposition (a third up within a key), convert to
spelled pitches, transpose by intervals, and convert back.

## Pitch bend

```rust
use music_theory_core::midi::{PitchBend, PitchBendRange};
use music_theory_core::tuning::Cents;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    // The receiver's range. Both ends must agree on it.
    let range = PitchBendRange::new(12, 0)?; // an octave each way

    // Sending: cents to the two data bytes of the message.
    let bend = PitchBend::from_cents(Cents::new(700.0), range)?; // a fifth up
    let (lsb, msb) = bend.to_data_bytes();
    assert_eq!((lsb, msb), (0x2B, 0x65));

    // Receiving: data bytes back to cents.
    let received = PitchBend::from_data_bytes(lsb, msb)?;
    assert!((received.to_cents(range).value() - 700.0).abs() < 0.1);

    // No bend.
    assert_eq!(PitchBend::CENTER.to_cents(range), Cents::ZERO);
    Ok(())
}
```

If you do not know the receiver's range, `PitchBendRange::GENERAL_MIDI`
(two semitones) is the standard default. If you set the range yourself,
send registered parameter 0 with `range.semitones()` as the coarse value
and `range.cents()` as the fine value; building those messages is the
application's part.

## A pitch between the keys

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention, PitchBend, PitchBendRange};
use music_theory_core::tuning::{Frequency, TwelveToneEqualTemperament};
use music_theory_core::Error;

/// The note and bend that make a MIDI instrument sound at `frequency`.
fn note_and_bend(frequency: Frequency, range: PitchBendRange) -> Result<(MidiNote, PitchBend), Error> {
    let tuning = TwelveToneEqualTemperament::A440;
    let (pitch, deviation) = tuning.nearest_pitch(frequency)?;
    Ok((
        MidiNote::from_pitch(pitch, OctaveConvention::MIDDLE_C4)?,
        PitchBend::from_cents(deviation, range)?,
    ))
}

fn main() -> Result<(), Error> {
    // The eleventh harmonic of A2, a note equal temperament does not have.
    let harmonic = Frequency::new(110.0 * 11.0)?;
    let (note, bend) = note_and_bend(harmonic, PitchBendRange::GENERAL_MIDI)?;
    assert_eq!(note.number(), 87);            // D#6, the nearest key
    assert!(bend < PitchBend::CENTER);        // and it is flat of that key
    Ok(())
}
```

The deviation from the nearest pitch is under 50 cents, so it fits any
bend range of a semitone or more. Remember that pitch bend affects a
whole channel.

## Where the library stops

See [MIDI integration boundaries](../integration/midi-boundaries.md).
