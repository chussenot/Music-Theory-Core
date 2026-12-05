---
title: Keys
description: The planned key module: major and minor keys, signatures, the circle of fifths and tonal context.
status: planned
category: module
tags:
  - keys
  - module
---

# Keys

**Status: planned for phase 3. Nothing on this page is implemented.**
The crate has no `key` module.

## Scope

| Capability | Status |
|---|---|
| Major and minor keys | Planned |
| Key signatures: which notes are sharp or flat | Planned |
| Circle of fifths: neighbouring keys, distance between keys | Planned |
| Relative and parallel keys | Planned |
| Diatonic degrees of a key | Planned |
| Key transposition | Planned |
| Spelling a pitch class in the context of a key | Planned |
| Key identification from notes and chords | Planned, in [Analysis](analysis.md) |

## What exists today

One piece of the foundation is already in place: the line of fifths.
A key signature is a window of seven adjacent names on it, and
`NoteName::fifths` gives each name's position.

```rust
use music_theory_core::{Error, Interval, NoteName};

fn main() -> Result<(), Error> {
    // The tonic of a major key sits one place from the left edge of its
    // seven-note window on the line of fifths, so its position is also
    // its signature: positive for sharps, negative for flats.
    assert_eq!(NoteName::C.fifths(), 0);       // no sharps or flats
    assert_eq!(NoteName::D.fifths(), 2);       // two sharps
    assert_eq!(NoteName::E_FLAT.fifths(), -3); // three flats

    // The relative minor is a minor third below the major tonic.
    let relative_minor = NoteName::E_FLAT.transpose(-Interval::MINOR_THIRD)?;
    assert_eq!(relative_minor, NoteName::C);

    // The next key round the circle is a fifth up.
    assert_eq!(NoteName::D.transpose(Interval::PERFECT_FIFTH)?, NoteName::A);
    Ok(())
}
```

That arithmetic is correct today; what is missing is the type that names
it and the operations around it.

## Design intent

- **A key is a tonic and a mode**: a `NoteName` and major or minor to
  begin with, extended to the diatonic modes.
- **Signatures come from the line of fifths**, not from a table.
- **A key is the spelling context.** The operation the rest of the
  library is waiting for is "spell this pitch class in this key", which
  replaces the context-free `SpellingPreference` wherever a key is
  known: MIDI input in particular.
- **Enharmonic keys stay distinct.** F♯ major and G♭ major are different
  keys with the same sound, as their tonics are different names.

## Open questions

| Question | Options |
|---|---|
| Theoretical keys | Whether keys needing double sharps in the signature (G♯ major) are representable or refused |
| Minor variants | Whether a minor key carries its harmonic and melodic alterations, or the scale module does |
| Chromatic notes | The rule for spelling a note outside the key: by direction, by the nearest diatonic neighbour, or by chord |

## Depends on

`pitch`, `interval` (implemented) and [`scale`](scales.md) (planned).
