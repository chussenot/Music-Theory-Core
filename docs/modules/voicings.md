---
title: Voicings
description: The voicing module: chord tones placed in octaves, the standard positions, a bounded search under constraints, voice-leading distance and motion checks.
status: current
category: module
tags:
  - voicings
  - voice-leading
  - module
---

# Voicings

A [chord](chords.md) says which notes sound. A voicing says where: in
which octaves, with which tones doubled or left out. The `voicing`
module holds the voicing type, the positions every textbook names, a
search for the voicings that fit given constraints, and the measure of
how far the voices move from one voicing to the next.

To use it step by step:
[Working with voicings](../guides/working-with-voicings.md).

## Scope

| Capability | Status |
|---|---|
| A voicing: pitches in specific octaves, lowest first | Implemented: `Voicing` |
| Close, stacked and open position of a chord | Implemented |
| Inversions as voicings | Implemented: the voicing of an inverted chord, `rotate_up`, `rotate_down` |
| Drop 2, drop 3, drop 2 and 4, any drop | Implemented |
| Rootless voicings, forms A and B | Implemented |
| Search under constraints: voices, range, gaps, span, bass, optional tones | Implemented: `Search` |
| Voice-leading distance, with the pairing of voices | Implemented: `Voicing::leading_to` |
| The voicing that moves least from another | Implemented: `Search::leading_from` |
| Parallel fifths, octaves and unisons; overlap | Implemented: `check` |
| Voice crossing | Not representable: see [limits](#limits) |
| Direct (hidden) fifths and octaves | Planned |
| A progression voiced as a whole, not chord by chord | Planned |
| Ranges and rules of particular instruments or styles | Not planned: they are the caller's parameters |
| Bass lines and arpeggio structures | Planned |

## A voicing

A `Voicing` is between one and twelve
[spelled pitches](pitch.md), kept sorted from the lowest. It is `Copy`,
37 bytes, and its operations do not allocate.

```rust
use music_theory_core::voicing::Voicing;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    // Read in any order, kept lowest first.
    let voicing: Voicing = "E4 C3 G3".parse()?;
    assert_eq!(voicing.to_string(), "C3 G3 E4");

    assert_eq!(voicing.len(), 3);
    assert_eq!(voicing.bass().to_string(), "C3");
    assert_eq!(voicing.top().to_string(), "E4");
    assert_eq!(voicing.span().to_string(), "M10");
    assert!(!voicing.is_close());

    // Built from pitches.
    let pitches = ["Bb2".parse()?, "D3".parse()?, "Ab3".parse()?];
    let built = Voicing::new(&pitches)?;
    assert_eq!(format!("{built:#}"), "B♭2 D3 A♭3");
    Ok(())
}
```

Because the pitches are sorted, **a voice is a position counted from the
bottom**. Two voices may share a pitch. A voicing is not tied to a
chord: to name what it sounds, give its pitch classes and its bass to
[`chord::identify`](chords.md#identification) or, in a key, to
[`harmony::identify`](harmony.md#from-notes).

## Positions of a chord

Each takes a chord and the octave of the lowest note, and voices every
tone once. The lowest note is the bass of the chord, so an inversion is
the voicing of the inverted chord.

| Function | What it builds | `Cmaj7` from C3 |
|---|---|---|
| `Voicing::close` | The other tones within the octave above the bass | C3 E3 G3 B3 |
| `Voicing::stacked` | Each tone above the one before, in the order of the chord | C3 E3 G3 B3 |
| `Voicing::open` | The close voicing with every second voice from the bottom an octave higher | C3 G3 E4 B4 |
| `Voicing::rootless` | No root; close position from the third (form A) or the seventh (form B) | E3 G3 B3 |

```rust
use music_theory_core::chord::Chord;
use music_theory_core::voicing::{RootlessForm, Voicing};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let chord: Chord = "Dm9".parse()?;
    assert_eq!(Voicing::close(chord, 3)?.to_string(), "D3 E3 F3 A3 C4");
    assert_eq!(Voicing::stacked(chord, 3)?.to_string(), "D3 F3 A3 C4 E4");
    assert_eq!(Voicing::open(chord, 3)?.to_string(), "D3 F3 C4 E4 A4");

    // Inversions and slash chords: the bass is the chord's.
    assert_eq!(Voicing::close("C/E".parse()?, 3)?.to_string(), "E3 G3 C4");
    assert_eq!(Voicing::close("C/D".parse()?, 3)?.to_string(), "D3 E3 G3 C4");

    // Rootless voicings need a third and a seventh.
    let form_a = Voicing::rootless(chord, RootlessForm::A, 3)?;
    assert_eq!(form_a.map(|v| v.to_string()).as_deref(), Some("F3 A3 C4 E4"));
    assert_eq!(Voicing::rootless("C6".parse()?, RootlessForm::A, 3)?, None);
    Ok(())
}
```

A position never adds a tone the chord does not have: the ninth of a
rootless voicing is there if the chord is a ninth chord.

## Transformations

| Method | Effect |
|---|---|
| `drop(n)` | The voice numbered `n` from the top, an octave lower |
| `drop2`, `drop3`, `drop2_and_4` | The named drops |
| `rotate_up` | The lowest voice moved above the top: the next inversion |
| `rotate_down` | The highest voice moved below the bass |
| `transpose(interval)` | Every pitch moved, spelling kept |

```rust
use music_theory_core::voicing::Voicing;
use music_theory_core::{Error, Interval};

fn main() -> Result<(), Error> {
    let close: Voicing = "C4 E4 G4 B4".parse()?;
    let text = |voicing: Option<Voicing>| voicing.map(|voicing| voicing.to_string());

    assert_eq!(text(close.drop2()).as_deref(), Some("G3 C4 E4 B4"));
    assert_eq!(text(close.drop3()).as_deref(), Some("E3 C4 G4 B4"));
    assert_eq!(text(close.drop2_and_4()).as_deref(), Some("C3 G3 E4 B4"));
    assert_eq!(text(close.rotate_up()).as_deref(), Some("E4 G4 B4 C5"));

    // A voicing with three voices has no fourth voice to drop.
    let triad: Voicing = "C4 E4 G4".parse()?;
    assert_eq!(triad.drop2_and_4(), None);

    assert_eq!(close.transpose(Interval::MINOR_THIRD)?.to_string(), "Eb4 G4 Bb4 D5");
    Ok(())
}
```

## Search

`Search` lists the voicings of a chord that fit constraints. The chord,
the number of voices and the range are required; nothing is assumed
about an instrument.

| Constraint | Meaning | Default |
|---|---|---|
| `Search::new(chord, voices, lowest, highest)` | Exactly this many voices, on distinct pitches within the range | Required |
| `max_gap(semitones)` | Between neighbouring voices, the lowest pair excepted | None |
| `max_bass_gap(semitones)` | Between the two lowest voices | None |
| `max_span(semitones)` | From the lowest voice to the highest | None |
| `optional(interval)` | The tone at this interval above the root may be left out | Every tone required |
| `without(interval)` | That tone is left out | |
| `any_bass()` | The lowest voice may be any tone | The bass of the chord |
| `limit(n)` | At most `n` results | 256 |
| `budget(n)` | At most `n` pitches tried | 100 000 |

Every required tone sounds at least once, and a tone may sound in
several octaves. A bass that is not a chord tone (`C/D`) sounds in the
lowest voice only.

```rust
use music_theory_core::chord::Chord;
use music_theory_core::voicing::Search;
use music_theory_core::{Error, Interval};

fn main() -> Result<(), Error> {
    let texts = |search: &Search| -> Vec<String> {
        search.voicings().items.iter().map(|v| v.to_string()).collect()
    };

    // Every three-voice C major from C3 to C5.
    let c: Chord = "C".parse()?;
    let search = Search::new(c, 3, "C3".parse()?, "C5".parse()?)?;
    assert_eq!(
        texts(&search),
        ["C3 E3 G3", "C3 E3 G4", "C3 G3 E4", "C3 E4 G4", "C4 E4 G4"]
    );

    // Five tones do not fit four voices until one is optional.
    let ninth: Chord = "C9".parse()?;
    let four = Search::new(ninth, 4, "C3".parse()?, "E4".parse()?)?;
    assert!(texts(&four).is_empty());
    assert_eq!(
        texts(&four.optional(Interval::PERFECT_FIFTH)),
        ["C3 D3 E3 Bb3", "C3 D3 Bb3 E4", "C3 E3 Bb3 D4", "C3 Bb3 D4 E4"]
    );

    // Rootless, for when something else plays the bass.
    let upper = four.any_bass().without(Interval::PERFECT_UNISON);
    assert_eq!(
        texts(&upper),
        ["D3 E3 G3 Bb3", "D3 G3 Bb3 E4", "E3 G3 Bb3 D4", "G3 Bb3 D4 E4"]
    );
    Ok(())
}
```

**Order.** `voicings` lists from the lowest: by the lowest voice, then
by the next voice up. The order says nothing about quality; the search
has no notion of a good voicing beyond its constraints.

### Cost and bounds

The search places voices from the bottom and abandons a start as soon
as it breaks a constraint. Its work grows with the number of ways of
choosing the voices among the chord's pitches in the range:

| Search | Voicings | Time |
|---|---|---|
| G7, 4 voices, C2 to C5, any bass | 81 | about 8 µs |
| G7, 4 voices, the 88 keys | 532 | about 45 µs |
| C13, 7 voices, C2 to C6 | 4 890 | about 0.9 ms |
| C13, 8 voices, C2 to C7 | 325 755 | about 40 ms, unbounded |
| The same, with the default budget | 14 928, not exhaustive | about 1.2 ms |

Two numbers bound it, and neither is a clock:

- the **limit** caps the results returned;
- the **budget** caps the pitches tried, so a search that would run long
  stops and returns what it has. The default budget is spent in about
  a millisecond on the reference machine.

The result says which happened:

```rust
use music_theory_core::chord::Chord;
use music_theory_core::voicing::Search;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let chord: Chord = "C13".parse()?;
    let wide = Search::new(chord, 8, "C2".parse()?, "C7".parse()?)?;

    let found = wide.limit(usize::MAX).voicings();
    assert!(!found.exhaustive); // The budget ran out.

    let first_ten = wide.limit(10).voicings();
    assert_eq!(first_ten.items.len(), 10);
    assert!(!first_ten.exhaustive); // There were more.

    // The same search gives the same answer.
    assert_eq!(wide.limit(10).voicings(), first_ten);
    Ok(())
}
```

The search is deterministic: the same inputs give the same list in the
same order on every machine, because it stops on a count and not on
elapsed time.

## Voice leading

`from.leading_to(&to)` gives the movement between two voicings: which
voice goes where, and how far.

- **Same number of voices.** Each voice goes to the voice in the same
  position, the lowest to the lowest. No other one-to-one pairing moves
  less.
- **Different numbers.** Voices split or merge. Every voice on each
  side is paired with at least one on the other, pairs do not cross,
  and the pairing with the least total movement is taken.

The **distance** is the sum of the semitones each pair moves, in twelve
tone equal temperament: enharmonic pitches are no distance apart.

```rust
use music_theory_core::voicing::Voicing;
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let dm7: Voicing = "D3 F3 A3 C4".parse()?;
    let g7: Voicing = "D3 F3 G3 B3".parse()?;
    let leading = dm7.leading_to(&g7);
    assert_eq!(leading.distance(), 3);
    assert_eq!(leading.largest(), 2);
    assert_eq!(leading.common_tones(), 2);

    // Four voices to three: D and F both go to E.
    let g7: Voicing = "B3 D4 F4 G4".parse()?;
    let c: Voicing = "C4 E4 G4".parse()?;
    let pairs: Vec<(usize, usize, i32)> = g7
        .leading_to(&c)
        .movements()
        .iter()
        .map(|movement| (movement.from(), movement.to(), movement.semitones()))
        .collect();
    assert_eq!(pairs, [(0, 0, 1), (1, 1, 2), (2, 1, -1), (3, 2, 0)]);
    Ok(())
}
```

`Search::leading_from` ranks the voicings that fit by that distance:
least total movement first, then the smallest largest movement, then
the order of `voicings`. The limit applies after ranking, so the first
result is the closest voicing there is whenever the search is
exhaustive.

```rust
use music_theory_core::chord::Chord;
use music_theory_core::voicing::{Search, Voicing};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let dm7: Voicing = "D3 F3 A3 C4".parse()?;
    let g7: Chord = "G7".parse()?;
    let search = Search::new(g7, 4, "C2".parse()?, "C5".parse()?)?.any_bass();

    let found = search.limit(1).leading_from(&dm7);
    assert!(found.exhaustive);
    assert_eq!(found.items[0].voicing.to_string(), "D3 F3 G3 B3");
    assert_eq!(found.items[0].distance, 3);
    Ok(())
}
```

## Checks

`check(&from, &to)` reports the motions that styles of part writing
single out, for two voicings with the same number of voices:

| Finding | When |
|---|---|
| `ParallelFifths` | Two voices a perfect fifth apart (octaves added or not) move in the same direction to another perfect fifth |
| `ParallelOctaves` | The same, for octaves |
| `ParallelUnisons` | Two voices on one pitch move together to another |
| `Overlap` | A voice moves past where its neighbour was |

```rust
use music_theory_core::voicing::{check, Finding, FindingKind, Voicing};
use music_theory_core::Error;

fn main() -> Result<(), Error> {
    let c: Voicing = "C3 G3 E4 C5".parse()?;
    let d: Voicing = "D3 A3 F4 D5".parse()?;
    let findings = check(&c, &d).ok_or(Error::InvalidVoicing)?;
    assert_eq!(
        findings,
        [
            Finding { kind: FindingKind::ParallelFifths, lower: 0, upper: 1 },
            Finding { kind: FindingKind::ParallelOctaves, lower: 0, upper: 3 },
        ]
    );
    Ok(())
}
```

Whether a finding is a fault is the caller's decision: parallel fifths
are an error in a chorale and the sound of a power-chord riff. Intervals
are judged as written, so a diminished sixth is not a fifth. `check`
returns `None` when the numbers of voices differ.

## Limits

- **No voice crossing.** A voicing is sorted, so a voice is its
  position: a tenor above an alto cannot be written down, and `check`
  cannot report it. Parts that cross need a type that names its voices.
- **The search does not double at the unison.** Its voices are on
  distinct pitches. `Voicing::new` accepts two voices on one pitch.
- **The search does not rank.** It knows constraints, not taste: no
  preference for a third above a low root, no avoidance of a muddy
  interval in the bass. Order the results yourself, or use
  `leading_from`.
- **One chord at a time.** `leading_from` finds the closest voicing to
  the previous one. Choosing each step this way does not always give
  the least movement over a whole progression.
- **Distance is in semitones.** It ignores spelling, and it is not
  defined for other tunings.
- **Checks are few.** Direct fifths and octaves, and fifths by contrary
  motion, are not reported.

These are recorded in [technical debt](../roadmap/technical-debt.md).

## Realtime

Building a position, a drop, a rotation and `leading_to` do not
allocate and take tens of nanoseconds. `Search` and `check` return a
`Vec` and belong on a control thread; the voicing they produce is plain
data that an engine can play
([realtime considerations](../architecture/realtime.md)).

## Depends on

[`pitch`](pitch.md), [`interval`](intervals.md) and [`chord`](chords.md).
