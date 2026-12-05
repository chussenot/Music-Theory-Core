---
title: Integration Architecture
description: How applications consume the library, which direction dependencies run, and where conversions happen.
status: draft
category: architecture
tags:
  - architecture
  - integration
---

# Integration architecture

This page states the rules of integration. The pages under
[Integration](../integration/mstudio.md) apply them to each consumer.

## Dependency direction

```mermaid
flowchart LR
    app["Application"] --> core["Music Theory Core"]
    app --> io["MIDI / audio I/O"]
```

An application depends on the library and on its I/O. The library and
the I/O never meet: there is no edge between them. Conversion between them happens in the application,
at its edge.

## Conversions happen at the boundary

Musical values enter and leave an application as numbers: a MIDI note
number from a keyboard, a fractional pitch handed to a synthesizer. The
rule is to convert once, at the edge, and to work in the library's types
in between.

```mermaid
flowchart LR
    in["MIDI in: u8"] -->|"MidiNote::new + to_spelled"| model["SpelledPitch, Interval"]
    model -->|"MidiNote::from_pitch"| out["MIDI out: u8"]
    model -->|"Tuning::frequency"| hz["Engine: Hz or fractional pitch"]
```

Two consequences:

- **The spelling is decided on the way in.** A MIDI note has none, so
  the application chooses a `SpellingPreference` when it reads one, and
  later the key or chord context will choose it instead. After that, the
  spelling is preserved by every operation.
- **The octave convention is the application's.** A studio that shows
  note names to a user knows which convention its user expects; the
  library does not.

## Contracts

| Contract | Where it is written |
|---|---|
| Public Rust API, stability and versioning | [Public API and compatibility](../integration/api-compatibility.md) |
| Type conversion rules | [Data model](data-model.md), [MIDI mapping](../reference/midi-mapping.md) |
| MIDI octave conventions | [MIDI conventions](../concepts/midi-conventions.md) |
| Error handling | [Error handling](../reference/error-handling.md) |
| What the library will not do at the MIDI boundary | [MIDI integration boundaries](../integration/midi-boundaries.md) |
| Feature flags | None exist; see [Public API and compatibility](../integration/api-compatibility.md#feature-flags) |
| C ABI | Not provided; see [Future FFI strategy](../integration/ffi.md) |

## Adapters, not shared types

Neither application's types appear in the library, and the library's
types need not appear in an application's public API. Where two models
meet, a small adapter in the application converts between them. For
Sonomorph this is one function from an `AbsolutePitch` to the `f32` the
engine takes ([Sonomorph integration](../integration/sonomorph.md)).

An adapter is preferred over a trait implemented across crates: it
keeps the coupling in one visible place, and it lets either side change
its representation without the other noticing.

## Threads

Every type in the library is `Send` and `Sync`, and none has interior
state. A value can be computed on a control thread and handed to an
audio thread through whatever channel the application uses.
[Realtime considerations](realtime.md) says which operations belong on
which side.
