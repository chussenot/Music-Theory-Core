---
title: Notes and Enharmonic Spelling
description: How note names are built from letters and accidentals, what enharmonic equivalence is, and how the library chooses a spelling.
status: current
category: concept
tags:
  - pitch
  - spelling
  - enharmonic
  - concepts
---

# Notes and enharmonic spelling

## Letters and accidentals

A note name is a letter and an accidental.

The seven **letters**, C D E F G A B, are the white keys. They are not
evenly spaced: E–F and B–C are a semitone apart, the others a whole
tone.

| Letter | C | D | E | F | G | A | B |
|---|---|---|---|---|---|---|---|
| Semitones above C | 0 | 2 | 4 | 5 | 7 | 9 | 11 |

An **accidental** moves a letter by semitones without changing the
letter:

| Accidental | Written | Semitones |
|---|---|---|
| Double flat | `bb`, 𝄫 | −2 |
| Flat | `b`, ♭ | −1 |
| Natural | nothing, ♮ | 0 |
| Sharp | `#`, ♯ | +1 |
| Double sharp | `##`, `x`, 𝄪 | +2 |

The library's `Accidental` is a signed number of semitones, so it also
holds the rare triple sharp and anything beyond. Double accidentals are
not exotic: G♯ minor's leading tone is F𝄪, and the diminished seventh
above C is B𝄫.

## Enharmonic equivalence

Two names are **enharmonic** when they land on the same key: C♯ and D♭,
E♯ and F, B♯ and C, F𝄪 and G. They are different names, and in this
library different values:

```rust
use music_theory_core::NoteName;

fn main() {
    let (c_sharp, d_flat) = (NoteName::C_SHARP, NoteName::D_FLAT);
    assert_ne!(c_sharp, d_flat);                       // equality is spelling
    assert!(c_sharp.is_enharmonic_with(d_flat));       // sounding alike is asked for
    assert_eq!(c_sharp.pitch_class(), d_flat.pitch_class());
}
```

`==` compares spelling. Whether two notes sound alike is a separate
question with its own method, so that code never merges them by
accident.

## The line of fifths

Names have a natural order that is not the keyboard's: the order of
perfect fifths.

```text
… F♭ C♭ G♭ D♭ A♭ E♭ B♭ F C G D A E B F♯ C♯ G♯ D♯ A♯ E♯ B♯ …
 -8                    -1 0 1         6                  12
```

Each step right is a perfect fifth up. The seven naturals are adjacent;
each further lap of seven adds a sharp, each lap left a flat. It is a
*line*, not a circle: twelve fifths up from C arrive at B♯, which is
enharmonic to C but is not C.

`NoteName::fifths` gives a name's position, and it is the cleanest way
to see what spelling-preserving transposition does: transposing by an
interval is a constant shift along the line.

```rust
use music_theory_core::{Error, Interval, NoteName};

fn main() -> Result<(), Error> {
    assert_eq!(NoteName::C.fifths(), 0);
    assert_eq!(NoteName::F_SHARP.fifths(), 6);
    assert_eq!(NoteName::G_FLAT.fifths(), -6);

    // A major third is four places along the line, from anywhere.
    for name in [NoteName::C, NoteName::C_SHARP, NoteName::D_FLAT] {
        let third = name.transpose(Interval::MAJOR_THIRD)?;
        assert_eq!(third.fifths(), name.fifths() + 4);
    }
    Ok(())
}
```

Names close together on the line belong to the same keys. That is how a
[key](keys-and-functions.md) chooses spellings: it names the twelve
tones from the stretch of the line around its tonic.

## Choosing a spelling

Going from a key on the keyboard back to a name requires a choice, and
the library makes the caller state it.

**When there is no context**, use a `SpellingPreference`. It gives the
simplest name: a natural where one exists, otherwise one sharp or one
flat.

```rust
use music_theory_core::{Error, NoteName, PitchClass, SpellingPreference};

fn main() -> Result<(), Error> {
    let black_key = PitchClass::from_semitones(10);
    assert_eq!(black_key.spell(SpellingPreference::Sharps), NoteName::A_SHARP);
    assert_eq!(black_key.spell(SpellingPreference::Flats), NoteName::B_FLAT);

    // The same choice simplifies an awkward spelling.
    let f_double_sharp: NoteName = "F##".parse()?;
    assert_eq!(f_double_sharp.respell(SpellingPreference::Sharps), NoteName::G);
    Ok(())
}
```

**When there is context**, do not respell: transpose. An interval
carries the spelling, so the third of a chord on C♯ comes out as E♯
because it was reached by a major third, with no preference involved.

**When there is a key**, it decides: `Key::spell` gives each of the
twelve tones the name it has in that key, so the black key above G is
A♭ in E♭ major and G♯ in E major
([Keys](../modules/keys.md#spelling-by-key)). A
[chord](../modules/chords.md) or a [scale](../modules/scales.md) spells
its own notes.

## Notation accepted and produced

The parser reads ASCII and Unicode; `Display` writes ASCII, and the
alternate form `{:#}` writes Unicode. The full grammar is in
[Musical notation conventions](../reference/notation.md).
