---
title: System Architecture
description: Where Music Theory Core sits between M Studio and Sonomorph, and how the library is layered inside.
status: current
category: architecture
tags:
  - architecture
  - overview
---

# System architecture

## Three projects, three responsibilities

```mermaid
flowchart TB
    subgraph mstudio["M Studio — composition, MIDI, hardware"]
        workbench["Harmony workbench"]
        midi_service["MIDI service"]
    end
    subgraph sonomorph["Sonomorph — synthesis, playback, rendering"]
        engine["Audio engine"]
    end
    subgraph core["Music Theory Core — musical knowledge"]
        theory["Pitches, intervals, MIDI numbers, tuning"]
    end
    mstudio -->|depends on| core
    mstudio -->|depends on| sonomorph
    sonomorph -.->|optional, behind an adapter| core
```

Music Theory Core is at the bottom: it depends on nothing, and neither of
the other two is needed to use it. M Studio depends on both. Sonomorph
does not depend on the library today, and should only do so for a
validated use case, through a small adapter
([Sonomorph integration](../integration/sonomorph.md)).

The library is not an audio engine, a DAW, or a MIDI device manager. It
opens no device, starts no thread, and holds no state between calls.

## One crate

The library is a single crate, `music-theory-core`, with one module per
musical concept. It is not a workspace of small crates, for three
reasons:

- The modules share their foundation closely. Chords and scales are
  built from `NoteName` and `Interval`, as every planned module will be; splitting them apart would give several
  crates that are always used, and versioned, together.
- There is no dependency to isolate. The crate has no runtime
  dependency, so no consumer needs to opt out of one.
- Splitting later is cheap, and merging is not. If a part grows a
  heavy dependency (a serialization format, an FFI layer), it becomes a
  feature flag or a second crate then.

## Three layers inside

```mermaid
flowchart LR
    subgraph notation["Notation"]
        direction TB
        NoteName
        SpelledPitch
        Interval
    end
    subgraph twelve["The twelve tones"]
        direction TB
        PitchClass
        AbsolutePitch
        MidiNote
    end
    subgraph sound["Sound"]
        direction TB
        Frequency
        Cents
    end
    notation -->|"total, drops the spelling"| twelve
    twelve -->|"needs a Tuning"| sound
    twelve -.->|"needs a SpellingPreference"| notation
    sound -.->|"nearest pitch + deviation"| twelve
```

| Layer | Question it answers | Types |
|---|---|---|
| Notation | What is written? | `NoteLetter`, `Accidental`, `NoteName`, `SpelledPitch`, `Interval`, `chord::Chord`, `scale::Scale`, `key::Key`, `harmony::RomanNumeral`, `voicing::Voicing` |
| The twelve tones | Which key is it? | `PitchClass`, `PitchClassSet`, `AbsolutePitch`, `midi::MidiNote` |
| Sound | What does it sound like? | `tuning::Frequency`, `tuning::Cents` |

Solid arrows lose information and always succeed. Dashed arrows go the
other way and need a decision from the caller: a spelling preference to
name a key, a rounding to turn a frequency into a pitch. The library
never makes those decisions silently; see the
[design principles](principles.md).

## Above the foundation

Chords and scales are structures of intervals on a note name: a
`ChordQuality` or a `ScalePattern` is a fixed array of intervals, and a
`Chord` or a `Scale` adds a root or tonic. They belong to the notation
layer and reach the twelve tones through `PitchClassSet`, which is also
what identification takes as input.

A `Key` is a tonic and a mode. `harmony` reads chords in a key, as
Roman numerals, and `progression` strings numerals into sequences that
belong to no key until given one.

A `Voicing` puts the tones of a chord in octaves. `voicing` depends on
`chord` and below, and knows nothing of keys.
The [dependency graph](dependency-graph.md) shows them, and
[module boundaries](module-boundaries.md) says what each one owns.
