# Music Theory Core

A Rust library of music theory primitives: note spelling, pitch,
intervals, MIDI conversion and tuning. It is the shared musical model of
[M Studio](https://github.com/chussenot/MStudio) and
[Sonomorph](https://github.com/chussenot/sonomorph), and depends on
neither.

- **Spelling is kept.** F♯ and G♭ are different notes that sound alike;
  a major third above E is G♯, never A♭.
- **Conventions are arguments.** The octave of middle C, the reference
  frequency and the choice of sharps or flats are passed in, not assumed.
- **Small and predictable.** No runtime dependencies, no `unsafe`, no
  global state; values are `Copy` and operations on them do not
  allocate.

```rust
use music_theory_core::midi::{MidiNote, OctaveConvention};
use music_theory_core::tuning::{Tuning, TwelveToneEqualTemperament};
use music_theory_core::{Error, Interval, SpelledPitch};

fn main() -> Result<(), Error> {
    // Transposition keeps the spelling.
    let e4: SpelledPitch = "E4".parse()?;
    let third = e4.transpose(Interval::MAJOR_THIRD)?;
    assert_eq!(third.to_string(), "G#4");

    // The interval between two notes depends on how they are written.
    let a_flat: SpelledPitch = "Ab4".parse()?;
    assert_eq!(e4.interval_to(third).to_string(), "M3");
    assert_eq!(e4.interval_to(a_flat).to_string(), "d4");

    // MIDI numbers need an octave convention; frequencies need a tuning.
    let note = MidiNote::from_pitch(third, OctaveConvention::MIDDLE_C4)?;
    assert_eq!(note.number(), 68);
    let hertz = TwelveToneEqualTemperament::A440.frequency(third.to_absolute()).hertz();
    assert!((hertz - 415.30).abs() < 0.01);
    Ok(())
}
```

## Status

Version 0.1, before its first release. Implemented and tested:

| Area | Types |
|---|---|
| Pitch | `NoteLetter`, `Accidental`, `NoteName`, `SpelledPitch`, `PitchClass`, `AbsolutePitch` |
| Intervals | `Interval`, `IntervalQuality`, `Direction`, `Consonance` |
| Chords | `chord::ChordQuality`, `Chord`, chord symbols, `chord::identify` |
| Scales | `scale::ScalePattern`, `Scale`, modes, `scale::identify` |
| Sets | `PitchClassSet` |
| Keys | `key::Key`, `KeySignature`, `Degree`, spelling by key |
| Harmony | `harmony::RomanNumeral`, diatonic and borrowed chords, `harmony::analyze` |
| Progressions | `progression::Progression`, cadences |
| Voicings | `voicing::Voicing`, positions and drops, `voicing::Search`, voice-leading distance |
| MIDI | `midi::MidiNote`, `OctaveConvention`, `PitchBend`, `PitchBendRange` |
| Tuning | `tuning::Frequency`, `Cents`, `Tuning`, `TwelveToneEqualTemperament`, `KeyboardTuning` (temperaments, just scales), `RegularTuning` |
| Analysis | `chord::identify_partial`, `key::estimate`, `harmony::scales_for` |

**Not implemented yet:** melody analysis; key estimation that follows a
modulation; divisions of the octave other than twelve; voicing a whole
progression at once; durations in progressions.
Their designs are documented and marked as planned; see the
[feature status](docs/roadmap/feature-status.md) and the
[roadmap](docs/roadmap/roadmap.md).

## Using it

The crate is not on crates.io yet. Depend on it by git revision:

```toml
[dependencies]
music-theory-core = { git = "https://github.com/chussenot/Music-Theory-Core", rev = "<commit>" }
```

Minimum Rust version: 1.82.

## Documentation

The documentation is under [`docs/`](docs/index.md) and builds into a
site with MkDocs:

```sh
pip install -r requirements-docs.txt
mkdocs serve
```

Start with [Getting started](docs/guides/getting-started.md) or the
[system architecture](docs/architecture/overview.md). Every Rust example
in the documentation is compiled and run by `cargo test`.

## Development

```sh
cargo fmt --check
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
mkdocs build --strict
```

```sh
cargo run --example notes
cargo run --example intervals
cargo run --example midi_and_frequency
cargo run --example chords
cargo run --example scales
cargo run --example keys
cargo run --example progressions
cargo run --example voicings
cargo run --example temperaments
cargo run --example analysis
cargo bench
```

More in [Development](docs/development.md).

## License

[MIT](LICENSE)
