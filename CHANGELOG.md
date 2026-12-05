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
- A single `Error` type for all fallible operations.
- Documentation site, with every Rust example compiled as a test.
