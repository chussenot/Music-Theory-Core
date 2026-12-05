---
title: Supported Scales
description: The scale patterns built into the library, with their names, constants and intervals, and the rules for custom patterns.
status: current
category: reference
tags:
  - reference
  - scales
  - modes
---

# Supported scales

The patterns in `ScalePattern::NAMED`, in order. The order matters: it
is the order [identification](../modules/scales.md#identification)
prefers them in.

## Built-in patterns

| Name | Constant | Intervals above the tonic |
|---|---|---|
| major | `MAJOR` | P1 M2 M3 P4 P5 M6 M7 |
| natural minor | `NATURAL_MINOR` | P1 M2 m3 P4 P5 m6 m7 |
| harmonic minor | `HARMONIC_MINOR` | P1 M2 m3 P4 P5 m6 M7 |
| melodic minor | `MELODIC_MINOR` | P1 M2 m3 P4 P5 M6 M7 |
| dorian | `DORIAN` | P1 M2 m3 P4 P5 M6 m7 |
| phrygian | `PHRYGIAN` | P1 m2 m3 P4 P5 m6 m7 |
| lydian | `LYDIAN` | P1 M2 M3 A4 P5 M6 M7 |
| mixolydian | `MIXOLYDIAN` | P1 M2 M3 P4 P5 M6 m7 |
| locrian | `LOCRIAN` | P1 m2 m3 P4 d5 m6 m7 |
| major pentatonic | `MAJOR_PENTATONIC` | P1 M2 M3 P5 M6 |
| minor pentatonic | `MINOR_PENTATONIC` | P1 m3 P4 P5 m7 |
| minor blues | `MINOR_BLUES` | P1 m3 P4 d5 P5 m7 |
| major blues | `MAJOR_BLUES` | P1 M2 m3 M3 P5 M6 |
| harmonic major | `HARMONIC_MAJOR` | P1 M2 M3 P4 P5 m6 M7 |
| phrygian dominant | `PHRYGIAN_DOMINANT` | P1 m2 M3 P4 P5 m6 m7 |
| lydian dominant | `LYDIAN_DOMINANT` | P1 M2 M3 A4 P5 M6 m7 |
| altered | `ALTERED` | P1 m2 m3 d4 d5 m6 m7 |
| double harmonic | `DOUBLE_HARMONIC` | P1 m2 M3 P4 P5 m6 M7 |
| hungarian minor | `HUNGARIAN_MINOR` | P1 M2 m3 A4 P5 m6 M7 |
| whole tone | `WHOLE_TONE` | P1 M2 M3 A4 A5 m7 |
| diminished whole-half | `DIMINISHED_WHOLE_HALF` | P1 M2 m3 P4 d5 m6 M6 M7 |
| diminished half-whole | `DIMINISHED_HALF_WHOLE` | P1 m2 m3 M3 A4 P5 M6 m7 |
| chromatic | `CHROMATIC` | P1 A1 M2 A2 M3 P4 A4 P5 A5 M6 A6 M7 |

The table is checked against the library:

```rust
use music_theory_core::scale::ScalePattern;
use music_theory_core::{Error, Interval};

fn main() -> Result<(), Error> {
    let table = [
        ("major", ScalePattern::MAJOR, "P1 M2 M3 P4 P5 M6 M7"),
        ("natural minor", ScalePattern::NATURAL_MINOR, "P1 M2 m3 P4 P5 m6 m7"),
        ("harmonic minor", ScalePattern::HARMONIC_MINOR, "P1 M2 m3 P4 P5 m6 M7"),
        ("melodic minor", ScalePattern::MELODIC_MINOR, "P1 M2 m3 P4 P5 M6 M7"),
        ("dorian", ScalePattern::DORIAN, "P1 M2 m3 P4 P5 M6 m7"),
        ("phrygian", ScalePattern::PHRYGIAN, "P1 m2 m3 P4 P5 m6 m7"),
        ("lydian", ScalePattern::LYDIAN, "P1 M2 M3 A4 P5 M6 M7"),
        ("mixolydian", ScalePattern::MIXOLYDIAN, "P1 M2 M3 P4 P5 M6 m7"),
        ("locrian", ScalePattern::LOCRIAN, "P1 m2 m3 P4 d5 m6 m7"),
        ("major pentatonic", ScalePattern::MAJOR_PENTATONIC, "P1 M2 M3 P5 M6"),
        ("minor pentatonic", ScalePattern::MINOR_PENTATONIC, "P1 m3 P4 P5 m7"),
        ("minor blues", ScalePattern::MINOR_BLUES, "P1 m3 P4 d5 P5 m7"),
        ("major blues", ScalePattern::MAJOR_BLUES, "P1 M2 m3 M3 P5 M6"),
        ("harmonic major", ScalePattern::HARMONIC_MAJOR, "P1 M2 M3 P4 P5 m6 M7"),
        ("phrygian dominant", ScalePattern::PHRYGIAN_DOMINANT, "P1 m2 M3 P4 P5 m6 m7"),
        ("lydian dominant", ScalePattern::LYDIAN_DOMINANT, "P1 M2 M3 A4 P5 M6 m7"),
        ("altered", ScalePattern::ALTERED, "P1 m2 m3 d4 d5 m6 m7"),
        ("double harmonic", ScalePattern::DOUBLE_HARMONIC, "P1 m2 M3 P4 P5 m6 M7"),
        ("hungarian minor", ScalePattern::HUNGARIAN_MINOR, "P1 M2 m3 A4 P5 m6 M7"),
        ("whole tone", ScalePattern::WHOLE_TONE, "P1 M2 M3 A4 A5 m7"),
        ("diminished whole-half", ScalePattern::DIMINISHED_WHOLE_HALF, "P1 M2 m3 P4 d5 m6 M6 M7"),
        ("diminished half-whole", ScalePattern::DIMINISHED_HALF_WHOLE, "P1 m2 m3 M3 A4 P5 M6 m7"),
        ("chromatic", ScalePattern::CHROMATIC, "P1 A1 M2 A2 M3 P4 A4 P5 A5 M6 A6 M7"),
    ];
    assert_eq!(table.len(), ScalePattern::NAMED.len());
    for (index, (name, pattern, intervals)) in table.into_iter().enumerate() {
        let expected: Vec<Interval> =
            intervals.split(' ').map(str::parse).collect::<Result<_, _>>()?;
        assert_eq!(pattern.intervals(), expected, "{name}");
        assert_eq!(ScalePattern::NAMED[index], (name, pattern));
        assert_eq!(name.parse(), Ok(pattern));
    }
    Ok(())
}
```

## Names

`ScalePattern::from_name` and `FromStr` read the names above, ignoring
case and treating hyphens and underscores as spaces, plus four aliases:

| Alias | Pattern |
|---|---|
| `ionian` | major |
| `aeolian` | natural minor |
| `minor` | natural minor |
| `blues` | minor blues |

`Display` writes the name of a built-in pattern, and the intervals of
any other.

## Spelling of scales that do not have seven notes

A seven-note pattern uses each interval number once, so its notes use
each letter once. Other sizes cannot, and their spelling is a
convention
([why](../concepts/scale-structures.md#scales-that-do-not-fit-seven-letters)).
The library's choices:

| Pattern | Convention | On C |
|---|---|---|
| Whole tone | Six letters; the last note is a minor seventh | C D E F♯ G♯ B♭ |
| Diminished, whole-half | The sixth letter twice | C D E♭ F G♭ A♭ A B |
| Diminished, half-whole | The third letter twice | C D♭ E♭ E F♯ G A B♭ |
| Chromatic | Raised notes as sharps | C C♯ D D♯ E F F♯ G G♯ A A♯ B |
| Minor blues | The "blue note" as a diminished fifth | C E♭ F G♭ G B♭ |
| Major blues | The "blue note" as a minor third | C D E♭ E G A |

A caller who wants another spelling builds a custom pattern.

## Melodic minor

`MELODIC_MINOR` is the ascending form. Classical practice descends
through the natural minor; the library does not model direction, and a
caller who needs the descending form uses `NATURAL_MINOR`.

## Modes

Modes are computed by rotation
([concept](../concepts/scale-structures.md#modes-are-rotations)), so
the modes of every pattern exist whether or not they are in the table.
Some rotations are themselves built in:

| Pattern | Is mode | Of |
|---|---|---|
| dorian, phrygian, lydian, mixolydian, natural minor, locrian | 2 to 7 | major |
| minor pentatonic | 5 | major pentatonic |
| phrygian dominant | 5 | harmonic minor |
| lydian dominant | 4 | melodic minor |
| altered | 7 | melodic minor |
| hungarian minor | 4 | double harmonic |

```rust
use music_theory_core::scale::ScalePattern;

fn main() {
    assert_eq!(ScalePattern::MINOR_PENTATONIC.mode_of(ScalePattern::MAJOR_PENTATONIC), Some(5));
    assert_eq!(ScalePattern::PHRYGIAN_DOMINANT.mode_of(ScalePattern::HARMONIC_MINOR), Some(5));
    assert_eq!(ScalePattern::LYDIAN_DOMINANT.mode_of(ScalePattern::MELODIC_MINOR), Some(4));
    assert_eq!(ScalePattern::ALTERED.mode_of(ScalePattern::MELODIC_MINOR), Some(7));
    assert_eq!(ScalePattern::HUNGARIAN_MINOR.mode_of(ScalePattern::DOUBLE_HARMONIC), Some(4));
}
```

## Custom patterns

`ScalePattern::new` accepts any list of intervals that:

- has between 1 and 12 intervals;
- starts with a perfect unison;
- rises: each interval is more semitones than the one before, on the
  same letter or a later one;
- stays within the octave.

## Not supported

Scales outside twelve-tone equal temperament (maqam, raga with their
intonation, Bohlen–Pierce) need pitch types the library does not have;
see [Future research](../roadmap/research.md).
