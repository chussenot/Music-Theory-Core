---
title: Analyzing Chords
description: Reading the interval structure of a group of notes and matching it against chord patterns, ahead of the planned analysis module.
status: current
category: guide
tags:
  - guide
  - chords
  - analysis
---

# Analyzing chords

!!! warning "No identification API yet"
    Chord identification is part of the planned
    [analysis module](../modules/analysis.md). This guide shows the
    reasoning with the implemented API, so that the approach, and its
    limits, are clear. The helper functions are yours to copy; none is
    part of the library.

## Step 1: the structure above a candidate root

Take one note as the root and measure the interval up to each of the
others. `NoteName::interval_to` always measures upwards, which is what a
chord structure is.

```rust
use music_theory_core::{Error, Interval, NoteName};

/// The intervals from `root` up to each note, narrowest first.
fn structure_above(root: NoteName, notes: &[NoteName]) -> Vec<Interval> {
    let mut intervals: Vec<Interval> = notes.iter().map(|&note| root.interval_to(note)).collect();
    intervals.sort_by_key(|interval| interval.semitones());
    intervals
}

fn main() -> Result<(), Error> {
    let notes: Vec<NoteName> = ["E", "G", "C"]
        .into_iter()
        .map(str::parse)
        .collect::<Result<_, _>>()?;

    let above_c: Vec<String> = structure_above(NoteName::C, &notes)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(above_c, ["P1", "M3", "P5"]); // a major triad on C

    let above_e: Vec<String> = structure_above(NoteName::E, &notes)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(above_e, ["P1", "m3", "m6"]); // not a stack of thirds
    Ok(())
}
```

Read from C, the notes are root, major third, perfect fifth. Read from
E, there is a sixth where a fifth should be. So the chord is C major,
and since E is the lowest note played, it is in first inversion.

## Step 2: match every candidate root

Try each note as the root and compare against known structures. Keep
every match: there may be more than one.

```rust
use music_theory_core::{Error, Interval, NoteName};

fn structure_above(root: NoteName, notes: &[NoteName]) -> Vec<Interval> {
    let mut intervals: Vec<Interval> = notes.iter().map(|&note| root.interval_to(note)).collect();
    intervals.sort_by_key(|interval| interval.semitones());
    intervals
}

/// Every reading of `notes` as one of `patterns`: (root, pattern name).
fn identify(
    notes: &[NoteName],
    patterns: &[(&'static str, Vec<Interval>)],
) -> Vec<(NoteName, &'static str)> {
    let mut readings = Vec::new();
    for &root in notes {
        let structure = structure_above(root, notes);
        for (name, pattern) in patterns {
            if &structure == pattern {
                readings.push((root, *name));
            }
        }
    }
    readings
}

fn main() -> Result<(), Error> {
    let pattern = |text: &str| -> Result<Vec<Interval>, Error> {
        text.split_whitespace().map(str::parse).collect()
    };
    let patterns = [
        ("major", pattern("P1 M3 P5")?),
        ("minor", pattern("P1 m3 P5")?),
        ("major sixth", pattern("P1 M3 P5 M6")?),
        ("minor seventh", pattern("P1 m3 P5 m7")?),
    ];
    let notes = |text: &str| -> Result<Vec<NoteName>, Error> {
        text.split_whitespace().map(str::parse).collect()
    };

    // One reading.
    let readings = identify(&notes("E G C")?, &patterns);
    assert_eq!(readings, [(NoteName::C, "major")]);

    // Two readings of the same four notes.
    let readings = identify(&notes("C E G A")?, &patterns);
    assert_eq!(readings, [(NoteName::C, "major sixth"), (NoteName::A, "minor seventh")]);
    Ok(())
}
```

C E G A is both C major sixth and A minor seventh. Neither is wrong.
Which one a listener hears depends on the bass, on what came before, and
on the key. A function returning one name would have to guess; this is
why the planned API returns ranked candidates.

## Step 3: the inversion

The inversion is where the bass, the lowest sounding note, falls in the
structure. That needs octaves, so use `SpelledPitch` and its ordering.

```rust
use music_theory_core::{Error, Interval, NoteName, SpelledPitch};

fn main() -> Result<(), Error> {
    let played: Vec<SpelledPitch> = ["G3", "C4", "E4"]
        .into_iter()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let root = NoteName::C; // from step 2

    let bass = played.iter().min().expect("not empty").name();
    let position = root.interval_to(bass);
    let inversion = match position {
        Interval::PERFECT_UNISON => "root position",
        Interval::MAJOR_THIRD | Interval::MINOR_THIRD => "first inversion",
        Interval::PERFECT_FIFTH => "second inversion",
        _ => "other bass",
    };
    assert_eq!(inversion, "second inversion");
    Ok(())
}
```

## Starting from MIDI input

Notes from a keyboard have no spelling. Two routes:

**Compare by sound.** Reduce everything to semitones above the candidate
root and compare with the patterns' semitones. This always works, and
tells you the chord's sound but not its spelling.

```rust
use music_theory_core::midi::MidiNote;
use music_theory_core::{Error, Interval, PitchClass};

fn main() -> Result<(), Error> {
    let held = [MidiNote::new(61)?, MidiNote::new(65)?, MidiNote::new(68)?];
    let classes: Vec<PitchClass> = held.iter().map(|note| note.pitch_class()).collect();

    let major = [Interval::PERFECT_UNISON, Interval::MAJOR_THIRD, Interval::PERFECT_FIFTH];
    let wanted: Vec<u8> = major
        .iter()
        .map(|interval| interval.semitones().rem_euclid(12) as u8)
        .collect();

    let root = classes.iter().copied().find(|&root| {
        let mut above: Vec<u8> = classes.iter().map(|&class| root.semitones_up_to(class)).collect();
        above.sort_unstable();
        above == wanted
    });
    assert_eq!(root.map(PitchClass::number), Some(1)); // a major triad on pitch class 1
    Ok(())
}
```

**Then spell from the root.** Once a root and a structure are known, the
spelling follows from one decision only, the name of the root. The other
tones are reached by intervals:

```rust
use music_theory_core::{Error, Interval, NoteName, PitchClass, SpellingPreference};

fn main() -> Result<(), Error> {
    let root_class = PitchClass::from_semitones(1);
    let major = [Interval::PERFECT_UNISON, Interval::MAJOR_THIRD, Interval::PERFECT_FIFTH];

    let spell = |preference| -> Result<Vec<String>, Error> {
        let root: NoteName = root_class.spell(preference);
        major
            .iter()
            .map(|&interval| root.transpose(interval).map(|tone| tone.to_string()))
            .collect()
    };
    assert_eq!(spell(SpellingPreference::Flats)?, ["Db", "F", "Ab"]);
    assert_eq!(spell(SpellingPreference::Sharps)?, ["C#", "E#", "G#"]);
    Ok(())
}
```

D♭ major and C♯ major are both correct spellings of those three keys.
Choosing between them is a question about the key, which the planned
[keys module](../modules/keys.md) will answer.

## The limits of this approach

The exact matching above is deliberately simple, and real input breaks
it:

| Real input | What exact matching does |
|---|---|
| Doubled notes (C E G C) | Fails unless duplicates are removed first |
| Omitted fifth (C E B♭ for C7) | No match |
| An added passing note | No match |
| Symmetric chords (augmented, diminished seventh) | Several roots match equally |
| Enharmonic input spelled "wrongly" (C E A♭ for C augmented) | No match on spelled comparison |

Handling these means scoring partial matches and ranking the results,
which is what the planned module is for. Until then, compare by sound
when input is unspelled, deduplicate pitch classes first, and treat the
result as a set of readings.
