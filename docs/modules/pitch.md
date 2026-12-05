---
title: Pitch
description: The pitch module: note letters, accidentals, note names, spelled pitches, pitch classes and absolute pitches.
status: current
category: module
tags:
  - pitch
  - module
---

# Pitch

**Status: implemented.** Module `music_theory_core::pitch`; its types
are also exported at the crate root.

The module models a pitch as written and as sounding, and keeps the two
apart. Background: [Musical pitch](../concepts/pitch.md),
[Notes and enharmonic spelling](../concepts/spelling.md).

## Types

| Type | What it is | Example |
|---|---|---|
| `NoteLetter` | One of the seven letters | `NoteLetter::C` |
| `Accidental` | A signed alteration in semitones | `Accidental::SHARP` |
| `NoteName` | Letter + accidental, no octave | `NoteName::C_SHARP` |
| `SpelledPitch` | Note name + octave | `"C#4".parse()` |
| `PitchClass` | One of the twelve tones, no octave, no spelling | `PitchClass::from_semitones(1)` |
| `AbsolutePitch` | A tone in an octave, no spelling | `AbsolutePitch::C4` |
| `PitchClassSet` | Any of the twelve tones together, as one `u16` | `PitchClassSet::EMPTY.with(class)` |
| `SpellingPreference` | `Sharps` or `Flats` | |

## Capabilities

| Capability | Where |
|---|---|
| Natural notes, sharps, flats, double and arbitrary accidentals | `Accidental::new`, the named constants |
| Parsing and formatting, ASCII and Unicode | `FromStr`, `Display` on each spelled type |
| Enharmonic equivalence | `is_enharmonic_with` on `NoteName` and `SpelledPitch` |
| Pitch classes and their arithmetic | `PitchClass::transpose`, `semitones_up_to` |
| Octave handling | `SpelledPitch::octave` (written), `AbsolutePitch::octave` (sounding) |
| Comparison and ordering | `Ord` on `SpelledPitch`, `AbsolutePitch`, `PitchClass` |
| Transposition by interval | `NoteName::transpose`, `SpelledPitch::transpose` |
| Transposition by semitones | `PitchClass::transpose`, `AbsolutePitch::transpose` |
| Spelling an unspelled pitch | `PitchClass::spell`, `AbsolutePitch::spell` |
| Simplifying a spelling | `NoteName::respell`, `SpelledPitch::respell` |
| The line of fifths | `NoteName::fifths`, `NoteName::from_fifths` |
| Sets of pitch classes: membership, union, intersection, difference, transposition, interval vector | `PitchClassSet` |

## Constructing

```rust
use music_theory_core::{Accidental, Error, NoteLetter, NoteName, SpelledPitch};

fn main() -> Result<(), Error> {
    // Parsed.
    let parsed: SpelledPitch = "Bb3".parse()?;
    // From parts.
    let built = SpelledPitch::new(NoteLetter::B, Accidental::FLAT, 3);
    // From a named constant.
    let named = NoteName::B_FLAT.in_octave(3);
    assert_eq!(parsed, built);
    assert_eq!(parsed, named);

    // Taken apart again.
    assert_eq!(parsed.letter(), NoteLetter::B);
    assert_eq!(parsed.accidental(), Accidental::FLAT);
    assert_eq!(parsed.octave(), 3);
    assert_eq!(parsed.name(), NoteName::B_FLAT);
    Ok(())
}
```

`NoteName` has constants for the seven naturals and their single sharps
and flats (`NoteName::C` to `NoteName::B_SHARP`). Anything else is built
with `NoteName::new` or parsed.

## Converting between the four pitch types

```rust
use music_theory_core::{AbsolutePitch, Error, SpelledPitch, SpellingPreference};

fn main() -> Result<(), Error> {
    let spelled: SpelledPitch = "Db4".parse()?;

    // Down: always succeeds, drops the spelling.
    let absolute: AbsolutePitch = spelled.to_absolute();
    assert_eq!(absolute.semitones_from_c0(), 49);
    assert_eq!(absolute.pitch_class().number(), 1);
    assert_eq!(spelled.pitch_class(), absolute.pitch_class());

    // Up: needs a preference.
    assert_eq!(absolute.spell(SpellingPreference::Flats)?, spelled);
    assert_eq!(absolute.spell(SpellingPreference::Sharps)?.to_string(), "C#4");
    Ok(())
}
```

`AbsolutePitch` also implements `From<SpelledPitch>`.

## Ordering

`SpelledPitch` orders by sound first, then by staff position, so that
the order is total and consistent with equality:

```rust
use music_theory_core::{Error, SpelledPitch};

fn main() -> Result<(), Error> {
    let mut pitches: Vec<SpelledPitch> = ["Db4", "C5", "C#4", "B#3", "C4"]
        .into_iter()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    pitches.sort();
    let sorted: Vec<String> = pitches.iter().map(ToString::to_string).collect();
    assert_eq!(sorted, ["B#3", "C4", "C#4", "Db4", "C5"]);
    Ok(())
}
```

`NoteName` has no order: without an octave, neither of two names is
higher.

## Pitch-class sets

A `PitchClassSet` is how collections of notes are compared: chords,
scales, the keys held down. It is built from pitch classes and behaves
as a set.

```rust
use music_theory_core::{NoteName, PitchClassSet};

fn main() {
    let held: PitchClassSet = [NoteName::G, NoteName::B, NoteName::D, NoteName::G]
        .iter()
        .map(|name| name.pitch_class())
        .collect();
    // Doubling disappears.
    assert_eq!(held.len(), 3);
    assert_eq!(held.to_string(), "{2, 7, 11}");

    let scale: PitchClassSet = [0, 2, 4, 5, 7, 9, 11]
        .iter()
        .map(|&semitones| music_theory_core::PitchClass::from_semitones(semitones))
        .collect();
    assert!(held.is_subset_of(scale));
    assert_eq!((scale - held).len(), 4);
    // The operators are those of sets: | union, & intersection, - difference, ! complement.
    assert_eq!(held | !held, PitchClassSet::CHROMATIC);
}
```

`Chord::pitch_class_set` and `Scale::pitch_class_set` give the set of a
chord or scale; `chord::identify` and `scale::identify` take one.

## Ranges and errors

| Operation | Fails when |
|---|---|
| Parsing | The text is not valid notation (`Error::Parse`) |
| `transpose` on spelled types | The result needs an octave or accidental outside `i8` |
| `AbsolutePitch::new`, `from_semitones_from_c0`, `transpose` | Outside −2048 to 2047 semitones from C0 |
| `AbsolutePitch::spell`, `SpelledPitch::respell` | The octave does not fit `i8` |
| `NoteName::from_fifths` | The position needs more accidentals than `i8` holds |

No music reaches these limits; they exist so that no input can cause a
panic or a silent wrap.

## Not in this module

- Frequencies: [Tuning](tuning.md).
- MIDI note numbers: [MIDI](midi.md).
- Spelling chosen by key: [`Key::spell`](keys.md#spelling-by-key). A
  chord or a scale spells its own notes: [Chords](chords.md),
  [Scales](scales.md).
- Microtonal accidentals (quarter tones): not modelled; see
  [Future research](../roadmap/research.md).
