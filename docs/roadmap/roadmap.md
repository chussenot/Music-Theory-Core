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
| Key-aware respelling of an unspelled pitch | Done in phase 3: `Key::spell_pitch` |
| Optional `serde` support | Not started |
| `no_std` support | Not started |

**Exit criteria.** The two unfinished rows are resolved or explicitly
moved, and M Studio has replaced one of its private pitch tables with
the library ([integration plan](../integration/mstudio.md)). Use by a
real consumer is part of the criteria because an API nobody has called
has not been tested.

## Phase 2: chords and scales — done

| Deliverable | State |
|---|---|
| Chord quality as a set of intervals | Done: [Chords](../modules/chords.md) |
| Chord with root, tones, optional bass, inversion | Done |
| Chord symbol parsing and formatting | Done: [grammar](../reference/chord-symbols.md) |
| Chord identification from notes | Done for complete chords; ranked candidates |
| Scale as an interval pattern; built-in definitions | Done: [list](../reference/scales.md) |
| Modes by rotation; scale degrees | Done: [Scales](../modules/scales.md) |
| Scale identification from notes | Done |
| Pitch-class sets | Done: `PitchClassSet` |

**Exit criteria, and how each was met.**

| Criterion | Evidence |
|---|---|
| Every row of the two reference tables is implemented and tested | `tests/chord.rs` and `tests/scale.rs` check each built-in quality and pattern against its notes |
| Chord symbols round-trip | Table tests, and a property test over generated qualities: every valid quality has a symbol that reads back as itself |
| Identification is tested on ambiguous input | C6 against Am7, the diminished seventh's four roots, the augmented triad's three |
| No allocation in construction or transposition | `tests/allocation.rs` runs them under a counting allocator |

**Decisions taken.** They are choices between defensible conventions,
and are the first things to revisit if a consumer disagrees:

| Question | Decision |
|---|---|
| Storage | Fixed arrays: 8 tones per chord, 12 notes per scale. No allocation, `Copy`. |
| What `C11` and `C13` contain | The complete stack of thirds. `C13` has seven tones, the 11th included; write `C9add13` for the common voicing. |
| Alterations | Literal: `C7b9` replaces the ninth if there is one, and adds a flat ninth if not. |
| Canonical symbol | One per quality, ASCII by default: `Cm7b5`, `Cmaj7`, `Cm(maj7)`, `Cdim7`. |
| Symmetric scales | Spelled with repeated letters where eight notes need them; documented per scale. |
| Melodic minor | The ascending form. Its descending form is the natural minor, which exists. |

**Carried over.** Identification of incomplete chords, and ranking by
musical context, moved to phase 3. Ranking by key was done there;
incomplete chords were not, and remain open.

## Phase 3: keys, harmony and progressions — done

| Deliverable | State |
|---|---|
| Key: tonic and mode; key signatures | Done: [Keys](../modules/keys.md) |
| Relative and parallel keys; circle of fifths | Done |
| Key-aware spelling | Done: `Key::spell`, `Key::spell_pitch` |
| Diatonic chords of a key | Done, for any scale: [Harmony](../modules/harmony.md) |
| Roman numerals: parse, format, realize in a key | Done: [notation](../reference/roman-numerals.md) |
| Harmonic function | Done: tonic, predominant, dominant |
| Secondary dominants, borrowed chords, tritone substitution | Done, as rules and as readings of `analyze` |
| Progressions; transposition; cadences | Done: [Progressions](../modules/progressions.md) |
| Chord identification ranked by key (from phase 2) | Done: `harmony::identify` |
| Chord identification with omitted tones (from phase 2) | Not done; still open |

**Exit criterion, and how it was met.** A progression written in Roman
numerals is realized in each of the thirty major and minor keys with
that key's spelling, and analysed back to the same numerals.
`tests/progression.rs` does this for thirteen progressions read back
directly and six with applied chords read back through `analyze`; a
property test does it for generated numerals in generated keys,
theoretical ones included.

**Decisions taken.** Each is a choice between conventions in real use:

| Question | Decision | Cost |
|---|---|---|
| What degrees are measured against | The major scale, in both modes: `bIII` in minor | Classical notation writes `III`; such text is read, as a different chord |
| Roman numeral dialect | Chord-symbol suffixes; case for the third | No figured bass: `I6` is an added sixth |
| Inversions in numerals | None; the realized chord takes a bass | A numeral alone cannot say "first inversion" |
| Minor keys | The scale is the natural minor; chords with the raised sixth or seventh are recognized as the key's own | |
| Theoretical keys | Representable, flagged by `is_conventional` | |
| Chromatic notes in a key | Named from five fifths below the tonic to six above | One name per key cannot suit every melodic line |
| Function model | Three functions, from the degree of the root; none for `bVII` | Coarse; ignores quality |
| Progression | Owns a `Vec` of numerals; no durations | Timing lives with the consumer for now |

**Moved out.** Durations, to whatever first needs them; voicings did
not. Generation and variation of progressions, pivot chords and
chord-scale compatibility, to phase 5.

## Phase 4: voicings and voice leading — done

| Deliverable | State |
|---|---|
| Voicing as an ordered set of pitches | Done: [Voicings](../modules/voicings.md) |
| Close, open, drop 2, drop 3, rootless | Done, with stacked position, drop 2 and 4, and any single drop |
| Register and span constraints | Done: explicit parameters of `Search`, no instrument model |
| Voice-leading distance and search | Done: `Voicing::leading_to`, `Search::leading_from` |
| Inversions as voicings | Done: the voicing of an inverted chord; `rotate_up`, `rotate_down` |
| Checks on a pair of voicings | Done for parallel fifths, octaves and unisons, and overlap |

**Exit criterion, and how it was met.** Voicing search is deterministic,
bounded in time, and documented for cost.

- *Deterministic.* The search visits pitches in a fixed order and stops
  on counts, never on a clock. `tests/voicing.rs` and a property test
  run each search twice and compare.
- *Bounded.* A limit caps the results and a budget caps the pitches
  tried; the result says whether the search was exhaustive. The default
  budget is spent in about a millisecond.
- *Documented for cost.* [Cost and bounds](../modules/voicings.md#cost-and-bounds)
  gives measured sizes and times, from benchmarks in the repository.

A property test checks every voicing found against the constraints of
its search, and counts the two-voice case independently.

**Decisions taken.**

| Question | Decision | Cost |
|---|---|---|
| Storage | Inline, twelve voices at most, `Copy` | 37 bytes whatever the number of voices |
| What a voice is | A position from the bottom: the voicing is sorted | Voice crossing cannot be represented |
| Search strategy | Exhaustive within the constraints, with a limit and a budget | No ranking by quality |
| Cost function | None for a single voicing. Between two: total semitones, then the largest movement | Not tunable |
| Distance between unequal voicings | Voices split and merge; least total movement without crossing | |
| What the positions contain | The tones of the chord, never more | A rootless voicing has a ninth only if the chord does |
| Checks | Reported as findings; the caller decides what is a fault | |

**Moved out.** Voicing a whole progression for least total movement,
direct fifths and octaves, bass lines and arpeggio structures: open,
recorded in [technical debt](technical-debt.md). Durations were not
needed here and stay deferred.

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
