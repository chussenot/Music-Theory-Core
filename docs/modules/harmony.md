---
title: Harmony
description: The harmony module, with Roman numerals, diatonic and borrowed chords, harmonic function, two substitution rules and the analysis of a chord in a key.
status: current
category: module
tags:
  - harmony
  - roman-numerals
  - module
---

# Harmony

`music_theory_core::harmony` relates chords to a key: it names a chord
by its place in the key, builds the chords a key has, and explains a
chord that the key does not have.

Background: [Keys and harmonic function](../concepts/keys-and-functions.md).
Tasks: [Building progressions](../guides/building-progressions.md).
Notation: [Roman numerals](../reference/roman-numerals.md).

## Scope

| Capability | Status |
|---|---|
| Roman numerals: value, parsing, formatting | Implemented |
| A numeral as a chord in a key, and back | Implemented |
| Applied chords (`V7/ii`) | Implemented, one level |
| Diatonic chords of any scale, triads to thirteenths | Implemented |
| Harmonic function: tonic, predominant, dominant | Implemented, from the degree of the root |
| Borrowed chords (modal interchange with the parallel key) | Implemented |
| Secondary dominants and leading-tone chords | Implemented |
| Tritone substitution | Implemented |
| Analysis of a chord in a key, with ranked readings | Implemented |
| Identification of notes in a key | Implemented for complete chords |
| Inversions in numerals (figured bass) | Deferred: [why](../reference/roman-numerals.md#what-is-not-read) |
| Other substitution rules (relative, diminished) | Planned |
| The scales that go with a chord | Implemented: `scales_for` |
| Pivot chords between two keys | Planned |
| Tension and resolution descriptors | Planned |

## Types and functions

| Item | Is |
|---|---|
| `RomanNumeral` | A chord with its root left relative: a degree, a quality, an optional target. 40 bytes, `Copy` |
| `Function` | `Tonic`, `Predominant` or `Dominant` |
| `diatonic_chord` | The chord a scale has on a degree |
| `borrowed_chords` | The chords of the parallel key that the key lacks |
| `dominant_of`, `tritone_substitute` | Two named rules |
| `analyze` | The readings of a chord in a key |
| `identify` | The readings of a set of notes in a key |
| `Analysis`, `Source` | One reading, and where the chord comes from |

## Roman numerals

A numeral holds the degree of the root, the quality, and optionally the
degree it is applied to. It is the key-independent form of a chord.

```rust
use music_theory_core::chord::ChordQuality;
use music_theory_core::harmony::RomanNumeral;
use music_theory_core::key::{Degree, Key, Mode};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let numeral: RomanNumeral = "ii7".parse()?;
    assert_eq!(numeral.degree(), Degree::II);
    assert_eq!(numeral.quality(), ChordQuality::MINOR_SEVENTH);

    // The same numeral in two keys.
    assert_eq!(numeral.chord_in("C major".parse()?)?.to_string(), "Dm7");
    assert_eq!(numeral.chord_in("Db major".parse()?)?.to_string(), "Ebm7");

    // And back from a chord.
    let key: Key = "G major".parse()?;
    assert_eq!(RomanNumeral::from_chord("Am7".parse()?, key)?, numeral);

    // An applied numeral is read in the key of its target.
    let applied: RomanNumeral = "V7/ii".parse()?;
    assert_eq!(applied.target(), Some((Degree::II, Mode::Minor)));
    assert_eq!(applied.chord_in(key)?.to_string(), "E7");
    Ok(())
}
```

Three conventions are fixed, and stated in full on the
[reference page](../reference/roman-numerals.md):

- **Degrees are measured against the major scale in both modes.** In A
  minor the chord on C is `bIII` and the chord on G is `bVII`; `V7` is
  E7 and `viio7` is G♯ diminished seventh, with no accidental.
- **The quality is written as in a chord symbol**, less the `m` that the
  lower case already says. Any chord quality can be written.
- **No figured bass.** `I6` is a chord with an added sixth. A numeral
  has no inversion; give the chord a bass instead.

## The chords of a scale

`diatonic_chord` stacks every other note of a scale. It works on any
scale, so the chords of the harmonic minor, or of a mode, need no
separate table.

```rust
use music_theory_core::harmony::diatonic_chord;
use music_theory_core::key::Key;
use music_theory_core::scale::{Scale, ScalePattern};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let chords = |scale: Scale, tones| -> Result<Vec<String>, Error> {
        (1..=7)
            .map(|degree| diatonic_chord(scale, degree, tones).map(|chord| chord.to_string()))
            .collect()
    };

    let key: Key = "A major".parse()?;
    assert_eq!(chords(key.scale(), 3)?, ["A", "Bm", "C#m", "D", "E", "F#m", "G#dim"]);
    assert_eq!(
        chords(key.scale(), 4)?,
        ["Amaj7", "Bm7", "C#m7", "Dmaj7", "E7", "F#m7", "G#m7b5"]
    );

    // The harmonic minor has the major dominant and the diminished
    // seventh chord.
    let harmonic = Scale::new(key.tonic(), ScalePattern::HARMONIC_MINOR)?;
    assert_eq!(chords(harmonic, 4)?[4], "E7");
    assert_eq!(chords(harmonic, 4)?[6], "G#dim7");
    Ok(())
}
```

## Function

A numeral's function is read from the degree of its root.

| Function | Degrees |
|---|---|
| Tonic | `I`, `iii`, `vi`, `bIII` |
| Predominant | `ii`, `IV`, `bII`, `bVI` |
| Dominant | `V`, `vii` |
| None given | `bVII`, and the other altered degrees |

```rust
use music_theory_core::harmony::{Function, RomanNumeral};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let function = |text: &str| -> Result<Option<Function>, Error> {
        Ok(text.parse::<RomanNumeral>()?.function())
    };
    assert_eq!(function("vi7")?, Some(Function::Tonic));
    assert_eq!(function("iv")?, Some(Function::Predominant));
    assert_eq!(function("viio7")?, Some(Function::Dominant));
    // An applied chord has its function in the key it is applied to.
    assert_eq!(function("V7/ii")?, Some(Function::Dominant));
    assert_eq!(function("bVII")?, None);
    Ok(())
}
```

Two limits are deliberate. The quality is not considered, so a minor
`v` is called a dominant although it has no leading tone. And `bVII`
gets no function, because the theories that assign one disagree
(dominant in one tradition, subdominant minor in another).

## Two rules of substitution

```rust
use music_theory_core::harmony::{dominant_of, tritone_substitute};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    // The secondary dominant of a chord: a dominant seventh a fifth above.
    assert_eq!(dominant_of("Em".parse()?)?.to_string(), "B7");

    // The tritone substitute of a dominant: the same quality a
    // diminished fifth away.
    let substitute = tritone_substitute("G7".parse()?)?;
    assert_eq!(substitute.map(|chord| chord.to_string()).as_deref(), Some("Db7"));
    // Only a chord with a major third and a minor seventh has one.
    assert_eq!(tritone_substitute("Gmaj7".parse()?)?, None);
    Ok(())
}
```

`borrowed_chords` lists what the parallel key lends:

```rust
use music_theory_core::harmony::borrowed_chords;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let borrowed: Vec<String> = borrowed_chords("G major".parse()?, 3)?
        .iter()
        .map(|reading| format!("{} {}", reading.numeral, reading.chord))
        .collect();
    assert_eq!(
        borrowed,
        ["i Gm", "iio Adim", "bIII Bb", "iv Cm", "v Dm", "bVI Eb", "bVII F"]
    );
    Ok(())
}
```

## Analysis

`analyze` reads a chord in a key and returns every reading, best first.
There is always at least one.

```rust
use music_theory_core::harmony::{analyze, Source};
use music_theory_core::key::Key;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let key: Key = "C major".parse()?;
    let read = |symbol: &str| -> Result<Vec<(String, Source)>, Error> {
        Ok(analyze(symbol.parse()?, key)?
            .iter()
            .map(|reading| (reading.numeral.to_string(), reading.source))
            .collect())
    };

    assert_eq!(read("Dm7")?, [("ii7".to_owned(), Source::Diatonic)]);
    assert_eq!(read("Fm")?, [("iv".to_owned(), Source::Borrowed)]);
    assert_eq!(
        read("A7")?,
        [
            ("V7/ii".to_owned(), Source::SecondaryDominant),
            ("VI7".to_owned(), Source::Chromatic),
        ]
    );
    assert_eq!(read("Ab7")?[0], ("bII7/V".to_owned(), Source::TritoneSubstitution));
    Ok(())
}
```

Each reading says where the chord comes from. The readings are ranked in
this order:

| `Source` | The chord |
|---|---|
| `Diatonic` | uses only notes of the key's scale |
| `HarmonicMinor` | in a minor key, uses the raised seventh degree |
| `MelodicMinor` | in a minor key, uses the raised sixth degree |
| `Borrowed` | belongs to the parallel key |
| `SecondaryDominant` | has a major third and no major seventh, a fifth above a degree of the key |
| `SecondaryLeadingTone` | is diminished or half-diminished, a semitone below a degree of the key |
| `TritoneSubstitution` | has a major third and a minor seventh, a semitone above the tonic or a degree of the key |
| `Chromatic` | is none of these; the numeral states root and quality |

A chord is applied only to a degree that carries a major or minor triad
in the key, and never to the tonic. Roots are compared as spelled: A♭7
is `bII7/V` in C major and G♯7 is not. The bass takes no part.

### From notes

`harmony::identify` starts from pitch classes, as live input does. It
takes each candidate of [`chord::identify`](chords.md#identification),
spells it as the key does, and ranks the candidates by how well they fit
the key.

```rust
use music_theory_core::harmony::identify;
use music_theory_core::{Error, NoteName, PitchClassSet};

fn main() -> Result<(), Error> {
    // Four keys a minor third apart: a diminished seventh chord, with
    // four possible roots.
    let notes: PitchClassSet = [NoteName::G_SHARP, NoteName::B, NoteName::D, NoteName::F]
        .iter()
        .map(|name| name.pitch_class())
        .collect();
    let bass = Some(NoteName::G_SHARP.pitch_class());

    let in_a_minor = identify(notes, bass, "A minor".parse()?)?[0];
    assert_eq!(in_a_minor.chord.to_string(), "G#dim7");
    assert_eq!(in_a_minor.numeral.to_string(), "viio7");

    // In C minor the same keys are the leading-tone chord on B, over A flat.
    let in_c_minor = identify(notes, bass, "C minor".parse()?)?[0];
    assert_eq!(in_c_minor.chord.to_string(), "Bdim7/Ab");
    assert_eq!(in_c_minor.numeral.to_string(), "viio7");
    Ok(())
}
```

## Scales for a chord

`scales_for(chord)` lists the built-in scales on the root of the chord
that contain all its tones: what chord-scale theory offers an improviser.

```rust
use music_theory_core::chord::Chord;
use music_theory_core::harmony::scales_for;
use music_theory_core::scale::ScalePattern;
use music_theory_core::{Error, NoteName, PitchClassSet};

fn main() -> Result<(), Error> {
    let chord: Chord = "Cmaj7".parse()?;
    let scales = scales_for(chord);

    let names: Vec<&str> = scales.iter().filter_map(|s| s.scale.pattern().name()).collect();
    assert_eq!(&names[..2], ["lydian", "major"]);
    assert!(!names.contains(&"mixolydian")); // It has B flat.

    // The major scale has one avoid note over Cmaj7: F, a semitone above E.
    let major = scales.iter().find(|s| s.scale.pattern() == ScalePattern::MAJOR);
    let avoid = major.map(|found| found.avoid);
    assert_eq!(avoid, Some(PitchClassSet::EMPTY.with(NoteName::F.pitch_class())));
    Ok(())
}
```

Each result has its **avoid notes**: the notes of the scale a semitone
above a chord tone, which clash with it when held. Scales with fewer
avoid notes come first, then the more common pattern.

The rule is mechanical. Practice accepts the flat ninth over a dominant
seventh chord, which the rule still marks; and the choice among the
results depends on the key, which this function does not know. In C
major a D minor seventh chord takes the Dorian mode because that is the
scale of the key.

## Limits

- **Context stops at the key.** The chord before and after are not
  considered, so `analyze` cannot tell a secondary dominant that
  resolves from one that does not.
- **The key is given, not found.** To find it from the notes, see
  [`key::estimate`](keys.md#finding-the-key).
- **Complete chords only** in `harmony::identify`, as in
  `chord::identify`. For chords with the fifth left out, use
  [`chord::identify_partial`](chords.md#with-tones-left-out) and
  `analyze` each candidate.

## Cost

| Operation | Allocates | Notes |
|---|---|---|
| `RomanNumeral`: construction, `chord_in`, `from_chord`, `function` | No | `chord_in` takes about 25 ns |
| Formatting a numeral | No | |
| Parsing a numeral | Only on error | About 80 ns |
| `diatonic_chord`, `dominant_of`, `tritone_substitute` | No | |
| `analyze`, `borrowed_chords`, `identify` | Yes | Return a `Vec`; `analyze` takes about 500 ns |

## Depends on

[`chord`](chords.md), [`scale`](scales.md) and [`key`](keys.md).
