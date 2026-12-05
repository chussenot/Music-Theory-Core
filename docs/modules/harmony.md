---
title: Harmony
description: The planned harmony module: diatonic chords, harmonic functions, Roman numerals, borrowed chords and substitutions.
status: planned
category: module
tags:
  - harmony
  - module
---

# Harmony

**Status: planned for phase 3. Nothing on this page is implemented.**
The crate has no `harmony` module.

This is the module M Studio's harmony workbench will lean on most
([M Studio integration](../integration/mstudio.md)).

## Scope

| Capability | Status |
|---|---|
| Diatonic triads and seventh chords of a key | Planned |
| Harmonic functions: tonic, predominant, dominant | Planned |
| Roman numeral analysis, in major and minor | Planned |
| Secondary dominants | Planned |
| Borrowed chords and modal interchange | Planned |
| Chord-scale compatibility | Planned |
| Common-tone analysis and pivot chords | Planned |
| Chord substitution candidates | Planned |
| Tension and resolution descriptors | Planned |

## Design intent

- **Rules are explicit and named.** A substitution is produced by a
  stated rule (tritone substitution, relative substitution, secondary
  dominant), and the result says which rule produced it. Nothing is a
  lookup table of "progressions that sound good".
- **Explanations are part of the result.** An analysis returns the
  Roman numeral, the function, and why: which key it was read in, which
  degree the root is, what was borrowed from where.
- **A Roman numeral is a value.** Degree, quality, inversion and applied
  target (as in V/V) are fields, with parsing and formatting, so
  progressions can be stored and transposed in that form.
- **Major and minor are both first-class**, including the variable sixth
  and seventh degrees of minor.
- **Ambiguity is returned.** A chord that belongs to several keys, or
  can be read as several functions, yields several analyses, ranked.

## Open questions

| Question | Options |
|---|---|
| Roman numeral dialect | Case for quality (`ii`, `V`) with figures for inversion (`V6/5`), or a configurable style |
| Function model | Three functions, or a finer one that separates mediant and submediant behaviour |
| Tension descriptors | Which measurable properties (tritones present, distance on the line of fifths, tendency tones) are worth exposing |
| Style | Whether rules are grouped into selectable sets (common practice, jazz) |

## Depends on

[`chord`](chords.md), [`scale`](scales.md) and [`key`](keys.md), all
planned.
