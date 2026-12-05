---
title: Pitch Classes
description: The twelve pitch classes, arithmetic modulo twelve, and when to use them instead of spelled names.
status: current
category: concept
tags:
  - pitch
  - pitch-class
  - concepts
---

# Pitch classes

A **pitch class** is what all the Cs have in common, or all the F♯s: a
tone with the octave removed. In the twelve-tone system there are twelve
of them, numbered from C.

| 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| C | C♯/D♭ | D | D♯/E♭ | E | F | F♯/G♭ | G | G♯/A♭ | A | A♯/B♭ | B |

A pitch class has no spelling either. Class 1 is C♯, D♭ and B𝄪 at once.

## Clock arithmetic

Pitch classes live on a circle of twelve. Going up twelve semitones
returns to the start, and going down from C arrives at B.

```rust
use music_theory_core::{NoteName, PitchClass};

fn main() {
    let c = NoteName::C.pitch_class();
    let b = NoteName::B.pitch_class();
    assert_eq!(c.transpose(12), c);
    assert_eq!(c.transpose(-1), b);
    assert_eq!(PitchClass::from_semitones(25).number(), 1);

    // Distance on the circle is measured upwards: 0 to 11.
    assert_eq!(b.semitones_up_to(c), 1);
    assert_eq!(c.semitones_up_to(b), 11);
}
```

## When to use them

Pitch classes are the right tool when the question is about sound and
the spelling is unknown or irrelevant:

- **Input from a keyboard.** A MIDI note has no spelling. Its pitch
  class is all that is known until a context names it.
- **Comparing collections.** Two chords have the same notes, whatever
  their spelling or voicing, if they have the same set of pitch classes.
- **Recognition.** Identifying a chord or a scale from played notes
  starts from pitch classes and proposes spellings afterwards.

They are the wrong tool for anything that will be read, or transposed
and then read: a chord built in pitch classes cannot say whether its
third is E♯ or F.

```rust
use music_theory_core::{Error, NoteName};

fn main() -> Result<(), Error> {
    // C# major and Db major: different spellings, the same three keys.
    let c_sharp_major: [NoteName; 3] = ["C#".parse()?, "E#".parse()?, "G#".parse()?];
    let d_flat_major: [NoteName; 3] = ["Db".parse()?, "F".parse()?, "Ab".parse()?];

    assert_ne!(c_sharp_major, d_flat_major);

    let classes = |chord: [NoteName; 3]| chord.map(NoteName::pitch_class);
    assert_eq!(classes(c_sharp_major), classes(d_flat_major));
    Ok(())
}
```

## Interval class

The same reduction applied to intervals gives the **interval class**:
the distance between two pitch classes, counted the short way round the
circle. It ranges from 0 to 6, and makes no difference between an
interval, its inversion and its compounds: a minor third, a major sixth
and a minor tenth are all class 3.

```rust
use music_theory_core::Interval;

fn main() {
    for interval in [Interval::MINOR_THIRD, Interval::MAJOR_SIXTH, Interval::MINOR_TENTH] {
        assert_eq!(interval.interval_class(), 3);
    }
    assert_eq!(Interval::AUGMENTED_FOURTH.interval_class(), 6);
}
```

## With an octave

A pitch class in an octave is an `AbsolutePitch`: a count of semitones
from C0. It is the unspelled counterpart of a `SpelledPitch`, and the
type that tunings and MIDI conversions work on.

!!! note "Twelve tones"
    `PitchClass` and `AbsolutePitch` are twelve-tone concepts. Systems
    that divide the octave differently will need their own pitch types;
    see [Temperaments](temperaments.md).

## Several at once

A `PitchClassSet` holds any of the twelve pitch classes: the notes of a
chord or a scale with octaves, spelling, order and doubling removed. It
is the form in which collections of notes are compared, and what chord
and scale identification work on.

```rust
use music_theory_core::{NoteName, PitchClassSet};

fn main() {
    let set = |names: &[NoteName]| -> PitchClassSet {
        names.iter().map(|name| name.pitch_class()).collect()
    };
    let c_major = set(&[NoteName::C, NoteName::E, NoteName::G]);
    let a_minor = set(&[NoteName::A, NoteName::C, NoteName::E]);

    // Two notes in common.
    assert_eq!((c_major & a_minor).len(), 2);
    // F major is C major moved up five semitones.
    assert_eq!(c_major.transpose(5), set(&[NoteName::F, NoteName::A, NoteName::C]));
    // Major and minor triads hold the same intervals: one minor third,
    // one major third, one fifth.
    assert_eq!(c_major.interval_vector(), a_minor.interval_vector());
}
```

Inversion and the normal and prime forms of set theory are not
implemented.
