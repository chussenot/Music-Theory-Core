---
title: API Review Before 1.0
description: What the two consumers do with pitch today, how the public API answers it, what was changed, and what stands between the library and 1.0.
status: current
category: integration
tags:
  - integration
  - api
  - review
---

# API review before 1.0

This is the review the [roadmap](../roadmap/roadmap.md) asks for in
phase 6. It was done by reading how M Studio and Sonomorph handle pitch
in their own code, and calling the library with what they use. Neither
repository was changed.

## The finding that matters most

**Neither consumer depends on the library.** Five phases are
implemented and no program calls them. Everything below is therefore a
review against what the consumers *would* call, not against use.

A 1.0 promises that the API will not break. That promise is cheap to
make and expensive to keep for an API nobody has used. The
recommendation of this review is to adopt first and stabilize second:
see [What stands before 1.0](#what-stands-before-10).

## What the consumers do today

### M Studio

| What it does | Where it lives | The library's answer |
|---|---|---|
| Nine scales as semitone tables, chosen by index | Rust, a constant table | `ScalePattern::from_name`; all nine present |
| A pad's step to a MIDI note, wrapping up an octave each time round the scale | Rust, `pitch_of` | `Scale::pitch_at`, then `MidiNote::from_pitch` |
| Note names, sharps only, for display | Rust, a table of twelve strings | `PitchClass::spell` |
| Pitch wheel to cents, a whole tone each way | Rust, one expression | `PitchBend::to_cents` |
| Chord symbols with a slash bass; thirteen qualities | Python, the composition script | `Chord` parses all thirteen |
| Chord tones in a range; voice leading to the nearest voicing | Python | `voicing::Search`, `leading_from` |
| The nearest pitch of a class; the next one above | Python | `AbsolutePitch::nearest_in`, `at_or_above` (added by this review) |
| A note moved into the key | Python | `AbsolutePitch::nearest_in` with the key's pitch classes |
| Keys as sets of pitch classes | Python | `Key::pitch_class_set` |

The richest theory in M Studio is not in Rust: it is in a Python script
that composes a piece. A Rust library does not reach it. That bears on
[bindings](ffi.md).

### Sonomorph

| What it does | Where it lives | The library's answer |
|---|---|---|
| A pitch as a fractional MIDI note number in `f32` | The engine's interface | `TwelveToneEqualTemperament::frequency_at` (added by this review) |
| MIDI note to frequency, equal temperament at 440 | C, in several places | `Tuning::frequency` |
| Frequency to the nearest MIDI note | C | `nearest_pitch` |
| Cents for tuning, detune, bend, vibrato | C | `Cents`, `Frequency::shifted_by` |
| Note names: scientific, and lowercase as in SFZ files | C, two parsers | `SpelledPitch` parses both |
| A key name to the accidental of each letter | C, the ABC reader | `Key`, `KeySignature::accidental_of` |
| Note lengths, ties, dynamics | C, the ABC reader | Out of scope: the library has no time |

Almost all of this is in C, on the far side of an interface that takes
a number. The library can serve the Rust side; it cannot replace the C
tables without a C interface.

Two defects were seen in passing. They are Sonomorph's to fix and are
recorded here only because the library has the right answer to compare
with (`tests/consumers.rs`):

- The ABC reader's key signatures are wrong for flat keys and for C
  sharp major: `K:Bb` is read as four sharps, and `K:C#` as none.
- A live note is released by comparing its `f32` pitch for equality, so
  a caller must pass back the very number it started the note with. A
  pitch that went through a conversion and back may not match.

## What this review changed

### Added, because a consumer needs it

```rust
use music_theory_core::key::Key;
use music_theory_core::tuning::TwelveToneEqualTemperament;
use music_theory_core::{AbsolutePitch, Error, PitchClass};

fn main() -> Result<(), Error> {
    // A fractional pitch, as an engine holds it: MIDI 60.5.
    let tuning = TwelveToneEqualTemperament::A440;
    let frequency = tuning.frequency_at(60.5 - 12.0)?;
    assert!((frequency.hertz() - 269.29).abs() < 0.01);

    // The next G at or above middle C.
    let g = PitchClass::from_semitones(7);
    let above = AbsolutePitch::C4.at_or_above(g).expect("in range");
    assert_eq!(AbsolutePitch::C4.semitones_to(above), 7);

    // B natural, moved into F major: B flat and C are equally near,
    // and the higher is taken.
    let key: Key = "F major".parse()?;
    let b3 = AbsolutePitch::C4.transpose(-1).expect("in range");
    assert_eq!(b3.nearest_in(key.pitch_class_set()), Some(AbsolutePitch::C4));
    Ok(())
}
```

`pentatonic` is also read as a name for the major pentatonic scale,
which is what M Studio calls it.

### Made safe to extend

A result type whose fields are public cannot gain a field without
breaking every program that builds or destructures it; an enum cannot
gain a variant without breaking every exhaustive `match`. Before 1.0
this costs nothing to fix; afterwards it costs a major version.

| Type | Now | Why |
|---|---|---|
| `harmony::Source`, `voicing::FindingKind`, `progression::CadenceKind` | `#[non_exhaustive]` | Each lists the cases the library recognizes today, and each has known additions: more sources of chords, more voice-leading checks, more cadences |
| `ChordMatch`, `PartialChordMatch`, `ScaleMatch`, `KeyEstimate`, `Analysis`, `ChordScale`, `Cadence`, `Found`, `Led` | `#[non_exhaustive]` | Results the library produces and the caller reads. A score or a confidence is a likely addition to several |
| `voicing::Finding` | Left as it was | Three fields that say everything about a finding; callers build one to compare with |
| `key::Mode`, `harmony::Function`, `voicing::RootlessForm`, and the pitch and interval enums | Left exhaustive, on purpose | Closed sets. Keys in the other modes, if they come, will be a new type and not new variants of `Mode` |

**This breaks** code that builds one of the result types with a struct
expression, or matches one of the three enums without a wildcard. No
consumer does, because no consumer exists.

### Checked and found sound

| Question | Result |
|---|---|
| Is every public type `Send + Sync`, and a plain value? | Yes: all but three are `Copy`. Now tested for every type (`tests/api.rs`) |
| Does every type have `Debug`, `Clone`, `PartialEq`? | Yes |
| Is the error usable with `?` and boxed errors? | Yes, tested |
| Does the crate package and build from its package? | Yes: `cargo package` builds the packaged crate |
| Runtime dependencies | None |
| Are conventions arguments and not settings? | Yes: octave convention, bend range, reference pitch, spelling preference |

## What was looked at and left

| Question | Decision | Reason |
|---|---|---|
| `serde` support | Not added | Neither consumer serializes a music type. Both store text or numbers, which `Display` and `FromStr` already give. Add it when a project file needs it |
| `f32` variants of the frequency functions | Not added | Sonomorph computes frequency in `f64` and narrows; the caller can do the same with `as f32` |
| Selecting a scale by a stable number | Not added | M Studio's mapping file picks a scale by its index in M Studio's own table. That order is M Studio's contract with its files; the adapter keeps the table of names |
| A fractional pitch type | Not added | `f64` semitones in, `Frequency` out covers the engine. A type would pull every operation into two versions |
| `no_std` | Not done | No consumer is `no_std`; see [technical debt](../roadmap/technical-debt.md) |
| ABC notation | Out of scope | It couples pitch to time; the library has none |

## What stands before 1.0

In order. Each is a decision or work outside this repository.

1. **One consumer adopts one thing.** The smallest real adoption is M
   Studio's pad mapping: replace `pitch_of` and the scale table with
   `Scale::pitch_at`. `tests/consumers.rs` already shows the two agree
   on every scale, root and step. Until something like this ships, the
   API is a proposal.
2. **Tag 0.1.0** on the default branch, so that the consumer pins a
   release and not a commit that happens to work. *Done: tag `0.1.0`.*
3. **Live with it for one cycle.** Collect what the adoption had to
   work around. Expect a 0.2 with small breaks.
4. **Then decide on crates.io.** Publishing is not reversible: a
   version can be yanked but never deleted, and the name is taken for
   good. For two private consumers a Git dependency is enough.
5. **Then 1.0.**

Publishing 1.0 now would be possible: every check passes. It is not
recommended, because the first adoption will find what review cannot.
