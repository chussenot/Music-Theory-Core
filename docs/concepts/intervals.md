---
title: Intervals
description: What an interval is, why it takes two numbers to describe one, and how quality, inversion and compound intervals follow.
status: current
category: concept
tags:
  - intervals
  - concepts
---

# Intervals

An interval is the distance between two notes. The distance has two
independent measurements, and both are needed.

## Two measurements

- The **diatonic steps**: how many letters apart the notes are. C to E
  spans three letters (C, D, E), which is two steps, and is called a
  *third*. The interval **number** is the steps plus one.
- The **semitones**: how many keys apart they are.

The number alone does not fix the semitones (C–E is a third of four
semitones, C–E♭ a third of three), and the semitones do not fix the
number:

| From C to | Steps | Semitones | Name |
|---|---|---|---|
| D♯ | 1 | 3 | Augmented second |
| E♭ | 2 | 3 | Minor third |
| F♯ | 3 | 6 | Augmented fourth |
| G♭ | 4 | 6 | Diminished fifth |

The library stores exactly these two numbers. An interval is not an
integer of semitones, because that would erase the difference between
the rows above, and with it the ability to transpose a note to the
right letter.

## Quality

The **quality** says how the semitones compare with a reference. The
reference is the major scale: the interval from its tonic up to each
degree.

- The unison, fourth, fifth and octave of the major scale are
  **perfect**. A semitone wider is **augmented**, a semitone narrower
  **diminished**.
- The second, third, sixth and seventh of the major scale are **major**.
  A semitone narrower is **minor**; narrower still, **diminished**. A
  semitone wider than major is **augmented**.

```text
perfect kind:   … diminished ← PERFECT → augmented …
major kind:     … diminished ← minor ← MAJOR → augmented …
```

There is no "perfect third" and no "major fifth", and the library
refuses to build one. Qualities repeat beyond one step: doubly
augmented, doubly diminished, and so on, written `AA4`, `dd7`.

```rust
use music_theory_core::{Error, Interval, IntervalQuality};

fn main() -> Result<(), Error> {
    let third = Interval::new(IntervalQuality::Minor, 3)?;
    assert_eq!((third.steps(), third.semitones()), (2, 3));

    assert!(Interval::new(IntervalQuality::Perfect, 3).is_err());
    assert!(Interval::new(IntervalQuality::Major, 5).is_err());

    // From C to F double sharp: a doubly augmented fourth.
    let wide = Interval::from_steps_and_semitones(3, 7)?;
    assert_eq!(wide.quality(), IntervalQuality::Augmented(2));
    assert_eq!(wide.to_string(), "AA4");
    Ok(())
}
```

## Direction

An interval goes up or down. In the library the sign of the two numbers
is the direction: a descending minor third is −2 steps and −3 semitones,
and negating an interval turns it around. Quality and number do not
depend on direction.

```rust
use music_theory_core::{Direction, Error, Interval, SpelledPitch};

fn main() -> Result<(), Error> {
    let c4: SpelledPitch = "C4".parse()?;
    let down = -Interval::MINOR_THIRD;
    assert_eq!(down.direction(), Direction::Descending);
    assert_eq!(c4.transpose(down)?.to_string(), "A3");
    assert_eq!(down.to_string(), "-m3");
    Ok(())
}
```

## Compound intervals

An interval wider than an octave is **compound**: a ninth is an octave
and a second, an eleventh an octave and a fourth, a thirteenth an octave
and a sixth. Reducing a compound interval removes the octaves and keeps
the quality.

These matter for chords: the "9", "11" and "13" of chord symbols are
compound intervals above the root, and "♯11" is an augmented eleventh.

## Inversion

Inverting an interval moves its lower note up an octave. What remains is
the rest of the octave, and the rules are regular:

- The numbers add up to nine: a third inverts to a sixth.
- Major becomes minor, augmented becomes diminished, and perfect stays
  perfect.

```rust
use music_theory_core::Interval;

fn main() {
    assert_eq!(Interval::MAJOR_THIRD.invert(), Interval::MINOR_SIXTH);
    assert_eq!(Interval::PERFECT_FOURTH.invert(), Interval::PERFECT_FIFTH);
    assert_eq!(Interval::AUGMENTED_FOURTH.invert(), Interval::DIMINISHED_FIFTH);
    // An interval and its inversion fill the octave.
    assert_eq!(
        Interval::MINOR_SEVENTH + Interval::MINOR_SEVENTH.invert(),
        Interval::PERFECT_OCTAVE
    );
}
```

## Intervals add up

Because an interval is a pair of numbers, stacking two intervals is
adding the pairs:

```rust
use music_theory_core::Interval;

fn main() {
    // The four triads are the four ways to stack two thirds.
    let (major, minor) = (Interval::MAJOR_THIRD, Interval::MINOR_THIRD);
    assert_eq!(major + minor, Interval::PERFECT_FIFTH);     // major triad
    assert_eq!(minor + major, Interval::PERFECT_FIFTH);     // minor triad
    assert_eq!(minor + minor, Interval::DIMINISHED_FIFTH);  // diminished triad
    assert_eq!(major + major, Interval::AUGMENTED_FIFTH);   // augmented triad
}
```

The spelling takes care of itself: two major thirds make an augmented
fifth, not a minor sixth, because the steps add up to four.

## The tritone, and the edge of the model

Six semitones, half an octave, is the **tritone**. It has two common
spellings, the augmented fourth and the diminished fifth, which are each
other's inversions. `is_tritone` answers for the sound; the two remain
different intervals.

One interval has no clean name: a unison that goes *down* in pitch, such
as C♯ to C. There is no such thing as a diminished unison, since a
distance cannot be less than nothing. The library treats it as what it
is, a descending augmented unison (`-A1`).

## Classifying intervals

| Question | Method | Ignores |
|---|---|---|
| How does it sound, at its simplest? | `interval_class` (0 to 6) | Spelling, direction, octaves, inversion |
| Is it traditionally consonant? | `consonance` | Direction, octaves |
| Is it a tritone? | `is_tritone` | Spelling, direction, octaves |

`consonance` goes by the spelling, as counterpoint does: an augmented
second is a dissonance although it sounds like a minor third. The
perfect fourth is reported as a perfect consonance, its acoustic class;
whether a particular fourth must be treated as a dissonance depends on
the voices around it. The [voicing](../modules/voicings.md) module
places the voices; it does not judge fourths.
