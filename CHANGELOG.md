# Changelog

All notable changes to this project are recorded here. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and
the project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Pitch: `NoteLetter`, `Accidental`, `NoteName`, `SpelledPitch`,
  `PitchClass`, `AbsolutePitch`, `SpellingPreference`; parsing and
  formatting in ASCII and Unicode; enharmonic comparison and respelling.
- Intervals: `Interval` with quality, number and direction; arithmetic,
  inversion, simple form and consonance; spelling-preserving
  transposition.
- MIDI: `MidiNote`, `OctaveConvention`, `PitchBend`, `PitchBendRange`.
- Tuning: `Frequency`, `Cents`, the `Tuning` trait and
  `TwelveToneEqualTemperament`.
- Chords: `ChordQuality` (33 built in, or any set of intervals),
  `Chord` with root and optional bass, inversions, transposition, chord
  symbol parsing and formatting, and `chord::identify`, which returns
  ranked readings of a set of notes.
- Scales: `ScalePattern` (23 built in, or custom), `Scale`, degrees,
  modes by rotation, pitches by scale step, and `scale::identify`.
- Keys: `Key` and `Mode`, `KeySignature`, the thirty conventional keys,
  relative, parallel and neighbouring keys, distance on the circle of
  fifths, `Degree`, and spelling of pitch classes and pitches by key
  (`Key::spell`, `Key::spell_pitch`).
- Harmony: `RomanNumeral` with parsing, formatting and applied chords;
  `diatonic_chord` for any scale; `Function`; `borrowed_chords`,
  `dominant_of` and `tritone_substitute`; `analyze`, which reads a chord
  in a key and says where it comes from; `identify`, which does so from
  notes.
- Progressions: `Progression` in Roman numerals, realized in any key
  and read back from chords; cadence identification.
- Voicings: `Voicing` (up to twelve pitches, lowest first), the close,
  stacked, open and rootless positions of a chord, drops and rotations;
  `Search`, which lists the voicings of a chord within a range and
  spacing constraints, bounded by a limit and a budget; voice-leading
  distance (`Voicing::leading_to`, `Search::leading_from`); `check` for
  parallel fifths, octaves and unisons and for overlap.
- `PitchClassSet`: sets of pitch classes with set operations,
  transposition and the interval vector.
- `Interval::AUGMENTED_SIXTH`.
- `Error::InvalidScalePattern`, `Error::InvalidChordQuality`;
  `Quantity::Degree`, `Quantity::KeySignature`; `Error::InvalidVoicing`.
- A single `Error` type for all fallible operations.
- A test that value operations do not allocate.
- Documentation site, with every Rust example compiled as a test.
