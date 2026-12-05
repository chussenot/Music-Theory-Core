---
title: Scales
description: The planned scale module: definitions, degrees, modes and scale identification.
status: planned
category: module
tags:
  - scales
  - modes
  - module
---

# Scales

**Status: planned for phase 2. Nothing on this page is implemented.**
The crate has no `scale` module and no scale type.

Background: [Scale structures](../concepts/scale-structures.md). What
can be done today with intervals alone:
[Working with scales](../guides/working-with-scales.md).

## Scope

| Capability | Status |
|---|---|
| Scale definition as an interval pattern above a tonic | Planned |
| Major and the three minors; the seven diatonic modes | Planned |
| Pentatonic, blues, whole tone, diminished, chromatic | Planned |
| Other common synthetic scales | Planned |
| Construction from tonic and definition; notes, degrees, intervals | Planned |
| Ascending and descending forms | Planned |
| Modes and parent scales | Planned |
| Identification from pitches, with ranked candidates | Planned |
| Structural comparison; transposition | Planned |

## Design intent

- **A definition is data.** A scale definition is a name and a list of
  spelled intervals above the tonic, optionally a second list for the
  descending form. No tonic-by-tonic table exists anywhere.
- **Definition and scale are different types.** "Dorian" is a
  definition; "D Dorian" is a scale, a definition placed on a
  `NoteName`.
- **Degrees are addressable.** Asking for degree 5, or the degree a
  given note falls on, is the operation chords and Roman numerals build
  on. Degrees beyond the first octave continue upward, which is the
  lookup a pad or step sequencer needs.
- **Modes are computed.** A mode is a rotation of its parent
  ([concept](../concepts/scale-structures.md#modes-are-rotations)), so
  mode and parent relations come from arithmetic, not from a list.
- **Callers can define their own.** A custom definition is a first-class
  value built from intervals.

## Open questions

| Question | Options |
|---|---|
| Spelling of non-heptatonic scales | A documented convention per scale ([why](../concepts/scale-structures.md#scales-that-do-not-fit-seven-letters)) |
| Storage | A fixed-capacity inline list (keeps `Copy`), or static slices for built-ins plus an owned form for custom scales |
| Identification ranking | Fewest extra notes, most common scale first, or caller-weighted |

The list under consideration is on
[Supported scales](../reference/scales.md).

## Depends on

`pitch` and `interval`, both implemented.
