---
title: Design Principles
description: The rules the library's design follows, and what each one rules out.
status: current
category: architecture
tags:
  - architecture
  - principles
---

# Design principles

Each principle is stated with what it forbids, because that is what
makes it checkable in review.

## 1. The musical domain is independent

The crate depends on no audio backend, MIDI implementation, plugin host,
or sibling project. Its runtime dependency list is empty.

*Rules out:* a `cpal`, `midir`, ALSA, JACK or PipeWire dependency;
importing a type from M Studio or Sonomorph; a feature flag that pulls
one in.

## 2. Notation, keys and sound are different things

`C#4` and `Db4` are different notes. They are the same key on a
keyboard, and in equal temperament the same frequency. The types keep
the three apart ([system architecture](overview.md#three-layers-inside)):

- Spelled types never compare equal across spellings. Equality is
  spelling; sounding alike is `is_enharmonic_with`.
- No pitch type stores a MIDI number or a frequency.
- An interval is not a count of semitones: an augmented fourth and a
  diminished fifth are different values.

*Rules out:* representing a note as an integer; a `PartialEq` that
treats enharmonics as equal; a `frequency()` method on a pitch.

## 3. No hidden convention

Every convention that could reasonably differ is a parameter:

| Convention | How the caller states it |
|---|---|
| Which octave middle C is labelled with | `midi::OctaveConvention` |
| The reference frequency | `tuning::TwelveToneEqualTemperament::new`, or the named `A440` |
| How to spell a black key | `SpellingPreference` |
| Which way an interval goes | The sign of the `Interval` |
| What a pitch bend means | `midi::PitchBendRange` |
| How a frequency rounds to a pitch | Documented on `nearest_pitch`: ties go up |

There is no `Default` for a tuning, an octave convention or a spelling
preference. The one fixed convention is internal and documented: octave
numbers are those of scientific pitch notation.

*Rules out:* global or thread-local settings; `Default` impls that
encode a musical assumption; a conversion that guesses.

## 4. Deterministic

The same call with the same arguments gives the same result, on every
run and every platform the crate is tested on. Nothing reads the clock,
the environment, or a random source.

Floating-point arithmetic appears only in the `tuning` module and in
pitch bend conversion; the pitch and interval model is integer
arithmetic.

*Rules out:* iteration over hash maps in results; randomized
tie-breaking; results that depend on locale.

## 5. Safe to use from realtime code

The library is not a realtime engine, but an engine must be able to hold
and transform its values on an audio thread. Pitch and interval types
are `Copy`, a few bytes wide, and their operations neither allocate nor
lock. Only parsing and error values allocate.
[Realtime considerations](realtime.md) lists which operations are safe
where.

*Rules out:* a `String` or `Vec` inside a pitch or interval; interior
mutability; lazy global tables.

## 6. Errors, not panics

Invalid input is a value of [`Error`](../reference/error-handling.md),
not a panic. Each type has a documented range and every operation either
stays inside it or reports leaving it.

The one exception is deliberate and documented: `Interval + Interval`
panics on overflow, as integer addition does, and has `checked_add`
beside it.

*Rules out:* `unwrap` on user input; silent wrapping or clamping of a
musical value.

## 7. Only what exists is claimed

A feature is documented as implemented when its behaviour is implemented
and tested. The crate exposes no type, trait method or enum variant for
a capability it does not have. A temperament is listed when its frequencies are
checked against a published table.

*Rules out:* stub modules; `todo!()` behind a public function; an enum
variant for a temperament with no conversion behind it.

## 8. Small API, explicit types

Operations are methods on the type they transform, constructors
validate, and generic programming is used only where two concrete types
genuinely share a behaviour. See
[API conventions](../reference/api-conventions.md).
