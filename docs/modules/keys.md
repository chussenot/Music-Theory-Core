---
title: Keys
description: The key module, with major and minor keys, signatures, related keys, scale degrees and spelling by key.
status: current
category: module
tags:
  - keys
  - module
---

# Keys

`music_theory_core::key` models a key as a tonic and a mode, and answers
what the key is made of, how keys relate, and how a note sits in a key.

Background: [Keys and harmonic function](../concepts/keys-and-functions.md).
Tasks: [Working with keys](../guides/working-with-keys.md).

## Scope

| Capability | Status |
|---|---|
| Major and minor keys on any tonic | Implemented |
| Key signatures: count, altered notes, accidental of a letter | Implemented |
| The thirty conventional keys; theoretical keys | Implemented |
| Relative, parallel, dominant and subdominant keys | Implemented |
| Distance between keys, along the line and round the circle of fifths | Implemented |
| Enharmonic keys and the simplest of them | Implemented |
| Scale degrees, measured against the major scale | Implemented |
| Spelling a pitch class or a pitch in a key | Implemented |
| Transposition | Implemented |
| Keys in the other diatonic modes (D Dorian as a key) | Deferred |
| Key estimation from a distribution of notes | Implemented: [Finding the key](#finding-the-key) |
| Key estimation that follows a passage or reads chords | Planned, in [Analysis](analysis.md) |

## Types

| Type | Is | Size |
|---|---|---|
| `Key` | A tonic and a mode | 3 bytes |
| `Mode` | `Major` or `Minor` | 1 byte |
| `KeySignature` | A number of sharps or flats | 2 bytes |
| `Degree` | A scale degree: a number from 1 to 7 and an alteration | 2 bytes |

All are `Copy` and none of their operations allocates.

## A key and its signature

```rust
use music_theory_core::key::{Key, Mode};
use music_theory_core::{Accidental, Error, NoteLetter, NoteName};

fn main() -> Result<(), Error> {
    let key = Key::new(NoteName::E_FLAT, Mode::Major)?;
    assert_eq!(key, "Eb major".parse()?);

    let signature = key.signature();
    assert_eq!(signature.fifths(), -3);
    assert_eq!(signature.flats(), 3);
    assert_eq!(signature.to_string(), "3 flats");
    // In the order they are written on the staff.
    let flats: Vec<String> = signature.altered().map(|note| note.to_string()).collect();
    assert_eq!(flats, ["Bb", "Eb", "Ab"]);
    assert_eq!(signature.accidental_of(NoteLetter::A), Accidental::FLAT);

    // A minor key's scale is the natural minor.
    let minor: Key = "C minor".parse()?;
    let notes: Vec<String> = minor.scale().notes().map(|note| note.to_string()).collect();
    assert_eq!(notes, ["C", "D", "Eb", "F", "G", "Ab", "Bb"]);
    assert_eq!(minor.signature(), signature);
    Ok(())
}
```

A signature is computed from the tonic's place on the line of fifths.
There is no table of keys.

## Conventional and theoretical keys

Any tonic makes a key. Thirty are in common use, those with at most
seven sharps or flats, and are listed in `Key::CONVENTIONAL`. The others
exist and behave the same, with double accidentals in their signature.

```rust
use music_theory_core::key::Key;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    assert_eq!(Key::CONVENTIONAL.len(), 30);

    let g_sharp: Key = "G# major".parse()?;
    assert!(!g_sharp.is_conventional());
    assert_eq!(g_sharp.signature().to_string(), "8 sharps");
    let notes: Vec<String> = g_sharp.scale().notes().map(|note| note.to_string()).collect();
    assert_eq!(notes, ["G#", "A#", "B#", "C#", "D#", "E#", "F##"]);

    // The key a score would be written in instead.
    assert_eq!(g_sharp.simplest_enharmonic()?.to_string(), "Ab major");
    Ok(())
}
```

Enharmonic keys are different keys. F♯ major and G♭ major are not
equal; `is_enharmonic_with` says they sound alike.

## Related keys

```rust
use music_theory_core::key::Key;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let key: Key = "A major".parse()?;
    assert_eq!(key.relative()?.to_string(), "F# minor");
    assert_eq!(key.parallel()?.to_string(), "A minor");
    assert_eq!(key.dominant()?.to_string(), "E major");
    assert_eq!(key.subdominant()?.to_string(), "D major");

    // Along the line of fifths: signed, in sharps.
    assert_eq!(key.fifths_to("Bb major".parse()?), -5);
    // Round the circle: 0 to 6, the same in both directions.
    assert_eq!(key.circle_distance("Bb major".parse()?), 5);
    assert_eq!(key.circle_distance("F# minor".parse()?), 0);
    Ok(())
}
```

## Degrees

A `Degree` is a number from 1 to 7 with an alteration, and the
alteration is measured **against the major scale in both modes**. The
third of C minor is `b3`, as a musician says "flat three".

```rust
use music_theory_core::key::{Degree, Key};
use music_theory_core::{Error, Interval, NoteName};

fn main() -> Result<(), Error> {
    let key: Key = "C minor".parse()?;
    assert_eq!(key.degree_of(NoteName::E_FLAT)?.to_string(), "b3");
    assert_eq!(key.degree_of(NoteName::B)?.to_string(), "7");

    let sharp_four: Degree = "#4".parse()?;
    assert_eq!(sharp_four.interval()?, Interval::AUGMENTED_FOURTH);
    assert_eq!(key.note_at(sharp_four)?, NoteName::F_SHARP);
    assert_eq!(key.note_at(Degree::V)?, NoteName::G);
    Ok(())
}
```

This differs on purpose from `Scale::degree_of`, which gives a note's
position among the notes of a scale: E♭ is the third note of C minor
there, with no alteration. The reason for the convention is on the
[concept page](../concepts/keys-and-functions.md#degrees).

## Spelling by key

`Key::spell` names one of the twelve tones as the key names it, and
`Key::spell_pitch` does the same for a pitch in an octave. This is how a
MIDI note gets a name once the key is known.

```rust
use music_theory_core::key::Key;
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::{Error, PitchClass};

fn main() -> Result<(), Error> {
    let black_key = PitchClass::from_semitones(8);
    assert_eq!("E major".parse::<Key>()?.spell(black_key)?.to_string(), "G#");
    assert_eq!("Eb major".parse::<Key>()?.spell(black_key)?.to_string(), "Ab");
    // The leading tone of A minor, though it is not in the signature.
    assert_eq!("A minor".parse::<Key>()?.spell(black_key)?.to_string(), "G#");

    let pitch = MidiNote::new(70)?.to_pitch(OctaveConvention::MIDDLE_C4)?;
    assert_eq!("F major".parse::<Key>()?.spell_pitch(pitch)?.to_string(), "Bb4");
    assert_eq!("B major".parse::<Key>()?.spell_pitch(pitch)?.to_string(), "A#4");
    Ok(())
}
```

**The rule.** A note of the key takes the key's name for it. The five
others take the names from five fifths below the tonic to six above:

| Mode | Chromatic notes are named |
|---|---|
| Major | `b2`, `b3`, `#4`, `b6`, `b7` |
| Minor | `b2`, `3`, `#4`, `6`, `7` |

In a minor key that gives the raised sixth and seventh of the melodic
and harmonic minor, and the major third of the dominant of the
subdominant.

**Its limit.** One name per key cannot suit every passage: a line
rising from C to D in C major is written with C♯, and this rule says
D♭. Where the chord is known, its tones are the better guide, which is
what [`harmony::identify`](harmony.md#from-notes) does.

## Finding the key

`key::estimate` ranks the twenty-four major and minor keys by how well
a distribution of notes fits each. Give it a weight per pitch class,
from C upward: a count of notes, or their total duration.

```rust
use music_theory_core::key::estimate;
use music_theory_core::{Error, SpelledPitch};

fn main() -> Result<(), Error> {
    let melody = "F#4 F#4 G4 A4 A4 G4 F#4 E4 D4 D4 E4 F#4 F#4 E4 E4";
    let mut weights = [0.0; 12];
    for note in melody.split_whitespace() {
        let pitch: SpelledPitch = note.parse()?;
        weights[usize::from(pitch.pitch_class().number())] += 1.0;
    }

    let estimates = estimate(&weights);
    assert_eq!(estimates[0].key.to_string(), "D major");
    // The runner-up shares most of the notes, and is close behind.
    assert_eq!(estimates[1].key.to_string(), "F# minor");
    assert!(estimates[0].correlation - estimates[1].correlation < 0.05);
    Ok(())
}
```

The method is Krumhansl and Schmuckler's: each key has a profile of how
strongly each of the twelve tones belongs to it (the probe-tone ratings
of Krumhansl and Kessler, 1982), and a key's score is the correlation
of the weights with its profile, from −1 to 1.

Read the result as a ranking with a margin, not as an answer:

- **It reads a distribution, not music.** No cadence, no last note, no
  order. Fifteen notes of a tune can fit a neighbouring key almost as
  well, as above.
- **Keys that share notes are close.** Relative and neighbouring keys
  differ only in which notes are dwelt on. Compare the first two
  correlations before trusting the first.
- **One key for the whole input.** A modulation blurs the estimate. To
  follow one, estimate over a moving window yourself.
- **Weights with no information give an empty list**: all equal, or not
  all finite and non-negative.

Each key is given under its simplest name: A♭ major, not G♯ major.

## Reading and writing

| Type | Written | Also read |
|---|---|---|
| `Key` | `Eb major`, `F# minor`; `{:#}` gives `E♭ major` | `Eb maj`, `Ebmaj`, `EbM`, `F#min`, `F#m`, `Eb` (major) |
| `Degree` | `1`, `b3`, `#4`; `{:#}` gives `♭3` | `♭3`, `♯4` |
| `KeySignature` | `3 flats`, `1 sharp`, `no sharps or flats` | Not parsed |

## Cost

| Operation | Allocates | Notes |
|---|---|---|
| Everything on `Key`, `KeySignature`, `Degree` | No | `spell_pitch` takes about 9 ns |
| Formatting | No | |
| Parsing | Only on error | |

## Depends on

`pitch`, `interval` and [`scale`](scales.md).
