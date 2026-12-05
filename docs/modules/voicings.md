---
title: Voicings
description: The planned voicing module: placing chord tones in registers, voice ranges, voice leading and motion checks.
status: planned
category: module
tags:
  - voicings
  - voice-leading
  - module
---

# Voicings

**Status: planned for phase 4. Nothing on this page is implemented.**
The crate has no `voicing` module.

What can be done today with pitches and intervals alone:
[Working with voicings](../guides/working-with-voicings.md).

## Scope

| Capability | Status |
|---|---|
| A voicing: chord tones placed in specific octaves | Planned |
| Inversions; closed and open position; drop voicings | Planned |
| Spacing constraints between adjacent voices | Planned |
| Voice ranges and preferred registers | Planned |
| Bass note selection | Planned |
| Assignment of tones to voices | Planned |
| Voice-leading distance between two voicings | Planned |
| Minimal-motion transitions | Planned |
| Candidate voicing generation under constraints | Planned |
| Parallel motion, voice crossing and overlap detection | Planned |
| Bass lines and arpeggio structures | Planned |

## Design intent

- **A voicing is pitches, not a chord.** It is an ordered list of
  `SpelledPitch` values, lowest first. Octave, doubling and omission
  live here and nowhere else.
- **Constraints are the caller's.** Range per voice, number of voices,
  maximum gap between neighbours, preferred register, and the smallest
  and largest movement allowed are parameters. Nothing is assumed about
  the instrument: no hand span, no keyboard.
- **Generation returns candidates, in order.** The best voicing depends
  on what comes before and after; the caller gets a ranked list with the
  cost of each.
- **Checks are separate from generation.** Parallel fifths and octaves,
  crossing and overlap are reported as findings on a pair of voicings.
  Whether they are errors is a matter of style, which the caller
  decides.
- **Voice-leading distance is defined precisely**: the sum of absolute
  semitone movements under a stated assignment of voices, with the
  assignment returned.

## Realtime

Voicing generation is a search and allocates its results. It runs on a
control thread; the voicing it produces is plain data that an engine can
play ([realtime considerations](../architecture/realtime.md)).

## Open questions

| Question | Options |
|---|---|
| Search strategy | Exhaustive within the ranges (small for four voices), or bounded best-first |
| Cost function | Fixed, or a set of weighted terms the caller tunes |
| Storage | Inline capacity for a typical number of voices, or always owned |

## Depends on

`pitch` (implemented) and [`chord`](chords.md) (planned).
