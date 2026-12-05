---
title: Feature Status
description: Every capability in the library's scope, marked as implemented, planned or deferred.
status: current
category: roadmap
tags:
  - roadmap
  - status
---

# Feature status

Three states are used:

| State | Meaning |
|---|---|
| **Implemented** | In the crate, tested, documented, with a checked example |
| **Planned** | Assigned to a phase of the [roadmap](roadmap.md); no code exists |
| **Deferred** | In scope, but not assigned to a phase; see the reason |

Nothing is "partly implemented": a capability with missing pieces is
split into rows.

## Pitch

| Capability | State | Where |
|---|---|---|
| Note letters and accidentals, any number of sharps or flats | Implemented | `NoteLetter`, `Accidental` |
| Note names; parsing and formatting, ASCII and Unicode | Implemented | `NoteName` |
| Spelled pitches with octave | Implemented | `SpelledPitch` |
| The nearest pitch of a class, or within a set; the next at or above | Implemented | `AbsolutePitch::nearest_in`, `at_or_above` |
| Pitch classes, with arithmetic modulo 12 | Implemented | `PitchClass` |
| Absolute pitches without spelling | Implemented | `AbsolutePitch` |
| Enharmonic comparison | Implemented | `is_enharmonic_with` |
| Respelling with sharps or flats | Implemented | `respell`, `spell` |
| Line-of-fifths position | Implemented | `NoteName::fifths` |
| Spelling chosen by key | Implemented | `Key::spell`, `Key::spell_pitch` |
| Spelling chosen by melodic direction | Deferred | Needs melodic context; phase 5b at the earliest |
| Other naming systems (solfège, German) | Deferred | No consumer needs them |
| Microtonal accidentals | Deferred | [Research](research.md) |

## Intervals

| Capability | State | Where |
|---|---|---|
| Quality and number, simple and compound | Implemented | `Interval`, `IntervalQuality` |
| Ascending and descending intervals | Implemented | Signed `Interval`, `Direction` |
| Interval between two spelled pitches or names | Implemented | `interval_to` |
| Transposition preserving spelling | Implemented | `transpose` |
| Transposition by semitones, unspelled | Implemented | `AbsolutePitch::transpose`, `PitchClass` arithmetic |
| Inversion, simple form, addition, subtraction | Implemented | `invert`, `simple`, `+`, `-` |
| Consonance classification | Implemented | `Interval::consonance` |
| Parsing and formatting of short names | Implemented | `FromStr`, `Display` |
| Interval class | Implemented | `Interval::interval_class`, `PitchClassSet::interval_vector` |
| Long names ("minor third") | Deferred | A presentation concern; arguably an application's |
| Pure intervals and commas in cents; ratio to cents | Implemented | `tuning::Cents` |
| Frequency of a fractional pitch | Implemented | `TwelveToneEqualTemperament::frequency_at` |

## MIDI

| Capability | State | Where |
|---|---|---|
| Note numbers, validated | Implemented | `midi::MidiNote` |
| Configurable octave convention | Implemented | `midi::OctaveConvention` |
| Note number to and from pitches | Implemented | `from_pitch`, `to_pitch`, `to_spelled` |
| Pitch bend values, data bytes, cents | Implemented | `midi::PitchBend`, `PitchBendRange` |
| Note and bend for an arbitrary frequency | Implemented by composition | [Guide](../guides/midi-interoperability.md#a-pitch-between-the-keys) |
| MIDI Tuning Standard messages | Deferred | No consumer needs them |
| MIDI 2.0 pitch (7.9 fixed point) | Deferred | The same |
| Message parsing, device I/O, files | Out of scope | [MIDI boundaries](../integration/midi-boundaries.md) |

## Tuning

| Capability | State | Where |
|---|---|---|
| Frequencies and cents | Implemented | `tuning::Frequency`, `Cents` |
| Twelve-tone equal temperament, any reference | Implemented | `tuning::TwelveToneEqualTemperament` |
| Nearest pitch to a frequency, with deviation | Implemented | `nearest_pitch` |
| An interface for other tunings | Implemented | `tuning::Tuning` |
| Pythagorean, quarter-comma meantone, Werckmeister III, Kirnberger III, Vallotti on twelve keys | Implemented | `tuning::KeyboardTuning` |
| A just scale on any tonic | Implemented | `KeyboardTuning::just`, `transposed_to` |
| Any twelve-note tuning, from its fifths or its notes | Implemented | `from_circle_of_fifths`, `from_cents` |
| Tunings that tell G♯ from A♭: Pythagorean, any meantone | Implemented | `tuning::RegularTuning`, `SpelledTuning` |
| Adaptive just intonation | Deferred | A performance practice, not a table |
| Equal divisions other than twelve | Deferred | Needs a pitch type that is not twelve-tone |
| Scala file import | Deferred | The same, plus file parsing |
| Stretched (inharmonic) tuning | Deferred | Instrument-specific |

## Chords

| Capability | State |
|---|---|
| Chord qualities, triads to thirteenths; 33 built in | Implemented |
| Alterations, added and omitted tones, custom qualities from intervals | Implemented |
| Root, bass, slash chords, inversions | Implemented |
| Chord symbols: parse and format | Implemented ([grammar](../reference/chord-symbols.md)) |
| Transposition; structural and enharmonic comparison | Implemented |
| Identification from notes, complete chords | Implemented |
| Identification ranked and spelled by key | Implemented: `harmony::identify` |
| Identification with the fifth left out (C7 without its fifth) | Implemented: `chord::identify_partial` |
| Identification with the root or third left out, or with added tones | Planned |
| Identification ranked by neighbouring chords | Planned |
| The `alt` symbol | Deferred: it names a family of chords, not one |
| Polychords, clusters | Deferred |

Quartal and other unnamed structures can be built with
`ChordQuality::new`; they have a symbol but are not found by
identification.

## Scales and keys

| Capability | State |
|---|---|
| Scale patterns; 23 built in; custom patterns | Implemented ([list](../reference/scales.md)) |
| Modes by rotation, parent scales | Implemented |
| Degrees, membership, pitches by scale step | Implemented |
| Scale identification | Implemented |
| A descending form distinct from the ascending one (melodic minor) | Deferred |
| Major and minor keys on any tonic; key signatures | Implemented |
| Relative, parallel and neighbouring keys; distance on the circle of fifths | Implemented |
| Scale degrees relative to a key | Implemented: `key::Degree` |
| Keys in the other diatonic modes | Deferred |
| Non-octave and microtonal scales | Deferred |

## Harmony and progressions

| Capability | State |
|---|---|
| Diatonic chords of any scale, triads to thirteenths | Implemented |
| Roman numerals: parse, format, realize in a key, read back | Implemented ([notation](../reference/roman-numerals.md)) |
| Applied chords (`V7/ii`), one level | Implemented |
| Harmonic function, three functions | Implemented, from the degree of the root |
| Borrowed chords, secondary dominants and leading-tone chords, tritone substitution | Implemented |
| Analysis of a chord in a key, with ranked readings | Implemented |
| Progressions in Roman numerals; realization and transposition | Implemented |
| Cadences: authentic, plagal, half, deceptive | Implemented, from pairs of chords |
| Inversions in Roman numerals (figured bass) | Deferred |
| Durations, bars and metre in a progression | Deferred |
| The scales that go with a chord, with avoid notes | Implemented: `harmony::scales_for` |
| Other substitution rules; pivot chords | Planned |
| Generation and variation of progressions | Planned |
| Augmented sixth chords as named chords | Deferred |
| Modulation detection | Deferred |

## Voicings

| Capability | State |
|---|---|
| A voicing: pitches in octaves, up to twelve voices | Implemented: `voicing::Voicing` |
| Close, stacked, open and rootless positions of a chord | Implemented |
| Drops and rotations (inversions) | Implemented |
| Search under constraints: voices, range, gaps, span, bass, optional tones | Implemented: `voicing::Search`, bounded by a limit and a budget |
| Voice-leading distance, with voices that split and merge | Implemented: `Voicing::leading_to` |
| The closest voicing to a given one | Implemented: `Search::leading_from` |
| Parallel fifths, octaves, unisons; overlap | Implemented: `voicing::check` |
| Voice crossing; named voices | Deferred: a voicing is sorted |
| Direct fifths and octaves | Planned |
| Least movement over a whole progression | Planned |
| Ranking voicings by quality | Planned |
| Bass lines and arpeggio structures | Planned |
| Instrument models (guitar fretboard, hand span) | Deferred |

## Analysis

| Capability | State |
|---|---|
| Interval analysis between pitches | Implemented |
| Pitch-class sets, interval vector | Implemented |
| Chord and scale identification | Implemented; see the sections above |
| Harmonic analysis of a chord in a key | Implemented: `harmony::analyze` |
| Harmonic analysis that follows a progression through changes of key | Planned |
| Normal form, prime form | Deferred |
| Key estimation from a distribution of notes | Implemented: `key::estimate` |
| Key estimation that follows a passage; modulation | Planned |
| Melodic contour and motifs | Planned, phase 5b |

## Crate-level

| Capability | State |
|---|---|
| No runtime dependencies | Implemented |
| No `unsafe` | Implemented, enforced by lint |
| Allocation-free operations on value types | Implemented, enforced by `tests/allocation.rs` |
| `serde` feature | Deferred: no consumer serializes a music type |
| `no_std` | Planned, phase 1 remainder |
| Publication on crates.io | Planned, phase 6 |
| Bindings for other languages | Deferred ([FFI](../integration/ffi.md)) |
