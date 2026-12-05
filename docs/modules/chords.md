---
title: Chords
description: The planned chord module: structures, construction, symbols, inversion and identification.
status: planned
category: module
tags:
  - chords
  - module
---

# Chords

**Status: planned for phase 2. Nothing on this page is implemented.**
The crate has no `chord` module and no chord type.

Background: [Chord structures](../concepts/chord-structures.md). What
can be done today with intervals alone:
[Building chords](../guides/building-chords.md).

## Scope

| Capability | Status |
|---|---|
| Chord structure as a set of intervals above a root | Planned |
| Triads: major, minor, diminished, augmented, sus2, sus4 | Planned |
| Sevenths: dominant, major, minor, minor-major, half-diminished, diminished, augmented | Planned |
| Extensions: 9, maj9, m9, 11, maj11, 13, maj13 | Planned |
| Alterations: ♭5, ♯5, ♭9, ♯9, ♯11, ♭13 | Planned |
| Added tones, power chords, arbitrary structures | Planned |
| Inversions and slash chords | Planned |
| Construction from root and structure; chord tones | Planned |
| Parsing and formatting chord symbols | Planned |
| Identification from notes, with ranked candidates | Planned |
| Structural and enharmonic comparison; transposition | Planned |

## Design intent

These are decisions already taken, because the foundation was built to
support them. Names are indicative.

- **A structure is spelled intervals.** A chord quality is a small
  sorted set of `Interval` values above the root, not a set of pitch
  classes. That is what lets a diminished seventh on C contain B𝄫, and
  what distinguishes C6 from Am7/C.
- **Three separate facts.** A chord is a structure, a root (`NoteName`),
  and an optional bass (`NoteName`). Inversion changes the bass only.
  Octaves and doubling are not part of a chord: they belong to a
  [voicing](voicings.md).
- **No allocation in the value type.** A structure holds a bounded
  number of intervals inline, so a chord stays `Copy` and usable where a
  pitch is ([realtime considerations](../architecture/realtime.md)).
- **Data-driven qualities.** Named qualities are a table of structures
  with their symbols. Adding one is adding a row.
- **Identification returns candidates.** Never one answer: a ranked list
  of interpretations, each with its root, structure, bass, the notes it
  omits or adds, and a score. It runs on a control thread.

## Open questions

| Question | Options |
|---|---|
| Chord symbol dialect | One canonical output (`Cmaj7`) with a tolerant parser (`CM7`, `CΔ7`, `Cma7`), or configurable output |
| Omitted tones | Whether "no fifth" voicings are a structure or an identification concern |
| Ranking | Which criteria, and whether the caller can weight them |
| Capacity | The maximum number of tones a structure holds inline |

The grammar under consideration is on
[Supported chord symbols](../reference/chord-symbols.md).

## Depends on

`pitch` and `interval`, both implemented.
