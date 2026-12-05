---
title: Analyzing Chords
description: How to name the chord a set of notes makes, starting from note names or MIDI input, and how to handle more than one answer.
status: current
category: guide
tags:
  - guide
  - chords
  - analysis
---

# Analyzing chords

How to go from notes to a chord name. The reverse direction is
[Building chords](building-chords.md).

## The short version

Collect the pitch classes, say which one is lowest, and ask.

```rust
use music_theory_core::chord::identify;
use music_theory_core::{Error, NoteName, PitchClassSet, SpellingPreference};

fn main() -> Result<(), Error> {
    let notes: PitchClassSet = [NoteName::E, NoteName::G, NoteName::B, NoteName::D]
        .iter()
        .map(|name| name.pitch_class())
        .collect();
    let candidates = identify(notes, Some(NoteName::E.pitch_class()));

    let best = candidates[0].chord(SpellingPreference::Sharps)?;
    assert_eq!(best.to_string(), "Em7");
    Ok(())
}
```

## There is often more than one answer

The same notes can be several chords. `identify` returns all of them and
ranks them; it never picks silently.

```rust
use music_theory_core::chord::identify;
use music_theory_core::{Error, NoteName, PitchClass, PitchClassSet, SpellingPreference};

fn readings(notes: PitchClassSet, bass: Option<PitchClass>) -> Result<Vec<String>, Error> {
    identify(notes, bass)
        .into_iter()
        .map(|candidate| candidate.chord(SpellingPreference::Flats).map(|c| c.to_string()))
        .collect()
}

fn main() -> Result<(), Error> {
    let notes: PitchClassSet = [NoteName::C, NoteName::E, NoteName::G, NoteName::A]
        .iter()
        .map(|name| name.pitch_class())
        .collect();

    // The bass decides which reading comes first.
    assert_eq!(readings(notes, Some(NoteName::C.pitch_class()))?, ["C6", "Am7/C"]);
    assert_eq!(readings(notes, Some(NoteName::A.pitch_class()))?, ["Am7", "C6/A"]);
    // Without a bass, the more common quality does.
    assert_eq!(readings(notes, None)?, ["Am7", "C6"]);
    Ok(())
}
```

The ranking rules are fixed and documented on the
[module page](../modules/chords.md#identification). An application that
knows more (the key, the previous chord) should use that knowledge to
choose among the candidates.

Symmetric chords have a reading on each of their tones:

```rust
use music_theory_core::chord::identify;
use music_theory_core::{Error, NoteName, PitchClassSet, SpellingPreference};

fn main() -> Result<(), Error> {
    let notes: PitchClassSet = [NoteName::C, NoteName::E, "G#".parse()?]
        .iter()
        .map(|name: &NoteName| name.pitch_class())
        .collect();
    let symbols: Vec<String> = identify(notes, None)
        .into_iter()
        .map(|candidate| candidate.chord(SpellingPreference::Sharps).map(|c| c.to_string()))
        .collect::<Result<_, _>>()?;
    assert_eq!(symbols, ["Caug", "Eaug", "G#aug"]);
    Ok(())
}
```

## Starting from MIDI input

Held keys are note numbers. The lowest is the bass; all of them, reduced
to pitch classes, are the notes.

```rust
use music_theory_core::chord::{identify, Chord};
use music_theory_core::midi::MidiNote;
use music_theory_core::{Error, PitchClassSet, SpellingPreference};

/// The most likely chord for the keys held down, if they make one.
fn chord_for(held: &[u8], preference: SpellingPreference) -> Result<Option<Chord>, Error> {
    let mut notes = PitchClassSet::EMPTY;
    for &number in held {
        notes = notes.with(MidiNote::new(number)?.pitch_class());
    }
    let bass = match held.iter().min() {
        Some(&lowest) => Some(MidiNote::new(lowest)?.pitch_class()),
        None => None,
    };
    identify(notes, bass).first().map(|candidate| candidate.chord(preference)).transpose()
}

fn main() -> Result<(), Error> {
    // E3 G3 C4 E4: C major, first inversion, with the E doubled.
    let chord = chord_for(&[52, 55, 60, 64], SpellingPreference::Flats)?.expect("a chord");
    assert_eq!(chord.to_string(), "C/E");

    // Bb2 D3 F3 Ab3.
    let chord = chord_for(&[46, 50, 53, 56], SpellingPreference::Flats)?.expect("a chord");
    assert_eq!(chord.to_string(), "Bb7");

    // Three adjacent keys are not a built-in chord.
    assert_eq!(chord_for(&[60, 61, 62], SpellingPreference::Flats)?, None);
    Ok(())
}
```

No octave convention is involved: pitch classes do not have one. A MIDI
note has no spelling either, so the caller says whether black keys are
sharps or flats. The chord then spells its own tones: B♭7 has an A♭, and
with `Sharps` the same keys give A♯7 with a G♯.

## Starting from written notes

When the notes are spelled, the spelling is evidence. Take the candidate
whose own tones match what is written.

```rust
use music_theory_core::chord::{identify, Chord};
use music_theory_core::{Error, NoteName, SpellingPreference};

/// The readings of `written` whose chord tones are spelled as written.
fn spelled_readings(written: &[NoteName]) -> Result<Vec<Chord>, Error> {
    let notes = written.iter().map(|name| name.pitch_class()).collect();
    let bass = written.first().map(|name| name.pitch_class());
    let mut matching = Vec::new();
    for candidate in identify(notes, bass) {
        for preference in [SpellingPreference::Sharps, SpellingPreference::Flats] {
            let chord = candidate.chord(preference)?;
            if written.iter().all(|&name| chord.contains(name)) && !matching.contains(&chord) {
                matching.push(chord);
            }
        }
    }
    Ok(matching)
}

fn main() -> Result<(), Error> {
    let parse = |names: &str| -> Result<Vec<NoteName>, Error> {
        names.split(' ').map(str::parse).collect()
    };
    // The same keys, written two ways, are two different chords.
    let sharp: Vec<String> =
        spelled_readings(&parse("F# A# C#")?)?.iter().map(|chord| chord.to_string()).collect();
    assert_eq!(sharp, ["F#"]);
    let flat: Vec<String> =
        spelled_readings(&parse("Gb Bb Db")?)?.iter().map(|chord| chord.to_string()).collect();
    assert_eq!(flat, ["Gb"]);
    Ok(())
}
```

## Comparing chords

To ask whether two chords are the same thing, decide what "same" means.

```rust
use music_theory_core::chord::Chord;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let (a, b): (Chord, Chord) = ("C#m7".parse()?, "Dbm7".parse()?);
    // Written differently.
    assert_ne!(a, b);
    // Sounding the same.
    assert!(a.is_enharmonic_with(b));
    // The same kind of chord.
    assert_eq!(a.quality(), b.quality());

    // How many notes two chords share: useful for smooth changes.
    let (c, am): (Chord, Chord) = ("C".parse()?, "Am".parse()?);
    let shared = c.pitch_class_set() & am.pitch_class_set();
    assert_eq!(shared.len(), 2);
    Ok(())
}
```

## Limits

- **`identify` recognizes complete chords.** For C–E–B♭, a seventh
  chord without its fifth, call
  [`identify_partial`](../modules/chords.md#with-tones-left-out), which
  allows a missing fifth. A missing root or third is not recognized.
- **Only built-in qualities are searched**: the 33 in
  `ChordQuality::NAMED`. A chord outside that list can still be built
  and named from its intervals
  ([Building chords](building-chords.md#from-intervals)).
- **No context.** `chord::identify` does not know the key. When you do,
  call [`harmony::identify`](../modules/harmony.md#from-notes) instead:
  it names the candidates as the key does, ranks them by how well they
  fit, and gives each its Roman numeral. Neither looks at the
  neighbouring chords.
- **It allocates.** `identify` returns a `Vec`; call it when the held
  notes change, on a control thread.
