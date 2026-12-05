---
title: Working with Voicings
description: Voicing a chord in a register, using drops and rootless forms, searching within a range, voicing a progression with little movement and checking the part writing.
status: current
category: guide
tags:
  - guide
  - voicings
  - voice-leading
---

# Working with voicings

A chord is a set of note names. To play it you choose octaves, and that
choice is a voicing. This guide goes from one chord in a register to a
progression voiced with as little movement as the range allows. The
reference is the [voicing module](../modules/voicings.md).

## Put a chord in a register

Give a chord and the octave of its lowest note:

```rust
use music_theory_core::chord::Chord;
use music_theory_core::voicing::Voicing;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let chord: Chord = "Fmaj7".parse()?;

    let close = Voicing::close(chord, 3)?;
    assert_eq!(close.to_string(), "F3 A3 C4 E4");
    assert!(close.is_close());

    let open = Voicing::open(chord, 2)?;
    assert_eq!(open.to_string(), "F2 C3 A3 E4");
    assert_eq!(open.span().to_string(), "M14");
    Ok(())
}
```

The notes keep the spelling of the chord: the third of D♭ major is F,
not E♯, in whatever octave it lands.

## Inversions

The bass of the chord is the lowest note of the voicing, so invert the
chord, or rotate the voicing:

```rust
use music_theory_core::chord::Chord;
use music_theory_core::voicing::Voicing;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let chord: Chord = "G7".parse()?;
    let root = Voicing::close(chord, 3)?;
    assert_eq!(root.to_string(), "G3 B3 D4 F4");

    // By the chord: its second inversion, bass in octave 3.
    let second = chord.inversion(2).ok_or(Error::InvalidVoicing)?;
    assert_eq!(second.to_string(), "G7/D");
    assert_eq!(Voicing::close(second, 3)?.to_string(), "D3 F3 G3 B3");

    // By the voicing: the lowest voice goes above the others.
    let first = root.rotate_up().ok_or(Error::InvalidVoicing)?;
    assert_eq!(first.to_string(), "B3 D4 F4 G4");
    Ok(())
}
```

## Drop voicings

A drop takes a voice of a close voicing, counted from the top, down an
octave. Guitarists and arrangers use them to open a seventh chord
without losing its order:

```rust
use music_theory_core::chord::Chord;
use music_theory_core::voicing::Voicing;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let chord: Chord = "Bbmaj7".parse()?;
    let close = Voicing::close(chord, 4)?;
    assert_eq!(close.to_string(), "Bb4 D5 F5 A5");

    let drop2 = close.drop2().ok_or(Error::InvalidVoicing)?;
    assert_eq!(drop2.to_string(), "F4 Bb4 D5 A5");

    // Each inversion has its own drop 2.
    let first = close.rotate_up().ok_or(Error::InvalidVoicing)?;
    let drop2 = first.drop2().ok_or(Error::InvalidVoicing)?;
    assert_eq!(drop2.to_string(), "A4 D5 F5 Bb5");
    Ok(())
}
```

The drops return `None` when the voicing has too few voices.

## Rootless voicings

When a bass plays the root, a pianist leaves it out. Form A starts on
the third and form B on the seventh. In a ii–V–I, alternating the forms
keeps the hand almost still:

```rust
use music_theory_core::chord::Chord;
use music_theory_core::voicing::{RootlessForm, Voicing};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let voice = |symbol: &str, form, octave| -> Result<Voicing, Error> {
        let chord: Chord = symbol.parse()?;
        Voicing::rootless(chord, form, octave)?.ok_or(Error::InvalidVoicing)
    };
    let dm9 = voice("Dm9", RootlessForm::A, 3)?;
    let g13 = voice("G9add13", RootlessForm::B, 3)?;
    let cmaj9 = voice("Cmaj9", RootlessForm::A, 3)?;

    assert_eq!(dm9.to_string(), "F3 A3 C4 E4");
    assert_eq!(g13.to_string(), "F3 A3 B3 D4 E4");
    assert_eq!(cmaj9.to_string(), "E3 G3 B3 D4");

    assert_eq!(dm9.leading_to(&cmaj9).distance(), 6);
    Ok(())
}
```

The voicing has the tones the chord has. Ask for `Dm9` to get a ninth,
and `G9add13` for a thirteenth chord without its eleventh.

## Find the voicings that fit a range

When no standard position fits, describe what does. A search takes the
chord, the number of voices and a range, then any spacing rules:

```rust
use music_theory_core::chord::Chord;
use music_theory_core::voicing::Search;
use music_theory_core::{Error, Interval};

fn main() -> Result<(), Error> {
    // Four voices for a five-tone chord: let the fifth go.
    let chord: Chord = "E7#9".parse()?;
    let search = Search::new(chord, 4, "E2".parse()?, "A4".parse()?)?
        .optional(Interval::PERFECT_FIFTH)
        .max_bass_gap(12)
        .max_gap(6);
    let found = search.voicings();
    assert!(found.exhaustive);

    let texts: Vec<String> = found.items.iter().map(|v| v.to_string()).collect();
    assert!(texts.contains(&"E3 G#3 D4 F##4".to_owned()));
    for voicing in &found.items {
        assert_eq!(voicing.bass().name().to_string(), "E");
        assert_eq!(voicing.len(), 4);
    }
    Ok(())
}
```

Ranges are yours to state. For an instrument, pass its range; for a
hand, add `max_span`. The library has no table of instruments.

If the result's `exhaustive` is `false`, the search stopped at its
limit or its budget: narrow the range, add a gap, or raise them
([cost and bounds](../modules/voicings.md#cost-and-bounds)).

## Voice a progression with little movement

Realize the progression in a key, voice the first chord, then ask each
next chord for the voicing closest to the one before:

```rust
use music_theory_core::progression::Progression;
use music_theory_core::voicing::{Search, Voicing};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let progression: Progression = "ii7 V7 Imaj7 vi7".parse()?;
    let chords = progression.chords_in("Bb major".parse()?)?;

    let mut voiced = vec![Voicing::close(chords[0], 3)?];
    for &chord in &chords[1..] {
        let previous = voiced[voiced.len() - 1];
        let search = Search::new(chord, 4, "G2".parse()?, "G4".parse()?)?.any_bass();
        let closest = search.leading_from(&previous).items;
        voiced.push(closest.first().ok_or(Error::InvalidVoicing)?.voicing);
    }

    let texts: Vec<String> = voiced.iter().map(|voicing| voicing.to_string()).collect();
    assert_eq!(
        texts,
        ["C3 Eb3 G3 Bb3", "C3 Eb3 F3 A3", "Bb2 D3 F3 A3", "Bb2 D3 F3 G3"]
    );

    // Eight semitones of movement over three changes.
    let moved: u32 = voiced
        .windows(2)
        .map(|pair| pair[0].leading_to(&pair[1]).distance())
        .sum();
    assert_eq!(moved, 8);
    Ok(())
}
```

`any_bass` lets the chords fall into whichever inversion is nearest,
which suits a pad or a comping hand. Leave it out to keep each chord's
bass at the bottom.

This takes the closest voicing at each step. That is not always the
least movement over the whole progression: a slightly longer first step
can make the later ones shorter.

## Check the part writing

`check` reports parallel perfect intervals and overlaps between two
voicings. What to do with them is a matter of style:

```rust
use music_theory_core::voicing::{check, FindingKind, Voicing};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let from: Voicing = "F3 C4 A4".parse()?;
    let parallel: Voicing = "G3 D4 B4".parse()?;
    let contrary: Voicing = "G3 B3 G4".parse()?;

    let findings = check(&from, &parallel).ok_or(Error::InvalidVoicing)?;
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].kind, FindingKind::ParallelFifths);
    assert_eq!((findings[0].lower, findings[0].upper), (0, 1));

    assert!(check(&from, &contrary).ok_or(Error::InvalidVoicing)?.is_empty());
    Ok(())
}
```

To voice a progression without parallels, take the first result of
`leading_from` whose `check` against the previous voicing is empty.

## From and to MIDI

A voicing is spelled pitches, and [MIDI notes](midi-interoperability.md)
convert to and from those:

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::voicing::Voicing;
use music_theory_core::{Error, SpelledPitch};

fn main() -> Result<(), Error> {
    let convention = OctaveConvention::MIDDLE_C4;

    // Out: the note numbers to send.
    let voicing: Voicing = "C3 G3 E4 Bb4".parse()?;
    let numbers = voicing
        .pitches()
        .iter()
        .map(|&pitch| Ok(MidiNote::from_pitch(pitch.to_absolute(), convention)?.number()))
        .collect::<Result<Vec<u8>, Error>>()?;
    assert_eq!(numbers, [48, 55, 64, 70]);

    // In: held notes, named by a key.
    let key: music_theory_core::key::Key = "F major".parse()?;
    let held = [70_u8, 48, 64, 55];
    let pitches = held
        .iter()
        .map(|&number| key.spell_pitch(MidiNote::new(number)?.to_pitch(convention)?))
        .collect::<Result<Vec<SpelledPitch>, Error>>()?;
    assert_eq!(Voicing::new(&pitches)?, voicing);
    Ok(())
}
```

## What is not here

- **Voices that cross.** A voicing is sorted; four named parts that
  cross need their own type.
- **Taste.** The search applies constraints and does not prefer one
  voicing that meets them over another.
- **Instruments.** No fretboard, no hand, no ranges.

See [the module's limits](../modules/voicings.md#limits).
