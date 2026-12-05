---
title: Analysis
description: The planned analysis module: interpreting note collections, with ranked candidates and their reasoning.
status: planned
category: module
tags:
  - analysis
  - module
---

# Analysis

**Status: planned, growing with phases 2 to 5. Nothing on this page is
implemented.** The crate has no `analysis` module.

Analysis is the read-only side of the library: given notes, say what
they could be. What can be done today by hand:
[Analyzing chords](../guides/analyzing-chords.md).

## Scope

| Capability | Arrives with | Status |
|---|---|---|
| Pitch-class sets of note collections | Phase 2 | Planned |
| Interval patterns within a collection | Phase 2 | Planned |
| Chord identification | Phase 2 | Planned |
| Scale identification | Phase 2 | Planned |
| Spelling an interval from semitones, in context | Phase 2 | Planned |
| Tonal centre and key estimation | Phase 3 | Planned |
| Harmonic analysis of a progression | Phase 3 | Planned |
| Chord-scale relationships | Phase 3 | Planned |
| Voice-leading analysis | Phase 4 | Planned |
| Melodic contour | Phase 5 | Planned |

## Design intent

One contract holds for every analysis operation.

- **Candidates, not an answer.** A result is a list of interpretations
  in a defined order. An empty list means nothing fits; one entry means
  the input was unambiguous under the rules applied.
- **Each candidate explains itself.** It carries the facts it was
  derived from: which note was taken as the root, which notes were
  treated as omitted or added, which key it was read in.
- **Scores are comparable within one result only.** A score ranks the
  candidates of one call. It is not a probability, and the documentation
  will say what it is made of.
- **Deterministic order.** Equal scores are ordered by a documented
  tie-break, never by hash order or insertion accident.
- **Input is what the caller has.** Operations accept unspelled input
  (pitch classes, MIDI notes) as well as spelled input, because live
  input has no spelling. Spelled output is proposed by the analysis.
- **Control thread only.** Analysis searches and allocates
  ([realtime considerations](../architecture/realtime.md)).

## Why a separate module

Identification could live beside the thing it identifies: chord
identification in `chord`. It is kept apart because it has a different
shape: it searches, it allocates, it returns ranked lists, and it
depends on every other module. Keeping it at the top of the
[dependency graph](../architecture/dependency-graph.md) keeps the
modules below it small, total and allocation-free.

## Open questions

| Question | Options |
|---|---|
| Result type | One generic "ranked candidates" container, or a specific type per analysis |
| Context | How a known key or previous chord is passed in to narrow the candidates |
| Incremental use | Whether a live analyzer needs a stateful form that updates as notes arrive, or whether re-running on each change is fast enough |

## Depends on

Every other module.
