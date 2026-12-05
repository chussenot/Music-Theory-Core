---
title: Working with Scales
description: How to build scales, read their notes and degrees, map scale steps to pitches across octaves, and work with modes.
status: current
category: guide
tags:
  - guide
  - scales
  - modes
---

# Working with scales

How to get the notes of a scale and use them. For the model behind it,
see [Scale structures](../concepts/scale-structures.md); for the API,
the [scale module](../modules/scales.md).

## A scale from a tonic

```rust
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::{Error, NoteName};

fn main() -> Result<(), Error> {
    let scale = Scale::new(NoteName::A, ScalePattern::MAJOR)?;
    let notes: Vec<String> = scale.notes().map(|note| note.to_string()).collect();
    assert_eq!(notes, ["A", "B", "C#", "D", "E", "F#", "G#"]);
    Ok(())
}
```

The pattern can come from its name, for instance from a configuration
file or a menu:

```rust
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let pattern: ScalePattern = "harmonic minor".parse()?;
    let scale = Scale::new("C".parse()?, pattern)?;
    assert_eq!(scale.to_string(), "C harmonic minor");

    // Every built-in pattern, for a menu.
    let names: Vec<&str> = ScalePattern::NAMED.iter().map(|&(name, _)| name).collect();
    assert_eq!(&names[..4], ["major", "natural minor", "harmonic minor", "melodic minor"]);
    Ok(())
}
```

The built-in patterns are listed in
[Supported scales](../reference/scales.md).

## Correct spelling on every tonic

Because a pattern is made of intervals, each tonic gets the accidentals
its key signature would have.

```rust
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let spell = |tonic: &str, pattern| -> Result<String, Error> {
        let scale = Scale::new(tonic.parse()?, pattern)?;
        Ok(scale.notes().map(|note| note.to_string()).collect::<Vec<_>>().join(" "))
    };
    assert_eq!(spell("F#", ScalePattern::MAJOR)?, "F# G# A# B C# D# E#");
    assert_eq!(spell("Gb", ScalePattern::MAJOR)?, "Gb Ab Bb Cb Db Eb F");
    assert_eq!(spell("G#", ScalePattern::HARMONIC_MINOR)?, "G# A# B C# D# E F##");
    Ok(())
}
```

F♯ major and G♭ major are the same keys on a piano and different scales
on paper; the library gives whichever was asked for.

## Degrees

```rust
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::{Error, NoteName};

fn main() -> Result<(), Error> {
    let scale = Scale::new(NoteName::D, ScalePattern::MAJOR)?;
    // The dominant: degree 5.
    assert_eq!(scale.note(5), Some(NoteName::A));
    // Which degree is F sharp?
    assert_eq!(scale.degree_of(NoteName::F_SHARP), Some(3));
    assert_eq!(scale.note(8), None);
    Ok(())
}
```

## Scale degrees over several octaves

A keyboard locked to a scale, a pad grid or a step sequencer needs
"the *n*-th note of the scale, counting on through the octaves".
`pitch_at` does that: offset 0 is the tonic in the octave given.

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::{Error, NoteName};

fn main() -> Result<(), Error> {
    let scale = Scale::new(NoteName::C, ScalePattern::MINOR_PENTATONIC)?;

    // Eight pads from C3.
    let pads: Vec<u8> = (0..8)
        .map(|pad| {
            let pitch = scale.pitch_at(3, pad)?;
            MidiNote::from_pitch(pitch, OctaveConvention::MIDDLE_C4).map(MidiNote::number)
        })
        .collect::<Result<_, _>>()?;
    assert_eq!(pads, [48, 51, 53, 55, 58, 60, 63, 65]);

    // Negative offsets go below the tonic.
    assert_eq!(scale.pitch_at(3, -1)?.to_string(), "Bb2");
    Ok(())
}
```

The octave number follows scientific pitch notation and changes at C,
whatever the tonic: in A minor from A3, the third note is C4.

## Is a note in the scale?

There are two questions, and they have different answers.

```rust
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::{Error, NoteName};

fn main() -> Result<(), Error> {
    let scale = Scale::new(NoteName::E, ScalePattern::MAJOR)?;
    let (g_sharp, a_flat): (NoteName, NoteName) = ("G#".parse()?, "Ab".parse()?);

    // As written: E major has G sharp, not A flat.
    assert!(scale.contains(g_sharp));
    assert!(!scale.contains(a_flat));

    // As sounded: a key pressed on a keyboard has no spelling.
    let pressed = a_flat.pitch_class();
    assert_eq!(scale.degree_of_pitch_class(pressed), Some(3));
    // The scale says how to write it.
    assert_eq!(scale.note(3), Some(g_sharp));
    Ok(())
}
```

That last step is how to name MIDI input correctly once the scale is
known: find the degree by pitch class, and take the scale's spelling.

To test many notes at once, compare pitch-class sets:

```rust
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::{Error, NoteName, PitchClassSet};

fn main() -> Result<(), Error> {
    let scale = Scale::new(NoteName::G, ScalePattern::MAJOR)?.pitch_class_set();
    let melody: PitchClassSet = [NoteName::G, NoteName::B, NoteName::D, NoteName::F_SHARP]
        .iter()
        .map(|name| name.pitch_class())
        .collect();
    assert!(melody.is_subset_of(scale));

    let with_f_natural = melody.with(NoteName::F.pitch_class());
    let outside = with_f_natural - scale;
    assert_eq!(outside.len(), 1);
    Ok(())
}
```

## Modes

```rust
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::{Error, NoteName};

fn main() -> Result<(), Error> {
    let c_major = Scale::new(NoteName::C, ScalePattern::MAJOR)?;
    let names: Vec<String> = (1..=7)
        .filter_map(|degree| c_major.mode(degree))
        .map(|mode| mode.to_string())
        .collect();
    assert_eq!(
        names,
        ["C major", "D dorian", "E phrygian", "F lydian", "G mixolydian", "A natural minor", "B locrian"]
    );

    // The other way: which major scale is F# Dorian a mode of?
    let degree = ScalePattern::DORIAN.mode_of(ScalePattern::MAJOR).expect("a mode of major");
    assert_eq!(degree, 2);
    Ok(())
}
```

## Which scale is this?

`scale::identify` lists the built-in scales that contain a set of notes.
With a tonic in mind, filter on it.

```rust
use music_theory_core::scale::{identify, ScalePattern};
use music_theory_core::{Error, NoteName, PitchClassSet};

fn main() -> Result<(), Error> {
    let notes: PitchClassSet = ["D", "E", "F", "G", "A", "B", "C"]
        .iter()
        .map(|name| name.parse::<NoteName>().map(|name| name.pitch_class()))
        .collect::<Result<_, _>>()?;

    // Seven scales fit exactly; the tune centres on D.
    let on_d = identify(notes)
        .into_iter()
        .find(|candidate| candidate.tonic == NoteName::D.pitch_class())
        .expect("a scale on D");
    assert_eq!(on_d.pattern, ScalePattern::DORIAN);
    assert_eq!(on_d.unused, 0);
    Ok(())
}
```

`identify` allocates its result; call it when the notes change, not in
an audio callback.

## A scale that is not built in

```rust
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::{Error, Interval, NoteName};

fn main() -> Result<(), Error> {
    // Lydian augmented: the third mode of melodic minor.
    let pattern = ScalePattern::MELODIC_MINOR.mode(3).expect("seven modes");
    assert_eq!(pattern.name(), None);
    assert_eq!(pattern.intervals()[4], Interval::AUGMENTED_FIFTH);

    let scale = Scale::new(NoteName::C, pattern)?;
    let notes: Vec<String> = scale.notes().map(|note| note.to_string()).collect();
    assert_eq!(notes, ["C", "D", "E", "F#", "G#", "A", "B"]);
    Ok(())
}
```

Or from scratch with `ScalePattern::new`, as shown on the
[module page](../modules/scales.md#custom-patterns).
