---
title: Building Progressions
description: Writing a progression in Roman numerals, hearing it in any key, listing the chords a key offers, reading chords back as numerals, and explaining chromatic chords.
status: current
category: guide
tags:
  - guide
  - progressions
  - harmony
---

# Building progressions

Module references: [Harmony](../modules/harmony.md),
[Progressions](../modules/progressions.md). Notation:
[Roman numerals](../reference/roman-numerals.md).

## Write once, play in any key

A progression in Roman numerals is not in a key until it is given one.

```rust
use music_theory_core::progression::Progression;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let progression: Progression = "I V vi IV".parse()?;
    let chords = |key: &str| -> Result<Vec<String>, Error> {
        Ok(progression
            .chords_in(key.parse()?)?
            .iter()
            .map(|chord| chord.to_string())
            .collect())
    };
    assert_eq!(chords("C major")?, ["C", "G", "Am", "F"]);
    assert_eq!(chords("A major")?, ["A", "E", "F#m", "D"]);
    assert_eq!(chords("Db major")?, ["Db", "Ab", "Bbm", "Gb"]);
    Ok(())
}
```

## List the chords a key offers

```rust
use music_theory_core::harmony::{analyze, diatonic_chord};
use music_theory_core::key::Key;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let key: Key = "G major".parse()?;
    let mut palette = Vec::new();
    for degree in 1..=7 {
        let chord = diatonic_chord(key.scale(), degree, 3)?;
        let numeral = analyze(chord, key)?[0].numeral;
        palette.push(format!("{numeral} {chord}"));
    }
    assert_eq!(
        palette,
        ["I G", "ii Am", "iii Bm", "IV C", "V D", "vi Em", "viio F#dim"]
    );
    Ok(())
}
```

Pass 4 for seventh chords. For a minor key, `key.scale()` is the natural
minor; build the harmonic minor's chords from
`Scale::new(key.tonic(), ScalePattern::HARMONIC_MINOR)`.

To widen the palette with the chords of the parallel key:

```rust
use music_theory_core::harmony::borrowed_chords;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let borrowed: Vec<String> = borrowed_chords("G major".parse()?, 3)?
        .iter()
        .map(|reading| reading.chord.to_string())
        .collect();
    assert_eq!(borrowed, ["Gm", "Adim", "Bb", "Cm", "Dm", "Eb", "F"]);
    Ok(())
}
```

## Build a progression from parts

```rust
use music_theory_core::chord::ChordQuality;
use music_theory_core::harmony::RomanNumeral;
use music_theory_core::key::{Degree, Mode};
use music_theory_core::progression::Progression;

fn main() {
    let two = RomanNumeral::new(Degree::II, ChordQuality::MINOR_SEVENTH);
    let five = RomanNumeral::new(Degree::V, ChordQuality::DOMINANT_SEVENTH);
    let one = RomanNumeral::new(Degree::I, ChordQuality::MAJOR_SEVENTH);
    let progression: Progression = [two, five, one].into_iter().collect();
    assert_eq!(progression.to_string(), "ii7 V7 Imaj7");

    // The same two chords aimed at the fourth degree: a ii-V to IV.
    let aimed: Progression = [two, five]
        .into_iter()
        .map(|numeral| numeral.applied_to(Degree::IV, Mode::Major))
        .collect();
    assert_eq!(aimed.to_string(), "ii7/IV V7/IV");
}
```

## Turn played chords into numerals

Given the key, chords become a progression that can be moved.

```rust
use music_theory_core::chord::Chord;
use music_theory_core::progression::Progression;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let played: Vec<Chord> = ["Am", "F", "C", "G"]
        .iter()
        .map(|symbol| symbol.parse())
        .collect::<Result<_, _>>()?;

    let in_c = Progression::from_chords(&played, "C major".parse()?)?;
    assert_eq!(in_c.to_string(), "vi IV I V");

    // The same chords heard in the relative minor.
    let in_a_minor = Progression::from_chords(&played, "A minor".parse()?)?;
    assert_eq!(in_a_minor.to_string(), "i bVI bIII bVII");

    // Up a tone.
    let moved: Vec<String> = in_c
        .chords_in("D major".parse()?)?
        .iter()
        .map(|chord| chord.to_string())
        .collect();
    assert_eq!(moved, ["Bm", "G", "D", "A"]);
    Ok(())
}
```

Which key the chords are in is the caller's decision: the library does
not estimate it yet.

## Add a secondary dominant

Any major or minor chord can be approached by its own dominant.

```rust
use music_theory_core::chord::Chord;
use music_theory_core::harmony::{analyze, dominant_of};
use music_theory_core::key::Key;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let key: Key = "C major".parse()?;
    let target: Chord = "Dm7".parse()?;
    let approach = dominant_of(target)?;
    assert_eq!(approach.to_string(), "A7");

    // The analysis names it.
    let reading = analyze(approach, key)?[0];
    assert_eq!(reading.numeral.to_string(), "V7/ii");
    Ok(())
}
```

## Substitute a dominant

```rust
use music_theory_core::harmony::tritone_substitute;
use music_theory_core::progression::Progression;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let key = "C major".parse()?;
    let mut chords = "ii7 V7 Imaj7".parse::<Progression>()?.chords_in(key)?;
    if let Some(substitute) = tritone_substitute(chords[1])? {
        chords[1] = substitute;
    }
    let symbols: Vec<String> = chords.iter().map(|chord| chord.to_string()).collect();
    assert_eq!(symbols, ["Dm7", "Db7", "Cmaj7"]);
    assert_eq!(Progression::from_chords(&chords, key)?.to_string(), "ii7 bII7 Imaj7");
    Ok(())
}
```

## Explain a chord that is not in the key

`analyze` returns every reading, best first, each with its source.

```rust
use music_theory_core::harmony::{analyze, Source};
use music_theory_core::key::Key;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let key: Key = "F major".parse()?;
    let explain = |symbol: &str| -> Result<(String, Source), Error> {
        let reading = analyze(symbol.parse()?, key)?[0];
        Ok((reading.numeral.to_string(), reading.source))
    };
    assert_eq!(explain("Bbm")?, ("iv".to_owned(), Source::Borrowed));
    assert_eq!(explain("D7")?, ("V7/ii".to_owned(), Source::SecondaryDominant));
    assert_eq!(explain("Bdim7")?, ("viio7/V".to_owned(), Source::SecondaryLeadingTone));
    assert_eq!(explain("Gb7")?, ("bII7".to_owned(), Source::TritoneSubstitution));
    assert_eq!(explain("B7")?, ("#IV7".to_owned(), Source::Chromatic));
    Ok(())
}
```

`Chromatic` means no rule applied. The numeral still says what the
chord is.

## Find the cadences

```rust
use music_theory_core::progression::{CadenceKind, Progression};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let progression: Progression = "I vi IV V".parse()?;
    let kinds: Vec<CadenceKind> = progression.cadences().iter().map(|c| c.kind).collect();
    assert_eq!(kinds, [CadenceKind::Half]);

    let closed: Progression = "I vi IV V I".parse()?;
    let kinds: Vec<CadenceKind> = closed.cadences().iter().map(|c| c.kind).collect();
    assert_eq!(kinds, [CadenceKind::Authentic]);
    Ok(())
}
```

## Label each chord's function

```rust
use music_theory_core::harmony::Function;
use music_theory_core::progression::Progression;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let progression: Progression = "I vi ii7 V7 I".parse()?;
    let functions: Vec<Option<Function>> =
        progression.numerals().iter().map(|numeral| numeral.function()).collect();
    assert_eq!(
        functions,
        [
            Some(Function::Tonic),
            Some(Function::Tonic),
            Some(Function::Predominant),
            Some(Function::Dominant),
            Some(Function::Tonic),
        ]
    );
    Ok(())
}
```

## What is not here

- **Durations and bars.** A progression is an ordered list; keep
  timing beside it ([why](../modules/progressions.md#no-time-yet)).
- **Inversions in numerals.** Give the realized chord a bass:
  `chord.inversion(1)`.
- **Key detection and modulation.** The key is an input.
- **Voicings.** `chords_in` gives chords, not pitches in a register:
  [Working with voicings](working-with-voicings.md).
