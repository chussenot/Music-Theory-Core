---
title: Working with Keys
description: Building keys, reading signatures, moving between related keys, and naming MIDI notes and chords as a key names them.
status: current
category: guide
tags:
  - keys
  - midi
  - guide
---

# Working with keys

Module reference: [Keys](../modules/keys.md). Background:
[Keys and harmonic function](../concepts/keys-and-functions.md).

## Make a key

```rust
use music_theory_core::key::{Key, Mode};
use music_theory_core::{Error, NoteName};

fn main() -> Result<(), Error> {
    // From parts, or from text.
    let built = Key::new(NoteName::F_SHARP, Mode::Minor)?;
    let parsed: Key = "F# minor".parse()?;
    assert_eq!(built, parsed);
    assert_eq!(built, Key::minor(NoteName::F_SHARP)?);

    assert_eq!(built.tonic(), NoteName::F_SHARP);
    assert_eq!(built.mode(), Mode::Minor);
    assert_eq!(format!("{built:#}"), "F♯ minor");
    Ok(())
}
```

## Show a key signature

```rust
use music_theory_core::key::Key;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let describe = |text: &str| -> Result<String, Error> {
        let signature = text.parse::<Key>()?.signature();
        let notes: Vec<String> = signature.altered().map(|note| note.to_string()).collect();
        Ok(format!("{signature}: {}", notes.join(" ")))
    };
    assert_eq!(describe("B major")?, "5 sharps: F# C# G# D# A#");
    assert_eq!(describe("F minor")?, "4 flats: Bb Eb Ab Db");
    assert_eq!(describe("A minor")?, "no sharps or flats: ");
    Ok(())
}
```

`altered` gives the notes in the order they are drawn on a staff.

## Offer a key picker

`Key::CONVENTIONAL` holds the thirty keys with at most seven sharps or
flats, majors then minors, each from seven flats to seven sharps.

```rust
use music_theory_core::key::{Key, Mode};

fn main() {
    let majors: Vec<String> = Key::CONVENTIONAL
        .iter()
        .filter(|key| key.mode() == Mode::Major)
        .map(|key| key.tonic().to_string())
        .collect();
    assert_eq!(
        majors,
        ["Cb", "Gb", "Db", "Ab", "Eb", "Bb", "F", "C", "G", "D", "A", "E", "B", "F#", "C#"]
    );
}
```

A user who types a key outside that list still gets a key. To show the
one a score would use:

```rust
use music_theory_core::key::Key;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let typed: Key = "A# major".parse()?;
    assert_eq!(typed.signature().sharps(), 10);
    assert_eq!(typed.simplest_enharmonic()?.to_string(), "Bb major");
    Ok(())
}
```

## Move to a related key

```rust
use music_theory_core::key::Key;
use music_theory_core::{Error, Interval};

fn main() -> Result<(), Error> {
    let key: Key = "D minor".parse()?;
    assert_eq!(key.relative()?.to_string(), "F major");
    assert_eq!(key.parallel()?.to_string(), "D major");
    assert_eq!(key.dominant()?.to_string(), "A minor");
    assert_eq!(key.transpose(Interval::MAJOR_SECOND)?.to_string(), "E minor");
    Ok(())
}
```

To rank candidate keys by how close they are, use `circle_distance`: 0
for the relative key, 1 for the neighbours, up to 6.

```rust
use music_theory_core::key::Key;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let home: Key = "C major".parse()?;
    let mut others: Vec<Key> = ["E major", "F major", "A minor", "Eb major"]
        .iter()
        .map(|text| text.parse())
        .collect::<Result<_, _>>()?;
    others.sort_by_key(|&other| home.circle_distance(other));
    let order: Vec<String> = others.iter().map(|key| key.to_string()).collect();
    assert_eq!(order, ["A minor", "F major", "Eb major", "E major"]);
    Ok(())
}
```

## Name MIDI notes in a key

Without a key, a black key needs a `SpellingPreference`. With one, the
key decides.

```rust
use music_theory_core::key::Key;
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::Error;

fn name(number: u8, key: Key) -> Result<String, Error> {
    let pitch = MidiNote::new(number)?.to_pitch(OctaveConvention::MIDDLE_C4)?;
    Ok(key.spell_pitch(pitch)?.to_string())
}

fn main() -> Result<(), Error> {
    let e_major: Key = "E major".parse()?;
    let a_flat_major: Key = "Ab major".parse()?;
    // The same five keys of the keyboard.
    let notes = [63, 66, 68, 70, 73];
    let in_e: Vec<String> = notes.iter().map(|&n| name(n, e_major)).collect::<Result<_, _>>()?;
    let in_a_flat: Vec<String> =
        notes.iter().map(|&n| name(n, a_flat_major)).collect::<Result<_, _>>()?;
    assert_eq!(in_e, ["D#4", "F#4", "G#4", "A#4", "C#5"]);
    assert_eq!(in_a_flat, ["Eb4", "Gb4", "Ab4", "Bb4", "Db5"]);
    Ok(())
}
```

Notes outside the key get the name of their usual alteration: in a
major key `b2 b3 #4 b6 b7`. [The rule and its
limit](../modules/keys.md#spelling-by-key).

## Name a note's degree

```rust
use music_theory_core::key::{Degree, Key};
use music_theory_core::{Error, NoteName};

fn main() -> Result<(), Error> {
    let key: Key = "G major".parse()?;
    assert_eq!(key.degree_of(NoteName::D)?, Degree::V);
    assert_eq!(key.degree_of(NoteName::F)?.to_string(), "b7");
    assert_eq!(key.note_at("b3".parse()?)?, NoteName::B_FLAT);
    Ok(())
}
```

Degrees are counted against the major scale in a minor key too, so the
third of G minor is `b3`. To ask instead which note of the key's scale a
note is, use `key.scale().degree_of(note)`.

## Next

Chords in a key, Roman numerals and progressions:
[Building progressions](building-progressions.md).
