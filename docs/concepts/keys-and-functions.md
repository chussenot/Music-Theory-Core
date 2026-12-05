---
title: Keys and Harmonic Function
description: What a key is, how signatures follow from the line of fifths, how scale degrees and Roman numerals name notes and chords relative to a key, and what harmonic function means.
status: current
category: concept
tags:
  - keys
  - harmony
  - roman-numerals
  - concept
---

# Keys and harmonic function

A key is a set of seven notes with one of them, the tonic, as home.
Once a key is known, every note and chord can be named by its relation
to the tonic, and those relative names are what stay true when the
music is moved to another key.

## A key is a window on the line of fifths

Order the note names by fifths:

```text
… Fb Cb Gb Db Ab Eb Bb F C G D A E B F# C# G# D# A# E# B# …
```

Any seven neighbours form a major scale and its relative minor. C major
is the window from F to B; moving the window one place to the right
drops F and takes in F♯, which is G major with one sharp.

That is all a key signature is: how far the window has moved. The
library computes signatures this way, from `NoteName::fifths`, and so
has no table of keys.

```rust
use music_theory_core::key::Key;
use music_theory_core::{Error, NoteName};

fn main() -> Result<(), Error> {
    // The tonic's position on the line is the major key's signature.
    assert_eq!(NoteName::A.fifths(), 3);
    assert_eq!("A major".parse::<Key>()?.signature().fifths(), 3);
    // The relative minor shares the window, so it shares the signature.
    assert_eq!("F# minor".parse::<Key>()?.signature().fifths(), 3);
    // Each step to the right adds a sharp.
    assert_eq!("E major".parse::<Key>()?.signature().fifths(), 4);
    Ok(())
}
```

The line does not close. Twelve places to the right of G♭ is F♯: the
same keys of the piano under different names, and a different key with
a different signature. The *circle* of fifths is the line with those
enharmonic keys identified, which is the right picture for how far
apart two keys sound and the wrong one for how they are written. The
library keeps both: `Key::fifths_to` on the line, `Key::circle_distance`
on the circle.

## Major, minor, and the notes a minor key adds

A major key and its relative minor share seven notes and differ in
which is home. The minor key's own scale, the natural minor, lacks a
leading tone: the seventh degree is a whole step below the tonic. Music
in minor keys routinely raises it, and often the sixth degree too.

| Scale on A | Notes | Used for |
|---|---|---|
| Natural minor | A B C D E F G | The key signature |
| Harmonic minor | A B C D E F **G♯** | The dominant chord, E major |
| Melodic minor | A B C D E **F♯ G♯** | A smooth line up to the tonic |

The library treats the raised notes as alterations made within the
key, not as other keys. `Key::scale` is the natural minor, and harmony
recognizes chords that use the raised degrees as belonging to the key
([`Source::HarmonicMinor`](../modules/harmony.md#analysis)).

## Degrees

A degree names a note by its place above the tonic. The library
measures every degree against the **major scale**, in both modes.

| Note in C minor | Degree |
|---|---|
| C | `1` |
| D | `2` |
| E♭ | `b3` |
| F | `4` |
| G | `5` |
| A♭ | `b6` |
| B♭ | `b7` |
| B | `7` |

Musicians use both this and the other convention, in which E♭ is simply
"the third" of C minor. The choice here has three reasons:

- **One meaning each.** `b3` is a minor third above the tonic in every
  key. Under the other convention "3" is a major third in C major and a
  minor third in C minor.
- **It matches chord symbols**, where the ninth of `C7b9` is lowered
  against the major scale whatever the key.
- **Chords borrowed across modes need no special case.** A♭ major in C
  major is `bVI`, the same numeral it has in C minor.

The cost is that the diatonic chords of a minor key carry accidentals:
`bIII`, `bVI`, `bVII`. The
[reference page](../reference/roman-numerals.md#the-three-conventions)
shows the correspondence with classical notation.

## Roman numerals

A Roman numeral is a chord with its root given as a degree: `V7` is the
dominant seventh chord on the fifth degree. It is to a chord what a
degree is to a note, and it makes a chord sequence independent of key.

```rust
use music_theory_core::harmony::RomanNumeral;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let numeral: RomanNumeral = "bVI".parse()?;
    assert_eq!(numeral.chord_in("C major".parse()?)?.to_string(), "Ab");
    assert_eq!(numeral.chord_in("E major".parse()?)?.to_string(), "C");
    assert_eq!(numeral.chord_in("E minor".parse()?)?.to_string(), "C");
    Ok(())
}
```

## Harmonic function

Function describes what a chord does in a key. The common model has
three:

| Function | Feels like | Chords of a major key |
|---|---|---|
| Tonic | Rest | `I`, and `vi` and `iii`, which share two notes with it |
| Predominant | Departure | `IV` and `ii` |
| Dominant | Tension that wants the tonic | `V` and `viio`, which hold the leading tone |

A phrase typically moves tonic, predominant, dominant, tonic. The model
is a simplification with known soft spots: `iii` can act as a weak
dominant, and theorists disagree about `bVII`. The library assigns a
function from the degree of the root and declines where there is no
agreement ([the table](../modules/harmony.md#function)).

## Chords from outside the key

Music uses chords its key does not have, and most have a standard
explanation. The library names four.

| Explanation | Example in C major | Idea |
|---|---|---|
| Borrowed chord | F minor, `iv` | Taken from the parallel key, C minor |
| Secondary dominant | A7, `V7/ii` | The dominant of a chord other than the tonic |
| Secondary leading-tone chord | F♯dim7, `viio7/V` | The diminished chord a semitone below such a chord |
| Tritone substitute | D♭7, `bII7` | A dominant replaced by the one a tritone away, which has the same third and seventh |

The last one rests on a fact about the dominant seventh chord. Its
third and seventh are a tritone apart, and a tritone inverts to a
tritone, so exactly one other dominant seventh chord contains the same
two notes:

```rust
use music_theory_core::chord::Chord;
use music_theory_core::harmony::tritone_substitute;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let g7: Chord = "G7".parse()?;
    let db7 = tritone_substitute(g7)?.expect("a dominant seventh");
    assert_eq!(db7.to_string(), "Db7");

    // B and F in G7; F and C flat, the same two keys, in D flat 7.
    let shared = g7.pitch_class_set() & db7.pitch_class_set();
    assert_eq!(shared.len(), 2);
    Ok(())
}
```

## What a key cannot tell

A key gives each of the twelve tones one name and each chord one best
reading. Real music changes key, and a chord can be heard in the old
key and the new at once. Finding the key from the notes, and following
it as it changes, is a separate problem that the library does not solve
yet ([roadmap](../roadmap/roadmap.md)).
