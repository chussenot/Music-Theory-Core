---
title: M Studio Integration
description: How M Studio, the primary consumer, can use Music Theory Core today and as the planned modules arrive.
status: draft
category: integration
tags:
  - integration
  - mstudio
---

# M Studio integration

!!! note "Where this stands"
    M Studio does not depend on the library yet. What it computes today,
    and how the library answers it, is in the
    [API review](api-review.md#what-the-consumers-do-today).

M Studio is the library's primary consumer. It owns the composition
workflow, MIDI and hardware; the library supplies the musical model
underneath.

!!! note "Status"
    M Studio does not depend on Music Theory Core yet. This page is the
    integration plan. It was written against M Studio as it stood when
    version 0.1 of the library was cut; nothing in M Studio was changed.

## Responsibilities

| M Studio owns | Music Theory Core owns |
|---|---|
| MIDI ports, device profiles, message framing | The meaning of a note number |
| Control surface mappings and feedback | Scales, chords, keys as values |
| The live studio loop and its timing | Transposition and spelling |
| What the pads and keys trigger | Which pitch a scale step is |
| Display of note names to the player | The names themselves |
| Calling Sonomorph | Nothing about audio |

## What can be adopted today

M Studio's live studio already contains a small, private music theory:
a table of scales as semitone offsets, a table of twelve note names, and
a function from a scale step to a pitch. The library covers that ground.

### Scale steps to pitches

The studio maps a pad's step number to a pitch by indexing a table of
semitone offsets and adding octaves. `Scale::pitch_at` is the same
mapping, and it keeps the note's name, so the display can show `Eb` in a
flat key instead of always `D#`:

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::{Error, NoteName};

/// The octave of the lowest pad.
const LOWEST_OCTAVE: i8 = 3;

fn main() -> Result<(), Error> {
    // Root C: the first pad is C3, MIDI note 48.
    let c_dorian = Scale::new(NoteName::C, ScalePattern::DORIAN)?;
    let first = c_dorian.pitch_at(LOWEST_OCTAVE, 0)?;
    assert_eq!(MidiNote::from_pitch(first, OctaveConvention::MIDDLE_C4)?.number(), 48);

    // Root F: the third pad is A-flat, and is named so.
    let f_dorian = Scale::new(NoteName::F, ScalePattern::DORIAN)?;
    let third = f_dorian.pitch_at(LOWEST_OCTAVE, 2)?;
    assert_eq!(third.to_string(), "Ab3");
    assert_eq!(MidiNote::from_pitch(third, OctaveConvention::MIDDLE_C4)?.number(), 56);

    // The ninth pad is an octave and a step above the first.
    assert_eq!(c_dorian.pitch_at(LOWEST_OCTAVE, 8)?.to_string(), "D4");
    Ok(())
}
```

A `Scale` is a `Copy` value of 52 bytes and `pitch_at` does not
allocate, so the lookup can sit wherever the pad is handled.

### Chords from what is played

The analyzer's core question, "what chord is held?", is one call. It
returns every reading, ranked, and the caller decides what to show:

```rust
use music_theory_core::chord;
use music_theory_core::midi::MidiNote;
use music_theory_core::{Error, PitchClassSet, SpellingPreference};

fn main() -> Result<(), Error> {
    // Held keys, lowest first: E3, G3, C4.
    let held = [MidiNote::new(52)?, MidiNote::new(55)?, MidiNote::new(60)?];
    let notes: PitchClassSet = held.iter().map(|note| note.pitch_class()).collect();
    let bass = held[0].pitch_class();

    let readings = chord::identify(notes, Some(bass));
    let best = readings[0].chord(SpellingPreference::Flats)?;
    assert_eq!(best.to_string(), "C/E");
    assert_eq!(best.inversion_number(), Some(1));
    Ok(())
}
```

`identify` returns a `Vec` and belongs on the analyzer's thread, not in
the audio callback. It finds complete chords only: a seventh chord
played without its fifth is not recognized yet
([technical debt](../roadmap/technical-debt.md)).

### Note names for display

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::{Error, SpellingPreference};

fn main() -> Result<(), Error> {
    let note = MidiNote::new(58)?;
    let convention = OctaveConvention::MIDDLE_C4;
    let sharp = note.to_spelled(convention, SpellingPreference::Sharps)?;
    let flat = note.to_spelled(convention, SpellingPreference::Flats)?;
    assert_eq!(format!("{sharp:#} / {flat:#}"), "A♯3 / B♭3");
    Ok(())
}
```

### Handing pitches to Sonomorph

The live engine takes a pitch as a fractional MIDI note number. The
conversion is one line, shown on the
[Sonomorph integration](sonomorph.md#the-adapter) page.

### Summary of what the library offers M Studio today

| M Studio need | Library support today |
|---|---|
| Validate and interpret incoming note numbers | `MidiNote`, `pitch_class`, `to_pitch`, `to_spelled` |
| Scale-step lookup for pads and keys | `Scale::pitch_at` ([guide](../guides/working-with-scales.md#scale-degrees-over-several-octaves)) |
| Explore scales, modes and chord structures | `ScalePattern::NAMED`, `mode`, `ChordQuality::NAMED`, chord symbols |
| Detect the chord being held, with its inversion | `chord::identify` (complete chords) |
| Suggest scales for the notes played | `scale::identify` |
| Correct note names on screen | `Key::spell_pitch` when the key is known; `SpellingPreference` when it is not |
| Chords of a key, with numerals and functions | `harmony::diatonic_chord`, `borrowed_chords`, `RomanNumeral` |
| Explain the chord being held in the session's key | `harmony::identify`, `harmony::analyze` |
| Store and transpose progressions | `progression::Progression` |
| Suggest substitutions | `harmony::dominant_of`, `tritone_substitute` |
| Recognize a chord played without its fifth | `chord::identify_partial` |
| Guess the key of what was played | `key::estimate` |
| Suggest scales over a chord | `harmony::scales_for` |
| Voice a chord in a range; lead smoothly from the last one | `voicing::Search`, `Voicing::leading_to` |
| Standard piano and guitar positions | `Voicing::close`, `open`, `rootless`, the drops |
| Transpose by key or interval | `transpose`, `interval_to` |
| Interpret the pitch wheel | `PitchBend`, `PitchBendRange`, `to_cents` |
| Pitches for the engine | `MidiNote::number`, `Tuning::frequency`, `semitones_from_c0` |

## What the planned modules will serve

| M Studio feature | Needs | Module | Phase |
|---|---|---|---|
| **MIDI harmony analyzer**: rootless chords; readings that follow the passage | Wider partial matching, context | [Analysis](../modules/analysis.md) | Open |
| Follow the key through a passage | Windowed key estimation | [Analysis](../modules/analysis.md) | Open |
| **Progression composer**: durations; generated variations | Time in progressions; generation rules | [Progressions](../modules/progressions.md) | Open |
| **Arrangement assistant**: voicings chosen by quality; bass lines, arpeggios | A cost for a voicing; a path over a progression | [Voicings](../modules/voicings.md) | Open |

## Integration shape

```mermaid
flowchart LR
    device["Control surface"] -->|bytes| control["mstudio-control: framing, profiles, mappings"]
    control -->|"note number, bend value"| studio["mstudio: live studio"]
    studio <-->|"MidiNote, SpelledPitch, Interval"| core["Music Theory Core"]
    studio -->|"LiveEvent with pitch as f32"| engine["Sonomorph"]
```

- **`mstudio-control` stays theory-free.** It deals in device events and
  has no audio and no device I/O of its own; it should not need the
  library either. Raw note numbers cross it unchanged.
- **`mstudio` converts at its edges**: note numbers become `MidiNote`
  on the way in, and pitches become the engine's `f32` on the way out.
- **Analysis runs off the audio path.** The harmony analyzer will be fed
  from the MIDI thread through a queue and run on its own thread; see
  [realtime considerations](../architecture/realtime.md).

## Recommended first step

Replace the studio's private scale table and step function with
`Scale::pitch_at`, behind the existing behaviour: the same pads play the same
MIDI notes, and the display gains correct names. It is a small,
testable change that exercises the dependency, the pinning and the
conventions before the larger features depend on them.

Pin the library by commit, as M Studio already does for Sonomorph, and
assert in a test that the notes produced are unchanged.

## Conventions to agree on

| Convention | Recommendation |
|---|---|
| Octave numbering | `OctaveConvention::MIDDLE_C4`. The studio's lowest pad is already documented as C3 for note 48, which is this convention. |
| Spelling of live input | The session's `Key` when one is set (`Key::spell_pitch`); a `SpellingPreference` otherwise. |
| Pitch bend range | Whatever the studio's mapping defines for the wheel, held as a `PitchBendRange` rather than a bare number. |
| Reference frequency | Sonomorph's concern; M Studio passes note numbers, not hertz. |
