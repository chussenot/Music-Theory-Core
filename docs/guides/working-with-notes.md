---
title: Working with Notes
description: Creating, comparing, transposing and respelling notes, and measuring the intervals between them.
status: current
category: guide
tags:
  - guide
  - pitch
  - intervals
---

# Working with notes

## Pick the right type

| You have | Use |
|---|---|
| A note with an octave: "C♯4" | `SpelledPitch` |
| A note without one: "the key of B♭", "the root is F♯" | `NoteName` |
| A key from a keyboard, octave known, name unknown | `AbsolutePitch` (or `midi::MidiNote`) |
| A key with neither octave nor name | `PitchClass` |

When in doubt, prefer the spelled types. They can always be reduced to
the unspelled ones; the reverse needs a decision.

## Create notes

```rust
use music_theory_core::{Accidental, Error, NoteLetter, NoteName, SpelledPitch};

fn main() -> Result<(), Error> {
    // From text. ASCII and Unicode accidentals are both read.
    let a: SpelledPitch = "F#3".parse()?;
    let b: SpelledPitch = "F♯3".parse()?;
    assert_eq!(a, b);

    // From parts, when the values come from code rather than text.
    let c = SpelledPitch::new(NoteLetter::F, Accidental::SHARP, 3);
    assert_eq!(a, c);

    // From a name constant.
    assert_eq!(NoteName::F_SHARP.in_octave(3), a);

    // Unusual accidentals.
    let double_sharp: NoteName = "Fx".parse()?;          // also "F##"
    let triple_flat = NoteName::new(NoteLetter::B, Accidental::new(-3));
    assert_eq!(double_sharp.to_string(), "F##");
    assert_eq!(triple_flat.to_string(), "Bbbb");

    // Bad input is an error value.
    assert!("H4".parse::<SpelledPitch>().is_err());
    assert!("C".parse::<SpelledPitch>().is_err()); // no octave
    Ok(())
}
```

## Print notes

```rust
use music_theory_core::{Error, SpelledPitch};

fn main() -> Result<(), Error> {
    let pitch: SpelledPitch = "Bb3".parse()?;
    assert_eq!(format!("{pitch}"), "Bb3");       // ASCII
    assert_eq!(format!("{pitch:#}"), "B♭3");     // Unicode
    assert_eq!(format!("[{pitch:>5}]"), "[  Bb3]"); // width and alignment
    Ok(())
}
```

## Compare notes

Two questions, two operations:

```rust
use music_theory_core::{Error, SpelledPitch};

fn main() -> Result<(), Error> {
    let g_sharp: SpelledPitch = "G#4".parse()?;
    let a_flat: SpelledPitch = "Ab4".parse()?;

    // Are they the same note?
    assert!(g_sharp != a_flat);
    // Do they sound the same?
    assert!(g_sharp.is_enharmonic_with(a_flat));

    // Which is higher? By sound, then by staff position.
    let a: SpelledPitch = "A4".parse()?;
    assert!(g_sharp < a);
    assert!(g_sharp < a_flat);
    Ok(())
}
```

To find the lowest or highest of several notes, use the ordering:

```rust
use music_theory_core::{Error, SpelledPitch};

fn main() -> Result<(), Error> {
    let notes: Vec<SpelledPitch> = ["E4", "C3", "G5", "C4"]
        .into_iter()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let lowest = notes.iter().min().expect("not empty");
    let highest = notes.iter().max().expect("not empty");
    assert_eq!((lowest.to_string(), highest.to_string()), ("C3".into(), "G5".into()));
    Ok(())
}
```

## Transpose

Transpose by an **interval** to keep the spelling right:

```rust
use music_theory_core::{Error, Interval, SpelledPitch};

fn main() -> Result<(), Error> {
    let pitch: SpelledPitch = "F#4".parse()?;
    assert_eq!(pitch.transpose(Interval::MAJOR_THIRD)?.to_string(), "A#4");
    assert_eq!(pitch.transpose(Interval::PERFECT_OCTAVE)?.to_string(), "F#5");
    assert_eq!(pitch.transpose(-Interval::MINOR_SECOND)?.to_string(), "E#4");

    // A whole melody.
    let melody = ["E4", "D4", "C4", "D4", "E4"];
    let up_a_fourth: Vec<String> = melody
        .into_iter()
        .map(|name| {
            let pitch: SpelledPitch = name.parse()?;
            Ok(pitch.transpose(Interval::PERFECT_FOURTH)?.to_string())
        })
        .collect::<Result<_, Error>>()?;
    assert_eq!(up_a_fourth, ["A4", "G4", "F4", "G4", "A4"]);
    Ok(())
}
```

Transpose by **semitones** only when there is no spelling to keep:

```rust
use music_theory_core::{AbsolutePitch, Error, SpelledPitch, SpellingPreference};

fn main() -> Result<(), Error> {
    let pitch: SpelledPitch = "F#4".parse()?;
    let up_four: AbsolutePitch = pitch
        .to_absolute()
        .transpose(4)
        .expect("in range");
    // The name is now a choice.
    assert_eq!(up_four.spell(SpellingPreference::Sharps)?.to_string(), "A#4");
    assert_eq!(up_four.spell(SpellingPreference::Flats)?.to_string(), "Bb4");
    Ok(())
}
```

!!! tip "Which interval for *n* semitones?"
    If you only know a number of semitones, you do not yet know the
    interval: three semitones may be a minor third or an augmented
    second. Either get the interval from the musical context (a scale
    degree, a chord tone), or transpose the unspelled pitch and choose a
    spelling afterwards, as above.

## Measure the distance between notes

```rust
use music_theory_core::{Error, Interval, SpelledPitch};

fn main() -> Result<(), Error> {
    let (low, high): (SpelledPitch, SpelledPitch) = ("D4".parse()?, "Bb4".parse()?);
    let interval = low.interval_to(high);
    assert_eq!(interval, Interval::MINOR_SIXTH);
    assert_eq!(interval.semitones(), 8);

    // Downwards is negative.
    assert_eq!(high.interval_to(low), -Interval::MINOR_SIXTH);

    // The interval carries one note to the other, exactly.
    assert_eq!(low.transpose(interval)?, high);
    Ok(())
}
```

Without octaves the interval is always measured upwards:

```rust
use music_theory_core::{Interval, NoteName};

fn main() {
    assert_eq!(NoteName::D.interval_to(NoteName::B_FLAT), Interval::MINOR_SIXTH);
    assert_eq!(NoteName::B_FLAT.interval_to(NoteName::D), Interval::MAJOR_THIRD);
}
```

## Tidy a spelling

After several transpositions a note may be spelled awkwardly. `respell`
gives the simplest name for the same sound:

```rust
use music_theory_core::{Error, SpelledPitch, SpellingPreference};

fn main() -> Result<(), Error> {
    let awkward: SpelledPitch = "E##4".parse()?;
    assert_eq!(awkward.respell(SpellingPreference::Sharps)?.to_string(), "F#4");
    assert_eq!(awkward.respell(SpellingPreference::Flats)?.to_string(), "Gb4");
    Ok(())
}
```

Respell for display. Do not respell notes you will transpose again as
part of a chord or scale: the awkward spelling is the correct one there.
