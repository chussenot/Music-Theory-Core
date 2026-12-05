---
title: MIDI Integration Boundaries
description: Exactly which parts of MIDI the library handles, which it leaves to the application, and how the two fit together.
status: current
category: integration
tags:
  - integration
  - midi
---

# MIDI integration boundaries

The library understands the musical *content* of some MIDI messages. It
does not implement MIDI. This page draws the line precisely, because it
is the boundary most likely to be pushed.

## The line

| Concern | Library | Application |
|---|---|---|
| Note number ↔ pitch | Yes | |
| Octave labelling conventions | Yes | Chooses which |
| Spelling a note number | Yes, given a preference | Chooses the preference |
| Pitch bend value ↔ cents | Yes | |
| Pitch bend range as a value | Yes | Sets it on the device |
| The two data bytes of a pitch bend | Yes | |
| Velocity | Planned, as a value type | Interprets it |
| Status bytes, channels | | Yes |
| Running status, real-time bytes, framing | | Yes |
| Controllers, program changes, aftertouch | | Yes |
| RPN / NRPN messages | | Yes |
| System exclusive | | Yes |
| Timing, clock, tempo, timestamps | | Yes |
| Ports, device discovery, hot-plug | | Yes |
| ALSA, JACK, PipeWire, CoreMIDI, WinMM, Bluetooth | | Yes |
| Standard MIDI Files | | Yes |
| MPE channel allocation | | Yes |
| MIDI 2.0 | | Yes |

## The test

A capability belongs in the library if it answers a question about
*music* and can be computed from its arguments alone. It belongs to the
application if it involves a byte stream, a device, a channel, or time.

"What pitch is note 61?" is music. "Which channel should this note go
on?" is routing.

## How the two fit

```mermaid
flowchart LR
    port["MIDI port"] -->|bytes| framing["Framing and parsing (application)"]
    framing -->|"note: u8, bend: (u8, u8)"| values["MidiNote::new, PitchBend::from_data_bytes"]
    values --> model["Musical model (library)"]
    model -->|"MidiNote, PitchBend"| build["u8::from, to_data_bytes"]
    build -->|"data bytes"| messages["Message building (application)"]
    messages -->|bytes| out["MIDI port"]
```

The library sits between parsing and building. It receives and returns
*data bytes*; the application supplies everything around them.

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention, PitchBend};
use music_theory_core::{Error, Interval, SpelledPitch, SpellingPreference};

/// The application's own message type, after framing.
enum Message {
    NoteOn { channel: u8, note: u8, velocity: u8 },
    PitchBend { channel: u8, lsb: u8, msb: u8 },
}

fn main() -> Result<(), Error> {
    let convention = OctaveConvention::MIDDLE_C4;

    // In: the application parsed a note-on; the library gives it meaning.
    let incoming = Message::NoteOn { channel: 0, note: 64, velocity: 96 };
    let Message::NoteOn { channel, note, velocity } = incoming else {
        unreachable!()
    };
    let pitch: SpelledPitch =
        MidiNote::new(note)?.to_spelled(convention, SpellingPreference::Sharps)?;

    // The musical operation: harmonize a major third above.
    let harmony = pitch.transpose(Interval::MAJOR_THIRD)?;

    // Out: the library gives a data byte; the application builds the message.
    let outgoing = Message::NoteOn {
        channel,
        note: MidiNote::from_pitch(harmony, convention)?.into(),
        velocity,
    };
    assert!(matches!(outgoing, Message::NoteOn { note: 68, .. }));

    // The same for a bend: data bytes in, a value out.
    let bend = Message::PitchBend { channel: 0, lsb: 0x00, msb: 0x40 };
    if let Message::PitchBend { lsb, msb, .. } = bend {
        assert_eq!(PitchBend::from_data_bytes(lsb, msb)?, PitchBend::CENTER);
    }
    Ok(())
}
```

Channel and velocity pass around the library untouched. That is the
intended shape.

## Why not include a message type

A `MidiMessage` enum looks harmless and would be convenient. It is left
out deliberately:

- **It is not music theory.** A message type invites a parser, a parser
  invites running status and real-time interleaving, and that is a MIDI
  library.
- **Applications already have one.** M Studio's control crate has its
  own message type and framing, shaped by its hardware. A second,
  slightly different one in the library would need converting to and
  from at every use.
- **It would freeze a view of MIDI.** MIDI 2.0 and MPE change what a
  message is. The musical content, a pitch and a bend, does not change.

## Velocity

Velocity is a performance parameter: how hard a key was struck. It is
not a property of a pitch, and no pitch type carries it. A small value
type for it (1 to 127, with note-on velocity 0 meaning note-off left to
the application's parser) is planned so that musical events have
something typed to hold; it will not be attached to `MidiNote`.

## Microtonal output

The library computes the nearest note and the bend for a frequency
([guide](../guides/midi-interoperability.md#a-pitch-between-the-keys)).
Because pitch bend applies to a channel, sounding several such notes at
once requires a channel per note. Allocating and recycling those
channels is routing, and belongs to the application.
