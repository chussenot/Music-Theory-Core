---
title: Development Roadmap
description: The phases of development, what each delivers, what it depends on, and when a phase counts as finished.
status: current
category: roadmap
tags:
  - roadmap
  - planning
---

# Development roadmap

The library is built in phases. Each phase delivers types that the next
one composes, so the order is a dependency order, not a priority list.
There are no dates: a phase is finished when its exit criteria hold.

For the state of individual capabilities, see
[Feature status](feature-status.md).

```mermaid
flowchart LR
    P0["0 Foundation"] --> P1["1 Primitives"]
    P1 --> P2["2 Chords and scales"]
    P2 --> P3["3 Keys and harmony"]
    P3 --> P4["4 Voicings"]
    P1 --> P5["5 Tunings and analysis"]
    P4 --> P5
    P2 --> P6["6 Integration"]
```

## Phase 0: foundation — done

| Deliverable | State |
|---|---|
| Crate, lint policy, minimum Rust version | Done |
| Test structure: unit, integration, property, documentation | Done |
| Benchmarks for the primitives | Done |
| Documentation site with checked examples | Done |
| Continuous integration: format, check, test, lint, MSRV, docs | Done |
| Architecture and integration documents | Done |

## Phase 1: primitives — mostly done

| Deliverable | State |
|---|---|
| Letters, accidentals, note names, spelled pitches | Done |
| Pitch classes and absolute pitches | Done |
| Intervals: construction, naming, arithmetic, inversion | Done |
| Spelling-preserving transposition | Done |
| Enharmonic comparison and respelling | Done |
| MIDI notes, octave conventions, pitch bend | Done |
| Frequency, cents, twelve-tone equal temperament | Done |
| Key-aware respelling of an unspelled pitch | Not started: needs keys (phase 3) |
| Optional `serde` support | Not started |
| `no_std` support | Not started |

**Exit criteria.** The three unfinished rows are resolved or explicitly
moved, and M Studio has replaced one of its private pitch tables with
the library ([integration plan](../integration/mstudio.md)). Use by a
real consumer is part of the criteria because an API nobody has called
has not been tested.

## Phase 2: chords and scales — next

Depends on phase 1 only.

| Deliverable | Notes |
|---|---|
| Chord quality as a set of intervals | [Design](../modules/chords.md) |
| Chord with root, tones, optional bass, inversion | Bass kept distinct from root |
| Chord symbol parsing and formatting | [Proposed grammar](../reference/chord-symbols.md) |
| Chord identification from notes | Returns ranked candidates, not one answer |
| Scale as an interval pattern; built-in definitions | [Proposed list](../reference/scales.md) |
| Modes by rotation; scale degrees | [Design](../modules/scales.md) |
| Scale identification from notes | |
| Pitch-class sets | Shared by both identifications |

**Decisions to settle first.** How chord tones are stored without
allocating (a fixed-capacity array is the working assumption); the
canonical chord symbol for each quality; the spelling of symmetric
scales.

**Exit criteria.** Every row in the two reference tables is implemented
and tested, including round trips of chord symbols; identification has
tests for ambiguous inputs (C6 against Am7); no allocation in
construction or transposition.

## Phase 3: keys, harmony and progressions

Depends on phase 2.

| Deliverable | Notes |
|---|---|
| Key: tonic and mode; key signatures | [Design](../modules/keys.md) |
| Relative and parallel keys; circle of fifths | |
| Key-aware spelling | Closes the phase 1 gap |
| Diatonic chords of a key | [Design](../modules/harmony.md) |
| Roman numerals: parse, format, realize in a key | |
| Harmonic function | Tonic, predominant, dominant |
| Secondary dominants, borrowed chords, tritone substitution | |
| Progressions; transposition; cadences | [Design](../modules/progressions.md) |

**Exit criteria.** A progression written in Roman numerals can be
realized in any of the thirty major and minor keys with correct
spelling, and analysed back to the same numerals.

## Phase 4: voicings and voice leading

Depends on phase 3 for context, phase 2 for content.

| Deliverable | Notes |
|---|---|
| Voicing as an ordered set of absolute pitches | [Design](../modules/voicings.md) |
| Close, open, drop-2, drop-3, rootless | |
| Register and span constraints | Explicit parameters, no hidden instrument model |
| Voice-leading distance and search | |
| Inversions as voicings | |

**Exit criteria.** Voicing search is deterministic (the same inputs
give the same voicing), bounded in time, and documented for cost.

## Phase 5: tunings and deeper analysis

| Deliverable | Notes |
|---|---|
| Just intonation, Pythagorean, meantone, well temperaments | Implementations of the existing `Tuning` trait |
| Tunings that depend on spelling | Needs a decision: see [Future research](research.md) |
| Key estimation from notes | |
| Chord-scale relationships | |
| Melodic contour, motifs, sequences | |

Tunings depend only on phase 1 and can be brought forward if Sonomorph
needs them earlier.

## Phase 6: integration and stabilization

| Deliverable | Notes |
|---|---|
| M Studio uses the library for all pitch logic | [Plan](../integration/mstudio.md) |
| Sonomorph adapter, on the consumer side | [Plan](../integration/sonomorph.md) |
| Decision on foreign-language bindings | [Options](../integration/ffi.md) |
| API review, then 1.0 | [Policy](../integration/api-compatibility.md) |
| Publication on crates.io | |

Integration starts as soon as phase 2 is usable; it is listed last
because it finishes last.

## How the roadmap changes

- A capability is marked implemented only when it has tests, public
  documentation and a checked example.
- A phase's scope is changed here, in the same change as the code that
  motivates it.
- Things decided against are recorded in
  [Future research](research.md) or [Technical debt](technical-debt.md)
  with the reason, not deleted.
