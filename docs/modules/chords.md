---
title: Chords
description: The chord module, with chord qualities, chords on a root, chord symbols, inversions and identification from notes.
status: current
category: module
tags:
  - chords
  - harmony
  - module
---

# Chords

`music_theory_core::chord` models a chord as three separate facts: its
quality, its root, and its bass.

Background: [Chord structures](../concepts/chord-structures.md). Tasks:
[Building chords](../guides/building-chords.md),
[Analyzing chords](../guides/analyzing-chords.md). Symbol grammar:
[Supported chord symbols](../reference/chord-symbols.md).

## Scope

| Capability | Status |
|---|---|
| Chord quality as spelled intervals above a root | Implemented |
| Triads: major, minor, diminished, augmented, sus2, sus4 | Implemented |
| Sevenths: dominant, major, minor, minor-major, half-diminished, diminished, augmented | Implemented |
| Sixths, ninths, elevenths, thirteenths | Implemented |
| Alterations: ♭5, ♯5, ♭9, ♯9, ♯11, ♭13 | Implemented |
| Added tones, omitted third or fifth, power chords | Implemented |
| Arbitrary qualities from a list of intervals | Implemented |
| Inversions and slash chords | Implemented |
| Parsing and formatting chord symbols | Implemented |
| Structural and enharmonic comparison; transposition | Implemented |
| Identification from notes, with ranked candidates | Implemented for complete chords |
| Identification of chords with the fifth left out | Implemented: `identify_partial` |
| The `alt` symbol, polychords | Deferred |

## Types

| Type | Is | Size |
|---|---|---|
| `ChordQuality` | Up to 8 intervals above the root, sorted | 34 bytes |
| `Chord` | A quality, a root, an optional bass | 38 bytes |
| `ChordTones` | An iterator over a chord's tones | |
| `ChordMatch` | One reading of a set of notes as a chord | |

Both `ChordQuality` and `Chord` are `Copy`, hold no pointer, and never
allocate.

## Quality, root, bass

```rust
use music_theory_core::chord::{Chord, ChordQuality};
use music_theory_core::{Error, Interval, NoteName};

fn main() -> Result<(), Error> {
    // A quality is a set of spelled intervals.
    let quality = ChordQuality::DIMINISHED_SEVENTH;
    assert_eq!(quality.intervals().last(), Some(&Interval::DIMINISHED_SEVENTH));
    assert_eq!(quality.name(), Some("diminished seventh"));

    // On a root it becomes a chord, with correctly spelled tones.
    let chord = Chord::new(NoteName::C, quality)?;
    let tones: Vec<String> = chord.tones().map(|tone| tone.to_string()).collect();
    assert_eq!(tones, ["C", "Eb", "Gb", "Bbb"]);
    assert_eq!(chord.to_string(), "Cdim7");

    // The bass is separate: an inversion changes nothing else.
    let inverted = chord.with_bass("Eb".parse()?);
    assert_eq!(inverted.to_string(), "Cdim7/Eb");
    assert_eq!(inverted.root(), NoteName::C);
    assert_eq!(inverted.quality(), quality);
    assert_eq!(inverted.inversion_number(), Some(1));
    Ok(())
}
```

Octaves and doubling are not part of a chord: `C/E` says E is lowest,
not which E. Placing tones in register is a
[voicing](voicings.md).

## Built-in and custom qualities

The built-in qualities are constants, also listed with their names in
`ChordQuality::NAMED`:

```rust
use music_theory_core::chord::ChordQuality;

fn main() {
    assert_eq!(ChordQuality::NAMED.len(), 33);
    assert_eq!(ChordQuality::NAMED[0], ("major", ChordQuality::MAJOR));
    assert_eq!(ChordQuality::MINOR_SEVENTH.to_string(), "m7");
    assert_eq!(ChordQuality::DOMINANT_THIRTEENTH.len(), 7);
}
```

Any other quality is built from intervals, or read from a symbol. It is
as much a quality as the built-in ones: it has tones, a symbol, and can
be transposed.

```rust
use music_theory_core::chord::{Chord, ChordQuality};
use music_theory_core::{Error, Interval, NoteName};

fn main() -> Result<(), Error> {
    // The "So What" chord's upper structure: stacked fourths.
    let quartal = ChordQuality::new(&[
        Interval::PERFECT_UNISON,
        Interval::PERFECT_FOURTH,
        Interval::MINOR_SEVENTH,
    ])?;
    assert_eq!(quartal.name(), None);
    assert_eq!(Chord::new(NoteName::E, quartal)?.to_string(), "E7sus4no5");

    // Read from a symbol instead.
    let altered: ChordQuality = "7b9#11".parse()?;
    assert_eq!(altered.len(), 6);
    Ok(())
}
```

`ChordQuality::new` accepts the intervals in any order and checks them:
the root is included, the others lie between a second and a fourteenth,
and no two sound the same pitch class. An octave above the root is
refused, because doubling belongs to a voicing.

## Symbols

`Display` writes one canonical symbol per chord; `FromStr` reads that
and the common variants.

```rust
use music_theory_core::chord::Chord;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    for (written, canonical) in [
        ("CM7", "Cmaj7"),
        ("C-7", "Cm7"),
        ("Cø", "Cm7b5"),
        ("C+7", "C7#5"),
        ("C7(b9,#11)", "C7b9#11"),
        ("C°7", "Cdim7"),
    ] {
        assert_eq!(written.parse::<Chord>()?.to_string(), canonical);
    }
    // The alternate form writes Unicode accidentals.
    assert_eq!(format!("{:#}", "Bb7#9".parse::<Chord>()?), "B♭7♯9");
    Ok(())
}
```

Every valid quality has a symbol, and the symbol reads back as the same
quality. That holds for qualities with no conventional name too, and a
property test checks it over generated qualities.

## Equal, or sounding alike

Two chords are equal when root, quality and bass are equal, spelling
included. `is_enharmonic_with` compares what sounds.

```rust
use music_theory_core::chord::Chord;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let c6: Chord = "C6".parse()?;
    let am7_over_c: Chord = "Am7/C".parse()?;
    assert_ne!(c6, am7_over_c);
    assert!(c6.is_enharmonic_with(am7_over_c));
    assert_eq!(c6.pitch_class_set(), am7_over_c.pitch_class_set());
    Ok(())
}
```

## Identification

`chord::identify` takes the pitch classes that sound and, optionally,
the lowest one. It returns every built-in chord made of exactly those
pitch classes, ranked by fixed rules:

1. readings whose root is the bass;
2. the more common quality, in the order of `ChordQuality::NAMED`;
3. the root, from C upward.

```rust
use music_theory_core::chord::identify;
use music_theory_core::{Error, NoteName, PitchClassSet, SpellingPreference};

fn main() -> Result<(), Error> {
    let notes: PitchClassSet = [NoteName::D, NoteName::F, NoteName::A, NoteName::B]
        .iter()
        .map(|name| name.pitch_class())
        .collect();

    let over_d = identify(notes, Some(NoteName::D.pitch_class()));
    let symbols: Vec<String> = over_d
        .iter()
        .map(|candidate| candidate.chord(SpellingPreference::Sharps).map(|c| c.to_string()))
        .collect::<Result<_, _>>()?;
    assert_eq!(symbols, ["Dm6", "Bm7b5/D"]);
    Ok(())
}
```

A candidate holds pitch classes; `ChordMatch::chord` spells it, taking a
preference for the root and giving the bass the spelling the chord
itself uses for that tone.

**Limits.** `identify` finds complete chords only; for C–E–B♭ see
[below](#with-tones-left-out). This function knows no key. When the key is known,
[`harmony::identify`](harmony.md#from-notes) names the candidates as the
key does and ranks them by how well they fit it.

### With tones left out

Players leave tones out. `identify_partial` also finds the chords the
notes would be with two common omissions, and says what is missing:

- the perfect fifth of a chord of four or more tones;
- the perfect eleventh of a thirteenth chord.

```rust
use music_theory_core::chord::{identify, identify_partial};
use music_theory_core::{Error, NoteName, PitchClassSet, SpellingPreference};

fn main() -> Result<(), Error> {
    let notes: PitchClassSet = [NoteName::C, NoteName::E, NoteName::B_FLAT]
        .iter()
        .map(|name| name.pitch_class())
        .collect();
    let bass = Some(NoteName::C.pitch_class());

    assert!(identify(notes, bass).is_empty());

    let found = identify_partial(notes, bass);
    assert_eq!(found[0].chord.chord(SpellingPreference::Flats)?.to_string(), "C7");
    assert!(found[0].omitted.contains(NoteName::G.pitch_class()));
    Ok(())
}
```

Complete chords come first, in the order `identify` gives them; then
readings with one omission, then two. The root is never taken to be
missing, and an incomplete reading needs three notes. Other omissions
(the third, the root of a rootless voicing) are not recognized: each
one multiplies the readings, and choosing among them needs the context
this function does not have.

## Cost

| Operation | Allocates | Notes |
|---|---|---|
| Construction, tones, inversion, transposition, comparison | No | A few integer operations per tone |
| Formatting a symbol | No | Writes straight to the formatter |
| Parsing a symbol | Only on error | The error owns a copy of the input |
| `identify` | Yes | Returns a `Vec`; tries every built-in quality on every note |

`identify` belongs on a control thread
([realtime considerations](../architecture/realtime.md)).

## Depends on

`pitch` and `interval`.
