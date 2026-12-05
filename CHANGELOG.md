# Changelog

All notable changes to this project are recorded here. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and
the project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0] - 2026-12-05

### Changed

- **Breaking.** `harmony::Source`, `voicing::FindingKind` and
  `progression::CadenceKind` are `#[non_exhaustive]`: match them with a
  wildcard arm. The result types `ChordMatch`, `PartialChordMatch`,
  `ScaleMatch`, `KeyEstimate`, `Analysis`, `ChordScale`, `Cadence`,
  `Found` and `Led` are `#[non_exhaustive]`: read their fields, do not
  build them.

### Added

- `AbsolutePitch::nearest_in` and `at_or_above`: the nearest pitch
  within a set of pitch classes (snapping to a scale or a key), and the
  next pitch of a class.
- `TwelveToneEqualTemperament::frequency_at`: the frequency of a
  fractional pitch.
- `pentatonic` as a name for the major pentatonic scale.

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
- Tunings: `KeyboardTuning`, any twelve notes repeating at the octave,
  with Pythagorean, quarter-comma meantone, Werckmeister III, Kirnberger
  III, Vallotti and a just scale built in, and constructors from a
  circle of fifths or from cents; `RegularTuning` and the
  `SpelledTuning` trait for tunings that tell G♯ from A♭; `Cents`
  constants for the commas and pure intervals, `Cents::from_ratio`.
- Analysis: `chord::identify_partial` (chords with the fifth left out),
  `key::estimate` (key from a distribution of notes),
  `harmony::scales_for` (the scales that go with a chord, with avoid
  notes).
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
  `Quantity::Degree`, `Quantity::KeySignature`; `Error::InvalidVoicing`, `Error::InvalidTuning`.
- A single `Error` type for all fallible operations.
- A test that value operations do not allocate.
- Documentation site, with every Rust example compiled as a test.
