---
title: Building Chords
description: How to build chords from symbols, qualities or intervals, read their tones, invert and transpose them, and turn them into playable notes.
status: current
category: guide
tags:
  - guide
  - chords
---

# Building chords

How to get from a chord name to notes. For the model behind it, see
[Chord structures](../concepts/chord-structures.md); for the API, the
[chord module](../modules/chords.md).

## From a symbol

The shortest route is to parse a chord symbol.

```rust
use music_theory_core::chord::Chord;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let chord: Chord = "Ebmaj7".parse()?;
    let tones: Vec<String> = chord.tones().map(|tone| tone.to_string()).collect();
    assert_eq!(tones, ["Eb", "G", "Bb", "D"]);
    Ok(())
}
```

Tones are spelled by the chord, not by a table of sharps or flats: the
third of E♭ is G, the seventh is D, and on another root the same quality
gives other accidentals.

```rust
use music_theory_core::chord::Chord;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let spell = |symbol: &str| -> Result<String, Error> {
        let chord: Chord = symbol.parse()?;
        Ok(chord.tones().map(|tone| tone.to_string()).collect::<Vec<_>>().join(" "))
    };
    assert_eq!(spell("E7")?, "E G# B D");
    assert_eq!(spell("Ab7")?, "Ab C Eb Gb");
    // The diminished seventh above C is B double flat.
    assert_eq!(spell("Cdim7")?, "C Eb Gb Bbb");
    assert_eq!(spell("F#7#9")?, "F# A# C# E G##");
    Ok(())
}
```

The symbols that are read are listed in
[Supported chord symbols](../reference/chord-symbols.md).

## From a root and a quality

When the root and the kind of chord are already separate values (a menu
selection, a pad row), build the chord without going through text.

```rust
use music_theory_core::chord::{Chord, ChordQuality};
use music_theory_core::{Error, NoteName};

fn main() -> Result<(), Error> {
    let chord = Chord::new(NoteName::D, ChordQuality::MINOR_NINTH)?;
    assert_eq!(chord.to_string(), "Dm9");
    assert_eq!(chord.len(), 5);

    // The same quality on every degree of a list of roots.
    let roots = [NoteName::C, NoteName::F, NoteName::G];
    let symbols: Vec<String> = roots
        .iter()
        .map(|&root| Chord::new(root, ChordQuality::DOMINANT_SEVENTH).map(|c| c.to_string()))
        .collect::<Result<_, _>>()?;
    assert_eq!(symbols, ["C7", "F7", "G7"]);
    Ok(())
}
```

## From intervals

A quality with no constant is a list of intervals above the root.

```rust
use music_theory_core::chord::{Chord, ChordQuality};
use music_theory_core::{Error, Interval, NoteName};

fn main() -> Result<(), Error> {
    // The "mu" chord: a major triad with an added second.
    let quality = ChordQuality::new(&[
        Interval::PERFECT_UNISON,
        Interval::MAJOR_SECOND,
        Interval::MAJOR_THIRD,
        Interval::PERFECT_FIFTH,
    ])?;
    let chord = Chord::new(NoteName::G, quality)?;
    assert_eq!(chord.to_string(), "Gadd2");
    Ok(())
}
```

## Stacking thirds from a scale

The chords of a key are built by taking every other note of its scale.
The [scale module](../modules/scales.md) gives the notes; the intervals
between them give the quality.

```rust
use music_theory_core::chord::{Chord, ChordQuality};
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::{Error, Interval, NoteName};

/// The seventh chord on `degree` (from 1) of a seven-note scale.
fn seventh_chord(scale: Scale, degree: usize) -> Result<Chord, Error> {
    let note = |offset: usize| scale.note((degree - 1 + offset) % 7 + 1).expect("a degree");
    let root = note(0);
    let intervals: Vec<Interval> =
        [0, 2, 4, 6].iter().map(|&offset| root.interval_to(note(offset))).collect();
    Chord::new(root, ChordQuality::new(&intervals)?)
}

fn main() -> Result<(), Error> {
    let key = Scale::new(NoteName::B_FLAT, ScalePattern::MAJOR)?;
    let chords: Vec<String> = (1..=7)
        .map(|degree| seventh_chord(key, degree).map(|chord| chord.to_string()))
        .collect::<Result<_, _>>()?;
    assert_eq!(chords, ["Bbmaj7", "Cm7", "Dm7", "Ebmaj7", "F7", "Gm7", "Am7b5"]);
    Ok(())
}
```

The library has this built in, for any scale and any number of tones:
[`harmony::diatonic_chord`](../modules/harmony.md#the-chords-of-a-scale).
For the chords of a key with their Roman numerals, see
[Building progressions](building-progressions.md).

## Inversions

An inversion puts another chord tone in the bass. Nothing else changes.

```rust
use music_theory_core::chord::Chord;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let chord: Chord = "Am7".parse()?;
    let second = chord.inversion(2).expect("the chord has a fifth");
    assert_eq!(second.to_string(), "Am7/E");
    assert_eq!(second.bass().to_string(), "E");
    assert_eq!(second.inversion_number(), Some(2));

    // Any bass can be set, chord tone or not.
    let over_d = chord.with_bass("D".parse()?);
    assert_eq!(over_d.to_string(), "Am7/D");
    assert_eq!(over_d.inversion_number(), None);
    Ok(())
}
```

## Transposition

```rust
use music_theory_core::chord::Chord;
use music_theory_core::{Error, Interval};

fn main() -> Result<(), Error> {
    let progression = ["Dm7", "G7", "Cmaj7", "A7b9"];
    let up_a_minor_third: Vec<String> = progression
        .iter()
        .map(|symbol| {
            let chord: Chord = symbol.parse()?;
            Ok(chord.transpose(Interval::MINOR_THIRD)?.to_string())
        })
        .collect::<Result<_, Error>>()?;
    assert_eq!(up_a_minor_third, ["Fm7", "Bb7", "Ebmaj7", "C7b9"]);
    Ok(())
}
```

Transposing by an interval, not by a number of semitones, is what keeps
the result spelled correctly: a minor third above D is F, never E♯.

## From chord to playable notes

A chord has no octaves. To play it, place its tones in register. The
simplest placement stacks them upward from the bass.

```rust
use music_theory_core::chord::Chord;
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::{Error, SpelledPitch};

/// The chord in close position: the bass in `octave`, every other tone
/// the next one above the last.
fn close_position(chord: Chord, octave: i8) -> Result<Vec<SpelledPitch>, Error> {
    let start = chord.inversion_number().unwrap_or(0);
    let mut pitches: Vec<SpelledPitch> = Vec::new();
    for index in 0..chord.len() {
        let tone = chord.tones().nth((start + index) % chord.len()).expect("in range");
        let pitch = match pitches.last() {
            None => tone.in_octave(octave),
            Some(&below) => below.transpose(below.name().interval_to(tone))?,
        };
        pitches.push(pitch);
    }
    Ok(pitches)
}

fn main() -> Result<(), Error> {
    let pitches = close_position("G7/B".parse()?, 3)?;
    let names: Vec<String> = pitches.iter().map(|pitch| pitch.to_string()).collect();
    assert_eq!(names, ["B3", "D4", "F4", "G4"]);

    let notes: Vec<u8> = pitches
        .into_iter()
        .map(|pitch| MidiNote::from_pitch(pitch, OctaveConvention::MIDDLE_C4).map(MidiNote::number))
        .collect::<Result<_, _>>()?;
    assert_eq!(notes, [59, 62, 65, 67]);
    Ok(())
}
```

Other placements (open, drop-2, rootless) and smooth movement between
chords are the subject of the planned
[voicing module](../modules/voicings.md);
[Working with voicings](working-with-voicings.md) shows what can be done
meanwhile.
