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
- `PitchClassSet`: sets of pitch classes with set operations,
  transposition and the interval vector.
- `Interval::AUGMENTED_SIXTH`.
- `Error::InvalidScalePattern`, `Error::InvalidChordQuality`.
- A single `Error` type for all fallible operations.
- A test that value operations do not allocate.
- Documentation site, with every Rust example compiled as a test.
