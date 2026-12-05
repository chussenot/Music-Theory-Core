---
title: Progressions
description: The planned progression module: chord sequences with durations, cadences, transposition and rule-driven variation.
status: planned
category: module
tags:
  - progressions
  - harmony
  - module
---

# Progressions

**Status: planned for phase 3. Nothing on this page is implemented.**
The crate has no `progression` module.

What can be done today with intervals alone:
[Building progressions](../guides/building-progressions.md).

## Scope

| Capability | Status |
|---|---|
| A progression as a sequence of chords | Planned |
| A progression as a sequence of Roman numerals in a key | Planned |
| Duration and position of each chord | Planned |
| Generation of diatonic progressions | Planned |
| Transposition | Planned |
| Functional analysis of a whole progression | Planned |
| Cadence identification | Planned |
| Substitution suggestions and variations | Planned |
| Compatibility evaluation between successive chords | Planned |

## Design intent

- **Two forms, convertible.** A progression exists as concrete chords
  (C G Am F) and as Roman numerals in a key (I V vi IV in C). The second
  is the key-independent form: transposing is changing the key.
- **Time is musical, not physical.** Durations are in beats or bars as
  exact rational values. Tempo, sample positions and clocks belong to
  the application. This is the first module to need a duration type, and
  it will be introduced then and no earlier.
- **Generation is deterministic.** Given the same key, rules and seed
  material, the same progression comes out. Where a choice exists, all
  candidates are returned in a defined order for the caller to pick
  from; the library does not draw random numbers.
- **No machine learning.** Generation and variation are rule-driven.
- **Cadences are recognised patterns** of function and degree
  (authentic, plagal, half, deceptive), reported with their position.

## Open questions

| Question | Options |
|---|---|
| Duration representation | A rational number of whole notes, or beats within a stated metre |
| Metre | Whether a progression knows its time signature, or only durations |
| Ownership | A progression is variable-length, so it owns a `Vec`; whether a borrowed, slice-based view is also needed |

## Depends on

[`harmony`](harmony.md), planned.
